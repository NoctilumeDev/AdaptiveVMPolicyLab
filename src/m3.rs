use crate::grid::TransitionGrid;
use crate::m3_model::{M3Arm, M3Config};
use crate::model::{
    ActionReason, Event, ExperimentConfig, FeedbackConfig, GridSnapshot, Metrics, PageId,
    PolicyAction, PolicyArm, QualificationResult, QualificationState, SimulationResult, sha256_hex,
};
use crate::qualification::{decide, qualify};
use crate::simulator::{Ledger, LruMemory, run_simulation, validate_ledger};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct RowWindowGrid {
    window_size: usize,
    rows: BTreeMap<PageId, VecDeque<PageId>>,
    counts: BTreeMap<(PageId, PageId), u64>,
}

impl RowWindowGrid {
    pub(crate) fn new(window_size: usize) -> Self {
        Self {
            window_size,
            rows: BTreeMap::new(),
            counts: BTreeMap::new(),
        }
    }

    pub(crate) fn observe(&mut self, from: PageId, to: PageId) {
        let row = self.rows.entry(from).or_default();
        row.push_back(to);
        *self.counts.entry((from, to)).or_default() += 1;
        if row.len() > self.window_size {
            let expired = row.pop_front().expect("oversized row has an oldest item");
            let count = self
                .counts
                .get_mut(&(from, expired))
                .expect("retained observation has a count");
            *count -= 1;
            if *count == 0 {
                self.counts.remove(&(from, expired));
            }
        }
    }

    pub(crate) fn snapshot(&self) -> GridSnapshot {
        GridSnapshot {
            counts: self
                .counts
                .iter()
                .map(|((from, to), count)| (format!("{from}->{to}"), *count))
                .collect(),
            row_supports: self
                .rows
                .iter()
                .filter_map(|(from, row)| (!row.is_empty()).then_some((*from, row.len() as u64)))
                .collect(),
        }
    }

    fn row_as_transition_grid(&self, page_universe: &[PageId], current: PageId) -> TransitionGrid {
        let mut row = TransitionGrid::default();
        for next in page_universe {
            let count = self.counts.get(&(current, *next)).copied().unwrap_or(0);
            for _ in 0..count {
                row.observe(current, *next);
            }
        }
        row
    }

    fn content_sha256(&self) -> String {
        let bytes = serde_json::to_vec(&self.snapshot())
            .expect("GridSnapshot serialization is infallible for integer maps");
        sha256_hex(&bytes)
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct M3WindowInputSnapshot {
    pub page_universe: Vec<PageId>,
    pub current_page: PageId,
    pub resident_pages: BTreeSet<PageId>,
    pub grid: GridSnapshot,
    pub qualification: crate::model::QualificationConfig,
}

struct WindowState {
    memory: LruMemory,
    grid: RowWindowGrid,
    ledger: Ledger,
    metrics: Metrics,
}

pub fn as_experiment_config(config: &M3Config) -> ExperimentConfig {
    ExperimentConfig {
        schema_version: "m3-cumulative-adapter/0.1".into(),
        run_class: config.run_class.clone(),
        contract_status: config.contract_status.clone(),
        contract_source_sha256: config.contract_source_sha256.clone(),
        harness_status: config.harness_status.clone(),
        strategy_effect_claims_allowed: config.strategy_effect_claims_allowed,
        world: config.world.clone(),
        qualification: config.qualification.clone(),
        feedback: FeedbackConfig {
            maximum_generation: config.maximum_generation,
            stop_rule: "EVALUATION_END".into(),
            behavior_after_maximum_generation: "FREEZE_AND_RECORD_SKIPPED".into(),
        },
        arms: vec![PolicyArm::P0, PolicyArm::F3],
    }
}

pub fn initial_window_input(config: &M3Config) -> Result<M3WindowInputSnapshot, String> {
    let state = prepare_window(config, "m3-window-input")?;
    let current = config.world.trace[config.world.warmup_boundary - 1];
    Ok(M3WindowInputSnapshot {
        page_universe: config.world.page_universe.clone(),
        current_page: current,
        resident_pages: state.memory.resident_pages(),
        grid: state.grid.snapshot(),
        qualification: config.qualification.clone(),
    })
}

pub(crate) fn qualify_window(
    config: &M3Config,
    grid: &RowWindowGrid,
    current: PageId,
    resident: &BTreeSet<PageId>,
) -> Result<QualificationResult, String> {
    let row = grid.row_as_transition_grid(&config.world.page_universe, current);
    qualify(
        &config.world.page_universe,
        &row,
        current,
        resident,
        &config.qualification,
    )
}

pub fn run_m3_simulation(
    config: &M3Config,
    arm: M3Arm,
    config_sha256: &str,
) -> Result<SimulationResult, String> {
    config.validate()?;
    if !config.arms.contains(&arm) {
        return Err(format!("M3 arm {} is not enabled", arm.label()));
    }
    match arm {
        M3Arm::P0 => run_simulation(&as_experiment_config(config), PolicyArm::P0, config_sha256),
        M3Arm::Cumulative => {
            run_simulation(&as_experiment_config(config), PolicyArm::F3, config_sha256)
        }
        M3Arm::RowWindow4 => run_window_simulation(config, config_sha256),
    }
}

fn run_window_simulation(
    config: &M3Config,
    config_sha256: &str,
) -> Result<SimulationResult, String> {
    let run_id = format!("{}-ROW_WINDOW_4", config.world.world_id);
    let mut state = prepare_window(config, &run_id)?;
    let warmup_grid = state.grid.snapshot();
    let mut generation = 0_u64;

    for current_index in (config.world.warmup_boundary - 1)..(config.world.evaluation_end - 1) {
        let current = config.world.trace[current_index];
        let next = config.world.trace[current_index + 1];
        let qualification =
            qualify_window(config, &state.grid, current, &state.memory.resident_pages())?;
        state.ledger.push(Event::QualificationEvaluated {
            step: current_index,
            state: qualification.state,
            reason: qualification.reason,
            actionable_first: qualification.actionable_first(),
        });
        match qualification.state {
            QualificationState::Known => state.metrics.known_decisions += 1,
            QualificationState::Unknown => state.metrics.unknown_decisions += 1,
            QualificationState::NoCandidate => state.metrics.no_candidate_decisions += 1,
        }
        if let Some(global_top) = qualification.global_ranking.first() {
            state.metrics.global_top1_predictions += 1;
            if global_top.page == next {
                state.metrics.global_top1_correct += 1;
            }
        }
        let action = decide(PolicyArm::F3, Some(&qualification));
        state.ledger.push(Event::DecisionSealed {
            step: current_index,
            arm: PolicyArm::F3,
            qualification_state: Some(qualification.state),
            action: action.clone(),
        });
        match action {
            PolicyAction::Prefetch { page } => {
                state
                    .memory
                    .prefetch(page, current_index, &mut state.ledger, &mut state.metrics)?
            }
            PolicyAction::NoOp { reason } => {
                state.ledger.push(Event::PrefetchSkipped {
                    step: current_index,
                    reason,
                });
                if reason == ActionReason::Abstain {
                    state.metrics.prefetch_abstentions += 1;
                }
            }
        }
        state.metrics.resident_page_steps += state.memory.resident_pages().len() as u64;
        state.memory.demand(
            next,
            current_index + 1,
            true,
            &mut state.ledger,
            &mut state.metrics,
        )?;
        let knowledge_updated = generation < config.maximum_generation;
        state.ledger.push(Event::ObservationRecorded {
            step: current_index + 1,
            from: current,
            to: next,
            knowledge_updated,
        });
        if knowledge_updated {
            state.grid.observe(current, next);
            generation += 1;
            state.metrics.feedback_updates += 1;
            state.ledger.push(Event::KnowledgeGenerationCreated {
                step: current_index + 1,
                generation,
                training_prefix_end: current_index + 1,
                grid_content_sha256: state.grid.content_sha256(),
            });
        } else {
            state.metrics.feedback_skipped_max_generation += 1;
            state.ledger.push(Event::FeedbackSkippedMaxGeneration {
                step: current_index + 1,
                generation,
            });
        }
    }

    state.memory.close_open_prefetches(
        config.world.evaluation_end,
        &mut state.ledger,
        &mut state.metrics,
    );
    let final_lru = state.memory.lru();
    let final_grid = state.grid.snapshot();
    let ledger = state.ledger.into_events();
    validate_ledger(&ledger, &run_id)?;
    Ok(SimulationResult {
        schema_version: "m3-window-simulation-result/0.1".into(),
        run_id,
        arm: PolicyArm::F3,
        world_id: config.world.world_id.clone(),
        config_sha256: config_sha256.into(),
        metrics: state.metrics,
        warmup_grid,
        final_grid,
        final_generation: generation,
        final_resident_lru_oldest_to_newest: final_lru,
        ledger,
    })
}

fn prepare_window(config: &M3Config, run_id: &str) -> Result<WindowState, String> {
    let mut state = WindowState {
        memory: LruMemory::new(
            config.world.capacity,
            &config.world.initial_resident,
            &config.world.initial_lru_oldest_to_newest,
        )?,
        grid: RowWindowGrid::new(config.window_size),
        ledger: Ledger::new(run_id.into()),
        metrics: Metrics::default(),
    };
    for step in 0..config.world.warmup_boundary {
        let page = config.world.trace[step];
        state
            .memory
            .demand(page, step, false, &mut state.ledger, &mut state.metrics)?;
        if step > 0 {
            state.grid.observe(config.world.trace[step - 1], page);
        }
    }
    Ok(state)
}

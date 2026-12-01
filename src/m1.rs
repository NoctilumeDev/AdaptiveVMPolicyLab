use crate::grid::TransitionGrid;
use crate::m1_model::{M1Arm, M1Config, M1SimulationResult};
use crate::model::{
    ActionReason, Event, GridSnapshot, Metrics, PageId, PolicyAction, PolicyArm,
    QualificationResult, QualificationState,
};
use crate::qualification::{decide, qualify};
use crate::simulator::{Ledger, LruMemory, validate_ledger};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct SecondOrderGrid {
    counts: BTreeMap<(PageId, PageId, PageId), u64>,
    row_supports: BTreeMap<(PageId, PageId), u64>,
}

impl SecondOrderGrid {
    fn observe(&mut self, previous: PageId, current: PageId, next: PageId) {
        *self.counts.entry((previous, current, next)).or_default() += 1;
        *self.row_supports.entry((previous, current)).or_default() += 1;
    }

    fn count(&self, previous: PageId, current: PageId, next: PageId) -> u64 {
        self.counts
            .get(&(previous, current, next))
            .copied()
            .unwrap_or(0)
    }

    fn row_as_first_order(
        &self,
        page_universe: &[PageId],
        previous: PageId,
        current: PageId,
    ) -> TransitionGrid {
        let mut row = TransitionGrid::default();
        for next in page_universe {
            for _ in 0..self.count(previous, current, *next) {
                row.observe(current, *next);
            }
        }
        row
    }

    fn snapshot(&self) -> SecondOrderSnapshot {
        SecondOrderSnapshot {
            counts: self
                .counts
                .iter()
                .map(|((previous, current, next), count)| {
                    (format!("{previous},{current}->{next}"), *count)
                })
                .collect(),
            row_supports: self
                .row_supports
                .iter()
                .map(|((previous, current), support)| (format!("{previous},{current}"), *support))
                .collect(),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct SecondOrderSnapshot {
    pub counts: BTreeMap<String, u64>,
    pub row_supports: BTreeMap<String, u64>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct M1PolicyInputSnapshot {
    pub arm: M1Arm,
    pub page_universe: Vec<PageId>,
    pub previous_demand_page: PageId,
    pub current_page: PageId,
    pub resident_pages: BTreeSet<PageId>,
    pub first_order_grid: GridSnapshot,
    pub second_order_grid: SecondOrderSnapshot,
    pub qualification: crate::model::QualificationConfig,
}

struct Prepared {
    memory: LruMemory,
    first_order: TransitionGrid,
    second_order: SecondOrderGrid,
    ledger: Ledger,
    metrics: Metrics,
}

pub fn initial_policy_input(
    config: &M1Config,
    arm: M1Arm,
) -> Result<M1PolicyInputSnapshot, String> {
    let state = prepare(
        config,
        &format!("{}-{}-input", config.world.world_id, arm.label()),
    )?;
    let current_index = config.world.warmup_boundary - 1;
    Ok(M1PolicyInputSnapshot {
        arm,
        page_universe: config.world.page_universe.clone(),
        previous_demand_page: config.world.trace[current_index - 1],
        current_page: config.world.trace[current_index],
        resident_pages: state.memory.resident_pages(),
        first_order_grid: state.first_order.snapshot(),
        second_order_grid: state.second_order.snapshot(),
        qualification: config.qualification.clone(),
    })
}

pub fn initial_qualification(
    config: &M1Config,
    arm: M1Arm,
) -> Result<Option<QualificationResult>, String> {
    if arm == M1Arm::P0 {
        return Ok(None);
    }
    let state = prepare(
        config,
        &format!("{}-{}-qualification", config.world.world_id, arm.label()),
    )?;
    let current_index = config.world.warmup_boundary - 1;
    qualify_for(
        config,
        arm,
        &state.first_order,
        &state.second_order,
        config.world.trace[current_index - 1],
        config.world.trace[current_index],
        &state.memory.resident_pages(),
    )
    .map(Some)
}

pub fn run_m1_simulation(
    config: &M1Config,
    arm: M1Arm,
    config_sha256: &str,
) -> Result<M1SimulationResult, String> {
    config.validate()?;
    if !config.arms.contains(&arm) {
        return Err(format!("M1 arm {} is not enabled", arm.label()));
    }
    let run_id = format!("{}-{}", config.world.world_id, arm.label());
    let mut state = prepare(config, &run_id)?;

    for current_index in (config.world.warmup_boundary - 1)..(config.world.evaluation_end - 1) {
        let previous = config.world.trace[current_index - 1];
        let current = config.world.trace[current_index];
        let next = config.world.trace[current_index + 1];
        let resident = state.memory.resident_pages();
        let qualification = if arm == M1Arm::P0 {
            None
        } else {
            let result = qualify_for(
                config,
                arm,
                &state.first_order,
                &state.second_order,
                previous,
                current,
                &resident,
            )?;
            state.ledger.push(Event::QualificationEvaluated {
                step: current_index,
                state: result.state,
                reason: result.reason,
                actionable_first: result.actionable_first(),
            });
            match result.state {
                QualificationState::Known => state.metrics.known_decisions += 1,
                QualificationState::Unknown => state.metrics.unknown_decisions += 1,
                QualificationState::NoCandidate => state.metrics.no_candidate_decisions += 1,
            }
            if let Some(global_top) = result.global_ranking.first() {
                state.metrics.global_top1_predictions += 1;
                if global_top.page == next {
                    state.metrics.global_top1_correct += 1;
                }
            }
            Some(result)
        };
        let policy_arm = if arm == M1Arm::P0 {
            PolicyArm::P0
        } else {
            PolicyArm::F1
        };
        let action = decide(policy_arm, qualification.as_ref());
        state.ledger.push(Event::DecisionSealed {
            step: current_index,
            arm: policy_arm,
            qualification_state: qualification.as_ref().map(|result| result.state),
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
    }

    state.memory.close_open_prefetches(
        config.world.evaluation_end,
        &mut state.ledger,
        &mut state.metrics,
    );
    let predictor_cells = match arm {
        M1Arm::P0 => 0,
        M1Arm::P1 => state.first_order.snapshot().counts.len(),
        M1Arm::P2 => state.second_order.counts.len(),
    };
    let final_lru = state.memory.lru();
    let ledger = state.ledger.into_events();
    validate_ledger(&ledger, &run_id)?;
    Ok(M1SimulationResult {
        schema_version: "m1-simulation-result/0.1".into(),
        run_id,
        arm,
        world_id: config.world.world_id.clone(),
        config_sha256: config_sha256.into(),
        metrics: state.metrics,
        predictor_cells,
        context_width: arm.context_width(),
        final_resident_lru_oldest_to_newest: final_lru,
        ledger,
    })
}

fn prepare(config: &M1Config, run_id: &str) -> Result<Prepared, String> {
    let mut state = Prepared {
        memory: LruMemory::new(
            config.world.capacity,
            &config.world.initial_resident,
            &config.world.initial_lru_oldest_to_newest,
        )?,
        first_order: TransitionGrid::default(),
        second_order: SecondOrderGrid::default(),
        ledger: Ledger::new(run_id.into()),
        metrics: Metrics::default(),
    };
    for step in 0..config.world.warmup_boundary {
        let page = config.world.trace[step];
        state
            .memory
            .demand(page, step, false, &mut state.ledger, &mut state.metrics)?;
        if step > 0 {
            state
                .first_order
                .observe(config.world.trace[step - 1], page);
        }
        if step > 1 {
            state.second_order.observe(
                config.world.trace[step - 2],
                config.world.trace[step - 1],
                page,
            );
        }
    }
    Ok(state)
}

fn qualify_for(
    config: &M1Config,
    arm: M1Arm,
    first_order: &TransitionGrid,
    second_order: &SecondOrderGrid,
    previous: PageId,
    current: PageId,
    resident: &BTreeSet<PageId>,
) -> Result<QualificationResult, String> {
    match arm {
        M1Arm::P0 => Err("P0 has no qualification".into()),
        M1Arm::P1 => qualify(
            &config.world.page_universe,
            first_order,
            current,
            resident,
            &config.qualification,
        ),
        M1Arm::P2 => {
            let row =
                second_order.row_as_first_order(&config.world.page_universe, previous, current);
            qualify(
                &config.world.page_universe,
                &row,
                current,
                resident,
                &config.qualification,
            )
        }
    }
}

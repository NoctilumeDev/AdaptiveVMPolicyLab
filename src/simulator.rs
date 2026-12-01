use crate::grid::TransitionGrid;
use crate::model::{
    ActionReason, Event, ExperimentConfig, LedgerEvent, LoadCause, Metrics, PageId, PolicyAction,
    PolicyArm, PrefetchOutcome, QualificationConfig, QualificationState, SimulationResult,
};
use crate::qualification::{decide, qualify};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct PolicyInputSnapshot {
    pub page_universe: Vec<PageId>,
    pub current_page: PageId,
    pub resident_pages: BTreeSet<PageId>,
    pub warmup_grid: crate::model::GridSnapshot,
    pub qualification: QualificationConfig,
}

#[derive(Clone, Debug)]
struct Residency {
    id: u64,
    source: LoadCause,
    used_by_demand: bool,
}

#[derive(Clone, Debug)]
pub(crate) struct LruMemory {
    capacity: usize,
    oldest_to_newest: VecDeque<PageId>,
    residencies: BTreeMap<PageId, Residency>,
    next_residency_id: u64,
}

impl LruMemory {
    pub(crate) fn new(
        capacity: usize,
        initial_resident: &[PageId],
        initial_lru: &[PageId],
    ) -> Result<Self, String> {
        let mut residencies = BTreeMap::new();
        let mut next_residency_id = 1;
        for page in initial_resident {
            residencies.insert(
                *page,
                Residency {
                    id: next_residency_id,
                    source: LoadCause::Demand,
                    used_by_demand: true,
                },
            );
            next_residency_id += 1;
        }
        let memory = Self {
            capacity,
            oldest_to_newest: initial_lru.iter().copied().collect(),
            residencies,
            next_residency_id,
        };
        memory.validate()?;
        Ok(memory)
    }

    pub(crate) fn resident_pages(&self) -> BTreeSet<PageId> {
        self.residencies.keys().copied().collect()
    }

    pub(crate) fn lru(&self) -> Vec<PageId> {
        self.oldest_to_newest.iter().copied().collect()
    }

    fn validate(&self) -> Result<(), String> {
        if self.residencies.len() > self.capacity {
            return Err("resident set exceeds capacity".into());
        }
        let lru: BTreeSet<_> = self.oldest_to_newest.iter().copied().collect();
        let resident: BTreeSet<_> = self.residencies.keys().copied().collect();
        if lru != resident || self.oldest_to_newest.len() != self.residencies.len() {
            return Err("LRU and resident set diverged".into());
        }
        Ok(())
    }

    fn touch(&mut self, page: PageId) {
        let position = self
            .oldest_to_newest
            .iter()
            .position(|candidate| *candidate == page)
            .expect("resident page must exist in LRU");
        self.oldest_to_newest.remove(position);
        self.oldest_to_newest.push_back(page);
    }

    fn load(
        &mut self,
        page: PageId,
        source: LoadCause,
        step: usize,
        in_evaluation: bool,
        ledger: &mut Ledger,
        metrics: &mut Metrics,
    ) -> Result<u64, String> {
        if self.residencies.contains_key(&page) {
            return Err(format!("attempted to load resident page {page}"));
        }
        if self.residencies.len() == self.capacity {
            let victim = self
                .oldest_to_newest
                .pop_front()
                .expect("full memory must have an LRU victim");
            let residency = self
                .residencies
                .remove(&victim)
                .expect("LRU victim must be resident");
            ledger.push(Event::PageEvicted {
                step,
                page: victim,
                residency_id: residency.id,
                cause: source,
            });
            if in_evaluation {
                metrics.page_evictions += 1;
            }
            if residency.source == LoadCause::Prefetch && !residency.used_by_demand {
                ledger.push(Event::PrefetchLifecycleClosed {
                    step,
                    page: victim,
                    residency_id: residency.id,
                    outcome: PrefetchOutcome::EvictedUnused,
                });
                if in_evaluation {
                    metrics.evicted_unused_prefetches += 1;
                }
            }
        }
        let residency_id = self.next_residency_id;
        self.next_residency_id += 1;
        self.residencies.insert(
            page,
            Residency {
                id: residency_id,
                source,
                used_by_demand: false,
            },
        );
        self.oldest_to_newest.push_back(page);
        ledger.push(Event::PageLoaded {
            step,
            page,
            residency_id,
            cause: source,
        });
        self.validate()?;
        Ok(residency_id)
    }

    pub(crate) fn demand(
        &mut self,
        page: PageId,
        step: usize,
        in_evaluation: bool,
        ledger: &mut Ledger,
        metrics: &mut Metrics,
    ) -> Result<(), String> {
        let hit = self.residencies.contains_key(&page);
        if hit {
            let lifecycle = {
                let residency = self
                    .residencies
                    .get_mut(&page)
                    .expect("hit page must be resident");
                let was_unused_prefetch =
                    residency.source == LoadCause::Prefetch && !residency.used_by_demand;
                residency.used_by_demand = true;
                was_unused_prefetch.then_some(residency.id)
            };
            if let Some(residency_id) = lifecycle {
                ledger.push(Event::PrefetchLifecycleClosed {
                    step,
                    page,
                    residency_id,
                    outcome: PrefetchOutcome::Useful,
                });
                if in_evaluation {
                    metrics.useful_prefetches += 1;
                }
            }
            self.touch(page);
        } else {
            if in_evaluation {
                metrics.demand_faults += 1;
                metrics.demand_page_loads += 1;
                metrics.backing_store_reads += 1;
            }
            self.load(
                page,
                LoadCause::Demand,
                step,
                in_evaluation,
                ledger,
                metrics,
            )?;
            self.residencies
                .get_mut(&page)
                .expect("new demand page must be resident")
                .used_by_demand = true;
        }
        let residency_id = self
            .residencies
            .get(&page)
            .expect("demand page must be resident after demand")
            .id;
        ledger.push(Event::DemandAccess {
            step,
            page,
            hit,
            residency_id,
            in_evaluation,
        });
        if in_evaluation {
            metrics.evaluation_demand_accesses += 1;
        }
        self.validate()
    }

    pub(crate) fn prefetch(
        &mut self,
        page: PageId,
        step: usize,
        ledger: &mut Ledger,
        metrics: &mut Metrics,
    ) -> Result<(), String> {
        if self.residencies.contains_key(&page) {
            return Err("ILLEGAL_SEALED_ACTION: prefetch target is already resident".into());
        }
        ledger.push(Event::PrefetchRequested { step, page });
        metrics.prefetch_requests += 1;
        metrics.prefetch_page_loads += 1;
        metrics.backing_store_reads += 1;
        self.load(page, LoadCause::Prefetch, step, true, ledger, metrics)?;
        Ok(())
    }

    pub(crate) fn close_open_prefetches(
        &self,
        step: usize,
        ledger: &mut Ledger,
        metrics: &mut Metrics,
    ) {
        for (page, residency) in &self.residencies {
            if residency.source == LoadCause::Prefetch && !residency.used_by_demand {
                ledger.push(Event::PrefetchLifecycleClosed {
                    step,
                    page: *page,
                    residency_id: residency.id,
                    outcome: PrefetchOutcome::ResidentUnusedAtEnd,
                });
                metrics.resident_unused_prefetches_at_end += 1;
            }
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Ledger {
    run_id: String,
    events: Vec<LedgerEvent>,
}

impl Ledger {
    pub(crate) fn new(run_id: String) -> Self {
        Self {
            run_id,
            events: Vec::new(),
        }
    }

    pub(crate) fn push(&mut self, event: Event) {
        self.events.push(LedgerEvent {
            sequence: self.events.len() as u64,
            run_id: self.run_id.clone(),
            event,
        });
    }

    pub(crate) fn into_events(self) -> Vec<LedgerEvent> {
        self.events
    }
}

#[derive(Clone, Debug)]
struct WarmupState {
    memory: LruMemory,
    grid: TransitionGrid,
    ledger: Ledger,
    metrics: Metrics,
}

pub fn initial_policy_input(config: &ExperimentConfig) -> Result<PolicyInputSnapshot, String> {
    let state = prepare_warmup(config, "future-isolation-probe")?;
    let current_page = config.world.trace[config.world.warmup_boundary - 1];
    Ok(PolicyInputSnapshot {
        page_universe: config.world.page_universe.clone(),
        current_page,
        resident_pages: state.memory.resident_pages(),
        warmup_grid: state.grid.snapshot(),
        qualification: config.qualification.clone(),
    })
}

pub fn run_simulation(
    config: &ExperimentConfig,
    arm: PolicyArm,
    config_sha256: &str,
) -> Result<SimulationResult, String> {
    config.validate()?;
    if !config.arms.contains(&arm) {
        return Err(format!("arm {} is not enabled by config", arm.label()));
    }
    let run_id = format!("{}-{}", config.world.world_id, arm.label());
    let mut state = prepare_warmup(config, &run_id)?;
    let warmup_grid = state.grid.snapshot();
    let mut generation = 0_u64;
    let first_decision_index = config.world.warmup_boundary - 1;

    for current_index in first_decision_index..(config.world.evaluation_end - 1) {
        let current_page = config.world.trace[current_index];
        let next_page = config.world.trace[current_index + 1];
        let resident = state.memory.resident_pages();

        let qualification = if arm == PolicyArm::P0 {
            None
        } else {
            let result = qualify(
                &config.world.page_universe,
                &state.grid,
                current_page,
                &resident,
                &config.qualification,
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
                if global_top.page == next_page {
                    state.metrics.global_top1_correct += 1;
                }
            }
            Some(result)
        };

        let action = decide(arm, qualification.as_ref());
        state.ledger.push(Event::DecisionSealed {
            step: current_index,
            arm,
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
        state.metrics.resident_page_steps += state.memory.residencies.len() as u64;

        state.memory.demand(
            next_page,
            current_index + 1,
            true,
            &mut state.ledger,
            &mut state.metrics,
        )?;
        let knowledge_updated =
            arm.feedback_enabled() && generation < config.feedback.maximum_generation;
        state.ledger.push(Event::ObservationRecorded {
            step: current_index + 1,
            from: current_page,
            to: next_page,
            knowledge_updated,
        });
        if knowledge_updated {
            state.grid.observe(current_page, next_page);
            generation += 1;
            state.metrics.feedback_updates += 1;
            state.ledger.push(Event::KnowledgeGenerationCreated {
                step: current_index + 1,
                generation,
                training_prefix_end: current_index + 1,
                grid_content_sha256: state.grid.content_sha256(),
            });
        } else if arm.feedback_enabled() {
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
    validate_ledger(&state.ledger.events, &run_id)?;
    let final_grid = state.grid.snapshot();

    Ok(SimulationResult {
        schema_version: "simulation-result/0.2".into(),
        run_id,
        arm,
        world_id: config.world.world_id.clone(),
        config_sha256: config_sha256.into(),
        metrics: state.metrics,
        warmup_grid,
        final_grid,
        final_generation: generation,
        final_resident_lru_oldest_to_newest: state.memory.lru(),
        ledger: state.ledger.events,
    })
}

fn prepare_warmup(config: &ExperimentConfig, run_id: &str) -> Result<WarmupState, String> {
    let mut state = WarmupState {
        memory: LruMemory::new(
            config.world.capacity,
            &config.world.initial_resident,
            &config.world.initial_lru_oldest_to_newest,
        )?,
        grid: TransitionGrid::default(),
        ledger: Ledger::new(run_id.into()),
        metrics: Metrics::default(),
    };
    let mut previous = None;
    for (step, page) in config
        .world
        .trace
        .iter()
        .copied()
        .take(config.world.warmup_boundary)
        .enumerate()
    {
        state
            .memory
            .demand(page, step, false, &mut state.ledger, &mut state.metrics)?;
        if let Some(from) = previous {
            state.grid.observe(from, page);
            state.ledger.push(Event::ObservationRecorded {
                step,
                from,
                to: page,
                knowledge_updated: true,
            });
        }
        previous = Some(page);
    }
    let current_page = config.world.trace[config.world.warmup_boundary - 1];
    if !state.memory.residencies.contains_key(&current_page) {
        return Err("INVALID_RUNTIME_CHECKPOINT: current warmup page is not resident".into());
    }
    Ok(state)
}

pub fn validate_ledger(events: &[LedgerEvent], run_id: &str) -> Result<(), String> {
    for (expected, event) in events.iter().enumerate() {
        if event.sequence != expected as u64 {
            return Err(format!("ledger sequence gap at index {expected}"));
        }
        if event.run_id != run_id {
            return Err(format!("ledger run identity mismatch at index {expected}"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config() -> ExperimentConfig {
        ExperimentConfig::from_bytes(include_bytes!("../config/m0-development.json")).unwrap()
    }

    #[test]
    fn forced_prefetch_can_pollute_lru() {
        let config = config();
        let forced = run_simulation(&config, PolicyArm::F0, "test").unwrap();
        let abstaining = run_simulation(&config, PolicyArm::F1, "test").unwrap();
        assert!(forced.metrics.demand_faults > abstaining.metrics.demand_faults);
        assert!(forced.metrics.prefetch_page_loads > 0);
        assert_eq!(abstaining.metrics.prefetch_page_loads, 0);
    }

    #[test]
    fn replay_is_byte_semantically_deterministic() {
        let config = config();
        let left = run_simulation(&config, PolicyArm::F0, "same").unwrap();
        let right = run_simulation(&config, PolicyArm::F0, "same").unwrap();
        assert_eq!(left, right);
    }
}

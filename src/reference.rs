//! Independent, deliberately duplicated reference calculations.
//!
//! This module may import shared data contracts, but it must not import production execution,
//! grid, ranking, qualification, or action helpers.

use crate::model::{
    ExperimentConfig, GridSnapshot, PageId, PolicyArm, QualificationState, ReferenceProjection,
};
use std::collections::{BTreeMap, BTreeSet};

pub fn reference_warmup_grid(config: &ExperimentConfig) -> GridSnapshot {
    let mut counts: BTreeMap<(PageId, PageId), u64> = BTreeMap::new();
    let mut supports: BTreeMap<PageId, u64> = BTreeMap::new();
    for pair in config.world.trace[..config.world.warmup_boundary].windows(2) {
        *counts.entry((pair[0], pair[1])).or_default() += 1;
        *supports.entry(pair[0]).or_default() += 1;
    }
    GridSnapshot {
        counts: counts
            .into_iter()
            .map(|((from, to), count)| (format!("{from}->{to}"), count))
            .collect(),
        row_supports: supports,
    }
}

pub fn run_reference(
    config: &ExperimentConfig,
    arm: PolicyArm,
) -> Result<ReferenceProjection, String> {
    config.validate()?;
    let mut state = RefState {
        capacity: config.world.capacity,
        lru: config.world.initial_lru_oldest_to_newest.clone(),
        counts: BTreeMap::new(),
        supports: BTreeMap::new(),
        output: ReferenceProjection {
            demand_faults: 0,
            demand_page_loads: 0,
            prefetch_page_loads: 0,
            backing_store_reads: 0,
            page_evictions: 0,
            prefetch_requests: 0,
            prefetch_abstentions: 0,
            known_decisions: 0,
            unknown_decisions: 0,
            no_candidate_decisions: 0,
            feedback_updates: 0,
            feedback_skipped_max_generation: 0,
            final_grid: GridSnapshot {
                counts: BTreeMap::new(),
                row_supports: BTreeMap::new(),
            },
            final_generation: 0,
            final_resident_lru_oldest_to_newest: Vec::new(),
        },
    };

    for step in 0..config.world.warmup_boundary {
        let page = config.world.trace[step];
        state.access(page, false);
        if step > 0 {
            let from = config.world.trace[step - 1];
            *state.counts.entry((from, page)).or_default() += 1;
            *state.supports.entry(from).or_default() += 1;
        }
    }

    for current_index in (config.world.warmup_boundary - 1)..(config.world.evaluation_end - 1) {
        let current = config.world.trace[current_index];
        if !state.lru.contains(&current) {
            return Err("reference checkpoint current page is not resident".into());
        }
        if arm != PolicyArm::P0 {
            let decision = state.classify(config, current)?;
            match decision.state {
                QualificationState::Known => state.output.known_decisions += 1,
                QualificationState::Unknown => state.output.unknown_decisions += 1,
                QualificationState::NoCandidate => state.output.no_candidate_decisions += 1,
            }
            let prefetch_target = match decision.state {
                QualificationState::NoCandidate => None,
                QualificationState::Known => decision.first,
                QualificationState::Unknown if arm.abstention_enabled() => {
                    state.output.prefetch_abstentions += 1;
                    None
                }
                QualificationState::Unknown => decision.first,
            };
            if let Some(page) = prefetch_target {
                if state.lru.contains(&page) {
                    return Err("reference selected resident prefetch target".into());
                }
                state.output.prefetch_requests += 1;
                state.output.prefetch_page_loads += 1;
                state.output.backing_store_reads += 1;
                state.insert(page, true);
            }
        }
        let next = config.world.trace[current_index + 1];
        state.access(next, true);
        if arm.feedback_enabled() {
            if state.output.feedback_updates < config.feedback.maximum_generation {
                *state.counts.entry((current, next)).or_default() += 1;
                *state.supports.entry(current).or_default() += 1;
                state.output.feedback_updates += 1;
            } else {
                state.output.feedback_skipped_max_generation += 1;
            }
        }
    }
    state.output.final_generation = state.output.feedback_updates;
    state.output.final_grid = GridSnapshot {
        counts: state
            .counts
            .iter()
            .map(|((from, to), count)| (format!("{from}->{to}"), *count))
            .collect(),
        row_supports: state.supports.clone(),
    };
    state.output.final_resident_lru_oldest_to_newest = state.lru;
    Ok(state.output)
}

struct RefState {
    capacity: usize,
    lru: Vec<PageId>,
    counts: BTreeMap<(PageId, PageId), u64>,
    supports: BTreeMap<PageId, u64>,
    output: ReferenceProjection,
}

impl RefState {
    fn access(&mut self, page: PageId, evaluation: bool) {
        if let Some(position) = self.lru.iter().position(|candidate| *candidate == page) {
            self.lru.remove(position);
            self.lru.push(page);
            return;
        }
        if evaluation {
            self.output.demand_faults += 1;
            self.output.demand_page_loads += 1;
            self.output.backing_store_reads += 1;
        }
        self.insert(page, evaluation);
    }

    fn insert(&mut self, page: PageId, evaluation: bool) {
        if self.lru.len() == self.capacity {
            self.lru.remove(0);
            if evaluation {
                self.output.page_evictions += 1;
            }
        }
        self.lru.push(page);
    }

    fn classify(&self, config: &ExperimentConfig, current: PageId) -> Result<RefDecision, String> {
        let resident: BTreeSet<_> = self.lru.iter().copied().collect();
        let mut available: Vec<_> = config
            .world
            .page_universe
            .iter()
            .copied()
            .filter(|page| !resident.contains(page))
            .collect();
        if available.is_empty() {
            return Ok(RefDecision {
                state: QualificationState::NoCandidate,
                first: None,
            });
        }
        let support = self.supports.get(&current).copied().unwrap_or(0);
        available.sort_by(|left, right| {
            let left_count = self.counts.get(&(current, *left)).copied().unwrap_or(0);
            let right_count = self.counts.get(&(current, *right)).copied().unwrap_or(0);
            right_count.cmp(&left_count).then_with(|| left.cmp(right))
        });
        let first = available[0];
        if support == 0 {
            return Ok(RefDecision {
                state: QualificationState::Unknown,
                first: Some(first),
            });
        }
        let first_count = self.counts.get(&(current, first)).copied().unwrap_or(0);
        let second_count = available
            .get(1)
            .map(|page| self.counts.get(&(current, *page)).copied().unwrap_or(0))
            .unwrap_or(0);
        let frequency = first_count as f64 / support as f64;
        let margin = (first_count - second_count) as f64 / support as f64;
        let known = support >= config.qualification.min_row_support
            && first_count >= config.qualification.min_candidate_support
            && frequency >= config.qualification.min_empirical_frequency
            && margin >= config.qualification.min_actionable_margin;
        Ok(RefDecision {
            state: if known {
                QualificationState::Known
            } else {
                QualificationState::Unknown
            },
            first: Some(first),
        })
    }
}

struct RefDecision {
    state: QualificationState,
    first: Option<PageId>,
}

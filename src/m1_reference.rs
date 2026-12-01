//! Independent M1 reference calculations.
//!
//! This module imports shared contracts only. It deliberately does not import production M1,
//! simulator, grid, ranking, qualification, or action helpers.

use crate::m1_model::{M1Arm, M1Config, M1Projection};
use crate::model::{PageId, QualificationState};
use std::collections::{BTreeMap, BTreeSet};

pub fn run_m1_reference(config: &M1Config, arm: M1Arm) -> Result<M1Projection, String> {
    config.validate()?;
    let mut state = RefState::new(config);
    let mut first_counts = BTreeMap::new();
    let mut first_supports = BTreeMap::new();
    let mut second_counts = BTreeMap::new();
    let mut second_supports = BTreeMap::new();

    for step in 0..config.world.warmup_boundary {
        let page = config.world.trace[step];
        state.demand(page, false);
        if step > 0 {
            let previous = config.world.trace[step - 1];
            *first_counts.entry((previous, page)).or_default() += 1;
            *first_supports.entry(previous).or_default() += 1;
        }
        if step > 1 {
            let previous = config.world.trace[step - 2];
            let current = config.world.trace[step - 1];
            *second_counts.entry((previous, current, page)).or_default() += 1;
            *second_supports.entry((previous, current)).or_default() += 1;
        }
    }

    for current_index in (config.world.warmup_boundary - 1)..(config.world.evaluation_end - 1) {
        let previous = config.world.trace[current_index - 1];
        let current = config.world.trace[current_index];
        let next = config.world.trace[current_index + 1];
        if !state.lru.contains(&current) {
            return Err("M1 reference current page is not resident".into());
        }
        if arm != M1Arm::P0 {
            let decision = classify(
                config,
                arm,
                previous,
                current,
                &state.resident_pages(),
                &first_counts,
                &first_supports,
                &second_counts,
                &second_supports,
            )?;
            match decision.state {
                QualificationState::Known => state.known_decisions += 1,
                QualificationState::Unknown => {
                    state.unknown_decisions += 1;
                    state.prefetch_abstentions += 1;
                }
                QualificationState::NoCandidate => state.no_candidate_decisions += 1,
            }
            state.global_top1_predictions += 1;
            if decision.global_first == next {
                state.global_top1_correct += 1;
            }
            if decision.state == QualificationState::Known {
                state.prefetch(decision.actionable_first.ok_or("KNOWN without candidate")?);
            }
        }
        state.demand(next, true);
    }
    state.close_open_prefetches();

    let predictor_cells = match arm {
        M1Arm::P0 => 0,
        M1Arm::P1 => first_counts.len(),
        M1Arm::P2 => second_counts.len(),
    };
    Ok(state.projection(arm, predictor_cells))
}

#[derive(Clone, Copy)]
struct RefResidency {
    prefetched: bool,
    used: bool,
}

struct RefState {
    capacity: usize,
    lru: Vec<PageId>,
    residencies: BTreeMap<PageId, RefResidency>,
    demand_faults: u64,
    demand_page_loads: u64,
    prefetch_page_loads: u64,
    backing_store_reads: u64,
    page_evictions: u64,
    prefetch_requests: u64,
    prefetch_abstentions: u64,
    useful_prefetches: u64,
    evicted_unused_prefetches: u64,
    resident_unused_prefetches_at_end: u64,
    known_decisions: u64,
    unknown_decisions: u64,
    no_candidate_decisions: u64,
    global_top1_correct: u64,
    global_top1_predictions: u64,
}

impl RefState {
    fn new(config: &M1Config) -> Self {
        Self {
            capacity: config.world.capacity,
            lru: config.world.initial_lru_oldest_to_newest.clone(),
            residencies: config
                .world
                .initial_resident
                .iter()
                .map(|page| {
                    (
                        *page,
                        RefResidency {
                            prefetched: false,
                            used: true,
                        },
                    )
                })
                .collect(),
            demand_faults: 0,
            demand_page_loads: 0,
            prefetch_page_loads: 0,
            backing_store_reads: 0,
            page_evictions: 0,
            prefetch_requests: 0,
            prefetch_abstentions: 0,
            useful_prefetches: 0,
            evicted_unused_prefetches: 0,
            resident_unused_prefetches_at_end: 0,
            known_decisions: 0,
            unknown_decisions: 0,
            no_candidate_decisions: 0,
            global_top1_correct: 0,
            global_top1_predictions: 0,
        }
    }

    fn resident_pages(&self) -> BTreeSet<PageId> {
        self.residencies.keys().copied().collect()
    }

    fn touch(&mut self, page: PageId) {
        let position = self
            .lru
            .iter()
            .position(|candidate| *candidate == page)
            .expect("resident page must have an LRU position");
        self.lru.remove(position);
        self.lru.push(page);
    }

    fn insert(&mut self, page: PageId, prefetched: bool, evaluation: bool) {
        if self.lru.len() == self.capacity {
            let victim = self.lru.remove(0);
            let residency = self
                .residencies
                .remove(&victim)
                .expect("LRU victim must be resident");
            if evaluation {
                self.page_evictions += 1;
                if residency.prefetched && !residency.used {
                    self.evicted_unused_prefetches += 1;
                }
            }
        }
        self.lru.push(page);
        self.residencies.insert(
            page,
            RefResidency {
                prefetched,
                used: false,
            },
        );
    }

    fn demand(&mut self, page: PageId, evaluation: bool) {
        if self.residencies.contains_key(&page) {
            let residency = self
                .residencies
                .get_mut(&page)
                .expect("checked residency must exist");
            if evaluation && residency.prefetched && !residency.used {
                self.useful_prefetches += 1;
            }
            residency.used = true;
            self.touch(page);
            return;
        }
        if evaluation {
            self.demand_faults += 1;
            self.demand_page_loads += 1;
            self.backing_store_reads += 1;
        }
        self.insert(page, false, evaluation);
        self.residencies
            .get_mut(&page)
            .expect("inserted demand page must exist")
            .used = true;
    }

    fn prefetch(&mut self, page: PageId) {
        self.prefetch_requests += 1;
        self.prefetch_page_loads += 1;
        self.backing_store_reads += 1;
        self.insert(page, true, true);
    }

    fn close_open_prefetches(&mut self) {
        self.resident_unused_prefetches_at_end += self
            .residencies
            .values()
            .filter(|residency| residency.prefetched && !residency.used)
            .count() as u64;
    }

    fn projection(self, arm: M1Arm, predictor_cells: usize) -> M1Projection {
        M1Projection {
            demand_faults: self.demand_faults,
            demand_page_loads: self.demand_page_loads,
            prefetch_page_loads: self.prefetch_page_loads,
            backing_store_reads: self.backing_store_reads,
            page_evictions: self.page_evictions,
            prefetch_requests: self.prefetch_requests,
            prefetch_abstentions: self.prefetch_abstentions,
            useful_prefetches: self.useful_prefetches,
            evicted_unused_prefetches: self.evicted_unused_prefetches,
            resident_unused_prefetches_at_end: self.resident_unused_prefetches_at_end,
            known_decisions: self.known_decisions,
            unknown_decisions: self.unknown_decisions,
            no_candidate_decisions: self.no_candidate_decisions,
            global_top1_correct: self.global_top1_correct,
            global_top1_predictions: self.global_top1_predictions,
            predictor_cells,
            context_width: arm.context_width(),
            final_resident_lru_oldest_to_newest: self.lru,
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn classify(
    config: &M1Config,
    arm: M1Arm,
    previous: PageId,
    current: PageId,
    resident: &BTreeSet<PageId>,
    first_counts: &BTreeMap<(PageId, PageId), u64>,
    first_supports: &BTreeMap<PageId, u64>,
    second_counts: &BTreeMap<(PageId, PageId, PageId), u64>,
    second_supports: &BTreeMap<(PageId, PageId), u64>,
) -> Result<RefDecision, String> {
    let count = |next| match arm {
        M1Arm::P0 => 0,
        M1Arm::P1 => first_counts.get(&(current, next)).copied().unwrap_or(0),
        M1Arm::P2 => second_counts
            .get(&(previous, current, next))
            .copied()
            .unwrap_or(0),
    };
    let support = match arm {
        M1Arm::P0 => 0,
        M1Arm::P1 => first_supports.get(&current).copied().unwrap_or(0),
        M1Arm::P2 => second_supports
            .get(&(previous, current))
            .copied()
            .unwrap_or(0),
    };
    let mut global = config.world.page_universe.clone();
    global.sort_by(|left, right| {
        count(*right)
            .cmp(&count(*left))
            .then_with(|| left.cmp(right))
    });
    let global_first = global[0];
    let mut actionable: Vec<_> = config
        .world
        .page_universe
        .iter()
        .copied()
        .filter(|page| !resident.contains(page))
        .collect();
    actionable.sort_by(|left, right| {
        count(*right)
            .cmp(&count(*left))
            .then_with(|| left.cmp(right))
    });
    if actionable.is_empty() {
        return Ok(RefDecision {
            state: QualificationState::NoCandidate,
            actionable_first: None,
            global_first,
        });
    }
    if support == 0 {
        return Ok(RefDecision {
            state: QualificationState::Unknown,
            actionable_first: Some(actionable[0]),
            global_first,
        });
    }
    let first = actionable[0];
    let first_count = count(first);
    let second_count = actionable.get(1).map(|page| count(*page)).unwrap_or(0);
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
        actionable_first: Some(first),
        global_first,
    })
}

struct RefDecision {
    state: QualificationState,
    actionable_first: Option<PageId>,
    global_first: PageId,
}

//! Independent M3 row-window reference calculations.
//!
//! This module imports shared contracts only. It does not import production M3, simulator,
//! grid, ranking, qualification, or action helpers.

use crate::m3_model::{M3Config, M3Projection};
use crate::model::{GridSnapshot, PageId, QualificationState};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

pub fn run_m3_window_reference(config: &M3Config) -> Result<M3Projection, String> {
    config.validate()?;
    let mut state = RefState::new(config);
    let mut rows: BTreeMap<PageId, VecDeque<PageId>> = BTreeMap::new();
    let mut counts: BTreeMap<(PageId, PageId), u64> = BTreeMap::new();

    for step in 0..config.world.warmup_boundary {
        let page = config.world.trace[step];
        state.demand(page, false);
        if step > 0 {
            observe(
                config.window_size,
                &mut rows,
                &mut counts,
                config.world.trace[step - 1],
                page,
            );
        }
    }

    for current_index in (config.world.warmup_boundary - 1)..(config.world.evaluation_end - 1) {
        let current = config.world.trace[current_index];
        let next = config.world.trace[current_index + 1];
        if !state.lru.contains(&current) {
            return Err("M3 reference current page is not resident".into());
        }
        let decision = classify(config, current, &state.resident_pages(), &rows, &counts)?;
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
        state.demand(next, true);
        if state.feedback_updates < config.maximum_generation {
            observe(config.window_size, &mut rows, &mut counts, current, next);
            state.feedback_updates += 1;
        }
    }
    state.close_open_prefetches();
    Ok(state.projection(snapshot(&rows, &counts)))
}

fn observe(
    window_size: usize,
    rows: &mut BTreeMap<PageId, VecDeque<PageId>>,
    counts: &mut BTreeMap<(PageId, PageId), u64>,
    from: PageId,
    to: PageId,
) {
    let row = rows.entry(from).or_default();
    row.push_back(to);
    *counts.entry((from, to)).or_default() += 1;
    if row.len() > window_size {
        let expired = row.pop_front().expect("oversized row has an oldest item");
        let count = counts
            .get_mut(&(from, expired))
            .expect("retained observation has a count");
        *count -= 1;
        if *count == 0 {
            counts.remove(&(from, expired));
        }
    }
}

fn snapshot(
    rows: &BTreeMap<PageId, VecDeque<PageId>>,
    counts: &BTreeMap<(PageId, PageId), u64>,
) -> GridSnapshot {
    GridSnapshot {
        counts: counts
            .iter()
            .map(|((from, to), count)| (format!("{from}->{to}"), *count))
            .collect(),
        row_supports: rows
            .iter()
            .filter_map(|(from, row)| (!row.is_empty()).then_some((*from, row.len() as u64)))
            .collect(),
    }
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
    feedback_updates: u64,
    known_decisions: u64,
    unknown_decisions: u64,
    no_candidate_decisions: u64,
    global_top1_correct: u64,
    global_top1_predictions: u64,
}

impl RefState {
    fn new(config: &M3Config) -> Self {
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
            feedback_updates: 0,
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

    fn projection(self, final_grid: GridSnapshot) -> M3Projection {
        M3Projection {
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
            feedback_updates: self.feedback_updates,
            known_decisions: self.known_decisions,
            unknown_decisions: self.unknown_decisions,
            no_candidate_decisions: self.no_candidate_decisions,
            global_top1_correct: self.global_top1_correct,
            global_top1_predictions: self.global_top1_predictions,
            final_grid,
            final_generation: self.feedback_updates,
            final_resident_lru_oldest_to_newest: self.lru,
        }
    }
}

fn classify(
    config: &M3Config,
    current: PageId,
    resident: &BTreeSet<PageId>,
    rows: &BTreeMap<PageId, VecDeque<PageId>>,
    counts: &BTreeMap<(PageId, PageId), u64>,
) -> Result<RefDecision, String> {
    let support = rows.get(&current).map_or(0, |row| row.len() as u64);
    let count = |next| counts.get(&(current, next)).copied().unwrap_or(0);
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

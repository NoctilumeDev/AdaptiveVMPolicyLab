use crate::c0d_linux::{
    LinuxMmap, issue_readahead, monotonic_raw_ns, open_readahead_file, thread_rusage,
};
use crate::c0d_model::{C0D_PAGE_SIZE, C0dArm, C0dPolicyConfig, C0dPolicyReport};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{self, SyncSender, TrySendError};
use std::thread::{self, JoinHandle};

#[derive(Clone, Debug)]
enum ObserverEvent {
    Access {
        run_id: Arc<str>,
        world_id: Arc<str>,
        query_id: u64,
        ordinal: u32,
        current_page: u32,
        observed_at_ns: u64,
    },
    Complete {
        run_id: Arc<str>,
        world_id: Arc<str>,
        query_id: u64,
        final_ordinal: u32,
        completed_at_ns: u64,
    },
}

#[derive(Clone, Debug, Default)]
struct Row {
    support: u64,
    counts: HashMap<u32, u64>,
}

#[derive(Clone, Debug, Default)]
pub struct C0dKnowledgeState {
    rows: HashMap<u32, Row>,
    edges: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct C0dActionRecord {
    pub query_id: u64,
    pub ordinal: u32,
    pub current_page: u32,
    pub candidate_page: u32,
    pub observed_at_ns: u64,
    pub issued_at_ns: u64,
}

#[derive(Debug)]
pub struct C0dPolicyPhaseOutcome {
    pub knowledge: C0dKnowledgeState,
    pub report: C0dPolicyReport,
    pub actions: Vec<C0dActionRecord>,
    pub error: Option<String>,
}

pub struct C0dPolicySession {
    sender: Option<SyncSender<ObserverEvent>>,
    join: Option<JoinHandle<Result<C0dPolicyPhaseOutcome, String>>>,
    run_id: Arc<str>,
    world_id: Arc<str>,
    sent: u64,
    dropped: u64,
}

impl C0dPolicySession {
    #[allow(clippy::too_many_arguments)]
    pub fn start(
        policy: C0dPolicyConfig,
        dataset_path: &Path,
        dataset_length: usize,
        page_count: usize,
        run_id: &str,
        world_id: &str,
        knowledge: C0dKnowledgeState,
        arm: C0dArm,
    ) -> Result<Self, String> {
        if arm == C0dArm::Native {
            return Err("Native must not start a C0-D policy thread".into());
        }
        let capacity = policy.observer_channel_capacity;
        let (sender, receiver) = mpsc::sync_channel(capacity);
        let path = dataset_path.to_path_buf();
        let run_id: Arc<str> = Arc::from(run_id);
        let world_id: Arc<str> = Arc::from(world_id);
        let expected_run = Arc::clone(&run_id);
        let expected_world = Arc::clone(&world_id);
        let join = thread::Builder::new()
            .name("c0d-policy-sidecar".into())
            .spawn(move || {
                run_policy_thread(
                    policy,
                    path,
                    dataset_length,
                    page_count,
                    expected_run,
                    expected_world,
                    knowledge,
                    arm,
                    receiver,
                )
            })
            .map_err(|error| format!("cannot start C0-D policy thread: {error}"))?;
        Ok(Self {
            sender: Some(sender),
            join: Some(join),
            run_id,
            world_id,
            sent: 0,
            dropped: 0,
        })
    }

    pub fn observe(&mut self, query_id: u64, ordinal: u32, current_page: u32, observed_at_ns: u64) {
        let event = ObserverEvent::Access {
            run_id: Arc::clone(&self.run_id),
            world_id: Arc::clone(&self.world_id),
            query_id,
            ordinal,
            current_page,
            observed_at_ns,
        };
        self.try_send(event);
    }

    pub fn complete(&mut self, query_id: u64, final_ordinal: u32, completed_at_ns: u64) {
        let event = ObserverEvent::Complete {
            run_id: Arc::clone(&self.run_id),
            world_id: Arc::clone(&self.world_id),
            query_id,
            final_ordinal,
            completed_at_ns,
        };
        self.try_send(event);
    }

    fn try_send(&mut self, event: ObserverEvent) {
        let Some(sender) = &self.sender else {
            self.dropped = self.dropped.saturating_add(1);
            return;
        };
        match sender.try_send(event) {
            Ok(()) => self.sent = self.sent.saturating_add(1),
            Err(TrySendError::Full(_)) | Err(TrySendError::Disconnected(_)) => {
                self.dropped = self.dropped.saturating_add(1)
            }
        }
    }

    pub fn finish(mut self) -> C0dPolicyPhaseOutcome {
        self.sender.take();
        let join = self.join.take().expect("policy join handle missing");
        let mut outcome = match join.join() {
            Ok(Ok(outcome)) => outcome,
            Ok(Err(error)) => C0dPolicyPhaseOutcome {
                knowledge: C0dKnowledgeState::default(),
                report: C0dPolicyReport {
                    thread_failed: true,
                    ..C0dPolicyReport::default()
                },
                actions: Vec::new(),
                error: Some(error),
            },
            Err(_) => C0dPolicyPhaseOutcome {
                knowledge: C0dKnowledgeState::default(),
                report: C0dPolicyReport {
                    thread_failed: true,
                    ..C0dPolicyReport::default()
                },
                actions: Vec::new(),
                error: Some("C0-D policy thread panicked".into()),
            },
        };
        outcome.report.observer_events_sent = self.sent;
        outcome.report.observer_events_dropped = self.dropped;
        outcome
    }
}

#[allow(clippy::too_many_arguments)]
fn run_policy_thread(
    policy: C0dPolicyConfig,
    dataset_path: PathBuf,
    dataset_length: usize,
    page_count: usize,
    expected_run: Arc<str>,
    expected_world: Arc<str>,
    mut knowledge: C0dKnowledgeState,
    arm: C0dArm,
    receiver: mpsc::Receiver<ObserverEvent>,
) -> Result<C0dPolicyPhaseOutcome, String> {
    let cpu_start = thread_rusage()?;
    let learning_only = matches!(arm, C0dArm::ObserverOnly | C0dArm::LearnOnly);
    let mapping = if learning_only {
        None
    } else {
        Some(LinuxMmap::map_read_only(&dataset_path, dataset_length)?)
    };
    let file = if learning_only {
        None
    } else {
        Some(open_readahead_file(&dataset_path)?)
    };
    if arm == C0dArm::ObserverOnly {
        knowledge = C0dKnowledgeState::default();
    }
    let mut predecessors: HashMap<u64, (u32, u32)> = HashMap::new();
    let mut report = C0dPolicyReport::default();
    let mut actions = Vec::new();
    for event in receiver {
        report.observer_events_processed = report.observer_events_processed.saturating_add(1);
        match event {
            ObserverEvent::Access {
                run_id,
                world_id,
                query_id,
                ordinal,
                current_page,
                observed_at_ns,
            } => {
                if run_id.as_ref() != expected_run.as_ref()
                    || world_id.as_ref() != expected_world.as_ref()
                    || usize::try_from(current_page).map_err(|_| "page conversion failed")?
                        >= page_count
                {
                    return Err("C0-D observer identity or page universe violation".into());
                }
                match predecessors.get(&query_id).copied() {
                    None => {
                        predecessors.insert(query_id, (ordinal, current_page));
                    }
                    Some((previous_ordinal, previous_page))
                        if ordinal == previous_ordinal.saturating_add(1) =>
                    {
                        if arm != C0dArm::ObserverOnly {
                            update_knowledge(
                                &policy,
                                &mut knowledge,
                                previous_page,
                                current_page,
                                &mut report,
                            );
                        }
                        report.contiguous_transitions =
                            report.contiguous_transitions.saturating_add(1);
                        predecessors.insert(query_id, (ordinal, current_page));
                    }
                    Some((previous_ordinal, _)) if ordinal > previous_ordinal.saturating_add(1) => {
                        report.gap_resets = report.gap_resets.saturating_add(1);
                        predecessors.insert(query_id, (ordinal, current_page));
                    }
                    Some(_) => {
                        report.stale_resets = report.stale_resets.saturating_add(1);
                        predecessors.remove(&query_id);
                    }
                }
                if !learning_only {
                    decide_and_issue(
                        &policy,
                        &knowledge,
                        mapping.as_ref().ok_or("policy mapping missing")?,
                        file.as_ref().ok_or("policy action file missing")?,
                        query_id,
                        ordinal,
                        current_page,
                        observed_at_ns,
                        arm == C0dArm::Adaptive,
                        &mut report,
                        &mut actions,
                    )?;
                }
            }
            ObserverEvent::Complete {
                run_id,
                world_id,
                query_id,
                final_ordinal,
                completed_at_ns,
            } => {
                if run_id.as_ref() != expected_run.as_ref()
                    || world_id.as_ref() != expected_world.as_ref()
                    || completed_at_ns == 0
                {
                    return Err("C0-D completion identity violation".into());
                }
                if predecessors
                    .get(&query_id)
                    .is_some_and(|(ordinal, _)| *ordinal > final_ordinal)
                {
                    report.stale_resets = report.stale_resets.saturating_add(1);
                }
                predecessors.remove(&query_id);
            }
        }
    }
    let cpu_end = thread_rusage()?;
    report.thread_cpu_ns = cpu_end
        .user_ns
        .saturating_add(cpu_end.system_ns)
        .saturating_sub(cpu_start.user_ns.saturating_add(cpu_start.system_ns));
    report.metadata_rows = knowledge.rows.len();
    report.metadata_edges = knowledge.edges;
    Ok(C0dPolicyPhaseOutcome {
        knowledge,
        report,
        actions,
        error: None,
    })
}

fn update_knowledge(
    policy: &C0dPolicyConfig,
    knowledge: &mut C0dKnowledgeState,
    from: u32,
    to: u32,
    report: &mut C0dPolicyReport,
) {
    if !knowledge.rows.contains_key(&from) && knowledge.rows.len() >= policy.maximum_rows {
        report.metadata_rejections = report.metadata_rejections.saturating_add(1);
        return;
    }
    let row = knowledge.rows.entry(from).or_default();
    if !row.counts.contains_key(&to) && knowledge.edges >= policy.maximum_edges {
        report.metadata_rejections = report.metadata_rejections.saturating_add(1);
        return;
    }
    if !row.counts.contains_key(&to) {
        knowledge.edges += 1;
    }
    *row.counts.entry(to).or_default() = row
        .counts
        .get(&to)
        .copied()
        .unwrap_or_default()
        .saturating_add(1);
    row.support = row.support.saturating_add(1);
}

#[allow(clippy::too_many_arguments)]
fn decide_and_issue(
    policy: &C0dPolicyConfig,
    knowledge: &C0dKnowledgeState,
    mapping: &LinuxMmap,
    file: &std::fs::File,
    query_id: u64,
    ordinal: u32,
    current_page: u32,
    observed_at_ns: u64,
    issue_actions: bool,
    report: &mut C0dPolicyReport,
    actions: &mut Vec<C0dActionRecord>,
) -> Result<(), String> {
    let Some(row) = knowledge.rows.get(&current_page) else {
        report.unknown_decisions = report.unknown_decisions.saturating_add(1);
        return Ok(());
    };
    if row.support < policy.minimum_row_support {
        report.unknown_decisions = report.unknown_decisions.saturating_add(1);
        return Ok(());
    }
    let mut ranked: Vec<_> = row
        .counts
        .iter()
        .map(|(page, count)| (*page, *count))
        .collect();
    ranked.sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.cmp(&right.0)));
    let mut actionable = Vec::with_capacity(ranked.len());
    for (page, count) in ranked {
        if mapping.is_page_resident(page)? {
            report.resident_candidate_skips = report.resident_candidate_skips.saturating_add(1);
        } else {
            actionable.push((page, count));
        }
    }
    let Some((candidate, best_count)) = actionable.first().copied() else {
        report.unknown_decisions = report.unknown_decisions.saturating_add(1);
        return Ok(());
    };
    let second_count = actionable.get(1).map(|entry| entry.1).unwrap_or_default();
    let frequency_bps = best_count.saturating_mul(10_000) / row.support;
    let margin_bps = best_count
        .saturating_sub(second_count)
        .saturating_mul(10_000)
        / row.support;
    if frequency_bps < policy.minimum_empirical_frequency_bps
        || margin_bps < policy.minimum_actionable_margin_bps
    {
        report.unknown_decisions = report.unknown_decisions.saturating_add(1);
        return Ok(());
    }
    report.qualification_passes = report.qualification_passes.saturating_add(1);
    let issued_at_ns = monotonic_raw_ns()?;
    if !issue_actions {
        report.shadow_actions_suppressed = report.shadow_actions_suppressed.saturating_add(1);
        actions.push(C0dActionRecord {
            query_id,
            ordinal,
            current_page,
            candidate_page: candidate,
            observed_at_ns,
            issued_at_ns,
        });
        return Ok(());
    }
    report.readahead_attempts = report.readahead_attempts.saturating_add(1);
    match issue_readahead(file, candidate) {
        Ok(()) => {
            report.readahead_successes = report.readahead_successes.saturating_add(1);
            report.prefetch_bytes = report.prefetch_bytes.saturating_add(C0D_PAGE_SIZE as u64);
            actions.push(C0dActionRecord {
                query_id,
                ordinal,
                current_page,
                candidate_page: candidate,
                observed_at_ns,
                issued_at_ns,
            });
        }
        Err(_) => report.readahead_failures = report.readahead_failures.saturating_add(1),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn policy() -> C0dPolicyConfig {
        crate::c0d_model::C0dConfig::from_bytes(include_bytes!(
            "../config/c0d-native-adaptive-development.json"
        ))
        .unwrap()
        .policy
    }

    #[test]
    fn capacity_rejection_does_not_modify_support() {
        let mut policy = policy();
        policy.maximum_rows = 1;
        policy.maximum_edges = 1;
        let mut knowledge = C0dKnowledgeState::default();
        let mut report = C0dPolicyReport::default();
        update_knowledge(&policy, &mut knowledge, 1, 2, &mut report);
        update_knowledge(&policy, &mut knowledge, 1, 3, &mut report);
        update_knowledge(&policy, &mut knowledge, 4, 5, &mut report);
        assert_eq!(knowledge.rows.get(&1).unwrap().support, 1);
        assert_eq!(knowledge.edges, 1);
        assert_eq!(report.metadata_rejections, 2);
    }
}

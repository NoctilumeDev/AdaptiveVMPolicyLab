use crate::c0d_dataset::{
    C0dRequestSpec, parse_page, request_spec, result_digest, selector_for_hop,
    validate_dataset_file,
};
use crate::c0d_linux::{
    IoSnapshot, LinuxMmap, RusageSnapshot, monotonic_raw_ns, process_rusage, read_cgroup_u64,
    reset_file_cache, root_io_snapshot,
};
use crate::c0d_model::{
    C0D_PAGE_SIZE, C0dArm, C0dArmReport, C0dConfig, C0dDatasetManifest, C0dGateResult,
    C0dPhaseKind, C0dPhaseReport, C0dPolicyReport, C0dResourceReport, C0dWorldConfig,
};
use crate::c0d_policy::{C0dActionRecord, C0dKnowledgeState, C0dPolicySession};
use crate::c0d_reference::run_reference_request;
use crate::model::sha256_hex;
use sha2::{Digest, Sha256};
#[cfg(target_os = "linux")]
use std::fs;
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

#[derive(Clone, Debug)]
struct QueryOutcome {
    request_id: u64,
    query_key: u64,
    final_page: u32,
    result_sha256: String,
    planned_arrival_ns: u64,
    completion_ns: u64,
}

struct PhaseExecution {
    report: C0dPhaseReport,
    knowledge: C0dKnowledgeState,
    policy: C0dPolicyReport,
    issue_leads: Vec<i64>,
    observation_opportunities: Vec<i64>,
    policy_error: Option<String>,
}

fn arm_report_schema_version(config: &C0dConfig) -> &'static str {
    if config.is_observer_decomposition() || config.is_policy_stage_decomposition() {
        "c0d-arm-report/0.3"
    } else if config.is_sidecar_decomposition() {
        "c0d-arm-report/0.2"
    } else {
        "c0d-arm-report/0.1"
    }
}

#[allow(clippy::too_many_arguments)]
pub fn run_arm(
    config: &C0dConfig,
    config_sha256: &str,
    manifest: &C0dDatasetManifest,
    dataset_path: &Path,
    world: &C0dWorldConfig,
    arm: C0dArm,
    order_index: usize,
    run_id: &str,
    source_ref: &str,
    captured_at: &str,
) -> Result<C0dArmReport, String> {
    if world.arm_order.get(order_index) != Some(&arm) {
        return Err("requested arm does not match frozen World order".into());
    }
    validate_dataset_file(config, manifest, dataset_path)?;
    let dataset_length = config.dataset.byte_length()?;
    let resource_start = process_rusage()?;
    let io_start = root_io_snapshot()?;

    let cache_before_warmup = reset_file_cache(dataset_path, dataset_length, &config.cache)?;
    let warmup = execute_phase(
        config,
        world,
        arm,
        C0dPhaseKind::Warmup,
        run_id,
        dataset_path,
        C0dKnowledgeState::default(),
    )?;
    let cache_before_evaluation = reset_file_cache(dataset_path, dataset_length, &config.cache)?;
    let evaluation = execute_phase(
        config,
        world,
        arm,
        C0dPhaseKind::Evaluation,
        run_id,
        dataset_path,
        warmup.knowledge,
    )?;

    let resource_end = process_rusage()?;
    let io_end = root_io_snapshot()?;
    let resources = resource_report(resource_start, resource_end, io_start, io_end)?;
    let policy = combine_policy_reports(
        arm,
        warmup.policy,
        evaluation.policy,
        warmup.issue_leads,
        evaluation.issue_leads,
        warmup.observation_opportunities,
        evaluation.observation_opportunities,
    );
    let policy_error = warmup.policy_error.or(evaluation.policy_error);
    let gates = arm_gates(
        config,
        dataset_path,
        arm,
        cache_before_warmup,
        cache_before_evaluation,
        &warmup.report,
        &evaluation.report,
        &policy,
        policy_error.as_deref(),
    );
    let gates_passed = gates.iter().filter(|gate| gate.passed).count();
    let gates_failed = gates.len() - gates_passed;
    Ok(C0dArmReport {
        schema_version: arm_report_schema_version(config).into(),
        run_class: config.run_class.clone(),
        source_ref: source_ref.into(),
        config_sha256: config_sha256.into(),
        contract_source_sha256: config.contract_source_sha256.clone(),
        environment_class: config.environment.environment_class.clone(),
        io_control_mode: config.environment.io_control_mode.clone(),
        capability_certificate_allowed: false,
        run_id: format!("{run_id}@{captured_at}"),
        world_id: world.world_id.clone(),
        world_kind: world.world_kind,
        arm,
        order_index,
        dataset_sha256: manifest.dataset_sha256.clone(),
        dataset_bytes: manifest.byte_length,
        cache_resident_pages_before_warmup: cache_before_warmup,
        cache_resident_pages_before_evaluation: cache_before_evaluation,
        warmup: warmup.report,
        evaluation: evaluation.report,
        policy,
        resources,
        gates,
        gates_passed,
        gates_failed,
        overall_valid: gates_failed == 0,
    })
}

#[allow(clippy::too_many_arguments)]
fn execute_phase(
    config: &C0dConfig,
    world: &C0dWorldConfig,
    arm: C0dArm,
    phase: C0dPhaseKind,
    run_id: &str,
    dataset_path: &Path,
    knowledge: C0dKnowledgeState,
) -> Result<PhaseExecution, String> {
    let count = match phase {
        C0dPhaseKind::Warmup => config.schedule.warmup_requests,
        C0dPhaseKind::Evaluation => config.schedule.evaluation_requests,
    };
    let phase_name = match phase {
        C0dPhaseKind::Warmup => "WARMUP",
        C0dPhaseKind::Evaluation => "EVALUATION",
    };
    let mapping = LinuxMmap::map_read_only(dataset_path, config.dataset.byte_length()?)?;
    let mut policy_session = if arm != C0dArm::Native {
        Some(C0dPolicySession::start(
            config.policy.clone(),
            dataset_path,
            config.dataset.byte_length()?,
            config.dataset.page_count,
            run_id,
            &world.world_id,
            knowledge,
            arm,
        )?)
    } else {
        None
    };
    let origin_instant = Instant::now();
    let origin_ns = monotonic_raw_ns()?;
    let mut outcomes = Vec::with_capacity(count);
    let mut demand_starts = vec![0u64; count * config.dataset.query_hops];
    for request_index in 0..count {
        let planned_offset = Duration::from_micros(
            (request_index as u64)
                .checked_mul(config.schedule.planned_interval_us)
                .ok_or("planned request offset overflow")?,
        );
        let target = origin_instant + planned_offset;
        if let Some(remaining) = target.checked_duration_since(Instant::now()) {
            thread::sleep(remaining);
        }
        let planned_arrival_ns = origin_ns
            .checked_add(planned_offset.as_nanos() as u64)
            .ok_or("planned arrival timestamp overflow")?;
        let request = request_spec(config, world, phase, request_index)?;
        let (final_page, result_sha256, completion_ns) = run_request(
            config,
            &mapping,
            request,
            request_index,
            &mut demand_starts,
            policy_session.as_mut(),
        )?;
        outcomes.push(QueryOutcome {
            request_id: request.request_id,
            query_key: request.query_key,
            final_page,
            result_sha256,
            planned_arrival_ns,
            completion_ns,
        });
    }
    let policy_outcome = policy_session.map(C0dPolicySession::finish);
    drop(mapping);
    let mut policy_report = policy_outcome
        .as_ref()
        .map(|outcome| outcome.report.clone())
        .unwrap_or_default();
    let (issue_leads, observation_opportunities) = policy_outcome
        .as_ref()
        .map(|outcome| {
            correlate_actions(
                config,
                phase,
                &outcome.actions,
                &demand_starts,
                &mut policy_report,
            )
        })
        .transpose()?
        .unwrap_or_default();
    let knowledge = policy_outcome
        .as_ref()
        .map(|outcome| outcome.knowledge.clone())
        .unwrap_or_default();
    let policy_error = policy_outcome.and_then(|outcome| outcome.error);
    let report = build_phase_report(config, world, phase, phase_name, origin_ns, &outcomes)?;
    Ok(PhaseExecution {
        report,
        knowledge,
        policy: policy_report,
        issue_leads,
        observation_opportunities,
        policy_error,
    })
}

#[allow(clippy::too_many_arguments)]
fn run_request(
    config: &C0dConfig,
    mapping: &LinuxMmap,
    request: C0dRequestSpec,
    request_index: usize,
    demand_starts: &mut [u64],
    mut policy: Option<&mut C0dPolicySession>,
) -> Result<(u32, String, u64), String> {
    let mut current_page = request.start_page;
    let mut final_salt = None;
    for ordinal in 0..config.dataset.query_hops {
        let demand_start = monotonic_raw_ns()?;
        demand_starts[request_index * config.dataset.query_hops + ordinal] = demand_start;
        let page = mapping.touch_page(current_page)?;
        // Timestamp the page touch before trying to send the event. The
        // observation window includes time spent handing it to the channel.
        let observed_at = monotonic_raw_ns()?;
        if let Some(session) = policy.as_deref_mut() {
            session.observe(
                request.request_id,
                ordinal as u32,
                current_page,
                observed_at,
            );
        }
        let parsed = parse_page(config, page, current_page)?;
        if ordinal + 1 == config.dataset.query_hops {
            final_salt = Some(parsed.salt);
        } else {
            let selector = selector_for_hop(config, &request, ordinal);
            current_page = parsed.links[usize::from(selector)];
        }
    }
    let completion_ns = monotonic_raw_ns()?;
    if let Some(session) = policy {
        session.complete(
            request.request_id,
            (config.dataset.query_hops - 1) as u32,
            completion_ns,
        );
    }
    let salt = final_salt.ok_or("C0-D query produced no final salt")?;
    Ok((
        current_page,
        result_digest(&salt, request.query_key),
        completion_ns,
    ))
}

fn correlate_actions(
    config: &C0dConfig,
    phase: C0dPhaseKind,
    actions: &[C0dActionRecord],
    demand_starts: &[u64],
    report: &mut C0dPolicyReport,
) -> Result<(Vec<i64>, Vec<i64>), String> {
    let base = match phase {
        C0dPhaseKind::Warmup => 1,
        C0dPhaseKind::Evaluation => 1_000_001,
    };
    let mut issue_leads = Vec::new();
    let mut opportunities = Vec::new();
    for action in actions {
        if usize::try_from(action.ordinal).map_err(|_| "ordinal conversion failed")? + 1
            >= config.dataset.query_hops
        {
            continue;
        }
        let request_index = action
            .query_id
            .checked_sub(base)
            .ok_or("policy action query id precedes phase base")?
            as usize;
        // Compare with the next access in this query even if it went to a
        // different page. This measures timing, not prediction accuracy.
        let next_ordinal = action.ordinal as usize + 1;
        let index = request_index
            .checked_mul(config.dataset.query_hops)
            .and_then(|value| value.checked_add(next_ordinal))
            .ok_or("action timing index overflow")?;
        let next_demand = *demand_starts
            .get(index)
            .ok_or("policy action query id exceeds demand ledger")?;
        let issue_lead = signed_difference(next_demand, action.issued_at_ns);
        let opportunity = signed_difference(next_demand, action.observed_at_ns);
        report.actions_with_next_demand = report.actions_with_next_demand.saturating_add(1);
        if issue_lead >= 0 {
            report.actions_before_next_demand = report.actions_before_next_demand.saturating_add(1);
        } else {
            report.actions_after_next_demand = report.actions_after_next_demand.saturating_add(1);
        }
        issue_leads.push(issue_lead);
        opportunities.push(opportunity);
    }
    Ok((issue_leads, opportunities))
}

fn signed_difference(left: u64, right: u64) -> i64 {
    if left >= right {
        i64::try_from(left - right).unwrap_or(i64::MAX)
    } else {
        -i64::try_from(right - left).unwrap_or(i64::MAX)
    }
}

fn build_phase_report(
    config: &C0dConfig,
    world: &C0dWorldConfig,
    phase: C0dPhaseKind,
    phase_name: &str,
    origin_ns: u64,
    outcomes: &[QueryOutcome],
) -> Result<C0dPhaseReport, String> {
    let mut production_hasher = Sha256::new();
    let mut reference_hasher = Sha256::new();
    let mut mismatches = 0usize;
    let mut latencies = Vec::with_capacity(outcomes.len());
    for (index, outcome) in outcomes.iter().enumerate() {
        let reference = run_reference_request(config, world, phase, index)?;
        hash_result(
            &mut production_hasher,
            outcome.request_id,
            outcome.query_key,
            outcome.final_page,
            &outcome.result_sha256,
        );
        hash_result(
            &mut reference_hasher,
            reference.request_id,
            reference.query_key,
            reference.final_page,
            &reference.result_sha256,
        );
        if outcome.request_id != reference.request_id
            || outcome.query_key != reference.query_key
            || outcome.final_page != reference.final_page
            || outcome.result_sha256 != reference.result_sha256
        {
            mismatches += 1;
        }
        latencies.push(
            outcome
                .completion_ns
                .saturating_sub(outcome.planned_arrival_ns),
        );
    }
    let last_planned_arrival_ns = outcomes
        .last()
        .map(|outcome| outcome.planned_arrival_ns)
        .unwrap_or(origin_ns);
    let last_completion_ns = outcomes
        .last()
        .map(|outcome| outcome.completion_ns)
        .unwrap_or(origin_ns);
    let completion_span_ns = last_completion_ns.saturating_sub(origin_ns);
    Ok(C0dPhaseReport {
        phase: phase_name.into(),
        scheduled_requests: outcomes.len(),
        completed_requests: outcomes.len(),
        result_mismatches: mismatches,
        results_sha256: format!("{:x}", production_hasher.finalize()),
        reference_results_sha256: format!("{:x}", reference_hasher.finalize()),
        logical_demand_pages: (outcomes.len() * config.dataset.query_hops) as u64,
        first_planned_arrival_ns: origin_ns,
        last_planned_arrival_ns,
        last_completion_ns,
        completion_span_ns,
        p50_latency_ns: percentile_u64(&latencies, 50),
        p99_latency_ns: percentile_u64(&latencies, 99),
        max_latency_ns: latencies.iter().copied().max().unwrap_or_default(),
        latencies_ns: latencies,
    })
}

fn hash_result(hasher: &mut Sha256, request_id: u64, key: u64, page: u32, digest: &str) {
    hasher.update(request_id.to_be_bytes());
    hasher.update(key.to_be_bytes());
    hasher.update(page.to_be_bytes());
    hasher.update((digest.len() as u64).to_be_bytes());
    hasher.update(digest.as_bytes());
}

fn percentile_u64(values: &[u64], percentile: usize) -> u64 {
    if values.is_empty() {
        return 0;
    }
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    let rank = (percentile * sorted.len()).div_ceil(100).max(1);
    sorted[rank - 1]
}

fn percentile_i64(values: &[i64], percentile: usize) -> i64 {
    if values.is_empty() {
        return 0;
    }
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    let rank = (percentile * sorted.len()).div_ceil(100).max(1);
    sorted[rank - 1]
}

fn combine_policy_reports(
    arm: C0dArm,
    warmup: C0dPolicyReport,
    evaluation: C0dPolicyReport,
    mut warmup_leads: Vec<i64>,
    evaluation_leads: Vec<i64>,
    mut warmup_opportunities: Vec<i64>,
    evaluation_opportunities: Vec<i64>,
) -> C0dPolicyReport {
    warmup_leads.extend(evaluation_leads);
    warmup_opportunities.extend(evaluation_opportunities);
    C0dPolicyReport {
        observer_events_sent: warmup
            .observer_events_sent
            .saturating_add(evaluation.observer_events_sent),
        observer_events_dropped: warmup
            .observer_events_dropped
            .saturating_add(evaluation.observer_events_dropped),
        observer_events_processed: warmup
            .observer_events_processed
            .saturating_add(evaluation.observer_events_processed),
        contiguous_transitions: warmup
            .contiguous_transitions
            .saturating_add(evaluation.contiguous_transitions),
        gap_resets: warmup.gap_resets.saturating_add(evaluation.gap_resets),
        stale_resets: warmup.stale_resets.saturating_add(evaluation.stale_resets),
        unknown_decisions: warmup
            .unknown_decisions
            .saturating_add(evaluation.unknown_decisions),
        resident_candidate_skips: warmup
            .resident_candidate_skips
            .saturating_add(evaluation.resident_candidate_skips),
        qualification_passes: warmup
            .qualification_passes
            .saturating_add(evaluation.qualification_passes),
        shadow_actions_suppressed: warmup
            .shadow_actions_suppressed
            .saturating_add(evaluation.shadow_actions_suppressed),
        readahead_attempts: warmup
            .readahead_attempts
            .saturating_add(evaluation.readahead_attempts),
        readahead_successes: warmup
            .readahead_successes
            .saturating_add(evaluation.readahead_successes),
        readahead_failures: warmup
            .readahead_failures
            .saturating_add(evaluation.readahead_failures),
        metadata_rows: evaluation.metadata_rows.max(warmup.metadata_rows),
        metadata_edges: evaluation.metadata_edges.max(warmup.metadata_edges),
        metadata_rejections: warmup
            .metadata_rejections
            .saturating_add(evaluation.metadata_rejections),
        prefetch_bytes: warmup
            .prefetch_bytes
            .saturating_add(evaluation.prefetch_bytes),
        actions_with_next_demand: warmup
            .actions_with_next_demand
            .saturating_add(evaluation.actions_with_next_demand),
        actions_before_next_demand: warmup
            .actions_before_next_demand
            .saturating_add(evaluation.actions_before_next_demand),
        actions_after_next_demand: warmup
            .actions_after_next_demand
            .saturating_add(evaluation.actions_after_next_demand),
        issue_lead_p50_ns: if arm == C0dArm::Adaptive {
            percentile_i64(&warmup_leads, 50)
        } else {
            0
        },
        issue_lead_p99_ns: if arm == C0dArm::Adaptive {
            percentile_i64(&warmup_leads, 99)
        } else {
            0
        },
        proposal_lead_p50_ns: if arm == C0dArm::Shadow {
            percentile_i64(&warmup_leads, 50)
        } else {
            0
        },
        proposal_lead_p99_ns: if arm == C0dArm::Shadow {
            percentile_i64(&warmup_leads, 99)
        } else {
            0
        },
        observation_opportunity_p50_ns: percentile_i64(&warmup_opportunities, 50),
        observation_opportunity_p99_ns: percentile_i64(&warmup_opportunities, 99),
        thread_cpu_ns: warmup
            .thread_cpu_ns
            .saturating_add(evaluation.thread_cpu_ns),
        thread_failed: warmup.thread_failed || evaluation.thread_failed,
    }
}

fn resource_report(
    start: RusageSnapshot,
    end: RusageSnapshot,
    io_start: IoSnapshot,
    io_end: IoSnapshot,
) -> Result<C0dResourceReport, String> {
    Ok(C0dResourceReport {
        process_user_cpu_ns: end.user_ns.saturating_sub(start.user_ns),
        process_system_cpu_ns: end.system_ns.saturating_sub(start.system_ns),
        process_max_rss_kib: end.max_rss_kib,
        cgroup_memory_current_bytes: read_cgroup_u64("memory.current")?,
        cgroup_memory_peak_bytes: read_cgroup_u64("memory.peak")?,
        root_io_read_bytes_delta: io_end.read_bytes.saturating_sub(io_start.read_bytes),
        root_io_write_bytes_delta: io_end.write_bytes.saturating_sub(io_start.write_bytes),
        root_io_read_ios_delta: io_end.read_ios.saturating_sub(io_start.read_ios),
        root_io_write_ios_delta: io_end.write_ios.saturating_sub(io_start.write_ios),
        io_accounting_authority: "ROOT_ACCOUNTING_ONLY_SHARED_DIAGNOSTIC".into(),
    })
}

#[allow(clippy::too_many_arguments)]
fn arm_gates(
    config: &C0dConfig,
    dataset_path: &Path,
    arm: C0dArm,
    cache_before_warmup: usize,
    cache_before_evaluation: usize,
    warmup: &C0dPhaseReport,
    evaluation: &C0dPhaseReport,
    policy: &C0dPolicyReport,
    policy_error: Option<&str>,
) -> Vec<C0dGateResult> {
    let mut gates = Vec::new();
    let contract: &[u8] = if config.is_policy_stage_decomposition() {
        include_bytes!("../docs/archive/c0d-policy-stage-decomposition-development-contract.md")
    } else if config.is_observer_decomposition() {
        include_bytes!("../docs/archive/c0d-observer-decomposition-development-contract.md")
    } else if config.is_sidecar_decomposition() {
        include_bytes!("../docs/archive/c0d-sidecar-decomposition-development-contract.md")
    } else {
        include_bytes!("../docs/archive/c0d-native-adaptive-development-contract.md")
    };
    push_gate(
        &mut gates,
        "C0D-CONTRACT-IDENTITY",
        sha256_hex(contract) == config.contract_source_sha256,
        "contract digest must match config",
    );
    push_gate(
        &mut gates,
        "C0D-LINUX-ENVIRONMENT",
        linux_environment_matches(config, dataset_path).unwrap_or(false),
        "WSL2, ext4, page size, and cgroup limits must match",
    );
    push_gate(
        &mut gates,
        "C0D-CACHE-BOUNDARY",
        cache_before_warmup == 0 && cache_before_evaluation == 0,
        "warmup and evaluation must start with zero resident dataset pages",
    );
    push_gate(
        &mut gates,
        "C0D-REQUEST-ACCOUNTING",
        warmup.scheduled_requests == config.schedule.warmup_requests
            && warmup.completed_requests == warmup.scheduled_requests
            && evaluation.scheduled_requests == config.schedule.evaluation_requests
            && evaluation.completed_requests == evaluation.scheduled_requests,
        "every scheduled request must complete",
    );
    push_gate(
        &mut gates,
        "C0D-RESULT-CORRECTNESS",
        warmup.result_mismatches == 0
            && evaluation.result_mismatches == 0
            && warmup.results_sha256 == warmup.reference_results_sha256
            && evaluation.results_sha256 == evaluation.reference_results_sha256,
        "production and independent reference results must match",
    );
    let planned_end = evaluation
        .last_planned_arrival_ns
        .saturating_add(config.schedule.max_drain_seconds * 1_000_000_000);
    push_gate(
        &mut gates,
        "C0D-DRAIN-BOUND",
        evaluation.last_completion_ns <= planned_end,
        "evaluation must drain within the frozen bound",
    );
    let total_events = policy
        .observer_events_sent
        .saturating_add(policy.observer_events_dropped);
    let drop_bps = policy
        .observer_events_dropped
        .saturating_mul(10_000)
        .checked_div(total_events)
        .unwrap_or_default();
    let demand_bytes = warmup
        .logical_demand_pages
        .saturating_add(evaluation.logical_demand_pages)
        .saturating_mul(C0D_PAGE_SIZE as u64);
    let prefetch_bps = policy
        .prefetch_bytes
        .saturating_mul(10_000)
        .checked_div(demand_bytes)
        .unwrap_or_default();
    let expected_transitions = warmup
        .logical_demand_pages
        .saturating_add(evaluation.logical_demand_pages)
        .saturating_sub(
            u64::try_from(
                warmup
                    .completed_requests
                    .saturating_add(evaluation.completed_requests),
            )
            .unwrap_or(u64::MAX),
        );
    let policy_gate = match arm {
        C0dArm::Native => {
            total_events == 0 && policy.prefetch_bytes == 0 && policy.shadow_actions_suppressed == 0
        }
        C0dArm::ObserverOnly => {
            policy_error.is_none()
                && !policy.thread_failed
                && policy.observer_events_dropped == 0
                && policy.observer_events_processed == policy.observer_events_sent
                && policy.contiguous_transitions == expected_transitions
                && policy.gap_resets == 0
                && policy.stale_resets == 0
                && policy.unknown_decisions == 0
                && policy.resident_candidate_skips == 0
                && policy.qualification_passes == 0
                && policy.shadow_actions_suppressed == 0
                && policy.readahead_attempts == 0
                && policy.readahead_successes == 0
                && policy.readahead_failures == 0
                && policy.metadata_rows == 0
                && policy.metadata_edges == 0
                && policy.metadata_rejections == 0
                && policy.prefetch_bytes == 0
        }
        C0dArm::LearnOnly => {
            policy_error.is_none()
                && !policy.thread_failed
                && policy.observer_events_dropped == 0
                && policy.observer_events_processed == policy.observer_events_sent
                && policy.contiguous_transitions == expected_transitions
                && policy.gap_resets == 0
                && policy.stale_resets == 0
                && policy.unknown_decisions == 0
                && policy.resident_candidate_skips == 0
                && policy.qualification_passes == 0
                && policy.shadow_actions_suppressed == 0
                && policy.readahead_attempts == 0
                && policy.readahead_successes == 0
                && policy.readahead_failures == 0
                && policy.metadata_rows > 0
                && policy.metadata_rows <= config.policy.maximum_rows
                && policy.metadata_edges > 0
                && policy.metadata_edges <= config.policy.maximum_edges
                && policy.metadata_rejections == 0
                && policy.prefetch_bytes == 0
        }
        C0dArm::Shadow => {
            policy_error.is_none()
                && !policy.thread_failed
                && drop_bps <= config.policy.maximum_observer_drop_bps
                && policy.prefetch_bytes == 0
                && policy.readahead_attempts == 0
                && policy.readahead_successes == 0
                && policy.readahead_failures == 0
                && policy.shadow_actions_suppressed == policy.qualification_passes
                && policy.metadata_rows <= config.policy.maximum_rows
                && policy.metadata_edges <= config.policy.maximum_edges
        }
        C0dArm::Adaptive => {
            policy_error.is_none()
                && !policy.thread_failed
                && policy.shadow_actions_suppressed == 0
                && drop_bps <= config.policy.maximum_observer_drop_bps
                && prefetch_bps <= config.policy.maximum_prefetch_to_demand_bps
                && policy.metadata_rows <= config.policy.maximum_rows
                && policy.metadata_edges <= config.policy.maximum_edges
        }
    };
    push_gate(
        &mut gates,
        "C0D-POLICY-RESOURCE-BOUND",
        policy_gate,
        policy_error.unwrap_or("policy observer, metadata, and action bounds must hold"),
    );
    gates
}

fn push_gate(gates: &mut Vec<C0dGateResult>, id: &str, passed: bool, detail: &str) {
    gates.push(C0dGateResult {
        gate_id: id.into(),
        passed,
        detail: if passed { "PASS".into() } else { detail.into() },
    });
}

fn linux_environment_matches(config: &C0dConfig, dataset_path: &Path) -> Result<bool, String> {
    #[cfg(target_os = "linux")]
    {
        use std::ffi::CString;
        use std::os::unix::ffi::OsStrExt;
        let kernel = fs::read_to_string("/proc/sys/kernel/osrelease")
            .map_err(|error| format!("cannot read kernel release: {error}"))?;
        let page_size = unsafe { libc::sysconf(libc::_SC_PAGESIZE) };
        let path = CString::new(dataset_path.as_os_str().as_bytes())
            .map_err(|_| "dataset path contains NUL")?;
        let mut status: libc::statfs = unsafe { std::mem::zeroed() };
        if unsafe { libc::statfs(path.as_ptr(), &mut status) } != 0 {
            return Err(format!(
                "statfs failed: {}",
                std::io::Error::last_os_error()
            ));
        }
        let cgroup = crate::c0d_linux::current_cgroup_dir()?;
        let read = |name: &str| -> Result<String, String> {
            fs::read_to_string(cgroup.join(name))
                .map(|value| value.trim().to_string())
                .map_err(|error| format!("cannot read cgroup {name}: {error}"))
        };
        Ok(kernel.contains("microsoft-standard-WSL2")
            && page_size == config.environment.page_size as i64
            && status.f_type as i64 == 0xEF53
            && read("memory.high")? == config.cgroup.memory_high_bytes.to_string()
            && read("memory.max")? == config.cgroup.memory_max_bytes.to_string()
            && read("memory.swap.max")? == config.cgroup.memory_swap_max_bytes.to_string()
            && read("pids.max")? == config.cgroup.tasks_max.to_string()
            && read("cpu.max")? == "100000 100000")
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (config, dataset_path);
        Ok(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nearest_rank_percentiles_are_mechanical() {
        assert_eq!(percentile_u64(&[4, 1, 3, 2], 50), 2);
        assert_eq!(percentile_u64(&[4, 1, 3, 2], 99), 4);
        assert_eq!(percentile_i64(&[-10, 2, 7, 3], 50), 2);
    }

    #[test]
    fn signed_lead_preserves_late_actions() {
        assert_eq!(signed_difference(100, 70), 30);
        assert_eq!(signed_difference(70, 100), -30);
    }

    #[test]
    fn policy_stage_uses_the_reconciler_arm_report_schema() {
        let config = C0dConfig::from_bytes(include_bytes!(
            "../config/c0d-policy-stage-decomposition-development.json"
        ))
        .expect("policy-stage config must decode");

        assert_eq!(arm_report_schema_version(&config), "c0d-arm-report/0.3");
    }
}

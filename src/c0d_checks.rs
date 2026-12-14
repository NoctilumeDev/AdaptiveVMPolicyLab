//! Verify the inputs to each C0-D comparison before computing any differences.

use crate::c0d_model::{C0dArm, C0dArmReport, C0dConfig, C0dDatasetManifest, C0dPhaseReport};
use crate::model::sha256_hex;
use serde::Deserialize;
use serde_json::Value;
use std::ffi::OsStr;
use std::fs;
use std::path::Path;

pub enum RunMode {
    Published,
    NewRun,
}

impl RunMode {
    pub fn from_args(args: &mut Vec<impl AsRef<OsStr>>) -> Self {
        if args.get(1).is_some_and(|arg| arg.as_ref() == "--new-run") {
            args.remove(1);
            eprintln!("Checking new measurements without published file digests");
            Self::NewRun
        } else {
            Self::Published
        }
    }
}

const ARM_GATES: [&str; 7] = [
    "C0D-CONTRACT-IDENTITY",
    "C0D-LINUX-ENVIRONMENT",
    "C0D-CACHE-BOUNDARY",
    "C0D-REQUEST-ACCOUNTING",
    "C0D-RESULT-CORRECTNESS",
    "C0D-DRAIN-BOUND",
    "C0D-POLICY-RESOURCE-BOUND",
];

fn check_plan(
    config: &C0dConfig,
    digest: &str,
    manifest: &C0dDatasetManifest,
    source: &str,
) -> Result<(), String> {
    let bytes = if config.is_sidecar_decomposition() {
        include_str!("../veritrail/c0d-sidecar-decomposition-development-plan-v1.sealed.json")
    } else if config.is_observer_decomposition() {
        include_str!("../veritrail/c0d-observer-decomposition-development-plan-v1.sealed.json")
    } else if config.is_policy_stage_decomposition() {
        include_str!("../veritrail/c0d-policy-stage-decomposition-development-plan-v2.sealed.json")
    } else {
        include_str!("../veritrail/c0d-native-adaptive-development-plan-v2.sealed.json")
    };
    let mut plan: Value = serde_json::from_str(bytes).map_err(|e| e.to_string())?;
    let seal = plan
        .as_object_mut()
        .and_then(|p| p.remove("seal"))
        .ok_or("missing plan seal")?;
    if seal["algorithm"] != "sha256" || seal["digest"] != sha256_hex(plan.to_string().as_bytes()) {
        return Err("invalid C0-D plan seal".into());
    }
    if plan["subject"]["source_ref"] != source {
        return Err("source_ref differs from the sealed plan".into());
    }
    let datasets: Vec<_> = plan["variables"]
        .as_array()
        .ok_or("missing plan variables")?
        .iter()
        .filter(|v| v["name"] == "dataset_sha256")
        .map(|v| &v["value"])
        .collect();
    if plan["baseline"]["fingerprint"] != digest
        || manifest.config_sha256 != digest
        || datasets.len() != 1
        || datasets[0] != &manifest.dataset_sha256
    {
        return Err("configuration or dataset differs from the sealed plan".into());
    }
    Ok(())
}

fn phase_matches(phase: &C0dPhaseReport, name: &str, n: usize, config: &C0dConfig) -> bool {
    let Some(&last_latency) = phase.latencies_ns.last() else {
        return false;
    };
    let elapsed = (n - 1) as u64 * config.schedule.planned_interval_us * 1000;
    let start = phase.first_planned_arrival_ns;
    phase.phase == name
        && phase.scheduled_requests == n
        && phase.completed_requests == n
        && phase.latencies_ns.len() == n
        && phase.logical_demand_pages == (n * config.dataset.query_hops) as u64
        && phase.result_mismatches == 0
        && phase.results_sha256 == phase.reference_results_sha256
        && phase.latencies_ns.iter().max() == Some(&phase.max_latency_ns)
        && start.checked_add(elapsed) == Some(phase.last_planned_arrival_ns)
        && phase.last_planned_arrival_ns.checked_add(last_latency) == Some(phase.last_completion_ns)
        && elapsed.checked_add(last_latency) == Some(phase.completion_span_ns)
}

fn check_arm(report: &C0dArmReport, config: &C0dConfig) -> Result<(), &'static str> {
    let gates = &report.gates;
    if gates.len() != ARM_GATES.len()
        || !ARM_GATES
            .iter()
            .all(|id| gates.iter().any(|g| g.gate_id == *id && g.passed))
        || report.gates_passed != ARM_GATES.len()
        || report.gates_failed != 0
        || !report.overall_valid
    {
        return Err("missing, duplicate, failed or inconsistent arm checks");
    }
    let schedule = &config.schedule;
    if report.cache_resident_pages_before_warmup != 0
        || report.cache_resident_pages_before_evaluation != 0
        || !phase_matches(&report.warmup, "WARMUP", schedule.warmup_requests, config)
        || !phase_matches(
            &report.evaluation,
            "EVALUATION",
            schedule.evaluation_requests,
            config,
        )
        || report.evaluation.last_completion_ns - report.evaluation.last_planned_arrival_ns
            > schedule.max_drain_seconds * 1_000_000_000
    {
        return Err("inconsistent cache, request or drain records");
    }
    let p = &report.policy;
    let total = p.actions_with_next_demand;
    let late = p.actions_after_next_demand;
    let (actions, median, p99) = if report.arm == C0dArm::Shadow {
        (
            p.shadow_actions_suppressed,
            p.proposal_lead_p50_ns,
            p.proposal_lead_p99_ns,
        )
    } else {
        (
            p.readahead_successes,
            p.issue_lead_p50_ns,
            p.issue_lead_p99_ns,
        )
    };
    if p.actions_before_next_demand.checked_add(late) != Some(total)
        || total > actions
        || p.readahead_successes.checked_add(p.readahead_failures) != Some(p.readahead_attempts)
    {
        return Err("inconsistent action counts");
    }
    // A nearest-rank quantile is negative exactly when its rank falls in the late bucket.
    // This can disprove a split, but the original event timestamps were not retained.
    for (percent, value) in [(50, median), (99, p99)] {
        let rank = (u128::from(total) * percent).div_ceil(100);
        if total > 0 && (value < 0) != (u128::from(late) >= rank) {
            return Err("late count contradicts the reported lead times");
        }
    }
    if config.is_policy_stage_decomposition() && report.arm != C0dArm::Native {
        let n = schedule.warmup_requests + schedule.evaluation_requests;
        let hops = config.dataset.query_hops;
        if p.observer_events_sent != (n * (hops + 1)) as u64
            || p.observer_events_processed != p.observer_events_sent
            || p.contiguous_transitions != (n * (hops - 1)) as u64
            || p.observer_events_dropped != 0
            || p.gap_resets != 0
            || p.stale_resets != 0
            || p.thread_failed
        {
            return Err("incomplete policy-stage observation stream");
        }
    }
    Ok(())
}

#[derive(Deserialize)]
struct Receipt {
    arm_reports: Vec<ArmFile>,
}

#[derive(Deserialize)]
struct ArmFile {
    path: String,
    sha256: String,
    size: usize,
}

// Rust runs before the independent check on a new measurement. For a saved
// attempt, read only the original byte digests, never its computed results.
fn saved_files(root: &Path) -> Result<Receipt, String> {
    let path = root.with_file_name("independent-reconciliation.json");
    let bytes = fs::read(&path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let hash = sha256_hex(&bytes);
    if !include_str!("../tools/c0d-receipts.sha256")
        .lines()
        .any(|line| line.split_whitespace().next() == Some(hash.as_str()))
    {
        return Err("original reconciliation differs from c0d-development-v1".into());
    }
    serde_json::from_slice(&bytes).map_err(|e| e.to_string())
}

pub(crate) fn load_reports(
    config: &C0dConfig,
    digest: &str,
    manifest: &C0dDatasetManifest,
    root: &Path,
    source: &str,
    mode: RunMode,
) -> Result<Vec<C0dArmReport>, String> {
    check_plan(config, digest, manifest, source)?;
    let original = match mode {
        RunMode::Published => Some(saved_files(root)?),
        RunMode::NewRun => None,
    };
    let mut reports = Vec::new();
    for world in &config.worlds {
        for (index, arm) in world.arm_order.iter().enumerate() {
            let name = match arm {
                C0dArm::Native => "NATIVE",
                C0dArm::ObserverOnly => "OBSERVER_ONLY",
                C0dArm::LearnOnly => "LEARN_ONLY",
                C0dArm::Shadow => "SHADOW",
                C0dArm::Adaptive => "ADAPTIVE",
            };
            let relative = format!("{}/{index:02}-{name}/arm-report.json", world.world_id);
            let path = root.join(&relative);
            let bytes = fs::read(&path).map_err(|e| format!("cannot read {relative}: {e}"))?;
            let report: C0dArmReport = serde_json::from_slice(&bytes)
                .map_err(|e| format!("cannot decode {relative}: {e}"))?;
            if report.world_id != world.world_id
                || report.order_index != index
                || report.arm != *arm
                || report.source_ref != source
            {
                return Err(format!("wrong source_ref or arm identity in {relative}"));
            }
            check_arm(&report, config).map_err(|e| format!("{relative}: {e}"))?;
            if let Some(receipt) = &original {
                let file = receipt
                    .arm_reports
                    .get(reports.len())
                    .ok_or("missing original arm hash")?;
                let recorded = file.path.replace('\\', "/");
                if recorded.trim_start_matches("runs/") != relative
                    || file.size != bytes.len()
                    || file.sha256 != sha256_hex(&bytes)
                {
                    return Err(format!("original file digest mismatch in {relative}"));
                }
            }
            reports.push(report);
        }
    }
    Ok(reports)
}

use crate::c0d_model::{C0dArm, C0dArmReport, C0dConfig, C0dDatasetManifest, C0dGateResult};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct C0dPolicyStageMarginalComparison {
    pub p99_change_percent: f64,
    pub completion_span_change_percent: f64,
    pub process_cpu_change_percent: f64,
    pub max_rss_change_percent: f64,
    pub cgroup_peak_change_percent: f64,
    pub policy_thread_cpu_delta_ns: i64,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct C0dPolicyStageQuartetComparison {
    pub quartet_index: usize,
    pub native_order_index: usize,
    pub observer_only_order_index: usize,
    pub learn_only_order_index: usize,
    pub shadow_order_index: usize,
    pub observer_vs_native: C0dPolicyStageMarginalComparison,
    pub learn_vs_observer: C0dPolicyStageMarginalComparison,
    pub shadow_vs_learn: C0dPolicyStageMarginalComparison,
    pub shadow_vs_native: C0dPolicyStageMarginalComparison,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct C0dPolicyStageWorldDiagnostic {
    pub world_id: String,
    pub arm_order: Vec<C0dArm>,
    pub quartets: Vec<C0dPolicyStageQuartetComparison>,
    pub observer_overhead_consistent: bool,
    pub grid_overhead_consistent: bool,
    pub decision_overhead_consistent: bool,
    pub total_regression_reproduced: bool,
    pub classification: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct C0dPolicyStageDiagnosticReport {
    pub schema_version: String,
    pub run_class: String,
    pub source_ref: String,
    pub config_sha256: String,
    pub dataset_sha256: String,
    pub capability_certificate_allowed: bool,
    pub worlds: Vec<C0dPolicyStageWorldDiagnostic>,
    pub gates: Vec<C0dGateResult>,
    pub gates_passed: usize,
    pub gates_failed: usize,
    pub overall_valid: bool,
    pub interpretation: String,
    pub boundary: String,
}

pub fn reconcile_policy_stage_decomposition(
    config: &C0dConfig,
    config_sha256: &str,
    manifest: &C0dDatasetManifest,
    run_root: &Path,
    expected_source_ref: &str,
) -> Result<C0dPolicyStageDiagnosticReport, String> {
    if !config.is_policy_stage_decomposition() {
        return Err("policy-stage diagnostic requires its dedicated config".into());
    }
    let mut reports = Vec::new();
    for world in &config.worlds {
        for (order_index, arm) in world.arm_order.iter().enumerate() {
            let path = run_root
                .join(&world.world_id)
                .join(format!("{order_index:02}-{}", arm_name(*arm)))
                .join("arm-report.json");
            let bytes = fs::read(&path)
                .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
            let report: C0dArmReport = serde_json::from_slice(&bytes)
                .map_err(|error| format!("cannot decode {}: {error}", path.display()))?;
            reports.push(report);
        }
    }

    let mut gates = Vec::new();
    push_gate(
        &mut gates,
        "C0P-RECONCILE-ARM-COUNT",
        reports.len() == config.worlds.len() * 8,
        "all sixteen frozen arm reports must exist",
    );
    let identities_match = reports.iter().all(|report| {
        report.schema_version == "c0d-arm-report/0.3"
            && report.run_class == config.run_class
            && report.source_ref == expected_source_ref
            && report.config_sha256 == config_sha256
            && report.contract_source_sha256 == config.contract_source_sha256
            && report.dataset_sha256 == manifest.dataset_sha256
            && !report.capability_certificate_allowed
    });
    push_gate(
        &mut gates,
        "C0P-RECONCILE-IDENTITIES",
        identities_match,
        "source, config, contract, dataset, and authority identities must match",
    );

    let mut order_matches = true;
    let mut latency_matches = true;
    let mut measurement_valid = true;
    let mut arm_semantics_match = true;
    for report in &reports {
        let world = config.world(&report.world_id)?;
        order_matches &= world.world_kind == report.world_kind
            && world.arm_order.get(report.order_index) == Some(&report.arm);
        latency_matches &= percentile(&report.evaluation.latencies_ns, 99)
            == report.evaluation.p99_latency_ns
            && percentile(&report.evaluation.latencies_ns, 50) == report.evaluation.p50_latency_ns
            && report.evaluation.completed_requests == report.evaluation.latencies_ns.len();
        measurement_valid &= report.gates.iter().all(|gate| gate.passed);
        arm_semantics_match &= match report.arm {
            C0dArm::Native => {
                report.policy.observer_events_sent == 0
                    && report.policy.observer_events_processed == 0
                    && no_grid_decision_or_action(&report.policy)
            }
            C0dArm::ObserverOnly => {
                report.policy.observer_events_sent > 0
                    && report.policy.observer_events_dropped == 0
                    && report.policy.observer_events_processed == report.policy.observer_events_sent
                    && report.policy.contiguous_transitions > 0
                    && no_grid_decision_or_action(&report.policy)
            }
            C0dArm::LearnOnly => {
                report.policy.observer_events_sent > 0
                    && report.policy.observer_events_dropped == 0
                    && report.policy.observer_events_processed == report.policy.observer_events_sent
                    && report.policy.contiguous_transitions > 0
                    && report.policy.metadata_rows > 0
                    && report.policy.metadata_edges > 0
                    && report.policy.metadata_rejections == 0
                    && no_decision_or_action(&report.policy)
            }
            C0dArm::Shadow => {
                report.policy.observer_events_sent > 0
                    && report.policy.readahead_attempts == 0
                    && report.policy.readahead_successes == 0
                    && report.policy.readahead_failures == 0
                    && report.policy.prefetch_bytes == 0
                    && report.policy.shadow_actions_suppressed == report.policy.qualification_passes
                    && report.policy.metadata_rows > 0
                    && report.policy.metadata_edges > 0
            }
            C0dArm::Adaptive => false,
        };
    }
    push_gate(
        &mut gates,
        "C0P-RECONCILE-FROZEN-ORDER",
        order_matches,
        "World, arm, and order coordinates must match config",
    );
    push_gate(
        &mut gates,
        "C0P-RECONCILE-LATENCIES",
        latency_matches,
        "retained latency vectors must reproduce reported percentiles",
    );
    push_gate(
        &mut gates,
        "C0P-RECONCILE-MEASUREMENT-VALIDITY",
        measurement_valid,
        "all arm gates must pass",
    );
    push_gate(
        &mut gates,
        "C0P-RECONCILE-ARM-SEMANTICS",
        arm_semantics_match,
        "Native, ObserverOnly, LearnOnly, and Shadow semantics must remain distinct",
    );

    let mut worlds = Vec::new();
    for world in &config.worlds {
        let world_reports: Vec<_> = (0..8)
            .map(|order_index| {
                reports
                    .iter()
                    .find(|report| {
                        report.world_id == world.world_id && report.order_index == order_index
                    })
                    .ok_or_else(|| {
                        format!("missing report for {} order {order_index}", world.world_id)
                    })
            })
            .collect::<Result<_, _>>()?;
        let mut quartets = Vec::new();
        for quartet_index in 0..2 {
            let start = quartet_index * 4;
            let quartet = &world_reports[start..start + 4];
            let native = exactly_one(quartet, C0dArm::Native)?;
            let observer_only = exactly_one(quartet, C0dArm::ObserverOnly)?;
            let learn_only = exactly_one(quartet, C0dArm::LearnOnly)?;
            let shadow = exactly_one(quartet, C0dArm::Shadow)?;
            quartets.push(C0dPolicyStageQuartetComparison {
                quartet_index,
                native_order_index: native.order_index,
                observer_only_order_index: observer_only.order_index,
                learn_only_order_index: learn_only.order_index,
                shadow_order_index: shadow.order_index,
                observer_vs_native: compare(native, observer_only),
                learn_vs_observer: compare(observer_only, learn_only),
                shadow_vs_learn: compare(learn_only, shadow),
                shadow_vs_native: compare(native, shadow),
            });
        }
        let observer_overhead_consistent = measurement_valid
            && quartets
                .iter()
                .all(|quartet| regresses(&quartet.observer_vs_native));
        let grid_overhead_consistent = measurement_valid
            && quartets
                .iter()
                .all(|quartet| regresses(&quartet.learn_vs_observer));
        let decision_overhead_consistent = measurement_valid
            && quartets
                .iter()
                .all(|quartet| regresses(&quartet.shadow_vs_learn));
        let total_regression_reproduced = measurement_valid
            && quartets
                .iter()
                .all(|quartet| regresses(&quartet.shadow_vs_native));
        let classification = if !measurement_valid {
            "INCONCLUSIVE_INVALID_RUN"
        } else if grid_overhead_consistent && decision_overhead_consistent {
            "GRID_AND_DECISION_OVERHEAD_CONSISTENT"
        } else if grid_overhead_consistent {
            "GRID_OVERHEAD_CONSISTENT"
        } else if decision_overhead_consistent {
            "DECISION_OVERHEAD_CONSISTENT"
        } else {
            "MIXED_OR_NULL"
        };
        worlds.push(C0dPolicyStageWorldDiagnostic {
            world_id: world.world_id.clone(),
            arm_order: world.arm_order.clone(),
            quartets,
            observer_overhead_consistent,
            grid_overhead_consistent,
            decision_overhead_consistent,
            total_regression_reproduced,
            classification: classification.into(),
        });
    }

    let gates_passed = gates.iter().filter(|gate| gate.passed).count();
    let gates_failed = gates.len() - gates_passed;
    let overall_valid = gates_failed == 0;
    Ok(C0dPolicyStageDiagnosticReport {
        schema_version: "c0d-policy-stage-diagnostic-report/0.1".into(),
        run_class: config.run_class.clone(),
        source_ref: expected_source_ref.into(),
        config_sha256: config_sha256.into(),
        dataset_sha256: manifest.dataset_sha256.clone(),
        capability_certificate_allowed: false,
        worlds,
        gates,
        gates_passed,
        gates_failed,
        overall_valid,
        interpretation: if overall_valid {
            "DEVELOPMENT_MECHANISM_DIAGNOSTIC_ONLY".into()
        } else {
            "INCONCLUSIVE_INVALID_RUN".into()
        },
        boundary: "No tuning, Confirmation, CapabilityCertificate, A0 admission, inline execution, readahead action, neighbor-protection, bare-metal, or universal-cause claim.".into(),
    })
}

fn no_grid_decision_or_action(report: &crate::c0d_model::C0dPolicyReport) -> bool {
    report.metadata_rows == 0
        && report.metadata_edges == 0
        && report.metadata_rejections == 0
        && no_decision_or_action(report)
}

fn no_decision_or_action(report: &crate::c0d_model::C0dPolicyReport) -> bool {
    report.unknown_decisions == 0
        && report.resident_candidate_skips == 0
        && report.qualification_passes == 0
        && report.shadow_actions_suppressed == 0
        && report.readahead_attempts == 0
        && report.readahead_successes == 0
        && report.readahead_failures == 0
        && report.prefetch_bytes == 0
        && report.actions_with_next_demand == 0
        && report.actions_before_next_demand == 0
        && report.actions_after_next_demand == 0
}

fn exactly_one<'a>(
    reports: &'a [&'a C0dArmReport],
    arm: C0dArm,
) -> Result<&'a C0dArmReport, String> {
    let matches: Vec<_> = reports
        .iter()
        .copied()
        .filter(|report| report.arm == arm)
        .collect();
    if matches.len() != 1 {
        return Err("frozen quartet does not contain exactly one of each arm".into());
    }
    Ok(matches[0])
}

fn compare(baseline: &C0dArmReport, treatment: &C0dArmReport) -> C0dPolicyStageMarginalComparison {
    C0dPolicyStageMarginalComparison {
        p99_change_percent: percent_change(
            baseline.evaluation.p99_latency_ns,
            treatment.evaluation.p99_latency_ns,
        ),
        completion_span_change_percent: percent_change(
            baseline.evaluation.completion_span_ns,
            treatment.evaluation.completion_span_ns,
        ),
        process_cpu_change_percent: percent_change(
            process_cpu_ns(baseline),
            process_cpu_ns(treatment),
        ),
        max_rss_change_percent: percent_change(
            baseline.resources.process_max_rss_kib,
            treatment.resources.process_max_rss_kib,
        ),
        cgroup_peak_change_percent: percent_change(
            baseline.resources.cgroup_memory_peak_bytes,
            treatment.resources.cgroup_memory_peak_bytes,
        ),
        policy_thread_cpu_delta_ns: signed_delta(
            baseline.policy.thread_cpu_ns,
            treatment.policy.thread_cpu_ns,
        ),
    }
}

fn process_cpu_ns(report: &C0dArmReport) -> u64 {
    report
        .resources
        .process_user_cpu_ns
        .saturating_add(report.resources.process_system_cpu_ns)
}

fn signed_delta(baseline: u64, treatment: u64) -> i64 {
    let delta = i128::from(treatment) - i128::from(baseline);
    i64::try_from(delta).unwrap_or(if delta.is_negative() {
        i64::MIN
    } else {
        i64::MAX
    })
}

fn regresses(comparison: &C0dPolicyStageMarginalComparison) -> bool {
    comparison.p99_change_percent > 1.0 && comparison.completion_span_change_percent > 1.0
}

fn arm_name(arm: C0dArm) -> &'static str {
    match arm {
        C0dArm::Native => "NATIVE",
        C0dArm::ObserverOnly => "OBSERVER_ONLY",
        C0dArm::LearnOnly => "LEARN_ONLY",
        C0dArm::Shadow => "SHADOW",
        C0dArm::Adaptive => "ADAPTIVE",
    }
}

fn percentile(values: &[u64], percentile: usize) -> u64 {
    if values.is_empty() {
        return 0;
    }
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    let rank = (percentile * sorted.len()).div_ceil(100).max(1);
    sorted[rank - 1]
}

fn percent_change(baseline: u64, treatment: u64) -> f64 {
    if baseline == 0 {
        return 0.0;
    }
    (treatment as f64 - baseline as f64) * 100.0 / baseline as f64
}

fn push_gate(gates: &mut Vec<C0dGateResult>, id: &str, passed: bool, detail: &str) {
    gates.push(C0dGateResult {
        gate_id: id.into(),
        passed,
        detail: if passed { "PASS".into() } else { detail.into() },
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positive_percent_is_regression() {
        assert_eq!(percent_change(100, 101), 1.0);
        assert_eq!(percent_change(100, 99), -1.0);
    }

    #[test]
    fn signed_thread_delta_preserves_direction() {
        assert_eq!(signed_delta(10, 15), 5);
        assert_eq!(signed_delta(15, 10), -5);
    }
}

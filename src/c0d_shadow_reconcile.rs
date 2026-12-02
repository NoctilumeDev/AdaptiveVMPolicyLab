use crate::c0d_model::{C0dArm, C0dArmReport, C0dConfig, C0dDatasetManifest, C0dGateResult};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct C0dMarginalComparison {
    pub p99_change_percent: f64,
    pub completion_span_change_percent: f64,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct C0dSidecarTrioComparison {
    pub trio_index: usize,
    pub native_order_index: usize,
    pub shadow_order_index: usize,
    pub adaptive_order_index: usize,
    pub shadow_vs_native: C0dMarginalComparison,
    pub adaptive_vs_shadow: C0dMarginalComparison,
    pub adaptive_vs_native: C0dMarginalComparison,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct C0dSidecarWorldDiagnostic {
    pub world_id: String,
    pub arm_order: Vec<C0dArm>,
    pub trios: Vec<C0dSidecarTrioComparison>,
    pub sidecar_overhead_consistent: bool,
    pub action_overhead_consistent: bool,
    pub total_regression_reproduced: bool,
    pub classification: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct C0dSidecarDiagnosticReport {
    pub schema_version: String,
    pub run_class: String,
    pub source_ref: String,
    pub config_sha256: String,
    pub dataset_sha256: String,
    pub capability_certificate_allowed: bool,
    pub worlds: Vec<C0dSidecarWorldDiagnostic>,
    pub gates: Vec<C0dGateResult>,
    pub gates_passed: usize,
    pub gates_failed: usize,
    pub overall_valid: bool,
    pub interpretation: String,
    pub boundary: String,
}

pub fn reconcile_sidecar_decomposition(
    config: &C0dConfig,
    config_sha256: &str,
    manifest: &C0dDatasetManifest,
    run_root: &Path,
    expected_source_ref: &str,
) -> Result<C0dSidecarDiagnosticReport, String> {
    if !config.is_sidecar_decomposition() {
        return Err("sidecar diagnostic requires its dedicated config".into());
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
        "C0S-RECONCILE-ARM-COUNT",
        reports.len() == config.worlds.len() * 6,
        "all twelve frozen arm reports must exist",
    );
    let identities_match = reports.iter().all(|report| {
        report.schema_version == "c0d-arm-report/0.2"
            && report.run_class == config.run_class
            && report.source_ref == expected_source_ref
            && report.config_sha256 == config_sha256
            && report.contract_source_sha256 == config.contract_source_sha256
            && report.dataset_sha256 == manifest.dataset_sha256
            && !report.capability_certificate_allowed
    });
    push_gate(
        &mut gates,
        "C0S-RECONCILE-IDENTITIES",
        identities_match,
        "source, config, contract, dataset, and authority identities must match",
    );

    let mut order_matches = true;
    let mut latency_matches = true;
    let mut measurement_valid = true;
    let mut arm_semantics_match = true;
    let mut timing_semantics_match = true;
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
                    && report.policy.prefetch_bytes == 0
                    && report.policy.shadow_actions_suppressed == 0
            }
            C0dArm::ObserverOnly => false,
            C0dArm::LearnOnly => false,
            C0dArm::Shadow => {
                report.policy.readahead_attempts == 0
                    && report.policy.readahead_successes == 0
                    && report.policy.readahead_failures == 0
                    && report.policy.prefetch_bytes == 0
                    && report.policy.shadow_actions_suppressed == report.policy.qualification_passes
            }
            C0dArm::Adaptive => {
                report.policy.shadow_actions_suppressed == 0
                    && report.policy.readahead_attempts
                        == report
                            .policy
                            .readahead_successes
                            .saturating_add(report.policy.readahead_failures)
            }
        };
        timing_semantics_match &= match report.arm {
            C0dArm::Native => {
                report.policy.actions_with_next_demand == 0
                    && report.policy.issue_lead_p50_ns == 0
                    && report.policy.proposal_lead_p50_ns == 0
            }
            C0dArm::ObserverOnly => false,
            C0dArm::LearnOnly => false,
            C0dArm::Shadow => {
                report.policy.issue_lead_p50_ns == 0
                    && report.policy.issue_lead_p99_ns == 0
                    && report.policy.actions_with_next_demand
                        <= report.policy.shadow_actions_suppressed
            }
            C0dArm::Adaptive => {
                report.policy.proposal_lead_p50_ns == 0
                    && report.policy.proposal_lead_p99_ns == 0
                    && report.policy.actions_with_next_demand <= report.policy.readahead_successes
            }
        };
    }
    push_gate(
        &mut gates,
        "C0S-RECONCILE-FROZEN-ORDER",
        order_matches,
        "World, arm, and order coordinates must match config",
    );
    push_gate(
        &mut gates,
        "C0S-RECONCILE-LATENCIES",
        latency_matches,
        "retained latency vectors must reproduce reported percentiles",
    );
    push_gate(
        &mut gates,
        "C0S-RECONCILE-MEASUREMENT-VALIDITY",
        measurement_valid,
        "all arm gates must pass",
    );
    push_gate(
        &mut gates,
        "C0S-RECONCILE-ARM-SEMANTICS",
        arm_semantics_match,
        "Native, Shadow, and Adaptive action semantics must remain distinct",
    );
    push_gate(
        &mut gates,
        "C0S-RECONCILE-TIMING-SEMANTICS",
        timing_semantics_match,
        "issue and proposal timing identities must remain distinct",
    );

    let mut worlds = Vec::new();
    for world in &config.worlds {
        let world_reports: Vec<_> = (0..6)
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
        let mut trios = Vec::new();
        for trio_index in 0..2 {
            let start = trio_index * 3;
            let trio = &world_reports[start..start + 3];
            let native = exactly_one(trio, C0dArm::Native)?;
            let shadow = exactly_one(trio, C0dArm::Shadow)?;
            let adaptive = exactly_one(trio, C0dArm::Adaptive)?;
            trios.push(C0dSidecarTrioComparison {
                trio_index,
                native_order_index: native.order_index,
                shadow_order_index: shadow.order_index,
                adaptive_order_index: adaptive.order_index,
                shadow_vs_native: compare(native, shadow),
                adaptive_vs_shadow: compare(shadow, adaptive),
                adaptive_vs_native: compare(native, adaptive),
            });
        }
        let sidecar_overhead_consistent =
            measurement_valid && trios.iter().all(|trio| regresses(&trio.shadow_vs_native));
        let action_overhead_consistent =
            measurement_valid && trios.iter().all(|trio| regresses(&trio.adaptive_vs_shadow));
        let total_regression_reproduced =
            measurement_valid && trios.iter().all(|trio| regresses(&trio.adaptive_vs_native));
        let classification = if !measurement_valid {
            "INCONCLUSIVE_INVALID_RUN"
        } else if sidecar_overhead_consistent && action_overhead_consistent {
            "COMBINED_OVERHEAD_CONSISTENT"
        } else if sidecar_overhead_consistent {
            "SIDECAR_OVERHEAD_CONSISTENT"
        } else if action_overhead_consistent {
            "ACTION_OVERHEAD_CONSISTENT"
        } else {
            "MIXED_OR_NULL"
        };
        worlds.push(C0dSidecarWorldDiagnostic {
            world_id: world.world_id.clone(),
            arm_order: world.arm_order.clone(),
            trios,
            sidecar_overhead_consistent,
            action_overhead_consistent,
            total_regression_reproduced,
            classification: classification.into(),
        });
    }

    let gates_passed = gates.iter().filter(|gate| gate.passed).count();
    let gates_failed = gates.len() - gates_passed;
    let overall_valid = gates_failed == 0;
    Ok(C0dSidecarDiagnosticReport {
        schema_version: "c0d-sidecar-diagnostic-report/0.1".into(),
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
        boundary: "No tuning, Confirmation, CapabilityCertificate, A0 admission, inline execution, neighbor-protection, bare-metal, or universal-cause claim.".into(),
    })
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
        return Err("frozen trio does not contain exactly one of each arm".into());
    }
    Ok(matches[0])
}

fn compare(baseline: &C0dArmReport, treatment: &C0dArmReport) -> C0dMarginalComparison {
    C0dMarginalComparison {
        p99_change_percent: percent_change(
            baseline.evaluation.p99_latency_ns,
            treatment.evaluation.p99_latency_ns,
        ),
        completion_span_change_percent: percent_change(
            baseline.evaluation.completion_span_ns,
            treatment.evaluation.completion_span_ns,
        ),
    }
}

fn regresses(comparison: &C0dMarginalComparison) -> bool {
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
}

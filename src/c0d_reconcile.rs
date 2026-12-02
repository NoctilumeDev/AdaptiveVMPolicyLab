use crate::c0d_model::{
    C0dArm, C0dArmReport, C0dConfig, C0dDatasetManifest, C0dDevelopmentReport, C0dGateResult,
    C0dPairComparison, C0dWorldComparison,
};
use std::fs;
use std::path::Path;

pub fn reconcile_development(
    config: &C0dConfig,
    config_sha256: &str,
    manifest: &C0dDatasetManifest,
    run_root: &Path,
    expected_source_ref: &str,
) -> Result<C0dDevelopmentReport, String> {
    if config.is_mechanism_diagnostic() {
        return Err("mechanism decomposition requires its dedicated reconciler".into());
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
        "C0D-RECONCILE-ARM-COUNT",
        reports.len() == config.worlds.len() * 4,
        "all frozen arm reports must exist",
    );
    let identities_match = reports.iter().all(|report| {
        report.schema_version == "c0d-arm-report/0.1"
            && report.run_class == config.run_class
            && report.source_ref == expected_source_ref
            && report.config_sha256 == config_sha256
            && report.contract_source_sha256 == config.contract_source_sha256
            && report.dataset_sha256 == manifest.dataset_sha256
            && !report.capability_certificate_allowed
    });
    push_gate(
        &mut gates,
        "C0D-RECONCILE-IDENTITIES",
        identities_match,
        "source, config, contract, dataset, and authority identities must match",
    );
    let mut order_matches = true;
    let mut latency_matches = true;
    let mut measurement_valid = true;
    for report in &reports {
        let world = config.world(&report.world_id)?;
        order_matches &= world.world_kind == report.world_kind
            && world.arm_order.get(report.order_index) == Some(&report.arm);
        latency_matches &= percentile(&report.evaluation.latencies_ns, 99)
            == report.evaluation.p99_latency_ns
            && percentile(&report.evaluation.latencies_ns, 50) == report.evaluation.p50_latency_ns
            && report.evaluation.completed_requests == report.evaluation.latencies_ns.len();
        measurement_valid &= report
            .gates
            .iter()
            .filter(|gate| gate.gate_id != "C0D-POLICY-RESOURCE-BOUND")
            .all(|gate| gate.passed);
    }
    push_gate(
        &mut gates,
        "C0D-RECONCILE-FROZEN-ORDER",
        order_matches,
        "World, arm, and order coordinates must match config",
    );
    push_gate(
        &mut gates,
        "C0D-RECONCILE-LATENCIES",
        latency_matches,
        "retained latency vectors must reproduce reported percentiles",
    );
    push_gate(
        &mut gates,
        "C0D-RECONCILE-MEASUREMENT-VALIDITY",
        measurement_valid,
        "all non-policy-resource arm gates must pass",
    );

    let mut worlds = Vec::new();
    for world in &config.worlds {
        let world_reports: Vec<_> = (0..4)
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
        let mut pairs = Vec::new();
        for pair_index in 0..2 {
            let first = world_reports[pair_index * 2];
            let second = world_reports[pair_index * 2 + 1];
            let (native, adaptive) = match (first.arm, second.arm) {
                (C0dArm::Native, C0dArm::Adaptive) => (first, second),
                (C0dArm::Adaptive, C0dArm::Native) => (second, first),
                _ => return Err("frozen pair does not contain one Native and one Adaptive".into()),
            };
            pairs.push(C0dPairComparison {
                pair_index,
                native_order_index: native.order_index,
                adaptive_order_index: adaptive.order_index,
                native_p99_latency_ns: native.evaluation.p99_latency_ns,
                adaptive_p99_latency_ns: adaptive.evaluation.p99_latency_ns,
                p99_change_percent: percent_change(
                    native.evaluation.p99_latency_ns,
                    adaptive.evaluation.p99_latency_ns,
                ),
                native_completion_span_ns: native.evaluation.completion_span_ns,
                adaptive_completion_span_ns: adaptive.evaluation.completion_span_ns,
                completion_span_change_percent: percent_change(
                    native.evaluation.completion_span_ns,
                    adaptive.evaluation.completion_span_ns,
                ),
                adaptive_resource_gate_passed: resource_gate(adaptive),
            });
        }
        let classification = if !measurement_valid {
            "INCONCLUSIVE_INVALID_RUN"
        } else if pairs.iter().all(|pair| {
            pair.adaptive_resource_gate_passed
                && pair.p99_change_percent < -1.0
                && pair.completion_span_change_percent < -1.0
        }) {
            "CONSISTENT_POSITIVE_SIGNAL"
        } else if pairs.iter().all(|pair| {
            !pair.adaptive_resource_gate_passed
                || (pair.p99_change_percent > 1.0 && pair.completion_span_change_percent > 1.0)
        }) {
            "CONSISTENT_NEGATIVE_SIGNAL"
        } else {
            "MIXED_OR_NULL_SIGNAL"
        };
        worlds.push(C0dWorldComparison {
            world_id: world.world_id.clone(),
            arm_order: world.arm_order.clone(),
            pairs,
            classification: classification.into(),
        });
    }
    let gates_passed = gates.iter().filter(|gate| gate.passed).count();
    let gates_failed = gates.len() - gates_passed;
    let overall_valid = gates_failed == 0;
    let interpretation = if overall_valid {
        "DEVELOPMENT_OBSERVATION_ONLY"
    } else {
        "INCONCLUSIVE_INVALID_RUN"
    };
    Ok(C0dDevelopmentReport {
        schema_version: "c0d-development-report/0.1".into(),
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
        interpretation: interpretation.into(),
        boundary: "No CapabilityCertificate, A0 admission, neighbor-protection, bare-metal, or universal-effect claim.".into(),
    })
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

fn resource_gate(report: &C0dArmReport) -> bool {
    report
        .gates
        .iter()
        .any(|gate| gate.gate_id == "C0D-POLICY-RESOURCE-BOUND" && gate.passed)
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

fn percent_change(native: u64, adaptive: u64) -> f64 {
    if native == 0 {
        return 0.0;
    }
    (adaptive as f64 - native as f64) * 100.0 / native as f64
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

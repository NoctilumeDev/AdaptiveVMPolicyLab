use crate::e0::{E0Report, GateResult, run_composition_e0_suite};
use crate::m1::{initial_policy_input, initial_qualification, run_m1_simulation};
use crate::m1_model::{M1Arm, M1Config, M1Projection};
use crate::m1_reference::run_m1_reference;
use crate::model::{ExperimentConfig, QualificationState, sha256_hex};
use crate::simulator::validate_ledger;

type GateCheck = fn(&M1Config, &str) -> Result<(), String>;

pub fn run_m1_e0_suite(config: &M1Config, config_sha256: &str) -> E0Report {
    let checks: [(&str, GateCheck); 7] = [
        ("M1-E0-M0-REGRESSION", m0_regression),
        ("M1-E0-DETERMINISTIC-REPLAY", deterministic_replay),
        ("M1-E0-FUTURE-ISOLATION", future_isolation),
        ("M1-E0-REFERENCE-RECONCILIATION", reference_reconciliation),
        ("M1-E0-REPRESENTATION-WITNESS", representation_witness),
        ("M1-E0-LEDGER-INTEGRITY", ledger_integrity),
        ("M1-E0-REFERENCE-IMPORT-BOUNDARY", reference_import_boundary),
    ];
    let gates: Vec<_> = checks
        .into_iter()
        .map(|(gate_id, check)| match check(config, config_sha256) {
            Ok(()) => GateResult {
                gate_id: gate_id.into(),
                passed: true,
                detail: "PASS".into(),
            },
            Err(detail) => GateResult {
                gate_id: gate_id.into(),
                passed: false,
                detail,
            },
        })
        .collect();
    let gates_passed = gates.iter().filter(|gate| gate.passed).count();
    let gates_failed = gates.len() - gates_passed;
    E0Report {
        schema_version: "m1-e0-qualification-report/0.1".into(),
        run_class: config.run_class.clone(),
        contract_source_sha256: config.contract_source_sha256.clone(),
        config_sha256: config_sha256.into(),
        overall_pass: gates_failed == 0,
        gates_passed,
        gates_failed,
        gates,
    }
}

fn m0_regression(_: &M1Config, _: &str) -> Result<(), String> {
    let bytes = include_bytes!("../config/m0-composition-development.json");
    let config = ExperimentConfig::from_bytes(bytes)?;
    let report = run_composition_e0_suite(&config, &sha256_hex(bytes));
    if !report.overall_pass {
        return Err(format!(
            "M0 Composition E0 regression failed: {:?}",
            report.gates
        ));
    }
    Ok(())
}

fn deterministic_replay(config: &M1Config, digest: &str) -> Result<(), String> {
    for arm in [M1Arm::P0, M1Arm::P1, M1Arm::P2] {
        let first = run_m1_simulation(config, arm, digest)?;
        let second = run_m1_simulation(config, arm, digest)?;
        if first != second {
            return Err(format!("{} replay diverged", arm.label()));
        }
    }
    Ok(())
}

fn future_isolation(config: &M1Config, _: &str) -> Result<(), String> {
    let mut alternate = config.clone();
    let replacement = *alternate
        .world
        .page_universe
        .last()
        .ok_or("empty page universe")?;
    for page in &mut alternate.world.trace[alternate.world.warmup_boundary..] {
        *page = replacement;
    }
    alternate.validate()?;
    for arm in [M1Arm::P1, M1Arm::P2] {
        if initial_policy_input(config, arm)? != initial_policy_input(&alternate, arm)? {
            return Err(format!(
                "{} visible input changed when only the future suffix changed",
                arm.label()
            ));
        }
    }
    Ok(())
}

fn reference_reconciliation(config: &M1Config, digest: &str) -> Result<(), String> {
    for arm in [M1Arm::P0, M1Arm::P1, M1Arm::P2] {
        let production = run_m1_simulation(config, arm, digest)?;
        let actual = M1Projection::from(&production);
        let expected = run_m1_reference(config, arm)?;
        if actual != expected {
            return Err(format!(
                "{} projection mismatch: production={actual:?}, reference={expected:?}",
                arm.label()
            ));
        }
    }
    Ok(())
}

fn representation_witness(config: &M1Config, _: &str) -> Result<(), String> {
    // Qualify the fixed representation property in its own micro-world. A candidate World may
    // legitimately start with both Predictors KNOWN (S1) or with stale evidence (S2).
    let mut witness = config.clone();
    witness.world.world_id = "m1-e0-context-representation-witness".into();
    witness.world.page_universe = vec![0, 1, 2];
    witness.world.capacity = 1;
    witness.world.initial_resident.clear();
    witness.world.initial_lru_oldest_to_newest.clear();
    witness.world.trace = vec![
        0, 1, 0, 2, 0, 1, 0, 2, 0, 1, 0, 2, 0, 1, 0, 2, 0, 1, 0, 2, 0, 1, 0, 2, 0, 1,
    ];
    witness.world.warmup_boundary = 25;
    witness.world.evaluation_end = 26;
    witness.validate()?;
    let first = initial_qualification(&witness, M1Arm::P1)?.ok_or("P1 missing qualification")?;
    let second = initial_qualification(&witness, M1Arm::P2)?.ok_or("P2 missing qualification")?;
    if first.state != QualificationState::Unknown
        || first.global_margin != Some(0.0)
        || second.state != QualificationState::Known
        || second.actionable_first() != Some(1)
    {
        return Err(format!(
            "representation witness failed: P1={first:?}, P2={second:?}"
        ));
    }
    Ok(())
}

fn ledger_integrity(config: &M1Config, digest: &str) -> Result<(), String> {
    for arm in [M1Arm::P0, M1Arm::P1, M1Arm::P2] {
        let result = run_m1_simulation(config, arm, digest)?;
        validate_ledger(&result.ledger, &result.run_id)?;
    }
    Ok(())
}

fn reference_import_boundary(_: &M1Config, _: &str) -> Result<(), String> {
    let source = include_str!("m1_reference.rs");
    for forbidden in [
        "crate::m1::",
        "crate::simulator",
        "crate::qualification",
        "crate::grid",
        "run_m1_simulation",
        "qualify(",
    ] {
        if source.contains(forbidden) {
            return Err(format!(
                "M1 reference source contains forbidden dependency: {forbidden}"
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn m1_e0_suite_passes() {
        let bytes = include_bytes!("../config/m1-predictor-development.json");
        let config = M1Config::from_bytes(bytes).unwrap();
        let report = run_m1_e0_suite(&config, &sha256_hex(bytes));
        assert!(report.overall_pass, "{:#?}", report.gates);
        assert_eq!(report.gates_passed, 7);
    }

    #[test]
    fn m1_e0_suite_qualifies_counterexample_worlds() {
        for bytes in [
            include_bytes!("../config/m1-world-s1-first-order-sufficient.json").as_slice(),
            include_bytes!("../config/m1-world-s2-frozen-phase-shift.json").as_slice(),
        ] {
            let config = M1Config::from_bytes(bytes).unwrap();
            let report = run_m1_e0_suite(&config, &sha256_hex(bytes));
            assert!(report.overall_pass, "{:#?}", report.gates);
            assert_eq!(report.gates_passed, 7);
        }
    }
}

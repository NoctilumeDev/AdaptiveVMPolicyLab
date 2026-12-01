use crate::e0::{E0Report, GateResult, run_composition_e0_suite};
use crate::m3::{
    RowWindowGrid, as_experiment_config, initial_window_input, qualify_window, run_m3_simulation,
};
use crate::m3_model::{M3Arm, M3Config, M3Projection};
use crate::m3_reference::run_m3_window_reference;
use crate::model::{Event, ExperimentConfig, QualificationState, ReferenceProjection, sha256_hex};
use crate::reference::run_reference;
use crate::simulator::{initial_policy_input, validate_ledger};
use std::collections::BTreeSet;

type GateCheck = fn(&M3Config, &str) -> Result<(), String>;

pub fn run_m3_e0_suite(config: &M3Config, config_sha256: &str) -> E0Report {
    let checks: [(&str, GateCheck); 8] = [
        ("M3-E0-M0-REGRESSION", m0_regression),
        ("M3-E0-DETERMINISTIC-REPLAY", deterministic_replay),
        ("M3-E0-FUTURE-ISOLATION", future_isolation),
        ("M3-E0-REFERENCE-RECONCILIATION", reference_reconciliation),
        ("M3-E0-WINDOW-EXPIRY-WITNESS", window_expiry_witness),
        ("M3-E0-DEMAND-FEEDBACK-IDENTITY", demand_feedback_identity),
        ("M3-E0-LEDGER-INTEGRITY", ledger_integrity),
        ("M3-E0-REFERENCE-IMPORT-BOUNDARY", reference_import_boundary),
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
        schema_version: "m3-e0-qualification-report/0.1".into(),
        run_class: config.run_class.clone(),
        contract_source_sha256: config.contract_source_sha256.clone(),
        config_sha256: config_sha256.into(),
        overall_pass: gates_failed == 0,
        gates_passed,
        gates_failed,
        gates,
    }
}

fn m0_regression(_: &M3Config, _: &str) -> Result<(), String> {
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

fn deterministic_replay(config: &M3Config, digest: &str) -> Result<(), String> {
    for arm in [M3Arm::P0, M3Arm::Cumulative, M3Arm::RowWindow4] {
        let first = run_m3_simulation(config, arm, digest)?;
        let second = run_m3_simulation(config, arm, digest)?;
        if first != second {
            return Err(format!("{} replay diverged", arm.label()));
        }
    }
    Ok(())
}

fn future_isolation(config: &M3Config, _: &str) -> Result<(), String> {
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
    if initial_policy_input(&as_experiment_config(config))?
        != initial_policy_input(&as_experiment_config(&alternate))?
    {
        return Err("CUMULATIVE input changed when only the future suffix changed".into());
    }
    if initial_window_input(config)? != initial_window_input(&alternate)? {
        return Err("ROW_WINDOW_4 input changed when only the future suffix changed".into());
    }
    Ok(())
}

fn reference_reconciliation(config: &M3Config, digest: &str) -> Result<(), String> {
    let adapter = as_experiment_config(config);
    for (m3_arm, m0_arm) in [
        (M3Arm::P0, crate::model::PolicyArm::P0),
        (M3Arm::Cumulative, crate::model::PolicyArm::F3),
    ] {
        let production = run_m3_simulation(config, m3_arm, digest)?;
        if ReferenceProjection::from(&production) != run_reference(&adapter, m0_arm)? {
            return Err(format!("{} inherited reference mismatch", m3_arm.label()));
        }
    }
    let window = run_m3_simulation(config, M3Arm::RowWindow4, digest)?;
    let actual = M3Projection::from(&window);
    let expected = run_m3_window_reference(config)?;
    if actual != expected {
        return Err(format!(
            "ROW_WINDOW_4 projection mismatch: production={actual:?}, reference={expected:?}"
        ));
    }
    Ok(())
}

fn window_expiry_witness(config: &M3Config, _: &str) -> Result<(), String> {
    let resident = BTreeSet::from([0]);
    let mut grid = RowWindowGrid::new(config.window_size);
    for _ in 0..4 {
        grid.observe(0, 1);
    }
    let old = qualify_window(config, &grid, 0, &resident)?;
    grid.observe(0, 2);
    let boundary = qualify_window(config, &grid, 0, &resident)?;
    grid.observe(0, 2);
    let unknown = qualify_window(config, &grid, 0, &resident)?;
    grid.observe(0, 2);
    let new = qualify_window(config, &grid, 0, &resident)?;
    if old.state != QualificationState::Known
        || old.actionable_first() != Some(1)
        || boundary.state != QualificationState::Known
        || boundary.actionable_first() != Some(1)
        || unknown.state != QualificationState::Unknown
        || new.state != QualificationState::Known
        || new.actionable_first() != Some(2)
    {
        return Err(format!(
            "window expiry witness failed: old={old:?}, boundary={boundary:?}, unknown={unknown:?}, new={new:?}"
        ));
    }
    Ok(())
}

fn demand_feedback_identity(config: &M3Config, digest: &str) -> Result<(), String> {
    let result = run_m3_simulation(config, M3Arm::RowWindow4, digest)?;
    let observations = result
        .ledger
        .iter()
        .filter(|record| matches!(record.event, Event::ObservationRecorded { .. }))
        .count() as u64;
    let generations = result
        .ledger
        .iter()
        .filter(|record| matches!(record.event, Event::KnowledgeGenerationCreated { .. }))
        .count() as u64;
    if observations != config.maximum_generation
        || generations != config.maximum_generation
        || result.metrics.feedback_updates != config.maximum_generation
        || result.final_generation != config.maximum_generation
        || result.metrics.feedback_skipped_max_generation != 0
    {
        return Err(format!(
            "unexpected demand feedback identity: observations={observations}, generations={generations}, result={result:?}"
        ));
    }
    Ok(())
}

fn ledger_integrity(config: &M3Config, digest: &str) -> Result<(), String> {
    for arm in [M3Arm::P0, M3Arm::Cumulative, M3Arm::RowWindow4] {
        let result = run_m3_simulation(config, arm, digest)?;
        validate_ledger(&result.ledger, &result.run_id)?;
    }
    Ok(())
}

fn reference_import_boundary(_: &M3Config, _: &str) -> Result<(), String> {
    let source = include_str!("m3_reference.rs");
    for forbidden in [
        "crate::m3::",
        "crate::simulator",
        "crate::qualification",
        "crate::grid",
        "run_m3_simulation",
        "qualify(",
    ] {
        if source.contains(forbidden) {
            return Err(format!(
                "M3 reference source contains forbidden dependency: {forbidden}"
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn m3_e0_suite_passes() {
        let bytes = include_bytes!("../config/m3-feedback-retention-development.json");
        let config = M3Config::from_bytes(bytes).unwrap();
        let report = run_m3_e0_suite(&config, &sha256_hex(bytes));
        assert!(report.overall_pass, "{:#?}", report.gates);
        assert_eq!(report.gates_passed, 8);
    }

    #[test]
    fn m3_burst_counterexample_e0_suite_passes() {
        let bytes = include_bytes!("../config/m3-world-b1-burst-reversal.json");
        let config = M3Config::from_bytes(bytes).unwrap();
        let report = run_m3_e0_suite(&config, &sha256_hex(bytes));
        assert!(report.overall_pass, "{:#?}", report.gates);
        assert_eq!(report.gates_passed, 8);
    }
}

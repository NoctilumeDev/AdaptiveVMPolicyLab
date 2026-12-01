use crate::grid::TransitionGrid;
use crate::model::{
    ExperimentConfig, PolicyArm, QualificationConfig, QualificationState, ReferenceProjection,
};
use crate::qualification::qualify;
use crate::reference::{reference_warmup_grid, run_reference};
use crate::simulator::{initial_policy_input, run_simulation, validate_ledger};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct GateResult {
    pub gate_id: String,
    pub passed: bool,
    pub detail: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct E0Report {
    pub schema_version: String,
    pub run_class: String,
    pub contract_source_sha256: String,
    pub config_sha256: String,
    pub overall_pass: bool,
    pub gates_passed: usize,
    pub gates_failed: usize,
    pub gates: Vec<GateResult>,
}

type GateCheck = fn(&ExperimentConfig, &str) -> Result<(), String>;

pub fn run_e0_suite(config: &ExperimentConfig, config_sha256: &str) -> E0Report {
    let checks: [(&str, GateCheck); 9] = [
        ("E0-DETERMINISTIC-REPLAY", deterministic_replay),
        ("E0-FUTURE-ISOLATION", future_isolation),
        ("E0-GRID-RECONCILIATION", grid_reconciliation),
        ("E0-EXECUTION-RECONCILIATION", execution_reconciliation),
        ("E0-QUALIFICATION-EDGES", qualification_edges),
        ("E0-DEMAND-LRU-MICROWORLD", demand_lru_microworld),
        ("E0-PREFETCH-LIFECYCLE", prefetch_lifecycle),
        ("E0-LEDGER-INTEGRITY", ledger_integrity),
        ("E0-REFERENCE-IMPORT-BOUNDARY", reference_import_boundary),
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
        schema_version: "e0-qualification-report/0.1".into(),
        run_class: config.run_class.clone(),
        contract_source_sha256: config.contract_source_sha256.clone(),
        config_sha256: config_sha256.into(),
        overall_pass: gates_failed == 0,
        gates_passed,
        gates_failed,
        gates,
    }
}

pub fn run_feedback_e0_suite(config: &ExperimentConfig, config_sha256: &str) -> E0Report {
    let checks: [(&str, GateCheck); 8] = [
        ("E0F-BASELINE-REGRESSION", baseline_regression),
        ("E0F-DETERMINISTIC-REPLAY", feedback_deterministic_replay),
        ("E0F-FUTURE-ISOLATION", future_isolation),
        ("E0F-REFERENCE-RECONCILIATION", feedback_reconciliation),
        ("E0F-F1-GRID-FROZEN", feedback_off_grid_frozen),
        ("E0F-GENERATION-IDENTITY", feedback_generation_identity),
        ("E0F-MAX-GENERATION", maximum_generation_boundary),
        ("E0F-DEMAND-OBSERVATIONS-ONLY", demand_observations_only),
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
        schema_version: "feedback-e0-qualification-report/0.1".into(),
        run_class: config.run_class.clone(),
        contract_source_sha256: config.contract_source_sha256.clone(),
        config_sha256: config_sha256.into(),
        overall_pass: gates_failed == 0,
        gates_passed,
        gates_failed,
        gates,
    }
}

pub fn run_composition_e0_suite(config: &ExperimentConfig, config_sha256: &str) -> E0Report {
    let checks: [(&str, GateCheck); 6] = [
        (
            "E0C-PRIOR-QUALIFICATION-REGRESSION",
            composition_regressions,
        ),
        ("E0C-DETERMINISTIC-REPLAY", composition_deterministic_replay),
        ("E0C-FUTURE-ISOLATION", future_isolation),
        ("E0C-REFERENCE-RECONCILIATION", composition_reconciliation),
        (
            "E0C-F2-F3-KNOWLEDGE-CONSISTENCY",
            cross_arm_knowledge_consistency,
        ),
        ("E0C-COLD-START-ACTION-MAPPING", cold_start_action_mapping),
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
        schema_version: "composition-e0-qualification-report/0.1".into(),
        run_class: config.run_class.clone(),
        contract_source_sha256: config.contract_source_sha256.clone(),
        config_sha256: config_sha256.into(),
        overall_pass: gates_failed == 0,
        gates_passed,
        gates_failed,
        gates,
    }
}

fn deterministic_replay(config: &ExperimentConfig, digest: &str) -> Result<(), String> {
    for arm in [PolicyArm::P0, PolicyArm::F0, PolicyArm::F1] {
        let first = run_simulation(config, arm, digest)?;
        let second = run_simulation(config, arm, digest)?;
        if first != second {
            return Err(format!("{} replay diverged", arm.label()));
        }
    }
    Ok(())
}

fn future_isolation(config: &ExperimentConfig, _: &str) -> Result<(), String> {
    let left = initial_policy_input(config)?;
    let mut alternate = config.clone();
    for page in &mut alternate.world.trace[alternate.world.warmup_boundary..] {
        *page = alternate.world.page_universe[alternate.world.page_universe.len() - 1];
    }
    alternate.validate()?;
    let right = initial_policy_input(&alternate)?;
    if left != right {
        return Err("visible policy input changed when only the future suffix changed".into());
    }
    Ok(())
}

fn grid_reconciliation(config: &ExperimentConfig, digest: &str) -> Result<(), String> {
    let production = run_simulation(config, PolicyArm::P0, digest)?.warmup_grid;
    let reference = reference_warmup_grid(config);
    if production != reference {
        return Err(format!(
            "grid mismatch: production={production:?}, reference={reference:?}"
        ));
    }
    Ok(())
}

fn execution_reconciliation(config: &ExperimentConfig, digest: &str) -> Result<(), String> {
    for arm in [PolicyArm::P0, PolicyArm::F0, PolicyArm::F1] {
        let production = run_simulation(config, arm, digest)?;
        let actual = ReferenceProjection::from(&production);
        let expected = run_reference(config, arm)?;
        if actual != expected {
            return Err(format!(
                "{} projection mismatch: production={actual:?}, reference={expected:?}",
                arm.label()
            ));
        }
    }
    Ok(())
}

fn qualification_edges(_: &ExperimentConfig, _: &str) -> Result<(), String> {
    let domain = [0, 1, 2];
    let thresholds = QualificationConfig {
        min_row_support: 2,
        min_candidate_support: 1,
        min_empirical_frequency: 0.5,
        min_actionable_margin: 0.0,
    };
    let empty = TransitionGrid::default();

    let no_candidate = qualify(&domain, &empty, 0, &BTreeSet::from([0, 1, 2]), &thresholds)?;
    if no_candidate.state != QualificationState::NoCandidate {
        return Err("full resident set did not produce NO_CANDIDATE".into());
    }

    let no_observation = qualify(&domain, &empty, 0, &BTreeSet::from([0]), &thresholds)?;
    if no_observation.state != QualificationState::Unknown
        || no_observation.actionable_first() != Some(1)
    {
        return Err("zero-observation tie did not remain UNKNOWN with numeric tie-break".into());
    }

    let mut exact_threshold = TransitionGrid::default();
    exact_threshold.observe(0, 1);
    exact_threshold.observe(0, 2);
    let known = qualify(
        &domain,
        &exact_threshold,
        0,
        &BTreeSet::from([0]),
        &thresholds,
    )?;
    if known.state != QualificationState::Known || known.actionable_first() != Some(1) {
        return Err("inclusive threshold or numeric tie-break failed".into());
    }

    let local = qualify(
        &domain,
        &exact_threshold,
        0,
        &BTreeSet::from([0, 1]),
        &thresholds,
    )?;
    if local.global_margin != Some(0.0)
        || local.actionable_margin != Some(0.5)
        || local.actionable_first() != Some(2)
    {
        return Err("global ambiguity/actionable candidate separation failed".into());
    }

    let invalid = qualify(&domain, &empty, 0, &BTreeSet::from([1]), &thresholds);
    if !matches!(invalid, Err(message) if message.contains("INVALID_RUNTIME_CHECKPOINT")) {
        return Err("nonresident current page was not rejected".into());
    }
    Ok(())
}

fn demand_lru_microworld(config: &ExperimentConfig, digest: &str) -> Result<(), String> {
    let mut micro = config.clone();
    micro.world.world_id = "e0-demand-lru".into();
    micro.world.page_universe = vec![0, 1];
    micro.world.capacity = 1;
    micro.world.initial_resident.clear();
    micro.world.initial_lru_oldest_to_newest.clear();
    micro.world.trace = vec![0, 1, 0];
    micro.world.warmup_boundary = 2;
    micro.world.evaluation_end = 3;
    micro.validate()?;
    let result = run_simulation(&micro, PolicyArm::P0, digest)?;
    if result.metrics.demand_faults != 1
        || result.metrics.demand_page_loads != 1
        || result.metrics.page_evictions != 1
        || result.final_resident_lru_oldest_to_newest != [0]
    {
        return Err(format!(
            "unexpected demand/LRU micro-world result: {result:?}"
        ));
    }
    Ok(())
}

fn prefetch_lifecycle(config: &ExperimentConfig, digest: &str) -> Result<(), String> {
    let result = run_simulation(config, PolicyArm::F0, digest)?;
    let closed = result.metrics.useful_prefetches
        + result.metrics.evicted_unused_prefetches
        + result.metrics.resident_unused_prefetches_at_end;
    if result.metrics.prefetch_requests == 0 || closed != result.metrics.prefetch_requests {
        return Err(format!(
            "prefetch lifecycle mismatch: requested={}, closed={closed}",
            result.metrics.prefetch_requests
        ));
    }
    Ok(())
}

fn ledger_integrity(config: &ExperimentConfig, digest: &str) -> Result<(), String> {
    for arm in [PolicyArm::P0, PolicyArm::F0, PolicyArm::F1] {
        let result = run_simulation(config, arm, digest)?;
        validate_ledger(&result.ledger, &result.run_id)?;
    }
    Ok(())
}

fn reference_import_boundary(_: &ExperimentConfig, _: &str) -> Result<(), String> {
    let source = include_str!("reference.rs");
    for forbidden in [
        "crate::simulator",
        "crate::qualification",
        "crate::grid",
        "TransitionGrid",
        "run_simulation",
        "qualify(",
    ] {
        if source.contains(forbidden) {
            return Err(format!(
                "reference source contains forbidden dependency: {forbidden}"
            ));
        }
    }
    Ok(())
}

fn baseline_regression(_: &ExperimentConfig, _: &str) -> Result<(), String> {
    let bytes = include_bytes!("../config/m0-development.json");
    let baseline = ExperimentConfig::from_bytes(bytes)?;
    let report = run_e0_suite(&baseline, &crate::model::sha256_hex(bytes));
    if !report.overall_pass {
        return Err(format!("baseline E0 regression failed: {:?}", report.gates));
    }
    Ok(())
}

fn feedback_deterministic_replay(config: &ExperimentConfig, digest: &str) -> Result<(), String> {
    for arm in [PolicyArm::F1, PolicyArm::F3] {
        let first = run_simulation(config, arm, digest)?;
        let second = run_simulation(config, arm, digest)?;
        if first != second {
            return Err(format!("{} feedback replay diverged", arm.label()));
        }
    }
    Ok(())
}

fn feedback_reconciliation(config: &ExperimentConfig, digest: &str) -> Result<(), String> {
    for arm in [PolicyArm::P0, PolicyArm::F1, PolicyArm::F3] {
        let production = run_simulation(config, arm, digest)?;
        let actual = ReferenceProjection::from(&production);
        let expected = run_reference(config, arm)?;
        if actual != expected {
            return Err(format!(
                "{} feedback projection mismatch: production={actual:?}, reference={expected:?}",
                arm.label()
            ));
        }
    }
    Ok(())
}

fn feedback_off_grid_frozen(config: &ExperimentConfig, digest: &str) -> Result<(), String> {
    let result = run_simulation(config, PolicyArm::F1, digest)?;
    if result.final_generation != 0
        || result.metrics.feedback_updates != 0
        || result.final_grid != result.warmup_grid
    {
        return Err("F1 changed frozen K0 during evaluation".into());
    }
    Ok(())
}

fn feedback_generation_identity(config: &ExperimentConfig, digest: &str) -> Result<(), String> {
    let result = run_simulation(config, PolicyArm::F3, digest)?;
    if result.final_generation != config.feedback.maximum_generation
        || result.metrics.feedback_updates != config.feedback.maximum_generation
        || result.metrics.feedback_skipped_max_generation != 0
    {
        return Err(format!(
            "unexpected generation counters: generation={}, updates={}, skipped={}",
            result.final_generation,
            result.metrics.feedback_updates,
            result.metrics.feedback_skipped_max_generation
        ));
    }
    let generations: Vec<_> = result
        .ledger
        .iter()
        .filter_map(|record| match record.event {
            crate::model::Event::KnowledgeGenerationCreated {
                generation,
                training_prefix_end,
                ref grid_content_sha256,
                ..
            } => Some((generation, training_prefix_end, grid_content_sha256.clone())),
            _ => None,
        })
        .collect();
    let expected: Vec<_> = (1..=config.feedback.maximum_generation)
        .zip(config.world.warmup_boundary..config.world.evaluation_end)
        .zip(generations.iter().map(|(_, _, digest)| digest.clone()))
        .map(|((generation, prefix), digest)| (generation, prefix, digest))
        .collect();
    if generations.iter().any(|(_, _, digest)| {
        digest.len() != 64 || !digest.bytes().all(|byte| byte.is_ascii_hexdigit())
    }) {
        return Err("generation contains an invalid Grid content digest".into());
    }
    if generations != expected {
        return Err(format!(
            "generation lineage mismatch: actual={generations:?}, expected={expected:?}"
        ));
    }
    Ok(())
}

fn maximum_generation_boundary(config: &ExperimentConfig, digest: &str) -> Result<(), String> {
    let mut limited = config.clone();
    limited.feedback.maximum_generation = 2;
    let result = run_simulation(&limited, PolicyArm::F3, digest)?;
    let opportunities = limited.world.evaluation_end - limited.world.warmup_boundary;
    if result.final_generation != 2
        || result.metrics.feedback_updates != 2
        || result.metrics.feedback_skipped_max_generation != (opportunities as u64 - 2)
    {
        return Err(format!("maximum generation boundary failed: {result:?}"));
    }
    Ok(())
}

fn demand_observations_only(config: &ExperimentConfig, digest: &str) -> Result<(), String> {
    let result = run_simulation(config, PolicyArm::F3, digest)?;
    let warmup_support: u64 = result.warmup_grid.row_supports.values().sum();
    let final_support: u64 = result.final_grid.row_supports.values().sum();
    let evaluation_transitions =
        (config.world.evaluation_end - config.world.warmup_boundary) as u64;
    if final_support - warmup_support != evaluation_transitions {
        return Err(format!(
            "knowledge absorbed non-demand facts: warmup={warmup_support}, final={final_support}, expected_delta={evaluation_transitions}"
        ));
    }
    Ok(())
}

fn composition_regressions(_: &ExperimentConfig, _: &str) -> Result<(), String> {
    let baseline_bytes = include_bytes!("../config/m0-development.json");
    let baseline = ExperimentConfig::from_bytes(baseline_bytes)?;
    let baseline_report = run_e0_suite(&baseline, &crate::model::sha256_hex(baseline_bytes));
    if !baseline_report.overall_pass {
        return Err("original E0 regression failed".into());
    }
    let feedback_bytes = include_bytes!("../config/m0-feedback-development.json");
    let feedback = ExperimentConfig::from_bytes(feedback_bytes)?;
    let feedback_report =
        run_feedback_e0_suite(&feedback, &crate::model::sha256_hex(feedback_bytes));
    if !feedback_report.overall_pass {
        return Err("Feedback E0 regression failed".into());
    }
    Ok(())
}

fn composition_deterministic_replay(config: &ExperimentConfig, digest: &str) -> Result<(), String> {
    for arm in [
        PolicyArm::P0,
        PolicyArm::F0,
        PolicyArm::F1,
        PolicyArm::F2,
        PolicyArm::F3,
    ] {
        let first = run_simulation(config, arm, digest)?;
        let second = run_simulation(config, arm, digest)?;
        if first != second {
            return Err(format!("{} composition replay diverged", arm.label()));
        }
    }
    Ok(())
}

fn composition_reconciliation(config: &ExperimentConfig, digest: &str) -> Result<(), String> {
    for arm in [
        PolicyArm::P0,
        PolicyArm::F0,
        PolicyArm::F1,
        PolicyArm::F2,
        PolicyArm::F3,
    ] {
        let production = run_simulation(config, arm, digest)?;
        let actual = ReferenceProjection::from(&production);
        let expected = run_reference(config, arm)?;
        if actual != expected {
            return Err(format!(
                "{} composition projection mismatch: production={actual:?}, reference={expected:?}",
                arm.label()
            ));
        }
    }
    Ok(())
}

fn cross_arm_knowledge_consistency(config: &ExperimentConfig, digest: &str) -> Result<(), String> {
    let forced = run_simulation(config, PolicyArm::F2, digest)?;
    let abstaining = run_simulation(config, PolicyArm::F3, digest)?;
    if forced.final_generation != abstaining.final_generation
        || forced.final_grid != abstaining.final_grid
    {
        return Err("F2 and F3 final knowledge diverged".into());
    }
    let lineage = |result: &crate::model::SimulationResult| {
        result
            .ledger
            .iter()
            .filter_map(|record| match &record.event {
                crate::model::Event::KnowledgeGenerationCreated {
                    step,
                    generation,
                    training_prefix_end,
                    grid_content_sha256,
                } => Some((
                    *step,
                    *generation,
                    *training_prefix_end,
                    grid_content_sha256.clone(),
                )),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    if lineage(&forced) != lineage(&abstaining) {
        return Err("F2 and F3 per-generation knowledge lineage diverged".into());
    }
    Ok(())
}

fn cold_start_action_mapping(config: &ExperimentConfig, digest: &str) -> Result<(), String> {
    // This gate qualifies UNKNOWN-to-action mapping, not a property of the
    // candidate development World.  Keep it as an explicit micro-world so a
    // valid World whose first decision is KNOWN (for example, a phase shift)
    // does not fail an unrelated Harness gate.
    let mut micro = config.clone();
    micro.world.world_id = "e0-cold-start-action-mapping".into();
    micro.world.page_universe = vec![0, 1, 2];
    micro.world.capacity = 1;
    micro.world.initial_resident.clear();
    micro.world.initial_lru_oldest_to_newest.clear();
    micro.world.trace = vec![0, 1, 0];
    micro.world.warmup_boundary = 2;
    micro.world.evaluation_end = 3;
    micro.feedback.maximum_generation = 1;
    micro.validate()?;

    let forced = run_simulation(&micro, PolicyArm::F2, digest)?;
    let abstaining = run_simulation(&micro, PolicyArm::F3, digest)?;
    let first_action = |result: &crate::model::SimulationResult| {
        result.ledger.iter().find_map(|record| match &record.event {
            crate::model::Event::DecisionSealed {
                qualification_state,
                action,
                ..
            } => Some((*qualification_state, action.clone())),
            _ => None,
        })
    };
    let (forced_state, forced_action) =
        first_action(&forced).ok_or("F2 did not seal a first action")?;
    let (abstaining_state, abstaining_action) =
        first_action(&abstaining).ok_or("F3 did not seal a first action")?;
    if forced_state != Some(QualificationState::Unknown)
        || abstaining_state != Some(QualificationState::Unknown)
        || !matches!(forced_action, crate::model::PolicyAction::Prefetch { .. })
        || !matches!(
            abstaining_action,
            crate::model::PolicyAction::NoOp {
                reason: crate::model::ActionReason::Abstain
            }
        )
    {
        return Err("F2/F3 cold-start UNKNOWN mapping is incorrect".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frozen_e0_suite_passes() {
        let bytes = include_bytes!("../config/m0-development.json");
        let config = ExperimentConfig::from_bytes(bytes).unwrap();
        let report = run_e0_suite(&config, &crate::model::sha256_hex(bytes));
        assert!(report.overall_pass, "{:#?}", report.gates);
        assert_eq!(report.gates_passed, 9);
    }

    #[test]
    fn feedback_e0_suite_passes() {
        let bytes = include_bytes!("../config/m0-feedback-development.json");
        let config = ExperimentConfig::from_bytes(bytes).unwrap();
        let report = run_feedback_e0_suite(&config, &crate::model::sha256_hex(bytes));
        assert!(report.overall_pass, "{:#?}", report.gates);
        assert_eq!(report.gates_passed, 8);
    }

    #[test]
    fn composition_e0_suite_passes() {
        let bytes = include_bytes!("../config/m0-composition-development.json");
        let config = ExperimentConfig::from_bytes(bytes).unwrap();
        let report = run_composition_e0_suite(&config, &crate::model::sha256_hex(bytes));
        assert!(report.overall_pass, "{:#?}", report.gates);
        assert_eq!(report.gates_passed, 6);
    }

    #[test]
    fn composition_e0_suite_qualifies_each_development_world() {
        for bytes in [
            include_bytes!("../config/m0-world-t1b-repeated-loop.json").as_slice(),
            include_bytes!("../config/m0-world-t3-ambiguity.json").as_slice(),
            include_bytes!("../config/m0-world-t4-cold-goto.json").as_slice(),
            include_bytes!("../config/m0-world-t5-phase-shift.json").as_slice(),
        ] {
            let config = ExperimentConfig::from_bytes(bytes).unwrap();
            let report = run_composition_e0_suite(&config, &crate::model::sha256_hex(bytes));
            assert!(report.overall_pass, "{:#?}", report.gates);
            assert_eq!(report.gates_passed, 6);
        }
    }
}

use crate::c0::{build_dataset, build_manifest, run_query, validate_every_page};
use crate::c0_model::{
    C0FoundationConfig, C0ObservationOutcome, C0ObserverMessage, C0ObserverTracker,
    C0QueryIdentity, C0Request, C0Transition,
};
use crate::c0_reference::run_reference_query;
use crate::e0::{E0Report, GateResult, run_composition_e0_suite};
use crate::m1_e0::run_m1_e0_suite;
use crate::m1_model::M1Config;
use crate::m3_e0::run_m3_e0_suite;
use crate::m3_model::M3Config;
use crate::model::{ExperimentConfig, sha256_hex};
use serde_json::Value;

type GateCheck = fn(&C0FoundationConfig, &str) -> Result<(), String>;

pub fn run_c0_foundation_e0_suite(config: &C0FoundationConfig, config_sha256: &str) -> E0Report {
    let checks: [(&str, GateCheck); 8] = [
        ("C0-E0-CONTRACT-IDENTITY", contract_identity),
        ("C0-E0-DETERMINISTIC-DATASET", deterministic_dataset),
        ("C0-E0-PAGE-INTEGRITY", page_integrity),
        ("C0-E0-ORACLE-RECONCILIATION", oracle_reconciliation),
        ("C0-E0-FUTURE-ISOLATION", future_isolation),
        ("C0-E0-PER-QUERY-TRANSITIONS", per_query_transitions),
        ("C0-E0-SCHEDULE-ACCOUNTING", schedule_accounting),
        ("C0-E0-REFERENCE-AND-REGRESSION", reference_and_regression),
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
        schema_version: "c0-foundation-e0-report/0.1".into(),
        run_class: config.run_class.clone(),
        contract_source_sha256: config.contract_source_sha256.clone(),
        config_sha256: config_sha256.into(),
        overall_pass: gates_failed == 0,
        gates_passed,
        gates_failed,
        gates,
    }
}

fn contract_identity(config: &C0FoundationConfig, _: &str) -> Result<(), String> {
    let contract = include_bytes!("../docs/archive/c0-foundation-development-contract.md");
    let actual = sha256_hex(contract);
    if actual != config.contract_source_sha256 {
        return Err(format!(
            "C0 contract digest mismatch: config={}, actual={actual}",
            config.contract_source_sha256
        ));
    }
    Ok(())
}

fn deterministic_dataset(config: &C0FoundationConfig, _: &str) -> Result<(), String> {
    let first = build_dataset(config)?;
    let second = build_dataset(config)?;
    if first != second {
        return Err("C0 dataset generation is not deterministic".into());
    }
    let first_manifest = build_manifest(config, &first)?;
    let second_manifest = build_manifest(config, &second)?;
    if first_manifest != second_manifest
        || first_manifest.page_count != config.dataset.page_count
        || first_manifest.byte_length != config.dataset.page_count * config.dataset.page_size
    {
        return Err("C0 dataset manifest replay diverged".into());
    }
    Ok(())
}

fn page_integrity(config: &C0FoundationConfig, _: &str) -> Result<(), String> {
    let dataset = build_dataset(config)?;
    validate_every_page(config, &dataset)?;
    let mut corrupted = dataset.clone();
    let target = config.dataset.page_size + 100;
    corrupted.bytes[target] ^= 1;
    if validate_every_page(config, &corrupted).is_ok() {
        return Err("C0 page corruption was not rejected".into());
    }
    Ok(())
}

fn oracle_reconciliation(config: &C0FoundationConfig, _: &str) -> Result<(), String> {
    let dataset = build_dataset(config)?;
    for world in &config.worlds {
        for request in &world.requests {
            let production = run_query(config, &dataset, request)?;
            let reference = run_reference_query(config, request)?;
            if production != reference {
                return Err(format!(
                    "C0 query reconciliation failed for {} request {}: production={production:?}, reference={reference:?}",
                    world.world_id, request.request_id
                ));
            }
        }
    }
    for path in 0u64..64 {
        let request = C0Request {
            request_id: 10_000 + path,
            planned_offset_us: path,
            query_key_hex: format!("{:016x}", path << 58),
        };
        let production = run_query(config, &dataset, &request)?;
        let reference = run_reference_query(config, &request)?;
        if production != reference {
            return Err(format!(
                "C0 exhaustive selector-path reconciliation failed for path {path}: production={production:?}, reference={reference:?}"
            ));
        }
    }
    Ok(())
}

fn future_isolation(config: &C0FoundationConfig, _: &str) -> Result<(), String> {
    let dataset = build_dataset(config)?;
    let world = config.worlds.first().ok_or("C0 fixture has no World")?;
    let first = run_query(config, &dataset, &world.requests[0])?;
    let second = run_query(config, &dataset, &world.requests[1])?;
    if first.page_chain[..2] != second.page_chain[..2]
        || first.page_chain[2..] == second.page_chain[2..]
    {
        return Err("C0 future-isolation witness lacks equal prefix and different suffix".into());
    }
    let prefix = |chain: &[u32]| {
        chain
            .iter()
            .enumerate()
            .map(|(ordinal, page)| C0ObserverMessage::PageAccessObserved {
                run_id: "future-isolation-run".into(),
                world_id: world.world_id.clone(),
                query_id: 1,
                ordinal_in_query: ordinal as u32,
                current_page: *page,
                observed_at_mono_ns: ordinal as u64 * 100,
            })
            .collect::<Vec<_>>()
    };
    let first_prefix = prefix(&first.page_chain[..2]);
    let second_prefix = prefix(&second.page_chain[..2]);
    if serde_json::to_vec(&first_prefix).map_err(|error| error.to_string())?
        != serde_json::to_vec(&second_prefix).map_err(|error| error.to_string())?
    {
        return Err("C0 visible observation prefix changed with only the suffix".into());
    }
    let visible = serde_json::to_value(&first_prefix).map_err(|error| error.to_string())?;
    let visible_text = visible.to_string();
    for forbidden in ["query_key", "next_page", "page_chain", "hit", "fault"] {
        if visible_text.contains(forbidden) {
            return Err(format!(
                "C0 observation leaked forbidden field text: {forbidden}"
            ));
        }
    }
    let mut unknown_field = serde_json::to_value(&first_prefix[0])
        .map_err(|error| format!("cannot encode C0 observation: {error}"))?;
    let Value::Object(ref mut object) = unknown_field else {
        return Err("C0 observation did not encode as an object".into());
    };
    object.insert("next_page".into(), Value::from(99));
    if serde_json::from_value::<C0ObserverMessage>(unknown_field).is_ok() {
        return Err("C0 observation accepted an undeclared future field".into());
    }
    Ok(())
}

fn per_query_transitions(_: &C0FoundationConfig, _: &str) -> Result<(), String> {
    let observed_in = |run_id: &str, world_id: &str, query_id, ordinal, page| {
        C0ObserverMessage::PageAccessObserved {
            run_id: run_id.into(),
            world_id: world_id.into(),
            query_id,
            ordinal_in_query: ordinal,
            current_page: page,
            observed_at_mono_ns: u64::from(ordinal) * 100,
        }
    };
    let observed = |query_id, ordinal, page| {
        observed_in(
            "interleaving-run",
            "interleaving-world",
            query_id,
            ordinal,
            page,
        )
    };
    let identity = |query_id| C0QueryIdentity {
        run_id: "interleaving-run".into(),
        world_id: "interleaving-world".into(),
        query_id,
    };
    let mut tracker = C0ObserverTracker::default();
    if tracker.accept(&observed(1, 0, 10)) != C0ObservationOutcome::Started
        || tracker.accept(&observed(2, 0, 20)) != C0ObservationOutcome::Started
        || tracker.accept(&observed(1, 1, 11))
            != C0ObservationOutcome::Transition(C0Transition {
                identity: identity(1),
                from: 10,
                to: 11,
            })
        || tracker.accept(&observed(2, 1, 21))
            != C0ObservationOutcome::Transition(C0Transition {
                identity: identity(2),
                from: 20,
                to: 21,
            })
    {
        return Err("C0 interleaved queries formed an incorrect transition".into());
    }
    if tracker.accept(&observed(1, 3, 13)) != C0ObservationOutcome::GapReset
        || tracker.accept(&observed(1, 4, 14))
            != C0ObservationOutcome::Transition(C0Transition {
                identity: identity(1),
                from: 13,
                to: 14,
            })
        || tracker.accept(&observed(1, 4, 99)) != C0ObservationOutcome::StaleReset
        || tracker.accept(&observed(1, 5, 15)) != C0ObservationOutcome::Started
    {
        return Err("C0 ordinal gap/stale-event rule did not break predecessor continuity".into());
    }
    let completed = C0ObserverMessage::QueryCompleted {
        run_id: "interleaving-run".into(),
        world_id: "interleaving-world".into(),
        query_id: 1,
        final_ordinal_in_query: 5,
        completed_at_mono_ns: 1_000,
    };
    if tracker.accept(&completed) != C0ObservationOutcome::QueryCompleted
        || tracker.accept(&observed(1, 6, 16)) != C0ObservationOutcome::Started
    {
        return Err("C0 query completion did not remove predecessor state".into());
    }
    if tracker.accept(&observed_in("run-a", "world-a", 7, 0, 70)) != C0ObservationOutcome::Started
        || tracker.accept(&observed_in("run-a", "world-b", 7, 0, 80))
            != C0ObservationOutcome::Started
        || tracker.accept(&observed_in("run-b", "world-a", 7, 0, 90))
            != C0ObservationOutcome::Started
        || tracker.accept(&observed_in("run-a", "world-a", 7, 1, 71))
            != C0ObservationOutcome::Transition(C0Transition {
                identity: C0QueryIdentity {
                    run_id: "run-a".into(),
                    world_id: "world-a".into(),
                    query_id: 7,
                },
                from: 70,
                to: 71,
            })
    {
        return Err("C0 observer joined equal numeric query IDs across run/World identity".into());
    }
    Ok(())
}

fn schedule_accounting(config: &C0FoundationConfig, _: &str) -> Result<(), String> {
    let first = serde_json::to_vec(&config.worlds).map_err(|error| error.to_string())?;
    let second = serde_json::to_vec(&config.worlds).map_err(|error| error.to_string())?;
    if first != second {
        return Err("C0 request schedule serialization is not deterministic".into());
    }
    for world in &config.worlds {
        let scheduled = world.requests.len();
        let accounted = world
            .requests
            .iter()
            .filter(|request| request.request_id > 0)
            .count();
        if scheduled != 16 || accounted != scheduled {
            return Err(format!(
                "C0 request schedule is not fully accounted for in {}",
                world.world_id
            ));
        }
    }
    Ok(())
}

fn reference_and_regression(_: &C0FoundationConfig, _: &str) -> Result<(), String> {
    let reference_source = include_str!("c0_reference.rs");
    for forbidden in [
        "crate::c0::",
        "build_dataset",
        "run_query(",
        "parse_page",
        "build_page",
    ] {
        if reference_source.contains(forbidden) {
            return Err(format!(
                "C0 reference source contains forbidden dependency: {forbidden}"
            ));
        }
    }

    let m0_bytes = include_bytes!("../config/m0-composition-development.json");
    let m0 = ExperimentConfig::from_bytes(m0_bytes)?;
    if !run_composition_e0_suite(&m0, &sha256_hex(m0_bytes)).overall_pass {
        return Err("retained M0 Composition regression failed".into());
    }

    let m1_bytes = include_bytes!("../config/m1-predictor-development.json");
    let m1 = M1Config::from_bytes(m1_bytes)?;
    if !run_m1_e0_suite(&m1, &sha256_hex(m1_bytes)).overall_pass {
        return Err("retained M1 regression failed".into());
    }

    for m3_bytes in [
        include_bytes!("../config/m3-feedback-retention-development.json").as_slice(),
        include_bytes!("../config/m3-world-b1-burst-reversal.json").as_slice(),
    ] {
        let m3 = M3Config::from_bytes(m3_bytes)?;
        if !run_m3_e0_suite(&m3, &sha256_hex(m3_bytes)).overall_pass {
            return Err("retained M3 regression failed".into());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn c0_foundation_e0_passes() {
        let bytes = include_bytes!("../config/c0-foundation-development.json");
        let config = C0FoundationConfig::from_bytes(bytes).unwrap();
        let report = run_c0_foundation_e0_suite(&config, &sha256_hex(bytes));
        assert!(report.overall_pass, "{:#?}", report.gates);
        assert_eq!(report.gates_passed, 8);
    }
}

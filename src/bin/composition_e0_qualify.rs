use adaptive_vm_policy_lab::e0::run_composition_e0_suite;
use adaptive_vm_policy_lab::model::{ExperimentConfig, PolicyArm, sha256_hex};
use serde_json::json;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    if let Err(error) = run() {
        eprintln!("Composition E0 qualification runner failed: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let args: Vec<_> = env::args().collect();
    if args.len() != 4 {
        return Err(
            "usage: composition_e0_qualify <config.json> <new-output-dir> <captured-at-rfc3339>"
                .into(),
        );
    }
    let config_path = PathBuf::from(&args[1]);
    let output_dir = PathBuf::from(&args[2]);
    let captured_at = &args[3];
    if !is_narrow_rfc3339(captured_at) {
        return Err(
            "captured-at must use YYYY-MM-DDTHH:MM:SSZ or YYYY-MM-DDTHH:MM:SS+HH:MM".into(),
        );
    }
    create_new_output_dir(&output_dir)?;
    let config_bytes = fs::read(&config_path)
        .map_err(|error| format!("cannot read {}: {error}", config_path.display()))?;
    let config = ExperimentConfig::from_bytes(&config_bytes)?;
    for required in [
        PolicyArm::P0,
        PolicyArm::F0,
        PolicyArm::F1,
        PolicyArm::F2,
        PolicyArm::F3,
    ] {
        if !config.arms.contains(&required) {
            return Err(format!(
                "composition E0 config is missing arm {}",
                required.label()
            ));
        }
    }
    let config_sha256 = sha256_hex(&config_bytes);
    let report = run_composition_e0_suite(&config, &config_sha256);
    write_json(&output_dir.join("composition-e0-result.json"), &report)?;
    let evidence = json!({
        "schema_version": "0.1",
        "evidence_type": "automated.test-summary",
        "source": "AdaptiveVMPolicyLab Composition E0 qualification runner",
        "captured_at": captured_at,
        "facts": {
            "suite_passed": report.overall_pass,
            "failures": report.gates_failed,
            "tests": report.gates.len(),
            "gates_passed": report.gates_passed,
            "prior_qualification_regression": gate_passed(&report, "E0C-PRIOR-QUALIFICATION-REGRESSION"),
            "future_isolation": gate_passed(&report, "E0C-FUTURE-ISOLATION"),
            "independent_reconciliation": gate_passed(&report, "E0C-REFERENCE-RECONCILIATION"),
            "cross_arm_knowledge_consistency": gate_passed(&report, "E0C-F2-F3-KNOWLEDGE-CONSISTENCY"),
            "cold_start_action_mapping": gate_passed(&report, "E0C-COLD-START-ACTION-MAPPING")
        },
        "observed_variables": {
            "run_class": config.run_class,
            "config_sha256": config_sha256
        },
        "metadata": {
            "contract_source_sha256": config.contract_source_sha256,
            "effect_interpretation": "FORBIDDEN_UNTIL_COMPOSITION_E0_CLOSES"
        }
    });
    write_json(&output_dir.join("veritrail-evidence.json"), &evidence)?;
    if !report.overall_pass {
        return Err(format!(
            "{} composition E0 gate(s) failed; artifacts retained at {}",
            report.gates_failed,
            output_dir.display()
        ));
    }
    println!(
        "Composition E0 candidate passed {} gates; artifacts: {}",
        report.gates_passed,
        output_dir.display()
    );
    Ok(())
}

fn gate_passed(report: &adaptive_vm_policy_lab::e0::E0Report, id: &str) -> bool {
    report
        .gates
        .iter()
        .any(|gate| gate.gate_id == id && gate.passed)
}

fn is_narrow_rfc3339(value: &str) -> bool {
    let bytes = value.as_bytes();
    let shape = bytes.len() == 20 && bytes.get(19) == Some(&b'Z')
        || bytes.len() == 25
            && matches!(bytes.get(19), Some(b'+') | Some(b'-'))
            && bytes.get(22) == Some(&b':');
    shape
        && bytes.get(4) == Some(&b'-')
        && bytes.get(7) == Some(&b'-')
        && bytes.get(10) == Some(&b'T')
        && bytes.get(13) == Some(&b':')
        && bytes.get(16) == Some(&b':')
        && bytes.iter().enumerate().all(|(index, byte)| {
            matches!(index, 4 | 7 | 10 | 13 | 16 | 19 | 22) || byte.is_ascii_digit()
        })
}

fn create_new_output_dir(path: &Path) -> Result<(), String> {
    let parent = path.parent().ok_or("output directory must have a parent")?;
    fs::create_dir_all(parent)
        .map_err(|error| format!("cannot create output parent {}: {error}", parent.display()))?;
    fs::create_dir(path).map_err(|error| {
        format!(
            "refusing to overwrite retained output directory {}: {error}",
            path.display()
        )
    })
}

fn write_json(path: &Path, value: &impl serde::Serialize) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(value)
        .map_err(|error| format!("cannot encode {}: {error}", path.display()))?;
    fs::write(path, bytes).map_err(|error| format!("cannot write {}: {error}", path.display()))
}

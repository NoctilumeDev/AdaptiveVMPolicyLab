use adaptive_vm_policy_lab::e0::run_e0_suite;
use adaptive_vm_policy_lab::model::{ExperimentConfig, sha256_hex};
use serde_json::json;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    if let Err(error) = run() {
        eprintln!("E0 qualification runner failed: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let args: Vec<_> = env::args().collect();
    if args.len() != 4 {
        return Err(
            "usage: e0_qualify <config.json> <new-output-dir> <captured-at-rfc3339>".into(),
        );
    }
    let config_path = PathBuf::from(&args[1]);
    let output_dir = PathBuf::from(&args[2]);
    let captured_at = &args[3];
    if !captured_at.contains('T') {
        return Err("captured-at must be an explicit RFC3339-like timestamp".into());
    }
    create_new_output_dir(&output_dir)?;

    let config_bytes = fs::read(&config_path)
        .map_err(|error| format!("cannot read {}: {error}", config_path.display()))?;
    let config = ExperimentConfig::from_bytes(&config_bytes)?;
    let config_sha256 = sha256_hex(&config_bytes);
    let report = run_e0_suite(&config, &config_sha256);
    write_json(&output_dir.join("e0-result.json"), &report)?;

    let evidence = json!({
        "schema_version": "0.1",
        "evidence_type": "automated.test-summary",
        "source": "AdaptiveVMPolicyLab E0 qualification runner",
        "captured_at": captured_at,
        "facts": {
            "suite_passed": report.overall_pass,
            "failures": report.gates_failed,
            "tests": report.gates.len(),
            "gates_passed": report.gates_passed,
            "deterministic_replay": gate_passed(&report, "E0-DETERMINISTIC-REPLAY"),
            "future_isolation": gate_passed(&report, "E0-FUTURE-ISOLATION"),
            "independent_reconciliation": gate_passed(&report, "E0-EXECUTION-RECONCILIATION")
                && gate_passed(&report, "E0-GRID-RECONCILIATION")
        },
        "observed_variables": {
            "run_class": config.run_class,
            "config_sha256": config_sha256
        },
        "metadata": {
            "contract_source_sha256": config.contract_source_sha256,
            "effect_interpretation": "FORBIDDEN_UNTIL_E0_CLOSES"
        }
    });
    write_json(&output_dir.join("veritrail-evidence.json"), &evidence)?;
    if !report.overall_pass {
        return Err(format!(
            "{} E0 gate(s) failed; artifacts retained at {}",
            report.gates_failed,
            output_dir.display()
        ));
    }
    println!(
        "E0 candidate passed {} gates; artifacts: {}",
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

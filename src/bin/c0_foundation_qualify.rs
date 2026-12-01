use adaptive_vm_policy_lab::c0::{build_dataset, build_manifest};
use adaptive_vm_policy_lab::c0_e0::run_c0_foundation_e0_suite;
use adaptive_vm_policy_lab::c0_model::C0FoundationConfig;
use adaptive_vm_policy_lab::e0::E0Report;
use adaptive_vm_policy_lab::model::sha256_hex;
use serde_json::json;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    if let Err(error) = run() {
        eprintln!("C0 foundation qualification runner failed: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let args: Vec<_> = env::args().collect();
    if args.len() != 4 {
        return Err(
            "usage: c0_foundation_qualify <config.json> <new-output-dir> <captured-at-rfc3339>"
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
    let config = C0FoundationConfig::from_bytes(&config_bytes)?;
    let config_sha256 = sha256_hex(&config_bytes);
    let report = run_c0_foundation_e0_suite(&config, &config_sha256);
    let dataset = build_dataset(&config)?;
    let manifest = build_manifest(&config, &dataset)?;
    write_json(&output_dir.join("c0-foundation-e0-result.json"), &report)?;
    write_json(&output_dir.join("dataset-manifest.json"), &manifest)?;
    let evidence = json!({
        "schema_version": "0.1",
        "evidence_type": "automated.test-summary",
        "source": "AdaptiveVMPolicyLab C0 foundation qualification runner",
        "captured_at": captured_at,
        "facts": {
            "suite_passed": report.overall_pass,
            "failures": report.gates_failed,
            "tests": report.gates.len(),
            "gates_passed": report.gates_passed,
            "contract_identity": gate_passed(&report, "C0-E0-CONTRACT-IDENTITY"),
            "deterministic_dataset": gate_passed(&report, "C0-E0-DETERMINISTIC-DATASET"),
            "page_integrity": gate_passed(&report, "C0-E0-PAGE-INTEGRITY"),
            "oracle_reconciliation": gate_passed(&report, "C0-E0-ORACLE-RECONCILIATION"),
            "future_isolation": gate_passed(&report, "C0-E0-FUTURE-ISOLATION"),
            "per_query_transitions": gate_passed(&report, "C0-E0-PER-QUERY-TRANSITIONS"),
            "schedule_accounting": gate_passed(&report, "C0-E0-SCHEDULE-ACCOUNTING"),
            "reference_and_regression": gate_passed(&report, "C0-E0-REFERENCE-AND-REGRESSION")
        },
        "observed_variables": {
            "run_class": config.run_class,
            "config_sha256": config_sha256,
            "dataset_sha256": manifest.dataset_sha256,
            "environment_binding": config.environment_binding,
            "platform_execution_status": config.platform_execution_status
        },
        "metadata": {
            "contract_source_sha256": config.contract_source_sha256,
            "capability_certificate_allowed": false,
            "effect_interpretation": "FORBIDDEN_FOUNDATION_ONLY"
        }
    });
    write_json(&output_dir.join("veritrail-evidence.json"), &evidence)?;
    if !report.overall_pass {
        return Err(format!(
            "{} C0 foundation gate(s) failed; artifacts retained at {}",
            report.gates_failed,
            output_dir.display()
        ));
    }
    println!(
        "C0 foundation candidate passed {} gates; artifacts: {}",
        report.gates_passed,
        output_dir.display()
    );
    Ok(())
}

fn gate_passed(report: &E0Report, id: &str) -> bool {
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

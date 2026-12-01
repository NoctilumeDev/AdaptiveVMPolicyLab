use adaptive_vm_policy_lab::c0d_preflight::{C0dPreflightConfig, run_c0d_preflight};
use adaptive_vm_policy_lab::model::sha256_hex;
use serde_json::json;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    if let Err(error) = run() {
        eprintln!("C0-D Linux environment preflight failed: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let args: Vec<_> = env::args().collect();
    if args.len() != 4 {
        return Err(
            "usage: c0d_linux_preflight <config.json> <new-output-dir> <captured-at-rfc3339>"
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
    let config = C0dPreflightConfig::from_bytes(&config_bytes)?;
    let report = run_c0d_preflight(&config, &config_bytes, &output_dir, captured_at)?;
    write_json(&output_dir.join("c0d-linux-preflight-report.json"), &report)?;
    let evidence = json!({
        "schema_version": "0.1",
        "evidence_type": "automated.test-summary",
        "source": "AdaptiveVMPolicyLab C0-D Linux environment preflight runner",
        "captured_at": captured_at,
        "facts": {
            "suite_passed": report.overall_pass,
            "failures": report.gates_failed,
            "gates_passed": report.gates_passed,
            "contract_identity": gate_passed(&report, "C0D-PREFLIGHT-CONTRACT-IDENTITY"),
            "platform_identity": gate_passed(&report, "C0D-PREFLIGHT-PLATFORM-IDENTITY"),
            "cgroup_controllers": gate_passed(&report, "C0D-PREFLIGHT-CGROUP-CONTROLLERS"),
            "effective_limits": gate_passed(&report, "C0D-PREFLIGHT-EFFECTIVE-LIMITS"),
            "io_boundary": gate_passed(&report, "C0D-PREFLIGHT-IO-BOUNDARY"),
            "monotonic_raw": gate_passed(&report, "C0D-PREFLIGHT-MONOTONIC-RAW"),
            "file_cache_reset": gate_passed(&report, "C0D-PREFLIGHT-FILE-CACHE-RESET"),
            "readahead_issue": gate_passed(&report, "C0D-PREFLIGHT-READAHEAD-ISSUE"),
            "readahead_residency": gate_passed(&report, "C0D-PREFLIGHT-READAHEAD-RESIDENCY")
        },
        "observed_variables": {
            "run_class": report.run_class,
            "environment_class": report.environment_class,
            "config_sha256": report.config_sha256,
            "contract_source_sha256": report.contract_source_sha256,
            "kernel_release_sha256": sha256_hex(report.kernel_release.as_bytes()),
            "page_size": report.page_size,
            "io_control_mode": config.expected.io_control_mode,
            "cache_probe_sha256": report.cache_probe.file_sha256
        },
        "metadata": {
            "capability_certificate_allowed": false,
            "effect_interpretation": "FORBIDDEN_ENVIRONMENT_PREFLIGHT_ONLY"
        }
    });
    write_json(&output_dir.join("veritrail-evidence.json"), &evidence)?;
    if !report.overall_pass {
        return Err(format!(
            "{} C0-D preflight gate(s) failed; artifacts retained at {}",
            report.gates_failed,
            output_dir.display()
        ));
    }
    println!(
        "C0-D Linux environment passed {} preflight gates; artifacts: {}",
        report.gates_passed,
        output_dir.display()
    );
    Ok(())
}

fn gate_passed(
    report: &adaptive_vm_policy_lab::c0d_preflight::C0dPreflightReport,
    id: &str,
) -> bool {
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

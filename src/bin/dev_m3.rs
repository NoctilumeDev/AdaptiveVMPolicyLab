use adaptive_vm_policy_lab::e0::E0Report;
use adaptive_vm_policy_lab::m3::{as_experiment_config, run_m3_simulation};
use adaptive_vm_policy_lab::m3_model::{M3Arm, M3Config, M3Projection};
use adaptive_vm_policy_lab::m3_reference::run_m3_window_reference;
use adaptive_vm_policy_lab::model::{ReferenceProjection, sha256_hex};
use adaptive_vm_policy_lab::reference::run_reference;
use serde_json::json;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    if let Err(error) = run() {
        eprintln!("Development M3 runner failed: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let args: Vec<_> = env::args().collect();
    if args.len() != 4 {
        return Err("usage: dev_m3 <config.json> <new-output-dir> <m3-e0-result.json>".into());
    }
    let config_path = PathBuf::from(&args[1]);
    let output_dir = PathBuf::from(&args[2]);
    let e0_path = PathBuf::from(&args[3]);
    let config_bytes = fs::read(&config_path)
        .map_err(|error| format!("cannot read {}: {error}", config_path.display()))?;
    let config = M3Config::from_bytes(&config_bytes)?;
    let config_sha256 = sha256_hex(&config_bytes);
    let e0_bytes = fs::read(&e0_path)
        .map_err(|error| format!("cannot read {}: {error}", e0_path.display()))?;
    let e0: E0Report = serde_json::from_slice(&e0_bytes)
        .map_err(|error| format!("invalid M3 E0 report {}: {error}", e0_path.display()))?;
    if !e0.overall_pass
        || e0.config_sha256 != config_sha256
        || e0.schema_version != "m3-e0-qualification-report/0.1"
    {
        return Err("M3 is blocked: M3 E0 did not pass for this exact config".into());
    }
    create_new_output_dir(&output_dir)?;

    let adapter = as_experiment_config(&config);
    let mut results = Vec::new();
    for arm in [M3Arm::P0, M3Arm::Cumulative, M3Arm::RowWindow4] {
        let result = run_m3_simulation(&config, arm, &config_sha256)?;
        match arm {
            M3Arm::P0 => {
                if ReferenceProjection::from(&result)
                    != run_reference(&adapter, adaptive_vm_policy_lab::PolicyArm::P0)?
                {
                    return Err("P0 diverged from its inherited reference during M3".into());
                }
            }
            M3Arm::Cumulative => {
                if ReferenceProjection::from(&result)
                    != run_reference(&adapter, adaptive_vm_policy_lab::PolicyArm::F3)?
                {
                    return Err("CUMULATIVE diverged from its inherited reference during M3".into());
                }
            }
            M3Arm::RowWindow4 => {
                if M3Projection::from(&result) != run_m3_window_reference(&config)? {
                    return Err(
                        "ROW_WINDOW_4 diverged from its independent reference during M3".into(),
                    );
                }
            }
        }
        let arm_dir = output_dir.join(arm.label());
        fs::create_dir(&arm_dir)
            .map_err(|error| format!("cannot create {}: {error}", arm_dir.display()))?;
        write_json(&arm_dir.join("summary.json"), &result)?;
        write_json_lines(&arm_dir.join("event-ledger.jsonl"), &result.ledger)?;
        results.push(result);
    }
    let report = json!({
        "schema_version": "development-m3-result/0.1",
        "run_class": config.run_class,
        "interpretation_status": "DEVELOPMENT_OBSERVATION_ONLY",
        "confirmation_claim_allowed": false,
        "world_id": config.world.world_id,
        "config_sha256": config_sha256,
        "m3_e0_report_sha256": sha256_hex(&e0_bytes),
        "window_size": config.window_size,
        "arms": {
            "P0": results[0].metrics,
            "CUMULATIVE": results[1].metrics,
            "ROW_WINDOW_4": results[2].metrics
        },
        "controlled_comparison": "CUMULATIVE versus ROW_WINDOW_4 changes only per-row Feedback retention.",
        "boundary": "One deterministic phase-shift World; no optimal-window, noise-robustness, or confirmation verdict."
    });
    write_json(&output_dir.join("development-m3-result.json"), &report)?;
    println!("Development M3 artifacts: {}", output_dir.display());
    Ok(())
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

fn write_json_lines(path: &Path, values: &[impl serde::Serialize]) -> Result<(), String> {
    let mut bytes = Vec::new();
    for value in values {
        serde_json::to_writer(&mut bytes, value)
            .map_err(|error| format!("cannot encode {}: {error}", path.display()))?;
        bytes.push(b'\n');
    }
    fs::write(path, bytes).map_err(|error| format!("cannot write {}: {error}", path.display()))
}

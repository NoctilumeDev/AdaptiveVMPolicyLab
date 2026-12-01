use adaptive_vm_policy_lab::e0::E0Report;
use adaptive_vm_policy_lab::m1::run_m1_simulation;
use adaptive_vm_policy_lab::m1_model::{M1Arm, M1Config, M1Projection};
use adaptive_vm_policy_lab::m1_reference::run_m1_reference;
use adaptive_vm_policy_lab::model::sha256_hex;
use serde_json::json;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    if let Err(error) = run() {
        eprintln!("Development M1 runner failed: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let args: Vec<_> = env::args().collect();
    if args.len() != 4 {
        return Err("usage: dev_m1 <config.json> <new-output-dir> <m1-e0-result.json>".into());
    }
    let config_path = PathBuf::from(&args[1]);
    let output_dir = PathBuf::from(&args[2]);
    let e0_path = PathBuf::from(&args[3]);
    let config_bytes = fs::read(&config_path)
        .map_err(|error| format!("cannot read {}: {error}", config_path.display()))?;
    let config = M1Config::from_bytes(&config_bytes)?;
    let config_sha256 = sha256_hex(&config_bytes);
    let e0_bytes = fs::read(&e0_path)
        .map_err(|error| format!("cannot read {}: {error}", e0_path.display()))?;
    let e0: E0Report = serde_json::from_slice(&e0_bytes)
        .map_err(|error| format!("invalid M1 E0 report {}: {error}", e0_path.display()))?;
    if !e0.overall_pass
        || e0.config_sha256 != config_sha256
        || e0.schema_version != "m1-e0-qualification-report/0.1"
    {
        return Err("M1 is blocked: M1 E0 did not pass for this exact config".into());
    }
    create_new_output_dir(&output_dir)?;

    let mut results = Vec::new();
    for arm in [M1Arm::P0, M1Arm::P1, M1Arm::P2] {
        let result = run_m1_simulation(&config, arm, &config_sha256)?;
        if M1Projection::from(&result) != run_m1_reference(&config, arm)? {
            return Err(format!(
                "{} diverged from its independent reference during M1",
                arm.label()
            ));
        }
        let arm_dir = output_dir.join(arm.label());
        fs::create_dir(&arm_dir)
            .map_err(|error| format!("cannot create {}: {error}", arm_dir.display()))?;
        write_json(&arm_dir.join("summary.json"), &result)?;
        write_json_lines(&arm_dir.join("event-ledger.jsonl"), &result.ledger)?;
        results.push(result);
    }
    let report = json!({
        "schema_version": "development-m1-result/0.1",
        "run_class": config.run_class,
        "interpretation_status": "DEVELOPMENT_OBSERVATION_ONLY",
        "confirmation_claim_allowed": false,
        "world_id": config.world.world_id,
        "config_sha256": config_sha256,
        "m1_e0_report_sha256": sha256_hex(&e0_bytes),
        "arms": {
            "P0": {"metrics": results[0].metrics, "predictor_cells": results[0].predictor_cells, "context_width": results[0].context_width},
            "P1": {"metrics": results[1].metrics, "predictor_cells": results[1].predictor_cells, "context_width": results[1].context_width},
            "P2": {"metrics": results[2].metrics, "predictor_cells": results[2].predictor_cells, "context_width": results[2].context_width}
        },
        "controlled_comparison": "P1 versus P2 changes only the frozen Predictor context key in this declared World.",
        "boundary": "One deterministic capability World; no general Predictor ranking, state-cost valuation, or confirmation verdict."
    });
    write_json(&output_dir.join("development-m1-result.json"), &report)?;
    println!("Development M1 artifacts: {}", output_dir.display());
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

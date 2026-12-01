use adaptive_vm_policy_lab::e0::E0Report;
use adaptive_vm_policy_lab::model::{ExperimentConfig, PolicyArm, ReferenceProjection, sha256_hex};
use adaptive_vm_policy_lab::reference::run_reference;
use adaptive_vm_policy_lab::simulator::run_simulation;
use serde_json::json;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    if let Err(error) = run() {
        eprintln!("Development E2 runner failed: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let args: Vec<_> = env::args().collect();
    if args.len() != 4 {
        return Err(
            "usage: dev_e2 <config.json> <new-output-dir> <feedback-e0-result.json>".into(),
        );
    }
    let config_path = PathBuf::from(&args[1]);
    let output_dir = PathBuf::from(&args[2]);
    let e0_path = PathBuf::from(&args[3]);

    let config_bytes = fs::read(&config_path)
        .map_err(|error| format!("cannot read {}: {error}", config_path.display()))?;
    let config = ExperimentConfig::from_bytes(&config_bytes)?;
    let config_sha256 = sha256_hex(&config_bytes);
    let e0_bytes = fs::read(&e0_path)
        .map_err(|error| format!("cannot read {}: {error}", e0_path.display()))?;
    let e0: E0Report = serde_json::from_slice(&e0_bytes)
        .map_err(|error| format!("invalid feedback E0 report {}: {error}", e0_path.display()))?;
    if !e0.overall_pass
        || e0.config_sha256 != config_sha256
        || e0.schema_version != "feedback-e0-qualification-report/0.1"
    {
        return Err("E2 is blocked: Feedback E0 did not pass for this exact config".into());
    }
    create_new_output_dir(&output_dir)?;

    let mut summaries = Vec::new();
    for arm in [PolicyArm::P0, PolicyArm::F1, PolicyArm::F3] {
        let result = run_simulation(&config, arm, &config_sha256)?;
        let reference = run_reference(&config, arm)?;
        if ReferenceProjection::from(&result) != reference {
            return Err(format!(
                "{} diverged from its reference during E2",
                arm.label()
            ));
        }
        let arm_dir = output_dir.join(arm.label());
        fs::create_dir(&arm_dir)
            .map_err(|error| format!("cannot create {}: {error}", arm_dir.display()))?;
        write_json(&arm_dir.join("summary.json"), &result)?;
        write_json_lines(&arm_dir.join("event-ledger.jsonl"), &result.ledger)?;
        summaries.push(result);
    }

    let p0 = &summaries[0].metrics;
    let f1 = &summaries[1].metrics;
    let f3 = &summaries[2].metrics;
    let report = json!({
        "schema_version": "development-e2-result/0.1",
        "run_class": config.run_class,
        "interpretation_status": "DEVELOPMENT_OBSERVATION_ONLY",
        "confirmation_claim_allowed": false,
        "world_id": config.world.world_id,
        "config_sha256": config_sha256,
        "feedback_e0_report_sha256": sha256_hex(&e0_bytes),
        "arms": {
            "P0": p0,
            "F1": f1,
            "F3": f3
        },
        "raw_differences": {
            "f1_minus_f3_demand_faults": signed_difference(f1.demand_faults, f3.demand_faults),
            "f1_minus_f3_backing_store_reads": signed_difference(f1.backing_store_reads, f3.backing_store_reads),
            "f1_minus_f3_page_evictions": signed_difference(f1.page_evictions, f3.page_evictions),
            "f1_minus_f3_prefetch_page_loads": signed_difference(f1.prefetch_page_loads, f3.prefetch_page_loads)
        },
        "boundary": "Constructed development world; feedback may change fault timing without reducing physical reads."
    });
    write_json(&output_dir.join("development-e2-result.json"), &report)?;
    println!("Development E2 artifacts: {}", output_dir.display());
    Ok(())
}

fn signed_difference(left: u64, right: u64) -> i128 {
    i128::from(left) - i128::from(right)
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

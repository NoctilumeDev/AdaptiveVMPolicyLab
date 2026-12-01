use adaptive_vm_policy_lab::e0::E0Report;
use adaptive_vm_policy_lab::model::{ExperimentConfig, PolicyArm, ReferenceProjection, sha256_hex};
use adaptive_vm_policy_lab::reference::run_reference;
use adaptive_vm_policy_lab::simulator::run_simulation;
use serde_json::{Value, json};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    if let Err(error) = run() {
        eprintln!("Development E3 runner failed: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let args: Vec<_> = env::args().collect();
    if args.len() != 4 {
        return Err(
            "usage: dev_e3 <config.json> <new-output-dir> <composition-e0-result.json>".into(),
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
    let e0: E0Report = serde_json::from_slice(&e0_bytes).map_err(|error| {
        format!(
            "invalid Composition E0 report {}: {error}",
            e0_path.display()
        )
    })?;
    if !e0.overall_pass
        || e0.config_sha256 != config_sha256
        || e0.schema_version != "composition-e0-qualification-report/0.1"
    {
        return Err("E3 is blocked: Composition E0 did not pass for this exact config".into());
    }
    create_new_output_dir(&output_dir)?;

    let arms = [
        PolicyArm::P0,
        PolicyArm::F0,
        PolicyArm::F1,
        PolicyArm::F2,
        PolicyArm::F3,
    ];
    let mut results = Vec::new();
    for arm in arms {
        let result = run_simulation(&config, arm, &config_sha256)?;
        if ReferenceProjection::from(&result) != run_reference(&config, arm)? {
            return Err(format!(
                "{} diverged from its reference during E3",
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
    let p0 = &results[0].metrics;
    let f0 = &results[1].metrics;
    let f1 = &results[2].metrics;
    let f2 = &results[3].metrics;
    let f3 = &results[4].metrics;
    let report = json!({
        "schema_version": "development-e3-result/0.1",
        "run_class": config.run_class,
        "interpretation_status": "DEVELOPMENT_OBSERVATION_ONLY",
        "confirmation_claim_allowed": false,
        "world_id": config.world.world_id,
        "config_sha256": config_sha256,
        "composition_e0_report_sha256": sha256_hex(&e0_bytes),
        "arms": {
            "P0": p0,
            "F0": f0,
            "F1": f1,
            "F2": f2,
            "F3": f3
        },
        "factorial_raw_contrasts": {
            "demand_faults": factorial(
                f0.demand_faults, f1.demand_faults, f2.demand_faults, f3.demand_faults
            ),
            "backing_store_reads": factorial(
                f0.backing_store_reads, f1.backing_store_reads,
                f2.backing_store_reads, f3.backing_store_reads
            ),
            "page_evictions": factorial(
                f0.page_evictions, f1.page_evictions, f2.page_evictions, f3.page_evictions
            ),
            "prefetch_page_loads": factorial(
                f0.prefetch_page_loads, f1.prefetch_page_loads,
                f2.prefetch_page_loads, f3.prefetch_page_loads
            )
        },
        "boundary": "One deterministic development world; raw contrasts only, without equivalence or confirmation verdicts."
    });
    write_json(&output_dir.join("development-e3-result.json"), &report)?;
    println!("Development E3 artifacts: {}", output_dir.display());
    Ok(())
}

fn factorial(f0: u64, f1: u64, f2: u64, f3: u64) -> Value {
    let [f0, f1, f2, f3] = [f0, f1, f2, f3].map(|value| value as i64);
    json!({
        "abstention_main_effect_numerator": (f1 + f3) - (f0 + f2),
        "feedback_main_effect_numerator": (f2 + f3) - (f0 + f1),
        "main_effect_divisor": 2,
        "interaction": f3 - f2 - f1 + f0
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

fn write_json_lines(path: &Path, values: &[impl serde::Serialize]) -> Result<(), String> {
    let mut bytes = Vec::new();
    for value in values {
        serde_json::to_writer(&mut bytes, value)
            .map_err(|error| format!("cannot encode {}: {error}", path.display()))?;
        bytes.push(b'\n');
    }
    fs::write(path, bytes).map_err(|error| format!("cannot write {}: {error}", path.display()))
}

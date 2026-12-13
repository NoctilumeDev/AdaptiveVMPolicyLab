use adaptive_vm_policy_lab::c0d_model::{C0dArm, C0dConfig, C0dDatasetManifest};
use adaptive_vm_policy_lab::c0d_runtime::run_arm;
use adaptive_vm_policy_lab::model::sha256_hex;
use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    if let Err(error) = run() {
        eprintln!("C0-D arm failed: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let args: Vec<_> = env::args_os().collect();
    if args.len() != 11 {
        return Err("usage: c0d_run_arm <config> <manifest> <dataset> <world-id> <NATIVE|OBSERVER_ONLY|LEARN_ONLY|SHADOW|ADAPTIVE> <order-index> <run-id> <source-ref> <captured-at> <new-output-dir>".into());
    }
    let config_path = PathBuf::from(&args[1]);
    let manifest_path = PathBuf::from(&args[2]);
    let dataset_path = PathBuf::from(&args[3]);
    let world_id = args[4].to_string_lossy();
    let arm = match args[5].to_string_lossy().as_ref() {
        "NATIVE" => C0dArm::Native,
        "OBSERVER_ONLY" => C0dArm::ObserverOnly,
        "LEARN_ONLY" => C0dArm::LearnOnly,
        "SHADOW" => C0dArm::Shadow,
        "ADAPTIVE" => C0dArm::Adaptive,
        other => return Err(format!("unknown C0-D arm: {other}")),
    };
    let order_index = args[6]
        .to_string_lossy()
        .parse::<usize>()
        .map_err(|error| format!("invalid order index: {error}"))?;
    let run_id = args[7].to_string_lossy();
    let source_ref = args[8].to_string_lossy();
    let captured_at = args[9].to_string_lossy();
    let output_dir = PathBuf::from(&args[10]);
    create_new_dir(&output_dir)?;
    let config_bytes = fs::read(&config_path)
        .map_err(|error| format!("cannot read {}: {error}", config_path.display()))?;
    let config = C0dConfig::from_bytes(&config_bytes)?;
    let manifest: C0dDatasetManifest = serde_json::from_slice(
        &fs::read(&manifest_path)
            .map_err(|error| format!("cannot read {}: {error}", manifest_path.display()))?,
    )
    .map_err(|error| format!("cannot decode {}: {error}", manifest_path.display()))?;
    let world = config.world(&world_id)?;
    let report = run_arm(
        &config,
        &sha256_hex(&config_bytes),
        &manifest,
        &dataset_path,
        world,
        arm,
        order_index,
        &run_id,
        &source_ref,
        &captured_at,
    )?;
    write_json(&output_dir.join("arm-report.json"), &report)?;
    println!(
        "C0-D {} {} order {} valid={} p99={}ns span={}ns",
        world.world_id,
        args[5].to_string_lossy(),
        order_index,
        report.overall_valid,
        report.evaluation.p99_latency_ns,
        report.evaluation.completion_span_ns
    );
    let fatal_gate_failed = report
        .gates
        .iter()
        .any(|gate| gate.gate_id != "C0D-POLICY-RESOURCE-BOUND" && !gate.passed);
    if fatal_gate_failed {
        return Err("one or more C0-D measurement gates failed; report retained".into());
    }
    Ok(())
}

fn create_new_dir(path: &std::path::Path) -> Result<(), String> {
    let parent = path.parent().ok_or("output directory has no parent")?;
    fs::create_dir_all(parent)
        .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    fs::create_dir(path)
        .map_err(|error| format!("refusing to overwrite {}: {error}", path.display()))
}

fn write_json(path: &std::path::Path, value: &impl serde::Serialize) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(value)
        .map_err(|error| format!("cannot encode {}: {error}", path.display()))?;
    fs::write(path, bytes).map_err(|error| format!("cannot write {}: {error}", path.display()))
}

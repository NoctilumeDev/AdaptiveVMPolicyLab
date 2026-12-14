use adaptive_vm_policy_lab::c0d_model::{C0dConfig, C0dDatasetManifest};
use adaptive_vm_policy_lab::c0d_shadow_reconcile::reconcile_sidecar_decomposition;
use adaptive_vm_policy_lab::model::sha256_hex;
use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    if let Err(error) = run() {
        eprintln!("C0-D sidecar reconciliation failed: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let mut args: Vec<_> = env::args_os().collect();
    let mode = adaptive_vm_policy_lab::c0d_checks::RunMode::from_args(&mut args);
    if args.len() != 6 {
        return Err("usage: c0d_shadow_reconcile [--new-run] <config> <manifest> <run-root> <source-ref> <new-report.json>".into());
    }
    let config_path = PathBuf::from(&args[1]);
    let manifest_path = PathBuf::from(&args[2]);
    let run_root = PathBuf::from(&args[3]);
    let source_ref = args[4].to_string_lossy();
    let output_path = PathBuf::from(&args[5]);
    if output_path.exists() {
        return Err(format!("refusing to overwrite {}", output_path.display()));
    }
    let config_bytes = fs::read(&config_path)
        .map_err(|error| format!("cannot read {}: {error}", config_path.display()))?;
    let config = C0dConfig::from_bytes(&config_bytes)?;
    let manifest: C0dDatasetManifest = serde_json::from_slice(
        &fs::read(&manifest_path)
            .map_err(|error| format!("cannot read {}: {error}", manifest_path.display()))?,
    )
    .map_err(|error| format!("cannot decode {}: {error}", manifest_path.display()))?;
    let report = reconcile_sidecar_decomposition(
        &config,
        &sha256_hex(&config_bytes),
        &manifest,
        &run_root,
        &source_ref,
        mode,
    )?;
    let parent = output_path.parent().ok_or("report path has no parent")?;
    fs::create_dir_all(parent)
        .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    let bytes = serde_json::to_vec_pretty(&report)
        .map_err(|error| format!("cannot encode report: {error}"))?;
    fs::write(&output_path, bytes)
        .map_err(|error| format!("cannot write {}: {error}", output_path.display()))?;
    println!(
        "C0-D sidecar reconciliation valid={} interpretation={} report={}",
        report.overall_valid,
        report.interpretation,
        output_path.display()
    );
    if !report.overall_valid {
        return Err("C0-D sidecar reconciliation gates failed".into());
    }
    Ok(())
}

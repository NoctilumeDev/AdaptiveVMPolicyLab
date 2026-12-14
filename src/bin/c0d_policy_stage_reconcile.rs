use adaptive_vm_policy_lab::c0d_model::{C0dConfig, C0dDatasetManifest};
use adaptive_vm_policy_lab::c0d_policy_stage_reconcile::reconcile_policy_stage_decomposition;
use adaptive_vm_policy_lab::model::sha256_hex;
use std::fs;
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args: Vec<String> = std::env::args().collect();
    let mode = adaptive_vm_policy_lab::c0d_checks::RunMode::from_args(&mut args);
    if args.len() != 6 {
        return Err("usage: c0d_policy_stage_reconcile [--new-run] <config> <manifest> <runs-root> <source-ref> <new-report>".into());
    }
    let config_bytes = fs::read(&args[1])?;
    let config = C0dConfig::from_bytes(&config_bytes)?;
    let manifest: C0dDatasetManifest = serde_json::from_slice(&fs::read(&args[2])?)?;
    let report = reconcile_policy_stage_decomposition(
        &config,
        &sha256_hex(&config_bytes),
        &manifest,
        &PathBuf::from(&args[3]),
        &args[4],
        mode,
    )?;
    if !report.overall_valid {
        return Err("C0-D policy-stage reconciliation failed".into());
    }
    let output = PathBuf::from(&args[5]);
    if output.exists() {
        return Err(format!(
            "refusing to overwrite retained report: {}",
            output.display()
        )
        .into());
    }
    fs::write(&output, serde_json::to_vec_pretty(&report)?)?;
    println!(
        "C0-D policy-stage decomposition reconciliation: {}",
        output.display()
    );
    Ok(())
}

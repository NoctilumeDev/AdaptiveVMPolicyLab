use adaptive_vm_policy_lab::c0d_model::{C0dConfig, C0dDatasetManifest};
use adaptive_vm_policy_lab::c0d_observer_reconcile::reconcile_observer_decomposition;
use adaptive_vm_policy_lab::model::sha256_hex;
use std::env;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args: Vec<_> = env::args().collect();
    let mode = adaptive_vm_policy_lab::c0d_checks::RunMode::from_args(&mut args);
    if args.len() != 6 {
        return Err("usage: c0d_observer_reconcile [--new-run] <config> <manifest> <runs-root> <source-ref> <new-report>".into());
    }
    let config_bytes = fs::read(&args[1])?;
    let config = C0dConfig::from_bytes(&config_bytes)?;
    let config_sha256 = sha256_hex(&config_bytes);
    let manifest: C0dDatasetManifest = serde_json::from_slice(&fs::read(&args[2])?)?;
    if manifest.config_sha256 != config_sha256 {
        return Err("dataset manifest config identity mismatch".into());
    }
    let report = reconcile_observer_decomposition(
        &config,
        &config_sha256,
        &manifest,
        &PathBuf::from(&args[3]),
        &args[4],
        mode,
    )?;
    if !report.overall_valid {
        return Err("C0-D observer reconciliation failed".into());
    }
    let output = PathBuf::from(&args[5]);
    let mut destination = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&output)?;
    destination.write_all(&serde_json::to_vec_pretty(&report)?)?;
    destination.write_all(b"\n")?;
    println!(
        "C0-D observer decomposition reconciliation: {}",
        output.display()
    );
    Ok(())
}

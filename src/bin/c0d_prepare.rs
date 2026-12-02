use adaptive_vm_policy_lab::c0d_dataset::prepare_dataset;
use adaptive_vm_policy_lab::c0d_model::C0dConfig;
use adaptive_vm_policy_lab::model::sha256_hex;
use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    if let Err(error) = run() {
        eprintln!("C0-D dataset preparation failed: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let args: Vec<_> = env::args_os().collect();
    if args.len() != 3 {
        return Err("usage: c0d_prepare <config.json> <new-output-dir>".into());
    }
    let config_path = PathBuf::from(&args[1]);
    let output_dir = PathBuf::from(&args[2]);
    create_new_dir(&output_dir)?;
    let config_bytes = fs::read(&config_path)
        .map_err(|error| format!("cannot read {}: {error}", config_path.display()))?;
    let config = C0dConfig::from_bytes(&config_bytes)?;
    let manifest = prepare_dataset(
        &config,
        &sha256_hex(&config_bytes),
        &output_dir.join("dataset.bin"),
    )?;
    write_json(&output_dir.join("dataset-manifest.json"), &manifest)?;
    println!(
        "prepared {} bytes with SHA-256 {}",
        manifest.byte_length, manifest.dataset_sha256
    );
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

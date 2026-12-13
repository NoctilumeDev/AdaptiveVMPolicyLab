use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

#[cfg(target_os = "linux")]
use std::fs;
#[cfg(target_os = "linux")]
use std::fs::{File, OpenOptions};
#[cfg(target_os = "linux")]
use std::io::Write;
#[cfg(target_os = "linux")]
use std::os::fd::AsRawFd;
#[cfg(target_os = "linux")]
use std::time::{Duration, Instant};

#[cfg(target_os = "linux")]
use crate::model::sha256_hex;

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct C0dPreflightConfig {
    pub schema_version: String,
    pub run_class: String,
    pub contract_source_sha256: String,
    pub environment_class: String,
    pub capability_certificate_allowed: bool,
    pub expected: C0dExpectedEnvironment,
    pub limits: C0dExpectedLimits,
    pub cache_probe: C0dCacheProbeConfig,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct C0dExpectedEnvironment {
    pub distribution_id: String,
    pub distribution_version_id: String,
    pub kernel_release_contains: String,
    pub page_size: usize,
    pub rootfs_magic: u64,
    pub cgroup2_magic: u64,
    pub required_controllers: Vec<String>,
    pub io_control_mode: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct C0dExpectedLimits {
    pub memory_high: String,
    pub memory_max: String,
    pub memory_swap_max: String,
    pub cpu_max: String,
    pub pids_max: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct C0dCacheProbeConfig {
    pub page_count: usize,
    pub issue_page: usize,
    pub issue_bytes: usize,
    pub max_wait_ms: u64,
}

impl C0dPreflightConfig {
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, String> {
        let config: Self = serde_json::from_slice(bytes)
            .map_err(|error| format!("cannot decode C0-D preflight config: {error}"))?;
        config.validate()?;
        Ok(config)
    }

    fn validate(&self) -> Result<(), String> {
        if self.schema_version != "c0d-wsl-preflight-development/0.1" {
            return Err("unexpected C0-D preflight schema version".into());
        }
        if self.run_class != "DEVELOPMENT_ONLY" {
            return Err("C0-D preflight must remain DEVELOPMENT_ONLY".into());
        }
        if self.capability_certificate_allowed {
            return Err("C0-D preflight cannot authorize a CapabilityCertificate".into());
        }
        if self.expected.io_control_mode != "ROOT_ACCOUNTING_ONLY" {
            return Err("C0-D preflight I/O control mode is not frozen".into());
        }
        if self.cache_probe.page_count == 0
            || self.cache_probe.issue_page >= self.cache_probe.page_count
            || self.cache_probe.issue_bytes != self.expected.page_size
            || self.cache_probe.max_wait_ms == 0
        {
            return Err("invalid C0-D cache probe bounds".into());
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct C0dGateResult {
    pub gate_id: String,
    pub passed: bool,
    pub detail: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct C0dCacheProbeResult {
    pub file_bytes: usize,
    pub file_sha256: String,
    pub issue_offset: u64,
    pub issue_bytes: usize,
    pub resident_pages_after_dontneed: usize,
    pub resident_pages_after_issue: usize,
    pub target_resident_after_issue: bool,
    pub readahead_returned_success: bool,
    pub wait_until_target_resident_ns: Option<u64>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct C0dPreflightReport {
    pub schema_version: String,
    pub run_class: String,
    pub environment_class: String,
    pub capability_certificate_allowed: bool,
    pub captured_at: String,
    pub contract_source_sha256: String,
    pub config_sha256: String,
    pub os_release: BTreeMap<String, String>,
    pub kernel_release: String,
    pub page_size: usize,
    pub rootfs_magic: u64,
    pub cgroup2_magic: u64,
    pub controllers: Vec<String>,
    pub current_cgroup: String,
    pub effective_limits: C0dExpectedLimits,
    pub root_io_stat_nonempty: bool,
    pub current_cgroup_io_weight_present: bool,
    pub clock_monotonic_raw_ns: u64,
    pub cache_probe: C0dCacheProbeResult,
    pub gates: Vec<C0dGateResult>,
    pub gates_passed: usize,
    pub gates_failed: usize,
    pub overall_pass: bool,
}

#[cfg(target_os = "linux")]
pub fn run_c0d_preflight(
    config: &C0dPreflightConfig,
    config_bytes: &[u8],
    output_dir: &Path,
    captured_at: &str,
) -> Result<C0dPreflightReport, String> {
    let contract_bytes = fs::read("docs/archive/c0d-wsl-preflight-development-contract.md")
        .map_err(|error| format!("cannot read C0-D preflight contract: {error}"))?;
    let contract_identity = sha256_hex(&contract_bytes) == config.contract_source_sha256;
    let os_release = read_os_release()?;
    let kernel_release = read_trimmed("/proc/sys/kernel/osrelease")?;
    let page_size = system_page_size()?;
    let rootfs_magic = statfs_magic(Path::new("/"))?;
    let cgroup2_magic = statfs_magic(Path::new("/sys/fs/cgroup"))?;
    let controllers = read_trimmed("/sys/fs/cgroup/cgroup.controllers")?
        .split_whitespace()
        .map(str::to_owned)
        .collect::<Vec<_>>();
    let current_cgroup = current_cgroup_path()?;
    let cgroup_dir = Path::new("/sys/fs/cgroup").join(current_cgroup.trim_start_matches('/'));
    let effective_limits = C0dExpectedLimits {
        memory_high: read_trimmed(cgroup_dir.join("memory.high"))?,
        memory_max: read_trimmed(cgroup_dir.join("memory.max"))?,
        memory_swap_max: read_trimmed(cgroup_dir.join("memory.swap.max"))?,
        cpu_max: read_trimmed(cgroup_dir.join("cpu.max"))?,
        pids_max: read_trimmed(cgroup_dir.join("pids.max"))?,
    };
    let root_io_stat_nonempty = !read_trimmed("/sys/fs/cgroup/io.stat")?.is_empty();
    let current_cgroup_io_weight_present = cgroup_dir.join("io.weight").exists();
    let clock_monotonic_raw_ns = monotonic_raw_ns()?;
    let cache_probe = run_cache_probe(config, output_dir, page_size)?;

    let required_controllers_present = config
        .expected
        .required_controllers
        .iter()
        .all(|required| controllers.contains(required));
    let platform_identity = os_release.get("ID") == Some(&config.expected.distribution_id)
        && os_release.get("VERSION_ID") == Some(&config.expected.distribution_version_id)
        && kernel_release.contains(&config.expected.kernel_release_contains)
        && page_size == config.expected.page_size
        && rootfs_magic == config.expected.rootfs_magic
        && cgroup2_magic == config.expected.cgroup2_magic;
    let limits_match = effective_limits == config.limits;
    let io_boundary_match = root_io_stat_nonempty && !current_cgroup_io_weight_present;
    let gates = vec![
        gate("C0D-PREFLIGHT-CONTRACT-IDENTITY", contract_identity),
        gate("C0D-PREFLIGHT-PLATFORM-IDENTITY", platform_identity),
        gate(
            "C0D-PREFLIGHT-CGROUP-CONTROLLERS",
            required_controllers_present,
        ),
        gate("C0D-PREFLIGHT-EFFECTIVE-LIMITS", limits_match),
        gate("C0D-PREFLIGHT-IO-BOUNDARY", io_boundary_match),
        gate("C0D-PREFLIGHT-MONOTONIC-RAW", clock_monotonic_raw_ns > 0),
        gate(
            "C0D-PREFLIGHT-FILE-CACHE-RESET",
            cache_probe.resident_pages_after_dontneed == 0,
        ),
        gate(
            "C0D-PREFLIGHT-READAHEAD-ISSUE",
            cache_probe.readahead_returned_success,
        ),
        gate(
            "C0D-PREFLIGHT-READAHEAD-RESIDENCY",
            cache_probe.target_resident_after_issue,
        ),
    ];
    let gates_passed = gates.iter().filter(|gate| gate.passed).count();
    let gates_failed = gates.len() - gates_passed;
    Ok(C0dPreflightReport {
        schema_version: "c0d-linux-environment-preflight-report/0.1".into(),
        run_class: config.run_class.clone(),
        environment_class: config.environment_class.clone(),
        capability_certificate_allowed: false,
        captured_at: captured_at.into(),
        contract_source_sha256: config.contract_source_sha256.clone(),
        config_sha256: sha256_hex(config_bytes),
        os_release,
        kernel_release,
        page_size,
        rootfs_magic,
        cgroup2_magic,
        controllers,
        current_cgroup,
        effective_limits,
        root_io_stat_nonempty,
        current_cgroup_io_weight_present,
        clock_monotonic_raw_ns,
        cache_probe,
        gates,
        gates_passed,
        gates_failed,
        overall_pass: gates_failed == 0,
    })
}

#[cfg(not(target_os = "linux"))]
pub fn run_c0d_preflight(
    _: &C0dPreflightConfig,
    _: &[u8],
    _: &Path,
    _: &str,
) -> Result<C0dPreflightReport, String> {
    Err("C0-D environment preflight requires Linux".into())
}

#[cfg(target_os = "linux")]
fn gate(id: &str, passed: bool) -> C0dGateResult {
    C0dGateResult {
        gate_id: id.into(),
        passed,
        detail: if passed { "PASS" } else { "FAIL" }.into(),
    }
}

#[cfg(target_os = "linux")]
fn read_os_release() -> Result<BTreeMap<String, String>, String> {
    let content = fs::read_to_string("/etc/os-release")
        .map_err(|error| format!("cannot read /etc/os-release: {error}"))?;
    let mut values = BTreeMap::new();
    for line in content.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        values.insert(key.into(), value.trim_matches('"').into());
    }
    Ok(values)
}

#[cfg(target_os = "linux")]
fn read_trimmed(path: impl AsRef<Path>) -> Result<String, String> {
    let path = path.as_ref();
    fs::read_to_string(path)
        .map(|value| value.trim().to_owned())
        .map_err(|error| format!("cannot read {}: {error}", path.display()))
}

#[cfg(target_os = "linux")]
fn current_cgroup_path() -> Result<String, String> {
    let value = read_trimmed("/proc/self/cgroup")?;
    let (_, path) = value
        .split_once("0::")
        .ok_or("unexpected cgroup v2 membership record")?;
    Ok(path.into())
}

#[cfg(target_os = "linux")]
fn system_page_size() -> Result<usize, String> {
    // SAFETY: sysconf has no pointer arguments and _SC_PAGESIZE is valid on Linux.
    let value = unsafe { libc::sysconf(libc::_SC_PAGESIZE) };
    usize::try_from(value).map_err(|_| "sysconf returned an invalid page size".into())
}

#[cfg(target_os = "linux")]
fn statfs_magic(path: &Path) -> Result<u64, String> {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;

    let path =
        CString::new(path.as_os_str().as_bytes()).map_err(|_| "statfs path contains a NUL byte")?;
    // SAFETY: zeroed statfs is valid output storage and path is a live C string.
    let mut stats: libc::statfs = unsafe { std::mem::zeroed() };
    // SAFETY: pointers refer to valid path input and writable statfs output.
    let result = unsafe { libc::statfs(path.as_ptr(), &mut stats) };
    if result != 0 {
        return Err(format!(
            "statfs failed: {}",
            std::io::Error::last_os_error()
        ));
    }
    Ok(stats.f_type as u64)
}

#[cfg(target_os = "linux")]
fn monotonic_raw_ns() -> Result<u64, String> {
    // SAFETY: zeroed timespec is valid output storage.
    let mut value: libc::timespec = unsafe { std::mem::zeroed() };
    // SAFETY: CLOCK_MONOTONIC_RAW is valid and value is writable.
    let result = unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC_RAW, &mut value) };
    if result != 0 {
        return Err(format!(
            "clock_gettime failed: {}",
            std::io::Error::last_os_error()
        ));
    }
    let seconds = u64::try_from(value.tv_sec).map_err(|_| "negative monotonic seconds")?;
    let nanos = u64::try_from(value.tv_nsec).map_err(|_| "negative monotonic nanos")?;
    Ok(seconds * 1_000_000_000 + nanos)
}

#[cfg(target_os = "linux")]
fn run_cache_probe(
    config: &C0dPreflightConfig,
    output_dir: &Path,
    page_size: usize,
) -> Result<C0dCacheProbeResult, String> {
    let file_bytes = page_size
        .checked_mul(config.cache_probe.page_count)
        .ok_or("cache probe file size overflow")?;
    let issue_offset = page_size
        .checked_mul(config.cache_probe.issue_page)
        .ok_or("cache probe offset overflow")?;
    let probe_path = output_dir.join("cache-probe.bin");
    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .open(&probe_path)
        .map_err(|error| format!("cannot create {}: {error}", probe_path.display()))?;
    let mut page = vec![0u8; page_size];
    for page_index in 0..config.cache_probe.page_count {
        page[..8].copy_from_slice(&(page_index as u64).to_le_bytes());
        file.write_all(&page)
            .map_err(|error| format!("cannot write cache probe: {error}"))?;
    }
    file.sync_all()
        .map_err(|error| format!("cannot sync cache probe: {error}"))?;
    let file_sha256 = sha256_hex(
        &fs::read(&probe_path)
            .map_err(|error| format!("cannot hash {}: {error}", probe_path.display()))?,
    );
    // SAFETY: file descriptor is valid; offset 0 and length 0 mean the entire file.
    let dontneed =
        unsafe { libc::posix_fadvise(file.as_raw_fd(), 0, 0, libc::POSIX_FADV_DONTNEED) };
    if dontneed != 0 {
        return Err(format!("POSIX_FADV_DONTNEED failed with code {dontneed}"));
    }
    let after_dontneed = resident_vector(&file, file_bytes, page_size)?;

    let issue_started = Instant::now();
    // SAFETY: file descriptor is valid and the frozen offset/length are within the file.
    let readahead_result = unsafe {
        libc::readahead(
            file.as_raw_fd(),
            issue_offset as libc::off64_t,
            config.cache_probe.issue_bytes,
        )
    };
    let readahead_returned_success = readahead_result == 0;
    let deadline = issue_started + Duration::from_millis(config.cache_probe.max_wait_ms);
    let (after_issue, target_resident, observed_ns) = loop {
        let residency = resident_vector(&file, file_bytes, page_size)?;
        if residency[config.cache_probe.issue_page] {
            break (
                residency,
                true,
                Some(issue_started.elapsed().as_nanos() as u64),
            );
        }
        if Instant::now() >= deadline {
            break (residency, false, None);
        }
        std::thread::sleep(Duration::from_millis(1));
    };
    Ok(C0dCacheProbeResult {
        file_bytes,
        file_sha256,
        issue_offset: issue_offset as u64,
        issue_bytes: config.cache_probe.issue_bytes,
        resident_pages_after_dontneed: after_dontneed.iter().filter(|resident| **resident).count(),
        resident_pages_after_issue: after_issue.iter().filter(|resident| **resident).count(),
        target_resident_after_issue: target_resident,
        readahead_returned_success,
        wait_until_target_resident_ns: observed_ns,
    })
}

#[cfg(target_os = "linux")]
fn resident_vector(file: &File, file_bytes: usize, page_size: usize) -> Result<Vec<bool>, String> {
    // SAFETY: mmap arguments describe a valid shared mapping of the probe file.
    let address = unsafe {
        libc::mmap(
            std::ptr::null_mut(),
            file_bytes,
            libc::PROT_NONE,
            libc::MAP_SHARED,
            file.as_raw_fd(),
            0,
        )
    };
    if address == libc::MAP_FAILED {
        return Err(format!("mmap failed: {}", std::io::Error::last_os_error()));
    }
    let mut residency = vec![0u8; file_bytes.div_ceil(page_size)];
    // SAFETY: address is a live mapping, length matches it, and residency is writable.
    let result = unsafe { libc::mincore(address, file_bytes, residency.as_mut_ptr()) };
    // SAFETY: address and length are the exact successful mmap result.
    let unmap_result = unsafe { libc::munmap(address, file_bytes) };
    if result != 0 {
        return Err(format!(
            "mincore failed: {}",
            std::io::Error::last_os_error()
        ));
    }
    if unmap_result != 0 {
        return Err(format!(
            "munmap failed: {}",
            std::io::Error::last_os_error()
        ));
    }
    Ok(residency.into_iter().map(|value| value & 1 == 1).collect())
}

#[cfg(test)]
mod tests {
    use super::C0dPreflightConfig;

    #[test]
    fn rejects_capability_authority() {
        let bytes = br#"{
          "schema_version":"c0d-wsl-preflight-development/0.1",
          "run_class":"DEVELOPMENT_ONLY",
          "contract_source_sha256":"x",
          "environment_class":"WSL2_UBUNTU_24_04",
          "capability_certificate_allowed":true,
          "expected":{
            "distribution_id":"ubuntu",
            "distribution_version_id":"24.04",
            "kernel_release_contains":"microsoft-standard-WSL2",
            "page_size":4096,
            "rootfs_magic":61267,
            "cgroup2_magic":1667723888,
            "required_controllers":["cpu","io","memory","pids"],
            "io_control_mode":"ROOT_ACCOUNTING_ONLY"
          },
          "limits":{
            "memory_high":"67108864",
            "memory_max":"134217728",
            "memory_swap_max":"0",
            "cpu_max":"50000 100000",
            "pids_max":"64"
          },
          "cache_probe":{"page_count":256,"issue_page":128,"issue_bytes":4096,"max_wait_ms":2000}
        }"#;
        assert!(C0dPreflightConfig::from_bytes(bytes).is_err());
    }
}

#[cfg(target_os = "linux")]
mod implementation {
    use crate::c0d_model::{C0D_PAGE_SIZE, C0dCacheConfig};
    use std::fs::{self, File, OpenOptions};
    use std::os::fd::AsRawFd;
    use std::path::{Path, PathBuf};
    use std::ptr;
    use std::thread;
    use std::time::Duration;

    pub struct LinuxMmap {
        pointer: *mut libc::c_void,
        length: usize,
    }

    impl LinuxMmap {
        pub fn map_read_only(path: &Path, length: usize) -> Result<Self, String> {
            let file = File::open(path)
                .map_err(|error| format!("cannot open mmap file {}: {error}", path.display()))?;
            let pointer = unsafe {
                libc::mmap(
                    ptr::null_mut(),
                    length,
                    libc::PROT_READ,
                    libc::MAP_SHARED,
                    file.as_raw_fd(),
                    0,
                )
            };
            if pointer == libc::MAP_FAILED {
                return Err(format!(
                    "mmap failed for {}: {}",
                    path.display(),
                    std::io::Error::last_os_error()
                ));
            }
            Ok(Self { pointer, length })
        }

        pub fn touch_page(&self, page_id: u32) -> Result<&[u8], String> {
            let start = usize::try_from(page_id)
                .map_err(|_| "page id conversion failed")?
                .checked_mul(C0D_PAGE_SIZE)
                .ok_or("page offset overflow")?;
            let end = start
                .checked_add(C0D_PAGE_SIZE)
                .ok_or("page offset overflow")?;
            if end > self.length {
                return Err(format!("page {page_id} exceeds mmap length"));
            }
            let page = unsafe {
                let pointer = self.pointer.cast::<u8>().add(start);
                ptr::read_volatile(pointer);
                std::slice::from_raw_parts(pointer, C0D_PAGE_SIZE)
            };
            Ok(page)
        }

        pub fn is_page_resident(&self, page_id: u32) -> Result<bool, String> {
            let offset = usize::try_from(page_id)
                .map_err(|_| "page id conversion failed")?
                .checked_mul(C0D_PAGE_SIZE)
                .ok_or("page offset overflow")?;
            if offset >= self.length {
                return Err("residency page exceeds mmap length".into());
            }
            let mut vector = [0u8; 1];
            let result = unsafe {
                libc::mincore(
                    self.pointer.cast::<u8>().add(offset).cast(),
                    C0D_PAGE_SIZE,
                    vector.as_mut_ptr(),
                )
            };
            if result != 0 {
                return Err(format!(
                    "mincore failed: {}",
                    std::io::Error::last_os_error()
                ));
            }
            Ok(vector[0] & 1 == 1)
        }

        pub fn resident_pages(&self) -> Result<usize, String> {
            let pages = self.length.div_ceil(C0D_PAGE_SIZE);
            let mut vector = vec![0u8; pages];
            let result = unsafe { libc::mincore(self.pointer, self.length, vector.as_mut_ptr()) };
            if result != 0 {
                return Err(format!(
                    "mincore failed: {}",
                    std::io::Error::last_os_error()
                ));
            }
            Ok(vector.iter().filter(|entry| **entry & 1 == 1).count())
        }
    }

    impl Drop for LinuxMmap {
        fn drop(&mut self) {
            unsafe {
                libc::munmap(self.pointer, self.length);
            }
        }
    }

    pub fn open_readahead_file(path: &Path) -> Result<File, String> {
        OpenOptions::new()
            .read(true)
            .open(path)
            .map_err(|error| format!("cannot open readahead file {}: {error}", path.display()))
    }

    pub fn issue_readahead(file: &File, page_id: u32) -> Result<(), String> {
        let offset = i64::from(page_id)
            .checked_mul(C0D_PAGE_SIZE as i64)
            .ok_or("readahead offset overflow")?;
        let result = unsafe { libc::readahead(file.as_raw_fd(), offset, C0D_PAGE_SIZE) };
        if result != 0 {
            return Err(format!(
                "readahead failed: {}",
                std::io::Error::last_os_error()
            ));
        }
        Ok(())
    }

    pub fn reset_file_cache(
        path: &Path,
        length: usize,
        config: &C0dCacheConfig,
    ) -> Result<usize, String> {
        let file = OpenOptions::new()
            .read(true)
            .open(path)
            .map_err(|error| format!("cannot open cache-reset file {}: {error}", path.display()))?;
        for attempt in 0..config.drop_retry_count {
            let result = unsafe {
                libc::posix_fadvise(
                    file.as_raw_fd(),
                    0,
                    length as i64,
                    libc::POSIX_FADV_DONTNEED,
                )
            };
            if result != 0 {
                return Err(format!("POSIX_FADV_DONTNEED failed with code {result}"));
            }
            thread::sleep(Duration::from_millis(config.drop_retry_delay_ms));
            let mapping = LinuxMmap::map_read_only(path, length)?;
            let resident = mapping.resident_pages()?;
            drop(mapping);
            if resident == config.required_resident_pages_after_drop {
                return Ok(resident);
            }
            if attempt + 1 == config.drop_retry_count {
                return Err(format!(
                    "cache reset left {resident} resident pages after {} attempts",
                    config.drop_retry_count
                ));
            }
        }
        Err("cache reset exhausted without an observation".into())
    }

    pub fn monotonic_raw_ns() -> Result<u64, String> {
        let mut timestamp = libc::timespec {
            tv_sec: 0,
            tv_nsec: 0,
        };
        let result = unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC_RAW, &mut timestamp) };
        if result != 0 || timestamp.tv_sec < 0 || timestamp.tv_nsec < 0 {
            return Err(format!(
                "CLOCK_MONOTONIC_RAW failed: {}",
                std::io::Error::last_os_error()
            ));
        }
        (timestamp.tv_sec as u64)
            .checked_mul(1_000_000_000)
            .and_then(|value| value.checked_add(timestamp.tv_nsec as u64))
            .ok_or("monotonic timestamp overflow".into())
    }

    #[derive(Clone, Copy, Debug, Default)]
    pub struct RusageSnapshot {
        pub user_ns: u64,
        pub system_ns: u64,
        pub max_rss_kib: u64,
    }

    pub fn process_rusage() -> Result<RusageSnapshot, String> {
        rusage(libc::RUSAGE_SELF)
    }

    pub fn thread_rusage() -> Result<RusageSnapshot, String> {
        rusage(libc::RUSAGE_THREAD)
    }

    fn rusage(who: libc::c_int) -> Result<RusageSnapshot, String> {
        let mut usage: libc::rusage = unsafe { std::mem::zeroed() };
        let result = unsafe { libc::getrusage(who, &mut usage) };
        if result != 0 {
            return Err(format!(
                "getrusage failed: {}",
                std::io::Error::last_os_error()
            ));
        }
        Ok(RusageSnapshot {
            user_ns: timeval_ns(usage.ru_utime)?,
            system_ns: timeval_ns(usage.ru_stime)?,
            max_rss_kib: u64::try_from(usage.ru_maxrss).map_err(|_| "negative maxrss")?,
        })
    }

    fn timeval_ns(value: libc::timeval) -> Result<u64, String> {
        if value.tv_sec < 0 || value.tv_usec < 0 {
            return Err("negative rusage time".into());
        }
        (value.tv_sec as u64)
            .checked_mul(1_000_000_000)
            .and_then(|base| base.checked_add(value.tv_usec as u64 * 1000))
            .ok_or("rusage time overflow".into())
    }

    #[derive(Clone, Copy, Debug, Default)]
    pub struct IoSnapshot {
        pub read_bytes: u64,
        pub write_bytes: u64,
        pub read_ios: u64,
        pub write_ios: u64,
    }

    pub fn root_io_snapshot() -> Result<IoSnapshot, String> {
        let text = fs::read_to_string("/sys/fs/cgroup/io.stat")
            .map_err(|error| format!("cannot read root io.stat: {error}"))?;
        let mut snapshot = IoSnapshot::default();
        for token in text.split_whitespace() {
            let Some((name, value)) = token.split_once('=') else {
                continue;
            };
            let Ok(value) = value.parse::<u64>() else {
                continue;
            };
            match name {
                "rbytes" => snapshot.read_bytes = snapshot.read_bytes.saturating_add(value),
                "wbytes" => snapshot.write_bytes = snapshot.write_bytes.saturating_add(value),
                "rios" => snapshot.read_ios = snapshot.read_ios.saturating_add(value),
                "wios" => snapshot.write_ios = snapshot.write_ios.saturating_add(value),
                _ => {}
            }
        }
        Ok(snapshot)
    }

    pub fn current_cgroup_dir() -> Result<PathBuf, String> {
        let text = fs::read_to_string("/proc/self/cgroup")
            .map_err(|error| format!("cannot read /proc/self/cgroup: {error}"))?;
        let relative = text
            .lines()
            .find_map(|line| line.strip_prefix("0::"))
            .ok_or("cannot find cgroup v2 membership")?;
        Ok(Path::new("/sys/fs/cgroup").join(relative.trim_start_matches('/')))
    }

    pub fn read_cgroup_u64(name: &str) -> Result<u64, String> {
        let path = current_cgroup_dir()?.join(name);
        let value = fs::read_to_string(&path)
            .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
        value
            .trim()
            .parse::<u64>()
            .map_err(|error| format!("invalid {}: {error}", path.display()))
    }
}

#[cfg(target_os = "linux")]
pub use implementation::*;

#[cfg(not(target_os = "linux"))]
mod non_linux {
    use crate::c0d_model::C0dCacheConfig;
    use std::fs::File;
    use std::path::{Path, PathBuf};

    pub struct LinuxMmap;
    impl Drop for LinuxMmap {
        fn drop(&mut self) {}
    }
    impl LinuxMmap {
        pub fn map_read_only(_: &Path, _: usize) -> Result<Self, String> {
            Err(not_linux())
        }
        pub fn touch_page(&self, _: u32) -> Result<&[u8], String> {
            Err(not_linux())
        }
        pub fn is_page_resident(&self, _: u32) -> Result<bool, String> {
            Err(not_linux())
        }
        pub fn resident_pages(&self) -> Result<usize, String> {
            Err(not_linux())
        }
    }
    #[derive(Clone, Copy, Debug, Default)]
    pub struct RusageSnapshot {
        pub user_ns: u64,
        pub system_ns: u64,
        pub max_rss_kib: u64,
    }
    #[derive(Clone, Copy, Debug, Default)]
    pub struct IoSnapshot {
        pub read_bytes: u64,
        pub write_bytes: u64,
        pub read_ios: u64,
        pub write_ios: u64,
    }
    fn not_linux() -> String {
        "C0-D Linux execution requires Linux".into()
    }
    pub fn open_readahead_file(_: &Path) -> Result<File, String> {
        Err(not_linux())
    }
    pub fn issue_readahead(_: &File, _: u32) -> Result<(), String> {
        Err(not_linux())
    }
    pub fn reset_file_cache(_: &Path, _: usize, _: &C0dCacheConfig) -> Result<usize, String> {
        Err(not_linux())
    }
    pub fn monotonic_raw_ns() -> Result<u64, String> {
        Err(not_linux())
    }
    pub fn process_rusage() -> Result<RusageSnapshot, String> {
        Err(not_linux())
    }
    pub fn thread_rusage() -> Result<RusageSnapshot, String> {
        Err(not_linux())
    }
    pub fn root_io_snapshot() -> Result<IoSnapshot, String> {
        Err(not_linux())
    }
    pub fn current_cgroup_dir() -> Result<PathBuf, String> {
        Err(not_linux())
    }
    pub fn read_cgroup_u64(_: &str) -> Result<u64, String> {
        Err(not_linux())
    }
}

#[cfg(not(target_os = "linux"))]
pub use non_linux::*;

#[cfg(all(test, target_os = "linux"))]
#[test]
fn read_two_pages_through_the_linux_interfaces() -> Result<(), String> {
    use crate::c0d_model::C0D_PAGE_SIZE as PAGE;
    use std::path::Path;

    // Use an ordinary file already in the checkout. No cgroup or cache reset is needed.
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("LICENSE");
    let expected = include_bytes!("../LICENSE");
    let mapping = LinuxMmap::map_read_only(&path, 2 * PAGE)?;
    issue_readahead(&open_readahead_file(&path)?, 1)?;
    // Neither syscall success nor residency tells us whether a read saved time.
    mapping.is_page_resident(0)?;
    assert_eq!(mapping.touch_page(0)?, &expected[..PAGE]);
    assert_eq!(mapping.touch_page(1)?, &expected[PAGE..2 * PAGE]);
    assert!(mapping.touch_page(2).is_err());
    assert!(mapping.is_page_resident(2).is_err());
    Ok(())
}

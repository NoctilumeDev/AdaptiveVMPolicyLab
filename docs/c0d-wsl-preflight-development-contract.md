# C0-D WSL environment preflight contract 0.1

Status: `ENVIRONMENT_PREFLIGHT / DEVELOPMENT_CANDIDATE`

This contract qualifies only one virtualized Linux development environment for constructing the C0-D runner. It does not compare Native and Adaptive arms and cannot establish latency benefit, non-regression, a CapabilityCertificate, A0 applicability, or runtime authority.

## Bound environment class

- Distribution name: `AdaptiveVMPolicyLab-Ubuntu-24.04`
- Distribution family: Ubuntu 24.04 LTS on WSL2
- Physical VHD location: `D:\WSL\AdaptiveVMPolicyLab-Ubuntu-24.04\ext4.vhdx`
- Linux work tree and experiment files: WSL ext4, not `/mnt/c` or `/mnt/d`
- Rust toolchain: exactly 1.100.1 with rustfmt and Clippy
- Default experiment user: `avmlab`; root is reserved for bounded setup, cgroup, and cache-control operations

The current `.wslconfig` networking settings are part of the host coordinate. This preflight does not add a global CPU or memory cap because that would also affect other WSL distributions. Effective experiment limits are applied to a transient child cgroup instead.

## Required Linux facts

- Linux kernel release identifies Microsoft WSL2.
- Root and probe files use ext4.
- Base page size is exactly 4096 bytes.
- cgroup v2 exposes `cpu`, `io`, `memory`, and `pids` controllers.
- A transient child cgroup applies the frozen memory, swap, CPU, and task limits.
- `CLOCK_MONOTONIC_RAW` is readable.
- The libc `readahead(2)` path can issue one 4096-byte request on an ext4 file.
- File-specific `POSIX_FADV_DONTNEED` cache preparation can remove the probe pages before readahead.
- The target page becomes resident within the frozen bounded observation interval.

`readahead(2)` returning successfully is not treated as proof of readiness. Readiness is checked independently with `mincore(2)` after issue.

## I/O control boundary

This WSL coordinate currently exposes root-level block-I/O accounting for the ext4 device, but the root cgroup does not enable `io` in `cgroup.subtree_control`; consequently `system.slice` child services do not expose `io.weight`.

The preflight therefore freezes:

```plaintext
io_control_mode = ROOT_ACCOUNTING_ONLY
```

This permits development observation of I/O and a single-workload signal search. It forbids claims of per-cgroup I/O enforcement, neighbor protection, or production non-regression. Enabling the root I/O controller globally is outside this preflight because it would alter the shared WSL VM boundary.

## Effective child limits

The preflight runner must execute inside a new transient systemd service with:

```plaintext
MemoryHigh    = 64 MiB
MemoryMax     = 128 MiB
MemorySwapMax = 0
CPUQuota      = 50%
TasksMax      = 64
User          = avmlab
```

These small values qualify limit plumbing only; they are not the future C0-D workload budget.

## Cache probe

The runner creates a new 1 MiB deterministic file inside its new output directory, flushes it, uses file-specific `POSIX_FADV_DONTNEED`, verifies zero resident pages, issues `readahead(fd, middle_page_offset, 4096)`, and polls `mincore(2)` for at most 2000 ms.

The complete resident-page vector is diagnostic. The gate requires only that the requested target page becomes resident. It does not assume the filesystem reads exactly one physical page and does not claim that a later demand would avoid all waiting.

## Qualification boundary

A preflight PASS means only that this exact WSL environment can host the next C0-D Development implementation. It does not authorize an effect experiment until the real workload size, request process, cache preparation, arm order, drain rule, cgroup budget, and interpretation rules are separately frozen.

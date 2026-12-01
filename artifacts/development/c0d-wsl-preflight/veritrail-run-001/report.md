# VeriTrail run `c0d-wsl-preflight-run-001`

- Execution status: `COMPLETED`
- Verdict: `PASS`
- Plan: `adaptive-vm-policy-lab-c0d-wsl-preflight@2`
- Plan SHA-256: `189c01250ce696b21d79f586faaf2b1ae5b0e369b36683f59bb4400d19a678c6`
- Baseline: `c0d-wsl2-ubuntu-24.04-ext4-preflight-v1` (`VALID`)
- Random seed: `0`
- Created at: `2026-12-01T10:07:55.379036Z`

## Reasons

- `ALL_DECISIVE_ASSERTIONS_PASSED` — All required evidence is present and every decisive assertion passed\.

## Assertions

| ID | Severity | Status | Actual | Expected |
| --- | --- | --- | --- | --- |
| suite\-passed | HARD | PASS | true | true |
| zero\-failures | HARD | PASS | 0 | 0 |
| nine\-gates | HARD | PASS | 9 | 9 |
| contract\-identity | HARD | PASS | true | true |
| platform\-identity | HARD | PASS | true | true |
| cgroup\-controllers | HARD | PASS | true | true |
| effective\-limits | HARD | PASS | true | true |
| io\-boundary | HARD | PASS | true | true |
| monotonic\-raw | HARD | PASS | true | true |
| file\-cache\-reset | HARD | PASS | true | true |
| readahead\-issue | HARD | PASS | true | true |
| readahead\-residency | HARD | PASS | true | true |

## Evidence

- `automated.test-summary` — `f5b24dc99fc87c65eec5d6d649927d0a86d87e7c089a0692d97590445f5b3c0a` (1073 bytes, redactions: 0)

## Evidence gaps and contamination

- None detected by the active deterministic rule set.

## Applicability boundary

- Subject: `{"id":"adaptive-vm-policy-lab-c0d-wsl-environment","source_ref":"787a70601528cb16e5909fec360cbae4a5886511","version":"0.1.0-development"}`
- Primary variable: `{"name":"qualification_candidate","role":"PRIMARY","source":"sealed C0-D WSL preflight plan","value":"c0d-wsl-environment-preflight-0.1"}`
- Load model: `{"duration_seconds":30,"total_requests":1}`
- Resource budget: `{"max_artifact_bytes":2097152,"memory_hard_mb":128,"memory_soft_mb":64}`
- Change scope: `{"consumers":["C0-D Linux preflight runner","VeriTrail Core 0.13.0"],"expected_blast_radius":"One WSL2 Ubuntu environment preflight only; no Native/Adaptive comparison or capability claim","level":"L2_CONTRACT","owner":"AdaptiveVMPolicyLab"}`

## Reproduction and cleanup

1. Check out source\_ref inside the WSL ext4 filesystem\.
2. Run Linux format, strict Clippy, and tests with Rust 1\.100\.1\.
3. Build the release preflight binary\.
4. Run it as avmlab inside the frozen transient systemd child cgroup\.
5. Seal and evaluate this plan with the emitted evidence\.

Cleanup:

1. Let systemd collect the transient service\.
2. Do not overwrite retained preflight output directories\.
3. Do not interpret a preflight PASS as workload benefit\.

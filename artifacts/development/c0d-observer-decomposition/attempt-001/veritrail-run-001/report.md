# VeriTrail run `c0d-observer-decomposition-development-run-001`

- Execution status: `COMPLETED`
- Verdict: `PASS`
- Plan: `adaptive-vm-policy-lab-c0d-observer-decomposition-development@1`
- Plan SHA-256: `1dd2e0599ba975cc7046faff7de7e2143d1ff6bd8d79ef90fb204895c6da88ea`
- Baseline: `c0d-observer-decomposition-wsl2-v1` (`VALID`)
- Random seed: `15111065706836454659`
- Created at: `2026-12-02T10:48:27.022641Z`

## Reasons

- `ALL_DECISIVE_ASSERTIONS_PASSED` — All required evidence is present and every decisive assertion passed\.

## Assertions

| ID | Severity | Status | Actual | Expected |
| --- | --- | --- | --- | --- |
| suite\-passed | HARD | PASS | true | true |
| zero\-failures | HARD | PASS | 0 | 0 |
| twelve\-arms | HARD | PASS | 12 | 12 |
| two\-worlds | HARD | PASS | 2 | 2 |
| measurement\-valid | HARD | PASS | true | true |
| independent\-reconciliation | HARD | PASS | true | true |
| correctness | HARD | PASS | true | true |
| cache\-boundary | HARD | PASS | true | true |
| observer\-only\-semantics | HARD | PASS | true | true |
| no\-actions\-issued | HARD | PASS | true | true |
| arm\-semantics | HARD | PASS | true | true |
| diagnostic\-only | HARD | PASS | true | true |
| no\-capability | HARD | PASS | false | false |

## Evidence

- `automated.test-summary` — `024961032da101acc31f075e04d44c015927d4c541ca681913a657e3ff727fc3` (3931 bytes, redactions: 0)

## Evidence gaps and contamination

- None detected by the active deterministic rule set.

## Applicability boundary

- Subject: `{"id":"adaptive-vm-policy-lab-c0d-observer-decomposition","source_ref":"c09e04f7c69afaad27ce70b1211e20d1583fd3c5","version":"0.1.0-development"}`
- Primary variable: `{"name":"background_work_mode","role":"PRIMARY","source":"sealed C0-D observer decomposition plan","value":"NATIVE_VS_OBSERVER_ONLY_VS_SHADOW"}`
- Load model: `{"duration_seconds":1440,"total_requests":147456}`
- Resource budget: `{"max_artifact_bytes":8388608,"memory_hard_mb":128,"memory_soft_mb":96}`
- Change scope: `{"consumers":["C0-D mmap worker","bounded observer channel","fixed background policy thread","C0-D observer diagnostic reconciler","VeriTrail Core 0.13.0"],"expected_blast_radius":"One fixed WSL2 Development mechanism diagnostic; no tuning, Confirmation, capability, A0, inline execution, readahead action, neighbor-protection, bare-metal, or production claim","level":"L2_CONTRACT","owner":"AdaptiveVMPolicyLab"}`

## Reproduction and cleanup

1. Check out the exact subject source on the WSL ext4 filesystem\.
2. Run Linux format, strict Clippy, all tests, release build, shell syntax, and independent reconciler syntax checks with Rust 1\.100\.1 and Python 3\.
3. Prepare the deterministic dataset and verify its bound digest\.
4. Run all twelve arms in the frozen transient cgroups and order\.
5. Run Rust reconciliation and the independent Python reconciliation\.
6. Evaluate the emitted evidence against this sealed plan\.

Cleanup:

1. Let systemd collect every transient arm service\.
2. Retain all failed and completed attempt identities without overwriting them\.
3. Do not tune against this diagnostic or interpret a mechanism label as a CapabilityCertificate\.

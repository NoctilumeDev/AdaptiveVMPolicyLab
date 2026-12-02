# VeriTrail run `c0d-sidecar-decomposition-development-run-001`

- Execution status: `COMPLETED`
- Verdict: `PASS`
- Plan: `adaptive-vm-policy-lab-c0d-sidecar-decomposition-development@1`
- Plan SHA-256: `cd703a827794933634260e6f84047e67b977c0780632e3dd3e41564747480866`
- Baseline: `c0d-sidecar-decomposition-wsl2-v1` (`VALID`)
- Random seed: `15111065706836454659`
- Created at: `2026-12-02T09:54:12.235194Z`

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
| shadow\-suppression | HARD | PASS | true | true |
| arm\-semantics | HARD | PASS | true | true |
| diagnostic\-only | HARD | PASS | true | true |
| no\-capability | HARD | PASS | false | false |

## Evidence

- `automated.test-summary` — `e538b80ac01a0cfc07af1c53618d03b946c08db7a7e3692bc88f9030c8196abb` (3402 bytes, redactions: 0)

## Evidence gaps and contamination

- None detected by the active deterministic rule set.

## Applicability boundary

- Subject: `{"id":"adaptive-vm-policy-lab-c0d-sidecar-decomposition","source_ref":"c51e2698f3948bd7271fe48dd84f4edffd0f211c","version":"0.1.0-development"}`
- Primary variable: `{"name":"action_mode","role":"PRIMARY","source":"sealed C0-D sidecar decomposition plan","value":"NATIVE_VS_SHADOW_VS_ADAPTIVE"}`
- Load model: `{"duration_seconds":1440,"total_requests":147456}`
- Resource budget: `{"max_artifact_bytes":8388608,"memory_hard_mb":128,"memory_soft_mb":96}`
- Change scope: `{"consumers":["C0-D mmap worker","fixed sidecar policy","C0-D sidecar diagnostic reconciler","VeriTrail Core 0.13.0"],"expected_blast_radius":"One fixed WSL2 Development mechanism diagnostic; no tuning, Confirmation, capability, A0, inline execution, neighbor-protection, bare-metal, or production claim","level":"L2_CONTRACT","owner":"AdaptiveVMPolicyLab"}`

## Reproduction and cleanup

1. Check out the exact subject source on the WSL ext4 filesystem\.
2. Run Linux format, strict Clippy, all tests, release build, and shell syntax checks with Rust 1\.100\.1\.
3. Prepare the deterministic dataset and verify its bound digest\.
4. Run all twelve arms in the frozen transient cgroups and order\.
5. Run Rust reconciliation and the independent Python reconciliation\.
6. Evaluate the emitted evidence against this sealed plan\.

Cleanup:

1. Let systemd collect every transient arm service\.
2. Retain all failed and completed attempt identities without overwriting them\.
3. Do not tune against this diagnostic or interpret a mechanism label as a CapabilityCertificate\.

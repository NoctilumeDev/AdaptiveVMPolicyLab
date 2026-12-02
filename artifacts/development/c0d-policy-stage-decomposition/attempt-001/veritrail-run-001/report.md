# VeriTrail run `c0d-policy-stage-decomposition-development-run-001`

- Execution status: `COMPLETED`
- Verdict: `PASS`
- Plan: `adaptive-vm-policy-lab-c0d-policy-stage@2`
- Plan SHA-256: `70b3bafbf92d4878878d501b343761d37bc2a724c954c1abd1b09690c464f8fd`
- Baseline: `c0d-policy-stage-decomposition-wsl2-v1` (`VALID`)
- Random seed: `15111065706836454659`
- Created at: `2026-12-02T12:26:03.586903Z`

## Reasons

- `ALL_DECISIVE_ASSERTIONS_PASSED` — All required evidence is present and every decisive assertion passed\.

## Assertions

| ID | Severity | Status | Actual | Expected |
| --- | --- | --- | --- | --- |
| suite\-passed | HARD | PASS | true | true |
| zero\-failures | HARD | PASS | 0 | 0 |
| sixteen\-arms | HARD | PASS | 16 | 16 |
| two\-worlds | HARD | PASS | 2 | 2 |
| measurement\-valid | HARD | PASS | true | true |
| independent\-reconciliation | HARD | PASS | true | true |
| correctness | HARD | PASS | true | true |
| cache\-boundary | HARD | PASS | true | true |
| observer\-only\-semantics | HARD | PASS | true | true |
| learn\-only\-semantics | HARD | PASS | true | true |
| no\-actions\-issued | HARD | PASS | true | true |
| arm\-semantics | HARD | PASS | true | true |
| diagnostic\-only | HARD | PASS | true | true |
| no\-capability | HARD | PASS | false | false |

## Evidence

- `automated.test-summary` — `37e2710a1eaa512029ca7267dd2221bf3be2d69b854fbe4c153bca26c3b0a51c` (6741 bytes, redactions: 0)

## Evidence gaps and contamination

- None detected by the active deterministic rule set.

## Applicability boundary

- Subject: `{"id":"adaptive-vm-policy-lab-c0d-policy-stage-decomposition","source_ref":"b1ab5e0b27d7189c92d5828ba1a7d4467c899db6","version":"0.1.0-development"}`
- Primary variable: `{"name":"background_work_mode","role":"PRIMARY","source":"sealed C0-D policy-stage decomposition plan","value":"NATIVE_VS_OBSERVER_ONLY_VS_LEARN_ONLY_VS_SHADOW"}`
- Load model: `{"duration_seconds":1920,"total_requests":196608}`
- Resource budget: `{"max_artifact_bytes":8388608,"memory_hard_mb":128,"memory_soft_mb":96}`
- Change scope: `{"consumers":["C0-D mmap worker","bounded observer channel","fixed background policy thread","cumulative first-order Grid","C0-D policy-stage diagnostic reconciler","VeriTrail Core 0.13.0"],"expected_blast_radius":"One fixed WSL2 Development mechanism diagnostic; no tuning, Confirmation, capability, A0, inline execution, readahead action, neighbor-protection, bare-metal, or production claim","level":"L2_CONTRACT","owner":"AdaptiveVMPolicyLab"}`

## Reproduction and cleanup

1. Check out the exact subject source on the WSL ext4 filesystem\.
2. Run Linux format, strict Clippy, all tests, release build, shell syntax, and independent reconciler syntax checks with Rust 1\.100\.1 and Python 3\.
3. Prepare the deterministic dataset and verify its bound digest\.
4. Run all sixteen arms in the frozen transient cgroups and order\.
5. Run Rust reconciliation and the independent Python reconciliation\.
6. Evaluate the emitted evidence against this sealed plan\.

Cleanup:

1. Let systemd collect every transient arm service\.
2. Retain all failed and completed attempt identities without overwriting them\.
3. Do not tune against this diagnostic or interpret a mechanism label as a CapabilityCertificate\.

# VeriTrail run `c0d-native-adaptive-development-run-001`

- Execution status: `COMPLETED`
- Verdict: `INCONCLUSIVE`
- Plan: `adaptive-vm-policy-lab-c0d-native-adaptive-development@2`
- Plan SHA-256: `cbcc1bc85896fb9ca39c8670fe7c6ecdc3593be5df140254583e346c83236b7d`
- Baseline: `c0d-native-linux-wsl2-v1` (`VALID`)
- Random seed: `15111065706836454659`
- Created at: `2026-12-02T09:02:42.238968Z`

## Reasons

- `CAUSAL_ATTRIBUTION_BLOCKED` — 1 variable, evidence\-integrity, or baseline issue\(s\) block attribution\.

## Assertions

| ID | Severity | Status | Actual | Expected |
| --- | --- | --- | --- | --- |
| suite\-passed | HARD | PASS | true | true |
| zero\-failures | HARD | PASS | 0 | 0 |
| eight\-arms | HARD | PASS | 8 | 8 |
| two\-worlds | HARD | PASS | 2 | 2 |
| measurement\-valid | HARD | PASS | true | true |
| independent\-reconciliation | HARD | PASS | true | true |
| correctness | HARD | PASS | true | true |
| cache\-boundary | HARD | PASS | true | true |
| development\-only | HARD | PASS | true | true |
| no\-capability | HARD | PASS | false | false |

## Evidence

- `automated.test-summary` — `e090146a4f960c80aadf98d459d153a8c539ac8871b192039cb87c300e7728a1` (1772 bytes, redactions: 0)

## Evidence gaps and contamination

- `UNKNOWN_VARIABLE` — Observed variable 'source\_ref' was not declared by the sealed plan\.

## Applicability boundary

- Subject: `{"id":"adaptive-vm-policy-lab-c0d-fixed-prefetch-layer","source_ref":"58c0f23fd84982c6beff2665e1e44716ab67378d","version":"0.2.0-development"}`
- Primary variable: `{"name":"adaptive_prefetch_layer","role":"PRIMARY","source":"sealed C0-D Development plan","value":"OFF_VS_FIXED_P1_ABSTENTION_CUMULATIVE_ON"}`
- Load model: `{"duration_seconds":960,"total_requests":98304}`
- Resource budget: `{"max_artifact_bytes":4194304,"memory_hard_mb":128,"memory_soft_mb":96}`
- Change scope: `{"consumers":["C0-D mmap worker","fixed adaptive sidecar","VeriTrail Core 0.13.0"],"expected_blast_radius":"One fixed WSL2 Development comparison; no Confirmation, capability, A0, neighbor-protection, or production claim","level":"L2_CONTRACT","owner":"AdaptiveVMPolicyLab"}`

## Reproduction and cleanup

1. Check out the exact subject source on the WSL ext4 filesystem\.
2. Run Linux format, strict Clippy, all tests, and release build with Rust 1\.100\.1\.
3. Prepare the deterministic dataset and verify its bound digest\.
4. Run all eight arms in the frozen transient cgroups and order\.
5. Run Rust reconciliation and the independent Python reconciliation\.
6. Evaluate the emitted evidence against this sealed plan\.

Cleanup:

1. Let systemd collect every transient arm service\.
2. Retain all failed and completed attempt identities without overwriting them\.
3. Do not interpret a Development classification as a CapabilityCertificate or deployment authorization\.

# VeriTrail run `m3-feedback-retention-e0-run-001`

- Execution status: `COMPLETED`
- Verdict: `PASS`
- Plan: `adaptive-vm-policy-lab-m3-feedback-retention-e0@1`
- Plan SHA-256: `0418c47b7bdd9595d318d4da3d22217b7aa5e0fa818dacf141f66e0022568f4f`
- Baseline: `m3-feedback-retention-phase-shift-v1` (`VALID`)
- Random seed: `0`
- Created at: `2026-12-01T05:46:30.700601Z`

## Reasons

- `ALL_DECISIVE_ASSERTIONS_PASSED` — All required evidence is present and every decisive assertion passed\.

## Assertions

| ID | Severity | Status | Actual | Expected |
| --- | --- | --- | --- | --- |
| suite\-passed | HARD | PASS | true | true |
| zero\-failures | HARD | PASS | 0 | 0 |
| eight\-gates | HARD | PASS | 8 | 8 |
| m0\-regression | HARD | PASS | true | true |
| deterministic\-replay | HARD | PASS | true | true |
| future\-isolation | HARD | PASS | true | true |
| independent\-reconciliation | HARD | PASS | true | true |
| window\-expiry | HARD | PASS | true | true |
| demand\-feedback\-identity | HARD | PASS | true | true |
| ledger\-integrity | HARD | PASS | true | true |
| reference\-boundary | HARD | PASS | true | true |

## Evidence

- `automated.test-summary` — `0cfebac0045710b28b639d873fa8643cbed7a1ab4aa4af00ad03735492b5124a` (757 bytes, redactions: 0)

## Evidence gaps and contamination

- None detected by the active deterministic rule set.

## Applicability boundary

- Subject: `{"id":"adaptive-vm-policy-lab-m3-feedback-harness","source_ref":"9de4462ed850de4c86568ce2aa11b6a451c148df","version":"0.1.0-development"}`
- Primary variable: `{"name":"qualification_candidate","role":"PRIMARY","source":"sealed M3 E0 plan","value":"m3-feedback-retention-harness-0.1"}`
- Load model: `{"duration_seconds":60,"total_requests":1}`
- Resource budget: `{"max_artifact_bytes":5242880,"memory_hard_mb":2048,"memory_soft_mb":1024}`
- Change scope: `{"consumers":["M3 E0 runner","Development M3 runner","VeriTrail Core 0.13.0"],"expected_blast_radius":"M3 Feedback retention witness and affected qualification only","level":"L2_CONTRACT","owner":"AdaptiveVMPolicyLab"}`

## Reproduction and cleanup

1. Check out source\_ref\.
2. Run Rust gates\.
3. Run m3\_e0\_qualify against the exact config\.
4. Seal and evaluate this plan\.

Cleanup:

1. Do not overwrite retained M3 outputs\.
2. Preserve failed attempts\.

# VeriTrail run `m1-predictor-e0-run-001`

- Execution status: `COMPLETED`
- Verdict: `PASS`
- Plan: `adaptive-vm-policy-lab-m1-predictor-e0@1`
- Plan SHA-256: `e5c7517873ad0b43e2db6554bbba2c6af968825948eef19a1ef490ee7e8d4394`
- Baseline: `m1-context-resolvable-ambiguity-v1` (`VALID`)
- Random seed: `0`
- Created at: `2026-12-01T05:20:49.994707Z`

## Reasons

- `ALL_DECISIVE_ASSERTIONS_PASSED` — All required evidence is present and every decisive assertion passed\.

## Assertions

| ID | Severity | Status | Actual | Expected |
| --- | --- | --- | --- | --- |
| m1\-suite\-passed | HARD | PASS | true | true |
| m1\-zero\-failures | HARD | PASS | 0 | 0 |
| m1\-seven\-gates | HARD | PASS | 7 | 7 |
| m1\-m0\-regression | HARD | PASS | true | true |
| m1\-deterministic\-replay | HARD | PASS | true | true |
| m1\-future\-isolation | HARD | PASS | true | true |
| m1\-independent\-reconciliation | HARD | PASS | true | true |
| m1\-representation\-witness | HARD | PASS | true | true |
| m1\-ledger\-integrity | HARD | PASS | true | true |
| m1\-reference\-boundary | HARD | PASS | true | true |

## Evidence

- `automated.test-summary` — `c3c09289249d9e756064b02c81322d2f27a286910970bee5969898ef6a79386b` (726 bytes, redactions: 0)

## Evidence gaps and contamination

- None detected by the active deterministic rule set.

## Applicability boundary

- Subject: `{"id":"adaptive-vm-policy-lab-m1-predictor-harness","source_ref":"1a7ce1b7d0f9b693b5eef4bbfbfdec6ed14336e8","version":"0.1.0-development"}`
- Primary variable: `{"name":"qualification_candidate","role":"PRIMARY","source":"sealed M1 E0 plan","value":"m1-predictor-harness-0.1"}`
- Load model: `{"duration_seconds":60,"total_requests":1}`
- Resource budget: `{"max_artifact_bytes":5242880,"memory_hard_mb":2048,"memory_soft_mb":1024}`
- Change scope: `{"consumers":["M1 E0 runner","Development M1 gate","VeriTrail Core 0.13.0"],"expected_blast_radius":"M1 P1-versus-P2 development witness and affected qualification only","level":"L2_CONTRACT","owner":"AdaptiveVMPolicyLab"}`

## Reproduction and cleanup

1. Check out source\_ref\.
2. Run Rust gates\.
3. Run m1\_e0\_qualify against the exact config\.
4. Seal this plan and evaluate the generated evidence\.

Cleanup:

1. Do not overwrite retained M1 outputs\.
2. Preserve failed attempts\.

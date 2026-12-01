# VeriTrail run `m3-b1-burst-reversal-e0-run-002`

- Execution status: `COMPLETED`
- Verdict: `PASS`
- Plan: `adaptive-vm-policy-lab-m3-b1-burst-reversal-e0@2`
- Plan SHA-256: `d16d1f6c33ac90c7a1874f16c477ae93a6e25d28e266e58d76a0d0e651e67309`
- Baseline: `m3-b1-burst-reversal-v1` (`VALID`)
- Random seed: `0`
- Created at: `2026-12-01T06:01:51.026301Z`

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

- `automated.test-summary` — `d628802f8c745903c63d30fb3613594bccfe36a3171663517e6ef18c74309fff` (757 bytes, redactions: 0)

## Evidence gaps and contamination

- None detected by the active deterministic rule set.

## Applicability boundary

- Subject: `{"id":"adaptive-vm-policy-lab-m3-feedback-harness","source_ref":"4eca0dc13fd6e53379ed16bb764e723b4265db2c","version":"0.1.0-development"}`
- Primary variable: `{"name":"qualification_candidate","role":"PRIMARY","source":"sealed M3 B1 E0 plan","value":"m3-feedback-retention-harness-0.1"}`
- Load model: `{"duration_seconds":60,"total_requests":1}`
- Resource budget: `{"max_artifact_bytes":8388608,"memory_hard_mb":2048,"memory_soft_mb":1024}`
- Change scope: `{"consumers":["M3 E0 runner","Development M3 runner","VeriTrail Core 0.13.0"],"expected_blast_radius":"One additional M3 deterministic World and its affected qualification only","level":"L2_CONTRACT","owner":"AdaptiveVMPolicyLab"}`

## Reproduction and cleanup

1. Check out source\_ref\.
2. Run Rust gates\.
3. Run m3\_e0\_qualify against the exact B1 config\.
4. Seal and evaluate this plan\.

Cleanup:

1. Do not overwrite retained B1 outputs\.
2. Preserve failed attempts\.

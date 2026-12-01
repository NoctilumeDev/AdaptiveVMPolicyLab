# VeriTrail run `m3-b1-burst-reversal-e0-run-001`

- Execution status: `COMPLETED`
- Verdict: `PASS`
- Plan: `adaptive-vm-policy-lab-m3-b1-burst-reversal-e0@1`
- Plan SHA-256: `f9fd2a63c7183887d3d413f0bede62a5b1d560d6b0787102b9d36b173a414a18`
- Baseline: `m3-b1-burst-reversal-v1` (`VALID`)
- Random seed: `0`
- Created at: `2026-12-01T05:54:47.890330Z`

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

- `automated.test-summary` — `6ff7bd9f36055b59647fd762f9e080c842eff0bb1f9738f512028ba47fe431a5` (757 bytes, redactions: 0)

## Evidence gaps and contamination

- None detected by the active deterministic rule set.

## Applicability boundary

- Subject: `{"id":"adaptive-vm-policy-lab-m3-feedback-harness","source_ref":"a243186d9647cf16edc085a49e147d8c31b41e1a","version":"0.1.0-development"}`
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

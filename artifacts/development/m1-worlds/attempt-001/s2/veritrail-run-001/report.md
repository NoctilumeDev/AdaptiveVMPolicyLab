# VeriTrail run `m1-world-s2-e0-run-001`

- Execution status: `COMPLETED`
- Verdict: `INCONCLUSIVE`
- Plan: `adaptive-vm-policy-lab-m1-world-s2-e0@1`
- Plan SHA-256: `b32547b711ce877ca989d42ecabe23c54e53cec4cf0581cf53868d6dd6803abd`
- Baseline: `m1-s2-frozen-phase-shift-v1` (`VALID`)
- Random seed: `0`
- Created at: `2026-12-01T05:31:48.958668Z`

## Reasons

- `CAUSAL_ATTRIBUTION_BLOCKED` — 1 variable, evidence\-integrity, or baseline issue\(s\) block attribution\.

## Assertions

| ID | Severity | Status | Actual | Expected |
| --- | --- | --- | --- | --- |
| suite\-passed | HARD | PASS | true | true |
| zero\-failures | HARD | PASS | 0 | 0 |
| seven\-gates | HARD | PASS | 7 | 7 |
| m0\-regression | HARD | PASS | true | true |
| future\-isolation | HARD | PASS | true | true |
| independent\-reconciliation | HARD | PASS | true | true |
| representation\-witness | HARD | PASS | true | true |
| reference\-boundary | HARD | PASS | true | true |

## Evidence

- `automated.test-summary` — `20eae1e507d307cfbfeae63b1dfd55db6057760fc9f558122fe94bfbcee470ce` (726 bytes, redactions: 0)

## Evidence gaps and contamination

- `UNKNOWN_VARIABLE` — Observed variable 'run\_class' was not declared by the sealed plan\.

## Applicability boundary

- Subject: `{"id":"adaptive-vm-policy-lab-m1-predictor-harness","source_ref":"3b93c4dafa607ea96452cc24ae45c04863a4bdd6","version":"0.1.1-development-worlds"}`
- Primary variable: `{"name":"qualification_candidate","role":"PRIMARY","source":"sealed S2 E0 plan","value":"m1-predictor-harness-s2"}`
- Load model: `{"duration_seconds":60,"total_requests":1}`
- Resource budget: `{"max_artifact_bytes":5242880,"memory_hard_mb":2048,"memory_soft_mb":1024}`
- Change scope: `{"consumers":["M1 E0 runner","Development M1 runner","VeriTrail Core 0.13.0"],"expected_blast_radius":"M1 S2 World qualification only","level":"L2_CONTRACT","owner":"AdaptiveVMPolicyLab"}`

## Reproduction and cleanup

1. Check out source\_ref\.
2. Run M1 E0 against S2\.
3. Seal and evaluate this plan\.

Cleanup:

1. Do not overwrite retained outputs\.
2. Preserve failed attempts\.

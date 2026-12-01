# VeriTrail run `m0-feedback-e0-attempt-001`

- Execution status: `COMPLETED`
- Verdict: `PASS`
- Plan: `adaptive-vm-policy-lab-m0-feedback-e0@1`
- Plan SHA-256: `b0eac673678a4234d641a05f8dfd7b4abbcadcf60f1e90843208da7922140c1d`
- Baseline: `m0-feedback-development-config-v1` (`VALID`)
- Random seed: `0`
- Created at: `2026-12-01T04:47:42.244546Z`

## Reasons

- `ALL_DECISIVE_ASSERTIONS_PASSED` — All required evidence is present and every decisive assertion passed\.

## Assertions

| ID | Severity | Status | Actual | Expected |
| --- | --- | --- | --- | --- |
| feedback\-e0\-suite\-passed | HARD | PASS | true | true |
| feedback\-e0\-zero\-failures | HARD | PASS | 0 | 0 |
| feedback\-e0\-eight\-gates | HARD | PASS | 8 | 8 |
| feedback\-e0\-baseline\-regression | HARD | PASS | true | true |
| feedback\-e0\-future\-isolation | HARD | PASS | true | true |
| feedback\-e0\-independent\-reconciliation | HARD | PASS | true | true |
| feedback\-e0\-generation\-identity | HARD | PASS | true | true |
| feedback\-e0\-maximum\-generation | HARD | PASS | true | true |

## Evidence

- `automated.test-summary` — `8f082355128c3f27c55be296795038df751e8154cb68e31e7b55c49917e18f20` (682 bytes, redactions: 0)

## Evidence gaps and contamination

- None detected by the active deterministic rule set.

## Applicability boundary

- Subject: `{"id":"adaptive-vm-policy-lab-m0-feedback-harness","source_ref":"5cf066ea57acb5e8fffa125d6070b1e0f7e9a9ac","version":"0.1.0-development"}`
- Primary variable: `{"name":"qualification_candidate","role":"PRIMARY","source":"sealed Feedback E0 plan","value":"m0-feedback-harness-0.1"}`
- Load model: `{"duration_seconds":60,"total_requests":1}`
- Resource budget: `{"max_artifact_bytes":5242880,"memory_hard_mb":2048,"memory_soft_mb":1024}`
- Change scope: `{"consumers":["Feedback E0 runner","Development E2 gate","VeriTrail Core 0.13.0"],"expected_blast_radius":"Feedback generation path and its affected M0 qualification only","level":"L2_CONTRACT","owner":"AdaptiveVMPolicyLab"}`

## Reproduction and cleanup

1. Check out the subject source\_ref\.
2. Run formatting, strict Clippy, and all Rust tests\.
3. Run feedback\_e0\_qualify against the exact config bytes\.
4. Seal this plan with VeriTrail Core 0\.13\.0 and evaluate the generated evidence\.

Cleanup:

1. Do not overwrite retained Feedback E0 output directories\.
2. Preserve any failed evidence\-admission or qualification attempt\.

# VeriTrail run `m0-world-t3-e0-run-001`

- Execution status: `COMPLETED`
- Verdict: `PASS`
- Plan: `adaptive-vm-policy-lab-m0-world-t3-e0@1`
- Plan SHA-256: `00d70f6acc96c99886012f850a6b773a3aa735beed00fbac3352cc90e51d0397`
- Baseline: `m0-world-t3-ambiguity-v1` (`VALID`)
- Random seed: `0`
- Created at: `2026-12-01T05:06:26.211219Z`

## Reasons

- `ALL_DECISIVE_ASSERTIONS_PASSED` — All required evidence is present and every decisive assertion passed\.

## Assertions

| ID | Severity | Status | Actual | Expected |
| --- | --- | --- | --- | --- |
| suite\-passed | HARD | PASS | true | true |
| zero\-failures | HARD | PASS | 0 | 0 |
| six\-gates | HARD | PASS | 6 | 6 |
| prior\-regression | HARD | PASS | true | true |
| future\-isolation | HARD | PASS | true | true |
| independent\-reconciliation | HARD | PASS | true | true |
| cross\-arm\-knowledge | HARD | PASS | true | true |
| cold\-start\-mapping | HARD | PASS | true | true |

## Evidence

- `automated.test-summary` — `fe6b37a104ce9207285e58965bfafb1faa1a094ed462aabf6c3a7f4cb8f41fc6` (718 bytes, redactions: 0)

## Evidence gaps and contamination

- None detected by the active deterministic rule set.

## Applicability boundary

- Subject: `{"id":"adaptive-vm-policy-lab-m0-composition-harness","source_ref":"cbff01a0c5d866c468de114e03c4c5af1ce011cf","version":"0.1.0-development-world-matrix"}`
- Primary variable: `{"name":"qualification_candidate","role":"PRIMARY","source":"sealed T3 E0 plan","value":"m0-composition-harness-world-t3"}`
- Load model: `{"duration_seconds":60,"total_requests":1}`
- Resource budget: `{"max_artifact_bytes":5242880,"memory_hard_mb":2048,"memory_soft_mb":1024}`
- Change scope: `{"consumers":["Composition E0 runner","Development E3 gate","VeriTrail Core 0.13.0"],"expected_blast_radius":"T3 World qualification only","level":"L2_CONTRACT","owner":"AdaptiveVMPolicyLab"}`

## Reproduction and cleanup

1. Check out source\_ref\.
2. Run Rust gates\.
3. Run composition\_e0\_qualify against the exact config\.
4. Seal this plan and evaluate the generated evidence\.

Cleanup:

1. Do not overwrite retained output directories\.
2. Preserve failed attempts\.

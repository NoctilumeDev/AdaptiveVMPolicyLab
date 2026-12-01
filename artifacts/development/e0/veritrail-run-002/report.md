# VeriTrail run `m0-e0-attempt-002`

- Execution status: `COMPLETED`
- Verdict: `PASS`
- Plan: `adaptive-vm-policy-lab-m0-e0@2`
- Plan SHA-256: `19e1f83b06520c33b62fbb57f17ecfe057532fa9495719bc88826d95d7cd2227`
- Baseline: `m0-development-config-v1` (`VALID`)
- Random seed: `0`
- Created at: `2026-12-01T04:32:11.299302Z`

## Reasons

- `ALL_DECISIVE_ASSERTIONS_PASSED` — All required evidence is present and every decisive assertion passed\.

## Assertions

| ID | Severity | Status | Actual | Expected |
| --- | --- | --- | --- | --- |
| e0\-suite\-passed | HARD | PASS | true | true |
| e0\-has\-zero\-failures | HARD | PASS | 0 | 0 |
| e0\-ran\-all\-nine\-gates | HARD | PASS | 9 | 9 |
| e0\-passed\-all\-nine\-gates | HARD | PASS | 9 | 9 |
| e0\-deterministic\-replay | HARD | PASS | true | true |
| e0\-future\-isolation | HARD | PASS | true | true |
| e0\-independent\-reconciliation | HARD | PASS | true | true |

## Evidence

- `automated.test-summary` — `97022db869a6c1fe8cfb782374fc592ba563a934095b2fd64ba82f681cbc51e6` (612 bytes, redactions: 0)

## Evidence gaps and contamination

- None detected by the active deterministic rule set.

## Applicability boundary

- Subject: `{"id":"adaptive-vm-policy-lab-m0-harness","source_ref":"27f1b2d33dbb0ddca8b1f17b10b72da5d19ba8cb","version":"0.1.0-development"}`
- Primary variable: `{"name":"qualification_candidate","role":"PRIMARY","source":"sealed E0 plan","value":"m0-harness-0.1-attempt-002"}`
- Load model: `{"duration_seconds":60,"total_requests":1}`
- Resource budget: `{"max_artifact_bytes":5242880,"memory_hard_mb":2048,"memory_soft_mb":1024}`
- Change scope: `{"consumers":["E0 runner","Development E1 gate","VeriTrail Core 0.13.0"],"expected_blast_radius":"M0 development harness qualification only","level":"L2_CONTRACT","owner":"AdaptiveVMPolicyLab"}`

## Reproduction and cleanup

1. Check out the subject source\_ref\.
2. Run cargo fmt \-\-check, strict Clippy, and cargo test \-\-all\-targets\.
3. Run e0\_qualify against the exact config bytes and retain its new output directory\.
4. Seal this plan with VeriTrail Core 0\.13\.0 and evaluate the generated evidence\.

Cleanup:

1. Do not overwrite retained E0 output directories\.
2. Remove only ignored build caches after recording their non\-authoritative status\.

# VeriTrail run `m0-composition-e0-attempt-001`

- Execution status: `COMPLETED`
- Verdict: `PASS`
- Plan: `adaptive-vm-policy-lab-m0-composition-e0@1`
- Plan SHA-256: `2657a684162a178b2e09c641e169a4133b0e87156e6ea5a7b19777ccd2b89b88`
- Baseline: `m0-composition-development-config-v1` (`VALID`)
- Random seed: `0`
- Created at: `2026-12-01T04:54:55.181301Z`

## Reasons

- `ALL_DECISIVE_ASSERTIONS_PASSED` — All required evidence is present and every decisive assertion passed\.

## Assertions

| ID | Severity | Status | Actual | Expected |
| --- | --- | --- | --- | --- |
| composition\-e0\-suite\-passed | HARD | PASS | true | true |
| composition\-e0\-zero\-failures | HARD | PASS | 0 | 0 |
| composition\-e0\-six\-gates | HARD | PASS | 6 | 6 |
| composition\-e0\-prior\-regression | HARD | PASS | true | true |
| composition\-e0\-cross\-arm\-knowledge | HARD | PASS | true | true |
| composition\-e0\-cold\-start\-mapping | HARD | PASS | true | true |

## Evidence

- `automated.test-summary` — `4a45dce3e24bdc24a66c280616e01aa5c9890c7e43b57228be66e50ddc19e924` (718 bytes, redactions: 0)

## Evidence gaps and contamination

- None detected by the active deterministic rule set.

## Applicability boundary

- Subject: `{"id":"adaptive-vm-policy-lab-m0-composition-harness","source_ref":"bee4050a6d0db90577dc2dd480baee7472c2168a","version":"0.1.0-development"}`
- Primary variable: `{"name":"qualification_candidate","role":"PRIMARY","source":"sealed Composition E0 plan","value":"m0-composition-harness-0.1"}`
- Load model: `{"duration_seconds":60,"total_requests":1}`
- Resource budget: `{"max_artifact_bytes":5242880,"memory_hard_mb":2048,"memory_soft_mb":1024}`
- Change scope: `{"consumers":["Composition E0 runner","Development E3 gate","VeriTrail Core 0.13.0"],"expected_blast_radius":"M0 F0-F3 composition and affected qualification only","level":"L2_CONTRACT","owner":"AdaptiveVMPolicyLab"}`

## Reproduction and cleanup

1. Check out the subject source\_ref\.
2. Run formatting, strict Clippy, and all Rust tests\.
3. Run composition\_e0\_qualify against the exact config bytes\.
4. Seal this plan with VeriTrail Core 0\.13\.0 and evaluate the generated evidence\.

Cleanup:

1. Do not overwrite retained Composition E0 output directories\.
2. Preserve any failed evidence\-admission or qualification attempt\.

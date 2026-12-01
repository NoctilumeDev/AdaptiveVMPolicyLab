# VeriTrail run `c0-foundation-e0-run-003`

- Execution status: `COMPLETED`
- Verdict: `PASS`
- Plan: `adaptive-vm-policy-lab-c0-foundation-e0@4`
- Plan SHA-256: `e4b78aaf0fd985132355e26382f385bff777b1755de9f0d9c03e553e961b672f`
- Baseline: `c0-foundation-fixture-v1` (`VALID`)
- Random seed: `0`
- Created at: `2026-12-01T08:50:06.565463Z`

## Reasons

- `ALL_DECISIVE_ASSERTIONS_PASSED` — All required evidence is present and every decisive assertion passed\.

## Assertions

| ID | Severity | Status | Actual | Expected |
| --- | --- | --- | --- | --- |
| suite\-passed | HARD | PASS | true | true |
| zero\-failures | HARD | PASS | 0 | 0 |
| eight\-gates | HARD | PASS | 8 | 8 |
| contract\-identity | HARD | PASS | true | true |
| deterministic\-dataset | HARD | PASS | true | true |
| page\-integrity | HARD | PASS | true | true |
| oracle\-reconciliation | HARD | PASS | true | true |
| future\-isolation | HARD | PASS | true | true |
| per\-query\-transitions | HARD | PASS | true | true |
| schedule\-accounting | HARD | PASS | true | true |
| reference\-and\-regression | HARD | PASS | true | true |

## Evidence

- `automated.test-summary` — `e9dc5e202c86253d85a2a63aa130e18f66260fb04eab5e7fd0e0325a5bca7c46` (950 bytes, redactions: 0)

## Evidence gaps and contamination

- None detected by the active deterministic rule set.

## Applicability boundary

- Subject: `{"id":"adaptive-vm-policy-lab-c0-foundation","source_ref":"a28ca80946664074da0bb425a7e6bada4afedc60","version":"0.1.0-development"}`
- Primary variable: `{"name":"qualification_candidate","role":"PRIMARY","source":"sealed C0 foundation E0 plan","value":"c0-foundation-0.1"}`
- Load model: `{"duration_seconds":60,"total_requests":1}`
- Resource budget: `{"max_artifact_bytes":8388608,"memory_hard_mb":2048,"memory_soft_mb":1024}`
- Change scope: `{"consumers":["C0 foundation E0 runner","VeriTrail Core 0.13.0"],"expected_blast_radius":"C0 platform-neutral foundation only; no Linux execution or capability claim","level":"L2_CONTRACT","owner":"AdaptiveVMPolicyLab"}`

## Reproduction and cleanup

1. Check out source\_ref\.
2. Run Rust format, Clippy, and tests\.
3. Run c0\_foundation\_qualify against the exact config\.
4. Seal and evaluate this plan\.

Cleanup:

1. Do not overwrite retained C0 foundation outputs\.
2. Preserve failed attempts and do not upgrade them after a later pass\.

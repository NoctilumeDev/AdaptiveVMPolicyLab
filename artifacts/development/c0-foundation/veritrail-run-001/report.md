# VeriTrail run `c0-foundation-e0-run-001`

- Execution status: `COMPLETED`
- Verdict: `INCONCLUSIVE`
- Plan: `adaptive-vm-policy-lab-c0-foundation-e0@2`
- Plan SHA-256: `f78aac9098a6f79eb3b5102ea65c2250cb072a4a395f072c93bd3b997f7fffcb`
- Baseline: `c0-foundation-fixture-v1` (`VALID`)
- Random seed: `0`
- Created at: `2026-12-01T08:39:49.458269Z`

## Reasons

- `CAUSAL_ATTRIBUTION_BLOCKED` — 1 variable, evidence\-integrity, or baseline issue\(s\) block attribution\.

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

- `automated.test-summary` — `3190716328b4ceda0ba9a2a5e1a68ccf707af2875afce5e99fdd6226147bbb53` (955 bytes, redactions: 0)

## Evidence gaps and contamination

- `UNKNOWN_VARIABLE` — Observed variable 'dataset\_sha256' was not declared by the sealed plan\.

## Applicability boundary

- Subject: `{"id":"adaptive-vm-policy-lab-c0-foundation","source_ref":"f1fb3fc2a75af4e5df060aaf912f8b4f431c76cb","version":"0.1.0-development"}`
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

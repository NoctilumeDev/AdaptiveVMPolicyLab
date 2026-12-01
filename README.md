# Adaptive VM Policy Lab

A research lab for controlled experiments on adaptive virtual-memory policies.

## Current boundary

The first milestone is a deterministic M0 development harness. It asks one narrow question under a fixed first-order predictor: what changes when an uncertain policy may abstain instead of being forced to prefetch?

Current state:

- contract: `DESIGN_CANDIDATE`
- run class: `DEVELOPMENT_ONLY`
- harness: `HARNESS_QUALIFIED` only for source `27f1b2d33dbb0ddca8b1f17b10b72da5d19ba8cb`, config `63f0b901ad835515fff5e2472e05fd311ba94a29a1a4107dfb17590fdcb2ea10`, and the retained E0 gates
- E0: attempt-001 retained as evidence-format `ERROR`; attempt-002 is VeriTrail `COMPLETED / PASS` plus independent byte reconciliation
- Development E1: attempt-001 completed; interpretation remains `DEVELOPMENT_OBSERVATION_ONLY`
- Feedback path: `HARNESS_QUALIFIED` only for source `5cf066ea57acb5e8fffa125d6070b1e0f7e9a9ac`, config `c4a04673820871a769a992a5e88705503517f5403b7046b2043067caad0df7ed`, and the retained Feedback E0 gates
- Development E2: attempt-001 completed; interpretation remains `DEVELOPMENT_OBSERVATION_ONLY`
- Composition path: `HARNESS_QUALIFIED` only for source `bee4050a6d0db90577dc2dd480baee7472c2168a`, config `50cff096f7837861f236bea607c95bbae0d81bfe2d7a73beb15184f0de6a0166`, and the retained Composition E0 gates
- Development E3: attempt-001 completed; interpretation remains `DEVELOPMENT_OBSERVATION_ONLY`
- confirmation or universal strategy effect claims: forbidden

The repository deliberately starts with P0, F0, and F1 only. It does not yet implement feedback experiments, predictor comparisons, asynchronous I/O, or confirmation statistics.

## Local workflow

```powershell
cargo fmt --check
cargo test --all-targets

$capturedAt = (Get-Date).ToString("yyyy-MM-ddTHH:mm:sszzz")
cargo run --bin e0_qualify -- `
  config/m0-development.json `
  artifacts/development/e0 `
  $capturedAt
```

Only after E0 reports `overall_pass: true`:

```powershell
cargo run --bin dev_e1 -- `
  config/m0-development.json `
  artifacts/development/e1 `
  artifacts/development/e0/e0-result.json
```

VeriTrail Core consumes the generated `veritrail-evidence.json` using the sealed E0 plan. VeriTrail records and evaluates evidence; it does not execute or certify the Rust harness by itself.

## First development observation

In the deliberately constructed `dev-e1-unknown-pollution-v1` world, all eight P1 decisions remained `UNKNOWN`. F0 forced eight prefetches and produced 12 backing-store reads, four demand faults, and 12 evictions. F1 abstained eight times and matched P0 at zero reads, faults, and evictions during evaluation.

This is useful for proving the harness can expose a harmful forced guess even when four prefetched residencies later become useful. It does not establish that abstention is generally beneficial.

In the constructed `dev-e2-feedback-fault-v1` world, F3 absorbed 12 demand transitions and moved from five `UNKNOWN` decisions to seven `KNOWN` decisions. Relative to frozen-grid F1, it reduced Demand Faults from 12 to 5, but both arms still performed 12 backing-store reads and 12 evictions. All seven F3 prefetches were later useful; they moved the same physical reads earlier instead of reducing them.

This is exactly why M0 keeps prediction quality, Demand Fault, physical reads, and eviction cost separate. It is not yet evidence of net system benefit.

The constructed `dev-e3-composition-cold-start-v1` world produced the following `(backing-store reads / Demand Faults / evictions)` tuples: P0 `12/12/12`, F0 `18/6/18`, F1 `12/12/12`, F2 `13/1/13`, and F3 `12/5/12`. Feedback reduced faults. Abstention protected F3 from F2's one extra cold-start read and eviction, but F3 incurred four more faults than F2. No arm reduced physical reads below P0; F3 used the same reads and evictions as P0 while moving seven reads before demand.

These are raw, per-metric development observations. The atomic model does not prove wall-clock improvement, and the repository does not collapse the trade-off into a synthetic winner.

## Method

The working rule is simple: freeze enough to make the next comparison meaningful, run it, retain contradictions and first failures, and update only the premise that evidence actually overturns. Contracts are evidence coordinates, not scripture.


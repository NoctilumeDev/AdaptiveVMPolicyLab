# Adaptive VM Policy Lab

A research lab for controlled experiments on adaptive virtual-memory policies.

## Current boundary

The first milestone is a deterministic M0 development harness. It asks one narrow question under a fixed first-order predictor: what changes when an uncertain policy may abstain instead of being forced to prefetch?

Current state:

- contract: `DESIGN_CANDIDATE`
- run class: `DEVELOPMENT_ONLY`
- harness: `NOT_QUALIFIED` until retained E0 evidence passes
- strategy effect claims: forbidden until E0 closes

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

## Method

The working rule is simple: freeze enough to make the next comparison meaningful, run it, retain contradictions and first failures, and update only the premise that evidence actually overturns. Contracts are evidence coordinates, not scripture.


# M1 predictor counterexample Worlds development contract 0.1

Status: `DEVELOPMENT_ONLY / CANDIDATE`

This contract extends the qualified P1-versus-P2 comparison to two counterexample Worlds. It does not change either Predictor and does not pool the Worlds.

## Fixed comparison

- P1 key: `current_page`.
- P2 key: `(previous_demand_page, current_page)`.
- target: next real demand page.
- empirical frequency scores without calibration.
- Abstention ON; Feedback OFF.
- identical page universe, Trace, warmup, capacity, LRU, qualification thresholds, and atomic execution within each World.
- P0 remains a DemandOnly external baseline.

## Worlds

### S1 — first-order-sufficient loop

`0,1,2,3,...` repeats. Warmup supplies enough evidence for both Predictors to qualify every context. This World asks whether P2 changes system outcomes when P1 is already sufficient.

### S2 — frozen phase shift

Warmup repeats `0,1`; evaluation switches to `0,2`. P1 retains the old `0 -> 1` row. P2 first encounters the old `(1,0)` context, then the unseen `(2,0)` context. This World asks whether the wider key changes stale-action exposure while both knowledge tables remain frozen.

The exact Trace bytes and intervals live in each machine-readable config.

## Qualification

Each exact config must independently pass the M1 E0 gates: M0 regression, deterministic replay, Future Isolation, independent reference reconciliation, the fixed representation micro-witness, ledger integrity, and reference import isolation.

## Report boundary

Report each World and metric separately. No pooled winner is defined. S1 can show equivalence only for that loop. S2 can show how context identity changes abstention under one phase shift; it cannot establish general drift detection, adaptation, or state-cost value.

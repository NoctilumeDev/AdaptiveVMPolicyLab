# M3 burst-reversal counterexample contract 0.1

Status: `DEVELOPMENT_ONLY / CANDIDATE`

This contract adds one bounded counterexample World to the qualified M3 retention harness. It does not tune the window and does not open M4.

## Question

When the long-run transition distribution is balanced but observations arrive in short alternating bursts, does `ROW_WINDOW_4` issue stale actions at burst reversals that `CUMULATIVE` avoids by remaining `UNKNOWN`?

## Controlled arms

The arms and all policy semantics are inherited unchanged from the M3 phase-shift contract:

- `P0`: DemandOnly;
- `CUMULATIVE`: P1, Abstention ON, all completed demand transitions retained;
- `ROW_WINDOW_4`: P1, Abstention ON, four most recent completed demand transitions retained per row.

Only the deterministic Trace changes. Predictor, Qualification, capacity-one LRU, atomic execution, page universe, thresholds, generation behavior, and references remain fixed.

## World B1

The current page is `0`; its two possible successors are `1` and `2`.

- Warmup repeats successor sequence `1,1,2,2` four times. Both retention arms enter evaluation with a balanced `0` row; neither may obtain a qualified action from that row.
- Evaluation repeats successor bursts `1,1,1,2,2,2` four times.
- Every successor demand returns to `0`, so the nonzero rows remain deterministic controls.

The Trace and evaluation boundary are frozen before the first run. No result-dependent extension is allowed.

## Required qualification

The exact config must pass the existing eight M3 E0 gates, including both independent references, Future Isolation, deterministic replay, demand-feedback identity, append-only ledger integrity, and the retained M0 regression.

## Report boundary

Report exact per-arm prediction, qualification, reads, faults, evictions, prefetch lifecycle, and generations. The diagnostic comparison is whether short-window actions align with the next demand at burst reversals; the result may confirm or refute the proposed counterexample.

No optimal retention rule, noise robustness, statistical generalization, deployment value, or winner is claimed. After this one World, the M3 counterexample search stops unless a qualification failure reopens a specific boundary.

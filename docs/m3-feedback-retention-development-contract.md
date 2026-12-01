# M3 feedback retention development contract 0.1

Status: `DEVELOPMENT_ONLY / CANDIDATE`

M2 Qualification work is deferred because current evidence does not require changing the frozen qualification rule. M3 opens only the Feedback retention boundary exposed by M0 T5.

## Question

In one deterministic phase shift, what changes when P1 feedback retains cumulative row counts versus only the four most recent observations in each row?

## Arms

| Arm | Predictor | Abstention | Feedback retention |
| --- | --- | --- | --- |
| P0 | none | not applicable | none |
| CUMULATIVE | P1 | ON | all observations |
| ROW_WINDOW_4 | P1 | ON | last 4 observations per current-page row |

P0 is an external DemandOnly baseline. The controlled comparison is CUMULATIVE versus ROW_WINDOW_4.

Window size 4 is frozen before execution because it equals `MIN_ROW_SUPPORT=4`, the smallest retained row that can qualify. This is a development stress bound, not a tuned optimum.

## Fixed inputs

- next real demand page is the target;
- first-order empirical frequencies, no calibration;
- identical phase-shift Trace, warmup, page universe, capacity-one LRU, numeric ordering, qualification thresholds, atomic prefetch timing, and maximum generation;
- feedback consumes only completed demand transitions;
- historical decisions are append-only and are never rewritten.

Warmup repeats `0 -> 1`; evaluation switches to `0 -> 2`. Both retention rules begin evaluation with the old direction qualified.

## Window semantics

Retention is per `current_page` row. On each completed demand transition, append the observed next page to that row. If its length exceeds four, remove exactly the oldest observation in that row before the next decision. Qualification uses the retained row support and counts without resident-page renormalization.

## Required qualification

The exact source/config must pass:

1. prior M0 Composition qualification regression;
2. deterministic replay for all arms;
3. same-prefix/different-suffix Future Isolation;
4. inherited cumulative reference reconciliation and independent window reference reconciliation;
5. a hand-calculated window expiry micro-world;
6. demand-only feedback identity and maximum-generation behavior;
7. append-only ledger integrity and reference import isolation.

## Report boundary

Report prediction, qualification, reads, faults, evictions, prefetch lifecycle, generations, and retained cells separately. No synthetic winner is defined. This one phase shift cannot establish a generally optimal window, robustness to noise, or production value.

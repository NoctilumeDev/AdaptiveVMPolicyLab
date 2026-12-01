# M1 predictor comparison development contract 0.1

Status: `DEVELOPMENT_ONLY / CANDIDATE`

This contract opens a new Predictor boundary. It does not revise M0 or inherit M0's Predictor qualification.

## Question

In one deterministic Trace whose next page is ambiguous under `current_page` but deterministic under `(previous_demand_page, current_page)`, does a frozen second-order empirical transition Predictor produce different prediction, qualification, and memory-system outcomes from the frozen first-order Predictor?

## Single changed variable

| Arm | Predictor key | Abstention | Feedback |
| --- | --- | --- | --- |
| P0 | none | not applicable | OFF |
| P1 | `current_page` | ON | OFF |
| P2 | `(previous_demand_page, current_page)` | ON | OFF |

P0 is an external DemandOnly baseline. The controlled comparison is P1 versus P2.

All arms share the exact World, warmup observations, page universe, capacity, LRU, atomic prefetch timing, qualification thresholds, numeric page ordering, and evaluation suffix.

## Predictor semantics

Both Predictors target the next real demand page. Scores are empirical transition frequencies, without calibration.

For P1:

```text
count(current, candidate) / support(current)
```

For P2:

```text
count(previous, current, candidate) / support(previous, current)
```

Missing in-domain cells are zero. Resident filtering never changes either denominator. Numeric page ID is the deterministic tie-break. Both knowledge tables are built from warmup only and remain frozen throughout evaluation.

## World

The Trace repeats:

```text
0, 1, 0, 2, ...
```

At `current_page = 0`, P1 sees a 50/50 next-page row. P2 can separate `(2,0) -> 1` from `(1,0) -> 2`. Capacity is one page, so a qualified prediction is actionable rather than hidden by residency.

Warmup and evaluation ranges, the exact Trace bytes, and all thresholds live in the machine-readable config and are part of its identity.

## Required qualification

Before the comparison may run, the exact source and config must pass:

1. M0 execution and qualification regression;
2. deterministic P0/P1/P2 replay;
3. same-prefix/different-suffix Future Isolation for both Predictor inputs;
4. an independent P0/P1/P2 reference reconciliation;
5. a hand-checkable representation witness: P1 is ambiguous at page 0 while P2 is qualified for the matching context;
6. append-only ledger integrity.

The reference implementation may import shared data contracts, but not production Predictor, ranking, qualification, memory, or runner helpers.

## Reported facts

Report separately for each arm:

- global Top1 correct/predictions;
- KNOWN, UNKNOWN, and NO_CANDIDATE decisions;
- backing-store reads and Demand Faults;
- prefetch loads, useful prefetches, and unused evictions;
- page evictions;
- frozen Predictor cell count and context width.

No synthetic winner or wall-clock claim is defined.

## Stop boundary

This development experiment can show that additional context resolves this declared representation ambiguity. It cannot establish that P2 is generally better, worth its state cost, calibrated, robust under phase changes, or suitable for Linux. Those require new Worlds and a later confirmation contract.

If the experiment requires changing more than Predictor representation, exposes future leakage, or cannot be independently reconciled, retain the first failure and reopen only the affected boundary.

# Adaptive VM Policy Lab

> How much of a local optimization survives as net system benefit?

**Status: Development evidence only — no CapabilityCertificate, no A0 admission, and no production authority.**

This repository studies whether an adaptive virtual-memory policy is worth adding to an existing system. It does not assume that prediction, abstention, feedback, or prefetching must win. The question is narrower:

> After observation, state maintenance, policy work, scheduling, execution, and resource costs are paid, is the whole workload better than Native?

The current answer for the qualified WSL2 coordinate is **no**.

## Current result

The current C0-D workload is a deterministic, read-only `mmap` index query service running on Ubuntu 24.04 under WSL2. It uses a fixed `P1 + Abstention + CUMULATIVE` policy and a one-page `readahead` action.

In the first formal Native/Adaptive comparison, Adaptive regressed in all four paired comparisons:

| World | Pair | Native P99 | Adaptive P99 | P99 change | Completion-span change |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stable locality | 0 | `25.197 s` | `32.056 s` | `+27.224%` | `+20.595%` |
| Stable locality | 1 | `26.311 s` | `30.363 s` | `+15.401%` | `+11.803%` |
| Frozen phase shift | 0 | `27.654 s` | `31.132 s` | `+12.578%` | `+9.888%` |
| Frozen phase shift | 1 | `27.527 s` | `34.334 s` | `+24.731%` | `+19.168%` |

Higher is worse. Both Worlds classify as `CONSISTENT_NEGATIVE_SIGNAL`.

P99 here is end-to-end request latency:

```text
completion time - planned arrival time
```

Requests arrive on a frozen one-millisecond open-loop schedule and one worker processes them serially. Queueing is therefore part of the measurement. These values are workload-level overload and completion observations, not single-page I/O latency.

## What the decomposition found

The negative total was then decomposed without changing the business workload.

| Diagnostic | Retained formal observation |
| --- | --- |
| Native / Shadow / Adaptive | Shadow regressed against Native in `4/4`; enabling the frozen action arm improved Adaptive relative to matched Shadow in `4/4`; Adaptive still regressed against Native in `4/4`. |
| Native / ObserverOnly / Shadow | The formal ObserverOnly path regressed against Native in `4/4`, but a retained pre-seal run contains a counterexample. The complete Shadow path regressed against ObserverOnly in all eight retained pre-seal and formal trios. |
| Native / ObserverOnly / LearnOnly / Shadow | Stable locality was `MIXED_OR_NULL`. Frozen phase shift was `GRID_OVERHEAD_CONSISTENT`. The complete Shadow path still regressed against Native in all four formal quartets. |

The narrow conclusion is:

```text
the adaptive action arm shows a positive marginal against matched Shadow
                         +
the complete background control path costs more than that marginal recovers
                         =
negative net workload effect in this coordinate
```

The “sidecar” in these experiments is not a separate process. It is a same-process Rust background thread behind a bounded, non-blocking channel.

The evidence does **not** establish that observer transport is universally harmful, that Grid maintenance is a universal root cause, or that inline execution would become net positive. It establishes only that this complete implementation does not pay for itself in the frozen WSL2 definition domain.

## Why the project starts with small worlds

M0–M3 isolate local mechanisms before C0 asks about whole-workload utility:

- **M0:** Abstention and Feedback can change faults, reads, evictions, and pollution in different directions. Fewer faults are not automatically lower system cost.
- **World matrix:** no fixed arm wins across every declared Trace World.
- **M1:** wider context can resolve one ambiguity while adding no value in a first-order-sufficient World.
- **M3:** a short feedback window adapts faster to sustained drift and overreacts to repeated burst reversal.
- **C0:** a locally useful mechanism must still pay for its observation, decision, scheduling, execution, and externality costs.

This progression exists to keep variable replacement meaningful. It is not a roadmap that must be completed for its own sake.

## What this repository claims

It claims that, for the exact retained Development coordinates:

- the experiment inputs, outputs, identities, and declared gates can be replayed and independently reconciled;
- local policy effects change with the World and cannot be promoted to a universal ranking;
- the current WSL2 Adaptive implementation has a negative net workload effect;
- the current evidence does not justify a CapabilityCertificate or any runtime authority.

It does not claim that:

- adaptive prefetch is generally harmful;
- native Linux or bare metal would reproduce the WSL2 result;
- search, far memory, CXL, DPU, or specialized devices are already qualified domains;
- the current decomposition identifies one universal cause;
- a production control plane exists.

## Candidate domains are hypotheses

Future work should not begin from labels such as “server,” “embedded,” or “AI.” A domain is worth testing only when several conditions may hold together:

```text
Native prediction is insufficient
        +
future access still has learnable structure
        +
a miss is expensive
        +
useful lead time exists
        +
observation and control are cheap enough
        +
wrong actions remain bounded
```

Search and index services, far-memory or CXL systems, tiered model memory, and DPU or specialized I/O devices are therefore **research hypotheses**, not recommendations. Their value must be measured inside their own business, hardware, workload, and failure boundaries.

## Working rule

Freeze only enough to make the next comparison meaningful. Run it. Retain first failures and counterexamples. Reopen only the premise that evidence actually overturns.

Contracts are evidence coordinates, not scripture. VeriTrail evaluates declared assertions and evidence identities; qualification comes from the frozen contract, completed run, independent reconciliation, and retained boundary together.

## Read next

- [Reproduce C0-D](docs/reproduce-c0d.md)
- [Current research report](docs/research-report.md)
- [Evidence and reproduction index](docs/evidence-index.md)
- [Development contracts](docs/)
- [Retained artifacts](artifacts/development/)
- [First-failure archive](artifacts/history/)
- [Sealed VeriTrail plans](veritrail/)

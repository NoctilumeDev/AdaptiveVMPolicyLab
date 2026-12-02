# C0-D policy-stage decomposition Development contract

Status: `REAL_LINUX_MECHANISM_DIAGNOSTIC_CANDIDATE`

## Question

The qualified observer decomposition found one stable mechanism observation: `SHADOW - OBSERVER_ONLY` regressed in all eight retained trios. This follow-up asks which of two fixed stages carries that marginal cost:

1. cumulative first-order Grid maintenance; or
2. ranking, residency inspection, qualification, and proposal recording after the Grid exists.

It does not tune the policy, search for a positive result, move work inline, or grant action authority.

## Frozen boundary

The dataset bytes, query semantics, two Worlds, open-loop one-millisecond arrival process, 4096 warmup requests, 8192 evaluation requests, cache reset, WSL2 environment, cgroup limits, event shape, channel capacity, application-cooperative observation point, and policy parameters remain identical to the qualified observer decomposition.

The only experimental variable is background-thread stage depth:

- `NATIVE`: ordinary demand execution; no observer channel or background thread.
- `OBSERVER_ONLY`: bounded non-blocking channel, identity checks, query-local predecessor continuity, gap/completion handling, and drain behavior; no Grid or decision work.
- `LEARN_ONLY`: the complete `OBSERVER_ONLY` path plus the unchanged cumulative first-order Grid update and metadata bounds; no dataset mapping, action file, ranking, residency check, qualification, proposal, or readahead.
- `SHADOW`: the unchanged complete fixed policy path, including Grid, mapping, ranking, residency checks, qualification, metadata limits, and suppressed proposals; no readahead.

All four arms execute in the same process model. The background path is one Rust thread behind a bounded channel, not a separate process.

## Pairing and measurements

Each World contains two mirrored quartets. Within each quartet the reconciler reports:

1. `OBSERVER_ONLY - NATIVE`: observer-path marginal;
2. `LEARN_ONLY - OBSERVER_ONLY`: cumulative Grid-maintenance marginal;
3. `SHADOW - LEARN_ONLY`: decision/residency/proposal marginal;
4. `SHADOW - NATIVE`: complete fixed-policy marginal.

P99 request latency and completion span are workload effects. Process CPU, policy-thread CPU, memory, root I/O accounting, metadata size, and policy counters are diagnostics. No arithmetic identity is assumed between independently measured marginals.

For diagnostic labels only, a stage is `*_OVERHEAD_CONSISTENT` when both P99 latency and completion span regress by more than 1% in both mirrored quartets of that World. This inherited mechanical threshold is not an equivalence margin or a deployment criterion; all exact deltas remain authoritative.

The plan freezes structure and validity assertions only. It contains no expected effect direction. A positive, null, negative, mixed, or inconclusive mechanism result is valid if execution and independent reconciliation pass.

## Required gates

- Every scheduled query completes with the independent expected result.
- Each warmup and evaluation starts with zero resident dataset pages.
- Every non-Native arm processes every sent event without gaps, stale resets, drops, or thread failure.
- `OBSERVER_ONLY` produces no Grid, decision, proposal, or action state.
- `LEARN_ONLY` produces bounded non-empty Grid state and no decision, proposal, mapping-dependent, or action state.
- `SHADOW` produces bounded Grid and decision state, suppresses every qualified proposal, and performs no readahead.
- Rust and independently implemented Python reconciliation agree on identities, arm semantics, quartets, metrics, classifications, and authority.

## Authority boundary

This is Development-only mechanism evidence. It cannot issue `readahead`, grant a CapabilityCertificate, authorize A0, justify inline execution, support Confirmation, or make native-Linux, bare-metal, neighbor-protection, or production claims.

Any later optimization must cite the retained stage result, open a new contract, and preserve this run unchanged.

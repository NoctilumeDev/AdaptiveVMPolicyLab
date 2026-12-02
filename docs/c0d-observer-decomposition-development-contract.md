# C0-D observer decomposition development contract 0.1

Status: `REAL_LINUX_MECHANISM_DIAGNOSTIC / DEVELOPMENT_CANDIDATE`

The qualified sidecar decomposition found that `SHADOW` consistently regressed against `NATIVE`, while the actual `readahead` action recovered part of that cost. The retained reports also show that the background policy thread accounts for only part of the additional process CPU. This follow-up does not tune the policy, seek a positive result, or move policy execution inline. It adds one `OBSERVER_ONLY` arm to distinguish the bounded event-channel and continuity-processing path from the marginal cost of the full fixed policy.

## Inherited immutable boundary

The dataset bytes, query semantics, two Worlds, open-loop one-millisecond arrival process, 4096 warmup requests, 8192 evaluation requests, cache reset, WSL2 environment, cgroup limits, event shape, channel capacity, application-cooperative observation point, and policy parameters are identical to the qualified C0-D sidecar diagnostic.

The observer receives only completed access events. No non-Native arm receives query keys, page links, future chains, expected results, cache labels, or suffixes. All arms start from a verified file-specific cold cache.

## Arms

- `NATIVE`: ordinary demand execution; no observer channel or background policy thread.
- `OBSERVER_ONLY`: the same bounded non-blocking channel, event identity checks, query-local predecessor continuity, gap handling, completion handling, and drain boundary as `SHADOW`; it does not construct a Grid, rank candidates, inspect residency, qualify proposals, open the action file, or issue actions.
- `SHADOW`: the unchanged full background policy thread, mapping, residency checks, cumulative Grid, ranking, qualification, metadata limits, and suppressed proposals. It issues no `readahead` action.

`OBSERVER_ONLY` is a measurement arm, not a runtime mode. It cannot grant authority.

## Frozen order

Each World contains two counterbalanced trios:

- Stable locality: `NATIVE, OBSERVER_ONLY, SHADOW, SHADOW, OBSERVER_ONLY, NATIVE`.
- Frozen phase shift: `SHADOW, OBSERVER_ONLY, NATIVE, NATIVE, OBSERVER_ONLY, SHADOW`.

Within each frozen trio the reconciler reports:

1. `OBSERVER_ONLY - NATIVE`: bounded channel, event validation, and continuity-processing marginal.
2. `SHADOW - OBSERVER_ONLY`: full fixed policy marginal after the observer path exists.
3. `SHADOW - NATIVE`: total background-thread path effect.

Positive percentage means higher latency and therefore regression. No trio or metric may be selected after observation.

## Mechanical interpretation

For both P99 end-to-end latency and completion span, using the frozen one-percent Development threshold:

- `OBSERVER_OVERHEAD_CONSISTENT`: every trio has `OBSERVER_ONLY - NATIVE > 1%`.
- `POLICY_OVERHEAD_CONSISTENT`: every trio has `SHADOW - OBSERVER_ONLY > 1%`.
- `COMBINED_OVERHEAD_CONSISTENT`: both preceding conditions hold.
- `TOTAL_REGRESSION_REPRODUCED`: every trio has `SHADOW - NATIVE > 1%`.
- otherwise the affected classification is `MIXED_OR_NULL`.

These labels describe measured marginals in this one-process, background-thread architecture and WSL2 environment. They do not prove a unique scheduler, channel, cache, allocator, instrumentation, or kernel cause.

## Stop boundary

This is the only follow-up opened by `SIDECAR_OVERHEAD_CONSISTENT`. It cannot issue a CapabilityCertificate, authorize A0, add inline execution, issue `readahead`, change thresholds, tune arrival rate, select another Predictor, or reinterpret earlier C0-D results. After this diagnostic, any execution-placement change requires a new decision using the retained evidence; no automatic positive-result search is authorized.

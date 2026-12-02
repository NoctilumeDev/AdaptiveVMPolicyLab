# C0-D sidecar decomposition development contract 0.1

Status: `REAL_LINUX_MECHANISM_DIAGNOSTIC / DEVELOPMENT_CANDIDATE`

The qualified C0-D comparison found a consistent negative Development signal and observed that most Adaptive actions were issued after their next demand. This follow-up does not tune the policy or seek a positive result. It adds one `SHADOW` arm to distinguish the cost of running the observer and fixed policy sidecar from the marginal cost of issuing actual one-page `readahead` actions.

## Inherited immutable boundary

The dataset bytes, query semantics, two Worlds, open-loop one-millisecond arrival process, 4096 warmup requests, 8192 evaluation requests, cache reset, WSL2 environment, cgroup limits, fixed P1 Predictor, Abstention thresholds, cumulative feedback, observer channel, metadata bounds, and one-page action are identical to C0-D contract 0.2.

The policy receives only completed access events. It never receives query keys, page links, future chains, expected results, cache labels, or suffixes. All three arms start with an empty policy state and a verified file-specific cold cache.

## Arms

- `NATIVE`: ordinary demand execution; no observer or policy sidecar.
- `SHADOW`: the same observer, sidecar thread, mapping, residency checks, cumulative knowledge, ranking, qualification, and metadata limits as `ADAPTIVE`, but every qualified action is suppressed before the `readahead` syscall. Suppressed proposals and their timestamps are recorded. No prefetch bytes may be issued.
- `ADAPTIVE`: the unchanged C0-D fixed sidecar and one-page `readahead` action.

`SHADOW` is not a runtime admission system and cannot grant authority. It exists only to decompose measured cost.

## Frozen order

Each World contains two counterbalanced trios:

- Stable locality: `NATIVE, SHADOW, ADAPTIVE, ADAPTIVE, SHADOW, NATIVE`.
- Frozen phase shift: `ADAPTIVE, SHADOW, NATIVE, NATIVE, SHADOW, ADAPTIVE`.

Within each frozen trio the reconciler reports:

1. `SHADOW - NATIVE`: observer and sidecar marginal.
2. `ADAPTIVE - SHADOW`: actual-action marginal.
3. `ADAPTIVE - NATIVE`: total layer effect.

Positive percentage means higher latency and therefore regression. No trio or metric may be selected after observation.

## Timing semantics

Adaptive `issue_lead_ns` remains the time from actual `readahead` issue to the next demand start. Shadow `proposal_lead_ns` is the time from the suppressed action point to the next demand start. A negative value means the action or proposal arrived after demand began. Syscall return is not page readiness.

The worker receives no artificial delay. End-to-end latency includes queueing, observer send, policy execution, action submission, and demand wait actually experienced by that arm.

## Mechanical interpretation

For both P99 end-to-end latency and completion span, using the frozen one-percent Development threshold:

- `SIDECAR_OVERHEAD_CONSISTENT`: every trio has `SHADOW - NATIVE > 1%`.
- `ACTION_OVERHEAD_CONSISTENT`: every trio has `ADAPTIVE - SHADOW > 1%`.
- `COMBINED_OVERHEAD_CONSISTENT`: both preceding conditions hold.
- `TOTAL_REGRESSION_REPRODUCED`: every trio has `ADAPTIVE - NATIVE > 1%`.
- otherwise the affected classification is `MIXED_OR_NULL`.

These labels describe measured marginals in this architecture and environment. They do not prove a unique causal mechanism, inline-policy benefit, storage behavior, neighbor protection, or general Linux behavior.

## Stop boundary

This is the only follow-up opened by the C0-D late-action observation. It cannot issue a CapabilityCertificate, authorize A0, add inline execution, change thresholds, tune arrival rate, introduce lookahead, select a different Predictor, or reinterpret the original C0-D result. Any such step requires a new evidence-directed contract after this diagnostic is closed.

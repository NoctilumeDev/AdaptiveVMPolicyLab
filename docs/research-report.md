# Adaptive VM Policy Lab — Current Research Report

## Executive summary

Adaptive VM Policy Lab asks one systems question:

> How much of a local optimization survives after it is integrated into a complete workload?

The current qualified Development evidence gives a negative answer for one narrow coordinate: Ubuntu 24.04 under WSL2, an ext4-backed read-only `mmap` query workload, a one-millisecond open-loop arrival schedule, one serial worker, and a same-process background policy thread implementing fixed `P1 + Abstention + CUMULATIVE` behavior.

The Native/Adaptive comparison regressed in all four frozen pairs. Later diagnostics found that enabling the frozen action arm improved Adaptive relative to matched Shadow in all four trios, but not enough to recover the cost of the complete control path. Further decomposition showed that the internal marginals vary by World and mirrored order. The full Shadow path nevertheless remained slower than Native in every formal quartet.

The result is therefore:

> The current implementation has negative net workload value in the qualified WSL2 definition domain. No CapabilityCertificate exists.

This is a useful result. The project is not trying to prove that an adaptive mechanism is clever. It is trying to determine when the mechanism pays its own complexity bill.

## 1. Research question

A policy can improve a local metric while making the system worse.

For example, it may reduce demand faults by moving the same physical reads earlier. It may improve prediction accuracy while increasing memory pressure. It may produce a useful prefetch while spending more CPU and scheduling time than the action saves.

The relevant quantity is not a local win:

```text
net workload effect
    = action benefit
    - observation cost
    - state-maintenance cost
    - policy and scheduling cost
    - execution cost
    - resource externality
    - failure and operating cost
```

Correctness, availability, fault isolation, and resource bounds are not points in a synthetic score. They are admission gates. Only after they hold does workload utility matter.

## 2. Evidence method

The working loop is deliberately small:

1. Freeze the next question, primary variable, inputs, metrics, boundaries, and stop conditions.
2. Run the smallest controlled comparison that can answer it.
3. Preserve first failures, invalid attempts, and counterexamples.
4. Reconcile the result with an implementation independent of the production calculation path.
5. Reopen only the premise that the evidence actually overturns.

Several states remain separate:

- **content correct:** the implementation or document says what was intended;
- **execution complete:** the declared run finished;
- **evidence admissible:** identities, artifacts, and declared assertions reconcile;
- **qualification established:** the retained contract and gates support the narrow claim;
- **authority granted:** the result is strong enough to authorize the next action.

A green test or VeriTrail verdict does not automatically upgrade the later states. VeriTrail mechanically evaluates the assertions and evidence identities declared in a sealed plan. Qualification comes from the contract, completed execution, independent reconciliation, retained artifacts, and explicit boundary together.

## 3. M0: local mechanisms do not define system value

M0 fixed a first-order transition predictor and isolated Abstention, Feedback, and their composition.

In the constructed cold-start composition World, the `(backing-store reads / demand faults / evictions)` results were:

| Arm | Reads / faults / evictions |
| --- | --- |
| P0 demand-only | `12 / 12 / 12` |
| F0 forced, frozen | `18 / 6 / 18` |
| F1 abstain, frozen | `12 / 12 / 12` |
| F2 forced, feedback | `13 / 1 / 13` |
| F3 abstain, feedback | `12 / 5 / 12` |

Feedback reduced faults. Abstention protected F3 from one extra cold-start read and eviction relative to F2. No policy arm reduced physical reads below P0. A useful prefetch did not automatically become net benefit.

The four-World matrix then held Predictor, Qualification, Feedback, and execution semantics fixed while changing only the Trace World:

| World | P0 | F0 | F1 | F2 | F3 |
| --- | --- | --- | --- | --- | --- |
| T1-B repeated loop | `24/24/24` | `24/0/24` | `24/24/24` | `24/0/24` | `24/12/24` |
| T3 first-order ambiguity | `24/24/24` | `30/6/30` | `24/24/24` | `30/6/30` | `24/18/24` |
| T4 cold goto | `2/2/2` | `4/2/4` | `3/2/3` | `4/2/4` | `3/2/3` |
| T5 phase shift | `40/40/40` | `60/20/60` | `60/40/60` | `47/7/47` | `43/22/43` |

These Worlds refuted a universal ranking. Forced action can be useful in one World and polluting in another. Abstention can avoid an ambiguous action but cannot protect against a stale action that still qualifies as `KNOWN`.

## 4. M1: more context is conditional, not inherently better

M1 compared a first-order predictor P1 with a wider-context P2 while keeping Abstention on, Feedback off, and every other declared input fixed.

In the specially constructed first-order ambiguity World, P2 resolved the ambiguity and moved all 24 reads before demand. It did not reduce physical reads or evictions.

Two counterexample Worlds then changed the conclusion:

| World / arm | Top1 | KNOWN / UNKNOWN | Reads / faults / evictions | Useful / wasted prefetches |
| --- | --- | --- | --- | --- |
| First-order-sufficient / P1 | `20/20` | `20/0` | `20/0/20` | `20/0` |
| First-order-sufficient / P2 | `20/20` | `20/0` | `20/0/20` | `20/0` |
| Frozen phase shift / P1 | `20/40` | `20/20` | `60/40/60` | `0/20` |
| Frozen phase shift / P2 | `20/40` | `1/39` | `41/40/41` | `0/1` |

P2 had no incremental value in the first World. In the phase-shift World, it did not improve Top1 or faults; its wider identity caused more stale actions to abstain, avoiding reads and evictions. Prediction accuracy and system cost remained different questions.

## 5. M3: faster adaptation can be faster overreaction

M3 held P1, Abstention, Qualification, LRU, and execution fixed while changing only Feedback retention.

In a sustained phase shift, a four-observation row window shortened adaptation and reduced faults:

| Arm | Top1 | KNOWN / UNKNOWN | Reads / faults / evictions | Useful / wasted |
| --- | --- | --- | --- | --- |
| P0 | n/a | n/a | `40/40/40` | `0/0` |
| CUMULATIVE | `33/40` | `21/19` | `43/22/43` | `18/3` |
| ROW_WINDOW_4 | `37/40` | `35/5` | `42/7/42` | `33/2` |

The same window was then tested in a frozen repeated-burst reversal World:

| Arm | Top1 | KNOWN / UNKNOWN | Reads / faults / evictions | Useful / wasted |
| --- | --- | --- | --- | --- |
| P0 | n/a | n/a | `48/48/48` | `0/0` |
| CUMULATIVE | `36/48` | `24/24` | `48/24/48` | `24/0` |
| ROW_WINDOW_4 | `30/48` | `38/10` | `62/24/62` | `24/14` |

The short window kept the same 24 faults and added 14 wasted prefetches, reads, and evictions. Faster forgetting helped sustained drift and harmed repeated reversal.

At this point, more local simulation could not answer whether the complete mechanism was worth adding to a real system. That required C0.

## 6. C0: move from mechanism metrics to workload utility

C0 introduced a deterministic, read-only index query workload with:

- page contents that determine the next page;
- an independent query Oracle;
- an application-cooperative observer that receives only completed accesses;
- query-local transition identity and ordinal continuity;
- a frozen open-loop request schedule;
- fixed cache preparation and arm order;
- explicit resource and completion gates.

The first Linux coordinate was Ubuntu 24.04 under WSL2 on ext4. The formal preflight qualified the `mmap`, file-specific cold-cache preparation, `readahead`, `mincore`, CPU, memory, swap, and task-limit plumbing.

The environment qualified only as `ROOT_ACCOUNTING_ONLY`. Root block-I/O counters were observable, but child cgroup I/O control was not available. This coordinate can support a single-workload Development signal search. It cannot establish neighbor protection, per-cgroup I/O enforcement, bare-metal behavior, or a CapabilityCertificate.

## 7. Metric semantics

Each arm runs 4,096 warmup requests followed by 8,192 evaluation requests. Planned arrivals are one millisecond apart. A single worker processes requests serially.

Evaluation latency is:

```text
request completion time - planned request arrival time
```

If the worker falls behind, later requests are already considered arrived. Queueing, observation, policy work, action cost, and page access waits are therefore included. The primary Development observations are nearest-rank P99 latency and total evaluation completion span.

All scheduled requests must finish and reconcile against the independent Oracle. Completed request count, derived throughput, CPU, memory, root I/O, observer loss, and policy actions remain separate diagnostics. PSI was not collected and is not part of the current evidence.

## 8. Native versus Adaptive: negative total effect

The formal replay held the environment, kernel, dataset, resource envelope, arrival plan, cache protocol, arm order, and fixed policy constant. The primary variable was the one-page adaptive action path off or on.

| World | Pair | Native P99 | Adaptive P99 | P99 change | Completion-span change |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stable locality | 0 | `25.197 s` | `32.056 s` | `+27.224%` | `+20.595%` |
| Stable locality | 1 | `26.311 s` | `30.363 s` | `+15.401%` | `+11.803%` |
| Frozen phase shift | 0 | `27.654 s` | `31.132 s` | `+12.578%` | `+9.888%` |
| Frozen phase shift | 1 | `27.527 s` | `34.334 s` | `+24.731%` | `+19.168%` |

Positive percentages are regressions. Both Worlds classify as `CONSISTENT_NEGATIVE_SIGNAL`.

Timing exposed an additional mechanism clue. Across the four Adaptive arms, only `7,428 / 296,381` attributable actions were issued before the next demand; `288,953` arrived after it. Median issue lead was roughly `-5.7` to `-6.0` microseconds while median observation opportunity was roughly `+10.4` microseconds.

This supports a narrow statement: the current asynchronous control path consumed the small available lead in this coordinate. It does not show that lateness is the only cause or that inline execution would win.

## 9. Native, Shadow, and Adaptive: the action arm recovers part of the loss

Shadow retained the same observer, background thread, P1 Grid, qualification, feedback, residency checks, and accounting as Adaptive, but stopped before the `readahead` action.

| World | Trio | Shadow vs Native P99 | Adaptive vs Shadow P99 | Adaptive vs Native P99 |
| --- | ---: | ---: | ---: | ---: |
| Stable locality | 0 | `+25.910%` | `-16.669%` | `+4.922%` |
| Stable locality | 1 | `+30.875%` | `-10.099%` | `+17.658%` |
| Frozen phase shift | 0 | `+38.603%` | `-4.681%` | `+32.115%` |
| Frozen phase shift | 1 | `+38.210%` | `-2.412%` | `+34.877%` |

Adaptive improved relative to matched Shadow in all four trios, but remained worse than Native in all four. Completion-span directions matched.

This is evidence for a positive marginal of the enabled action arm under this experiment. It is not a universal causal claim about `readahead`, because it remains an arm-level comparison inside one complete implementation.

## 10. ObserverOnly and Shadow: transport is not a universal explanation

The C0-D sidecar is a same-process background thread behind a bounded non-blocking Rust channel. ObserverOnly retained event construction, transport, identity checks, query-local continuity, and drain behavior, but did not build a Grid, rank candidates, inspect residency, qualify proposals, or issue actions.

Formal post-seal P99 marginals were:

| World | Trio | ObserverOnly vs Native | Shadow vs ObserverOnly | Shadow vs Native |
| --- | ---: | ---: | ---: | ---: |
| Stable locality | 0 | `+10.500%` | `+12.487%` | `+24.298%` |
| Stable locality | 1 | `+16.935%` | `+11.469%` | `+30.347%` |
| Frozen phase shift | 0 | `+14.015%` | `+14.702%` | `+30.777%` |
| Frozen phase shift | 1 | `+4.612%` | `+18.229%` | `+23.681%` |

The formal ObserverOnly path regressed in all four trios. Process CPU increased by `34.9%` to `49.8%` relative to Native. The full Shadow path added another `1.9%` to `12.6%` relative to ObserverOnly.

The retained pre-seal run matters: in one phase-shift trio, ObserverOnly was `9.72%` faster than Native even though process CPU was higher. That counterexample prevents a universal “observer transport is harmful” claim.

Across pre-seal and formal runs, `Shadow - ObserverOnly` regressed in all eight retained trios. This made the policy path a more stable diagnostic target, not a proven universal cause.

## 11. Policy-stage decomposition: no single universal culprit

LearnOnly was inserted between ObserverOnly and Shadow. It performs the unchanged cumulative first-order Grid update but performs no dataset mapping, ranking, residency inspection, qualification, proposal recording, or action.

| World | Quartet | ObserverOnly vs Native | LearnOnly vs ObserverOnly | Shadow vs LearnOnly | Shadow vs Native |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stable locality | 0 | `+23.228%` | `+0.552%` | `-4.849%` | `+17.901%` |
| Stable locality | 1 | `-8.064%` | `+15.071%` | `-0.586%` | `+5.172%` |
| Frozen phase shift | 0 | `+9.215%` | `+19.947%` | `+3.388%` | `+35.437%` |
| Frozen phase shift | 1 | `+10.008%` | `+16.682%` | `-0.133%` | `+28.188%` |

Stable locality classified as `MIXED_OR_NULL`: observer and Grid marginals changed materially across mirrored quartets, and the later decision path did not regress in either quartet.

Frozen phase shift classified as `GRID_OVERHEAD_CONSISTENT`: Grid maintenance exceeded the inherited one-percent diagnostic threshold in both quartets, while the decision-stage marginal remained mixed.

The Grid added about 171–279 ms of policy-thread CPU per run, while the complete Shadow policy thread added about 1.57–1.68 seconds relative to Native. The Grid also built roughly 65,000 rows and 138,000–166,000 edges. These data are consistent with a combined CPU, metadata, cache-pressure, and open-loop queue-amplification problem. They do not support a single-stage universal cause.

The complete Shadow path remained slower than Native in all four formal quartets.

## 12. Qualification state

The final policy-stage diagnostic retained:

- 16 valid arms;
- exact agreement between Rust and an independent Python reconciliation;
- VeriTrail `COMPLETED / PASS` with 14 hard assertions;
- zero missing evidence and zero contamination;
- independent bundle-byte reconciliation `PASS`;
- exact-main CI success for merge commit `c30448fce9dc3eff3c666b1cde4af7559f18b288`.

This qualifies the narrow Development evidence chain. It does not transform a negative strategy result into a positive one.

## 13. Current conclusion

The smallest honest conclusion is:

> In the frozen Ubuntu 24.04 WSL2, ext4, read-only `mmap`, one-millisecond open-loop, single-worker coordinate, the current Adaptive implementation has negative net workload value. The enabled action arm recovers part of the matched Shadow loss, but the complete control path costs more than it recovers. No CapabilityCertificate exists.

The evidence does not authorize:

- A0 applicability research as a deployment prerequisite;
- Confirmation or a benefit commitment;
- inline execution or failure-isolation changes;
- native-Linux or bare-metal extrapolation;
- threshold or workload tuning after seeing the result;
- production use.

## 14. Why a negative result is useful

The experiment distinguishes two very different failures:

```text
the local action has no useful signal
```

and:

```text
the local action has a useful marginal,
but integration costs erase it globally
```

The current evidence is closer to the second pattern. That does not make the implementation deployable. It tells future work what must change before the question is worth asking again.

It also supports a general engineering rule:

> Complexity must buy measurable net value inside a concrete definition domain. It does not receive a budget because its name sounds advanced.

## 15. Candidate domains remain hypotheses

The next useful domain should not be chosen by technology label. It should plausibly satisfy all of the following:

- Native behavior leaves an expensive, measurable miss cost;
- future access has structure that Native does not already exploit;
- the policy receives real lead time;
- observation, state, and action live close enough to the data path;
- wrong actions have bounded cost;
- the whole workload and protected neighbors can be measured.

Search and index services, far-memory or CXL systems, tiered model memory, and DPU or specialized I/O devices are candidate hypotheses because they may change the ratio between miss cost and control cost. Nothing in the current evidence qualifies them.

Any future test must define a new coordinate and repeat Native versus Native-plus-layer inside that coordinate. A result cannot be inherited merely because the mechanism name is unchanged.

## 16. Future authority model is conceptual only

If a future Confirmation experiment eventually establishes net benefit, the intended authority structure is:

```text
Capability
    Was this exact implementation beneficial in a frozen domain?

Applicability
    Does the current runtime still match that domain using prefix-only facts?

Lease
    Is this bounded action allowed now, within scope, budget, and expiry?

Any missing condition
    Fall back to Native.
```

This is a future conceptual model. The repository does not implement an applicability classifier, lease manager, Linux control plane, automatic revocation, or production fallback system.

## 17. Final statement

This repository is not trying to answer “Which virtual-memory policy is best?”

It is trying to answer:

> For this business task, workload, hardware, and operating boundary, is this optional optimization worth existing?

The current qualified answer is: **not in the tested WSL2 coordinate.**

For exact sources, plans, artifacts, reconciliations, rejected attempts, and CI coordinates, see the [evidence index](evidence-index.md).

# Adaptive VM Policy Lab

A research lab for controlled experiments on adaptive virtual-memory policies.

## Current boundary

The first milestone is a deterministic M0 development harness. Under one fixed first-order predictor, it asks what Abstention, Feedback, and their composition change across explicitly different Trace Worlds.

Current state:

- contract: `DESIGN_CANDIDATE`
- run class: `DEVELOPMENT_ONLY`
- harness: `HARNESS_QUALIFIED` only for source `27f1b2d33dbb0ddca8b1f17b10b72da5d19ba8cb`, config `63f0b901ad835515fff5e2472e05fd311ba94a29a1a4107dfb17590fdcb2ea10`, and the retained E0 gates
- E0: attempt-001 retained as evidence-format `ERROR`; attempt-002 is VeriTrail `COMPLETED / PASS` plus independent byte reconciliation
- Development E1: attempt-001 completed; interpretation remains `DEVELOPMENT_OBSERVATION_ONLY`
- Feedback path: `HARNESS_QUALIFIED` only for source `5cf066ea57acb5e8fffa125d6070b1e0f7e9a9ac`, config `c4a04673820871a769a992a5e88705503517f5403b7046b2043067caad0df7ed`, and the retained Feedback E0 gates
- Development E2: attempt-001 completed; interpretation remains `DEVELOPMENT_OBSERVATION_ONLY`
- Composition path: `HARNESS_QUALIFIED` only for source `bee4050a6d0db90577dc2dd480baee7472c2168a`, config `50cff096f7837861f236bea607c95bbae0d81bfe2d7a73beb15184f0de6a0166`, and the retained Composition E0 gates
- Development E3: attempt-001 completed; interpretation remains `DEVELOPMENT_OBSERVATION_ONLY`
- World Matrix path: `HARNESS_QUALIFIED` only for source `cbff01a0c5d866c468de114e03c4c5af1ce011cf`, the four exact T1-B/T3/T4/T5 config hashes in their sealed plans, and each World's retained Composition E0 gates
- Development World Matrix: attempt-001 completed; all four VeriTrail runs are `COMPLETED / PASS` and all four bundles passed independent reconciliation
- M1 Predictor path: `HARNESS_QUALIFIED` only for source `1a7ce1b7d0f9b693b5eef4bbfbfdec6ed14336e8`, config `ac444d04e9ac58272970c8904ca5ea792105569fb26ce1d5fa982bc9b688c231`, and the retained M1 E0 gates
- Development M1: attempt-001 completed; interpretation remains `DEVELOPMENT_OBSERVATION_ONLY`
- M1 counterexample Worlds: qualified only for source `3b93c4dafa607ea96452cc24ae45c04863a4bdd6`, each exact S1/S2 config, and the version 2 sealed plans; version 1 is retained as `INCONCLUSIVE` because `run_class` was undeclared
- M3 Feedback path: `HARNESS_QUALIFIED` only for source `9de4462ed850de4c86568ce2aa11b6a451c148df`, config `b48230a7652ef99ef93d7a03386dd2b66a8f48583003795c3074379583833a52`, and the retained M3 E0 gates
- Development M3: attempt-001 completed; interpretation remains `DEVELOPMENT_OBSERVATION_ONLY`; M2 is deferred rather than treated as a prerequisite KPI
- M3 B1 counterexample: qualified only for source `4eca0dc13fd6e53379ed16bb764e723b4265db2c`, config `635185aaad228fd3790520dfd0d37c414c5fd98ff5e34ec8d6bb461555e38723`, and the version 2 sealed plan; attempt-001 is retained with an inaccurate report-boundary label, while attempt-002 is VeriTrail `COMPLETED / PASS` plus independent reconciliation
- C0 foundation: qualified only for source `a28ca80946664074da0bb425a7e6bada4afedc60`, config `6ff4819bc2dbde75c5fe25f6f20d23264e32621cb6db3c7f7bd05d7f08115d0c`, deterministic dataset `2755fac96ea89add7ac9a364e0710d50f841c986f6da743441092a4df0a06480`, and sealed plan version 4; version 3 remains retained but was superseded after a pre-publication counterexample showed that numeric query IDs alone did not isolate predecessor state across runs and Worlds, while version 2 remains `INCONCLUSIVE` because the observed dataset identity was undeclared
- C0-D WSL environment preflight: qualified only for source `787a70601528cb16e5909fec360cbae4a5886511`, config `2e38748bb1afb80cfbb1e0538c610364807939440fff7de8885ff716f88aad08`, environment class `WSL2_UBUNTU_24_04_EXT4`, and sealed plan version 2; formal attempt-003 is VeriTrail `COMPLETED / PASS` plus independent reconciliation, while attempts 001 and 002 remain development setup runs
- C0-D Native/Adaptive Development: qualified only for source `58c0f23fd84982c6beff2665e1e44716ab67378d`, config `6c10faa7a2b1fd8a3d52d430835715085f7c64c703b78e87a476e5ba8e742e32`, dataset `196a4385d301d359e7eb2d757fac120eb70c3305cfc345cad7ad0341a451c798`, and sealed plan version 2; post-seal attempt-004 is independently reconciled and VeriTrail run-002 is `COMPLETED / PASS`, while run-001 remains `INCONCLUSIVE` because subject identity was initially emitted as an undeclared variable
- C0-D effect interpretation: both frozen Worlds are `CONSISTENT_NEGATIVE_SIGNAL`; this candidate obtains no CapabilityCertificate and does not authorize A0
- C0-D sidecar decomposition: qualified only for source `c51e2698f3948bd7271fe48dd84f4edffd0f211c`, config `8df9410d0436d79a7ae0d681af00b2790c63fd151c4cddf5e69ceacb47cd9dcc`, dataset `196a4385d301d359e7eb2d757fac120eb70c3305cfc345cad7ad0341a451c798`, and sealed plan version 1; attempt-001 and VeriTrail run-001 are independently reconciled `PASS`
- Sidecar diagnostic interpretation: both frozen Worlds are `SIDECAR_OVERHEAD_CONSISTENT`; Shadow regresses against Native in all four trios, Adaptive recovers part of that cost against Shadow in all four trios, and Adaptive still regresses against Native in all four trios. This is a narrow Development diagnosis, not an inline-execution or universal-cause claim
- C0-D observer decomposition: qualified only for source `c09e04f7c69afaad27ce70b1211e20d1583fd3c5`, config `f537d6121c93aa79d68f5817cd312e1094f314b93ee7e71800112507f4c81a27`, dataset `196a4385d301d359e7eb2d757fac120eb70c3305cfc345cad7ad0341a451c798`, and sealed plan version 1; formal attempt-001 is independently reconciled and VeriTrail run-001 is `COMPLETED / PASS`
- Observer diagnostic interpretation: the formal run classifies both Worlds as `COMBINED_OVERHEAD_CONSISTENT`, but the retained pre-seal run contains one negative ObserverOnly-minus-Native marginal. Across both runs, the full-policy `SHADOW - OBSERVER_ONLY` marginal is the stable regression; the ObserverOnly path is not claimed universally harmful
- C0-D policy-stage decomposition: qualified only for source `b1ab5e0b27d7189c92d5828ba1a7d4467c899db6`, config `3b14f2d71ef5334243320250ff5ff4df9aff794f10531cbbc143a9bdc49662ff`, dataset `196a4385d301d359e7eb2d757fac120eb70c3305cfc345cad7ad0341a451c798`, and sealed plan version 2 (`70b3bafbf92d4878878d501b343761d37bc2a724c954c1abd1b09690c464f8fd`); formal attempt-001 is independently reconciled and VeriTrail run-001 is `COMPLETED / PASS`
- Policy-stage diagnostic interpretation: Stable locality is `MIXED_OR_NULL`, while frozen phase shift is `GRID_OVERHEAD_CONSISTENT`. The complete Shadow path still regresses against Native in all four formal quartets, but no internal stage obtains a universal-cause claim
- confirmation or universal strategy effect claims: forbidden

The M0 composition slice implements P0 and F0-F3. M1 adds one isolated P1-versus-P2 capability witness. The repository does not provide a generic Predictor platform, model asynchronous I/O, select a system-level winner, or perform confirmation statistics.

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

## First development observation

In the deliberately constructed `dev-e1-unknown-pollution-v1` world, all eight P1 decisions remained `UNKNOWN`. F0 forced eight prefetches and produced 12 backing-store reads, four demand faults, and 12 evictions. F1 abstained eight times and matched P0 at zero reads, faults, and evictions during evaluation.

This is useful for proving the harness can expose a harmful forced guess even when four prefetched residencies later become useful. It does not establish that abstention is generally beneficial.

In the constructed `dev-e2-feedback-fault-v1` world, F3 absorbed 12 demand transitions and moved from five `UNKNOWN` decisions to seven `KNOWN` decisions. Relative to frozen-grid F1, it reduced Demand Faults from 12 to 5, but both arms still performed 12 backing-store reads and 12 evictions. All seven F3 prefetches were later useful; they moved the same physical reads earlier instead of reducing them.

This is exactly why M0 keeps prediction quality, Demand Fault, physical reads, and eviction cost separate. It is not yet evidence of net system benefit.

The constructed `dev-e3-composition-cold-start-v1` world produced the following `(backing-store reads / Demand Faults / evictions)` tuples: P0 `12/12/12`, F0 `18/6/18`, F1 `12/12/12`, F2 `13/1/13`, and F3 `12/5/12`. Feedback reduced faults. Abstention protected F3 from F2's one extra cold-start read and eviction, but F3 incurred four more faults than F2. No arm reduced physical reads below P0; F3 used the same reads and evictions as P0 while moving seven reads before demand.

These are raw, per-metric development observations. The atomic model does not prove wall-clock improvement, and the repository does not collapse the trade-off into a synthetic winner.

## Cross-World development observation

Attempt-001 then held Predictor, Qualification thresholds, Feedback rules, and execution semantics fixed while changing only the declared World. The exact `(backing-store reads / Demand Faults / evictions)` results were:

| World | P0 | F0 | F1 | F2 | F3 |
| --- | --- | --- | --- | --- | --- |
| T1-B repeated loop | `24/24/24` | `24/0/24` | `24/24/24` | `24/0/24` | `24/12/24` |
| T3 first-order ambiguity | `24/24/24` | `30/6/30` | `24/24/24` | `30/6/30` | `24/18/24` |
| T4 cold goto | `2/2/2` | `4/2/4` | `3/2/3` | `4/2/4` | `3/2/3` |
| T5 phase shift | `40/40/40` | `60/20/60` | `60/40/60` | `47/7/47` | `43/22/43` |

T1-B shows that forced action can be entirely useful even while evidence remains below the frozen qualification threshold. T3 shows that Abstention can remove ambiguous-row pollution while stable rows still qualify. T4 shows that Abstention does not protect against a stale action that remains `KNOWN`. In T5, F3's decisions from page 0 moved through three old-direction `KNOWN` decisions, fifteen `UNKNOWN` decisions, and two new-direction `KNOWN` decisions. The cumulative Grid adapts, but with measurable lag.

These Worlds refute a universal ranking. They do not authorize threshold tuning, a pooled winner, a wall-clock claim, or Predictor replacement without a separately qualified comparison.

## M1 development observation

M1 opened a separate contract for one controlled Predictor comparison. In the context-resolvable sequence `0,1,0,2,...`, P1 used `current_page`; P2 used `(previous_demand_page,current_page)`. Abstention remained ON, Feedback remained OFF, and every other declared input stayed fixed.

| Arm | Top1 | KNOWN / UNKNOWN | Reads / Faults / Evictions | Useful prefetches | Cells / context width |
| --- | --- | --- | --- | --- | --- |
| P0 | not applicable | not applicable | `24/24/24` | `0` | `0/0` |
| P1 | `18/24` | `12/12` | `24/12/24` | `12` | `4/1` |
| P2 | `24/24` | `24/0` | `24/0/24` | `24` | `4/2` |

P2 resolved this declared first-order ambiguity and moved all 24 reads before demand. It did not reduce physical reads or evictions. Equal non-zero cell counts are a property of this small fixture, not a general state-cost result; P2 still uses a wider context key. No general P2 ranking or production value claim follows.

Two counterexample Worlds kept the same comparison but changed the declared Trace:

| World / arm | Top1 | KNOWN / UNKNOWN | Reads / Faults / Evictions | Useful / wasted prefetches |
| --- | --- | --- | --- | --- |
| S1 first-order-sufficient / P1 | `20/20` | `20/0` | `20/0/20` | `20/0` |
| S1 first-order-sufficient / P2 | `20/20` | `20/0` | `20/0/20` | `20/0` |
| S2 frozen phase shift / P1 | `20/40` | `20/20` | `60/40/60` | `0/20` |
| S2 frozen phase shift / P2 | `20/40` | `1/39` | `41/40/41` | `0/1` |

S1 provides no incremental P2 benefit. In S2, Top1 accuracy and Demand Faults are equal, but P2's context identity turns 19 stale P1 actions into abstentions and avoids their reads and evictions. This is a useful counterexample to treating prediction accuracy as system value; it is not proof of general drift detection or adaptation.

## M3 development observation

M3 held P1, Abstention, Qualification, LRU, and execution fixed while changing only Feedback retention. `ROW_WINDOW_4` retains the four most recent observations in each current-page row; four was frozen because it equals the minimum row support.

| Arm | Top1 | KNOWN / UNKNOWN | Reads / Faults / Evictions | Prefetches | Useful / wasted |
| --- | --- | --- | --- | --- | --- |
| P0 | not applicable | not applicable | `40/40/40` | `0` | `0/0` |
| CUMULATIVE | `33/40` | `21/19` | `43/22/43` | `21` | `18/3` |
| ROW_WINDOW_4 | `37/40` | `35/5` | `42/7/42` | `35` | `33/2` |

In this phase shift, the window shortened page 0's transition from the old direction to the new direction from fifteen UNKNOWN decisions to one. It reduced faults sharply but issued fourteen more prefetches than CUMULATIVE and still used two more physical reads than P0. This does not identify an optimal window or establish robustness to bursty/noisy traces.

One frozen counterexample World then replaced the single phase shift with balanced three-access bursts that reverse repeatedly:

| B1 arm | Top1 | KNOWN / UNKNOWN | Reads / Faults / Evictions | Prefetches | Useful / wasted |
| --- | --- | --- | --- | --- | --- |
| P0 | not applicable | not applicable | `48/48/48` | `0` | `0/0` |
| CUMULATIVE | `36/48` | `24/24` | `48/24/48` | `24` | `24/0` |
| ROW_WINDOW_4 | `30/48` | `38/10` | `62/24/62` | `38` | `24/14` |

Both Feedback arms make the same 24 useful control prefetches and incur the same 24 Demand Faults. The short window additionally acts fourteen times on recent burst direction; every additional prefetch is evicted unused at a reversal, adding fourteen reads and evictions. Thus the phase-shift advantage is not monotonic: faster forgetting helps sustained drift but harms this burst-reversal World. This is a retained development counterexample, not a general claim that cumulative retention is better.

## C0 foundation

C0 moves from local mechanism diagnostics toward workload utility, but the first qualified slice is deliberately platform-neutral. It freezes a deterministic 4096-byte read-only tree-page format, two explicit request schedules, an independent query Oracle, and an application-cooperative observer protocol.

The observer carries only completed page-access facts. It tracks predecessors by the full `(run_id, world_id, query_id)` identity, never joins interleaved runs, Worlds, or queries, and forms a transition only for consecutive ordinals. A missing, duplicated, or reordered event breaks predecessor continuity instead of inventing a transition across missing facts. The independent Oracle reconciles every declared request and all 64 possible selector paths.

The fixture contains 85 pages (`348160` bytes) and has dataset SHA-256 `2755fac96ea89add7ac9a364e0710d50f841c986f6da743441092a4df0a06480`. It is a format/semantics fixture, not a pressure or performance workload. No `mmap`, `readahead`, cgroup, page-cache preparation, wall-clock comparison, C0-D utility result, CapabilityCertificate, A0 admission, or runtime authority has been implemented or claimed.

## C0-D WSL environment preflight

The first Linux coordinate is Ubuntu 24.04.5 LTS under WSL2, stored in `D:\WSL\AdaptiveVMPolicyLab-Ubuntu-24.04`. The source, build outputs, and probe files live on its ext4 filesystem. Rust is pinned to 1.100.1, and the non-root `avmlab` user owns the experiment work tree.

The formal preflight applied 64/128 MiB memory limits, zero cgroup swap, 50% CPU, and 64 tasks to a transient child service. It then prepared a deterministic 1 MiB ext4 file with file-specific `POSIX_FADV_DONTNEED`, observed zero resident pages, issued `readahead(fd, 524288, 4096)`, and independently observed only the requested page resident during the bounded poll. These facts qualify the action and observation plumbing, not query performance.

The WSL root records block-I/O activity, but `io` is not enabled in the root cgroup subtree and child services do not expose `io.weight`. This coordinate is therefore frozen as `ROOT_ACCOUNTING_ONLY`: it can support a single-workload Development signal search, but it cannot establish per-cgroup I/O enforcement, neighbor protection, Native/Adaptive non-regression, or a CapabilityCertificate.

## C0-D Native/Adaptive development observation

The formal post-seal replay held the WSL environment, kernel, ext4 dataset, cgroup limits, open-loop arrival plan, cache protocol, workload bytes, arm order, and fixed `P1 + Abstention + CUMULATIVE` sidecar constant. The sole primary variable was the adaptive one-page `readahead` layer OFF versus ON. All eight arms passed correctness, cache-boundary, accounting, drain, and policy-resource gates. Rust reconciliation and a separate Python implementation agreed on every retained arm and pair.

| World | Pair | Native P99 | Adaptive P99 | P99 change | Completion-span change |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stable locality | 0 | `25.197 s` | `32.056 s` | `+27.224%` | `+20.595%` |
| Stable locality | 1 | `26.311 s` | `30.363 s` | `+15.401%` | `+11.803%` |
| Frozen phase shift | 0 | `27.654 s` | `31.132 s` | `+12.578%` | `+9.888%` |
| Frozen phase shift | 1 | `27.527 s` | `34.334 s` | `+24.731%` | `+19.168%` |

Higher latency is worse, so both Worlds classify as `CONSISTENT_NEGATIVE_SIGNAL`. The layer did not merely fail to establish a positive signal; it consistently regressed both paired measures in this frozen, highly queued WSL2 domain.

The strongest mechanism diagnostic is timing. Across the four Adaptive arms, only `7,428 / 296,381` attributable prefetch actions (`2.51%`) were issued before their next demand; `288,953` (`97.49%`) arrived after it. Median issue lead was roughly `-5.7` to `-6.0` microseconds even though median observation opportunity was roughly `+10.4` microseconds. This supports a narrow diagnosis that sidecar scheduling consumed the available lead in this coordinate. It does not prove that lateness is the only cause, that inline execution would win, or that adaptive prefetch is generally harmful.

VeriTrail `PASS` means the Development evidence chain is internally admissible: ten hard assertions passed with no missing evidence or contamination, and a second reconciler verified the bundle hashes and identities. It does not reverse the negative effect, create a CapabilityCertificate, authorize A0, establish neighbor protection, or support a native-Linux/bare-metal claim.

## C0-D sidecar decomposition development observation

One evidence-directed follow-up introduced a `SHADOW` arm between Native and Adaptive. Shadow runs the same observer, background policy thread, P1 qualification, Feedback, residency checks, and accounting as Adaptive, but suppresses the action immediately before `readahead`. The two frozen arm orders form four Native/Shadow/Adaptive trios while retaining the same WSL coordinate, dataset, workload, cache protocol, policy, and resource envelope.

| World | Trio | Shadow vs Native P99 | Adaptive vs Shadow P99 | Adaptive vs Native P99 |
| --- | ---: | ---: | ---: | ---: |
| Stable locality | 0 | `+25.910%` | `-16.669%` | `+4.922%` |
| Stable locality | 1 | `+30.875%` | `-10.099%` | `+17.658%` |
| Frozen phase shift | 0 | `+38.603%` | `-4.681%` | `+32.115%` |
| Frozen phase shift | 1 | `+38.210%` | `-2.412%` | `+34.877%` |

Higher latency is worse. Shadow is consistently slower than Native, while enabling the frozen `readahead` action consistently reduces latency relative to Shadow but never enough to recover the sidecar cost. Completion-span deltas show the same direction in every trio. Both independent reconcilers therefore classify both Worlds as `SIDECAR_OVERHEAD_CONSISTENT`, not `ACTION_OVERHEAD_CONSISTENT`.

This changes the narrow mechanism diagnosis: the retained regression is not consistently attributable to the `readahead` syscall marginal. It is consistent with cost in the observed sidecar path as a whole. The experiment does not uniquely locate that cost, prove that inline execution would be safe or beneficial, or authorize a change in failure-isolation architecture. It creates no CapabilityCertificate and does not authorize A0, Confirmation, tuning, or production use.

## C0-D observer decomposition development observation

The C0-D sidecar is a same-process background thread behind a bounded non-blocking Rust channel, not a separate process. A second bounded diagnostic introduced `OBSERVER_ONLY`: it transports and validates the same completed-access events and query-local continuity facts as Shadow, but does not build a Grid, rank candidates, inspect residency, qualify proposals, or issue actions. Adaptive and `readahead` are absent from this experiment.

The formal post-seal replay produced these P99 marginals; positive means regression:

| World | Trio | ObserverOnly vs Native | Shadow vs ObserverOnly | Shadow vs Native |
| --- | ---: | ---: | ---: | ---: |
| Stable locality | 0 | `+10.500%` | `+12.487%` | `+24.298%` |
| Stable locality | 1 | `+16.935%` | `+11.469%` | `+30.347%` |
| Frozen phase shift | 0 | `+14.015%` | `+14.702%` | `+30.777%` |
| Frozen phase shift | 1 | `+4.612%` | `+18.229%` | `+23.681%` |

Completion-span deltas have the same direction in all four formal trios. Process CPU also rises: ObserverOnly is `+34.9%` to `+49.8%` over Native, and the full Shadow path adds a further `+1.9%` to `+12.6%` over ObserverOnly. Rust and independent Python reconciliation agree exactly, and VeriTrail passes all thirteen hard assertions without missing evidence or contamination.

The retained pre-seal setup run is deliberately not hidden: its phase-shift trio 0 measured ObserverOnly `9.72%` faster than Native even though process CPU was higher. Thus the formal `COMBINED_OVERHEAD_CONSISTENT` label is valid only for formal attempt-001; the broader retained evidence does not support a universal observer-overhead claim. The full-policy `SHADOW - OBSERVER_ONLY` marginal does regress in all eight pre-seal and formal trios, making policy work the more stable next optimization target in this coordinate.

These results remain bound to this hardware, WSL2 kernel, mmap workload, one-millisecond arrival process, memory envelope, and implementation hashes. They do not establish behavior on native Linux, other storage, or another business workload. No CapabilityCertificate exists, and A0, inline execution, tuning, Confirmation, or production authority remain unauthorized.

## C0-D policy-stage decomposition development observation

The retained observer diagnostic found that `SHADOW - OBSERVER_ONLY` regressed in all eight pre-seal and formal trios. A third bounded diagnostic therefore inserted `LEARN_ONLY` between ObserverOnly and Shadow. LearnOnly performs the unchanged cumulative first-order Grid update but does no dataset mapping, ranking, residency inspection, qualification, proposal recording, or action. The formal experiment contains two mirrored Native/ObserverOnly/LearnOnly/Shadow quartets per World; Adaptive and `readahead` remain absent.

The formal post-seal P99 marginals are shown below. Positive values mean regression relative to the immediately preceding stage, except the final column, which compares the complete Shadow path with Native.

| World | Quartet | ObserverOnly vs Native | LearnOnly vs ObserverOnly | Shadow vs LearnOnly | Shadow vs Native |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stable locality | 0 | `+23.228%` | `+0.552%` | `-4.849%` | `+17.901%` |
| Stable locality | 1 | `-8.064%` | `+15.071%` | `-0.586%` | `+5.172%` |
| Frozen phase shift | 0 | `+9.215%` | `+19.947%` | `+3.388%` | `+35.437%` |
| Frozen phase shift | 1 | `+10.008%` | `+16.682%` | `-0.133%` | `+28.188%` |

Rust and independently implemented Python reconciliation agree on all sixteen arms, four quartets, identities, percentiles, and classifications. VeriTrail passes all fourteen hard assertions with no missing evidence or contamination, and a second independent reconciler verifies the retained bundle bytes.

The formal evidence classifies Stable locality as `MIXED_OR_NULL`: the ObserverOnly and Grid marginals change substantially across the mirrored quartets, and the later decision path does not regress in either one. Frozen phase shift is `GRID_OVERHEAD_CONSISTENT`: Grid maintenance regresses by more than the inherited one-percent diagnostic threshold in both quartets, while the decision-stage marginal is mixed. The complete Shadow path still regresses against Native in all four formal quartets.

This narrows the diagnosis without establishing a universal cause. In this coordinate, cumulative Grid maintenance is a stable cost only in the phase-shift World; observer, Grid, and decision marginals are not interchangeable with a production cost model, and the valid pre-seal run did not reproduce every formal stage classification. No CapabilityCertificate exists, and the result does not authorize tuning, inline execution, A0, Confirmation, native-Linux claims, or production use.

## Method

The working rule is simple: freeze enough to make the next comparison meaningful, run it, retain contradictions and first failures, and update only the premise that evidence actually overturns. Contracts are evidence coordinates, not scripture.


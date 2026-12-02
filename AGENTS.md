# AdaptiveVMPolicyLab project instructions

## Current state

This repository has a qualified `M0 DEVELOPMENT` baseline, an isolated `M1 DEVELOPMENT` Predictor witness, an evidence-directed `M3 DEVELOPMENT` Feedback-retention witness, one formally reconciled C0-D Native/Adaptive Development comparison, and bounded C0-D sidecar-, observer-, and policy-stage-decomposition diagnostics. M2 is intentionally deferred. All contracts remain candidates. Each harness is qualified only for the exact source/config/E0 coordinates published in `docs/evidence-index.md`; this does not authorize confirmation or universal strategy-effect claims.

The user authorizes autonomous, evidence-driven progress through M5. Stop and return to the user only when a concrete counterexample breaks the research question or a core invariant, when the next step requires an ungranted risk/resource boundary, or when system-level value trade-offs cannot be mechanically decided. Ordinary implementation failures and negative experimental results are retained and handled inside the loop.

## Working method

1. Reconstruct the exact code, config, run, and artifact identities before acting.
2. Choose the smallest experiment that can answer the current question.
3. Preserve first failures and raw outputs; a later pass does not erase them.
4. Keep implementation correctness, run completion, harness qualification, effect interpretation, and next-step authorization separate.
5. If practice breaks a premise, version only the affected contract/config boundary. Do not rewrite an old run.

## Branch lifecycle

- Use one single-purpose branch for one bounded question or repository-maintenance change.
- The normal lifecycle is `main -> experiment/<one-question> or docs/<one-question> -> pull request -> protected merge -> exact-main CI and readback -> branch deletion`.
- A merged branch is not an archive authority. The pull request, exact commits, retained artifacts, and evidence index carry the recoverable history.
- Delete merged local and remote branches only after their tips are accounted for by the merged pull request and exact-main readback has passed.
- Do not delete an unmerged branch, a branch with unexplained unique commits, or retained evidence merely to make the branch list look clean.

## M0 boundary

- Implement only deterministic demand paging, LRU, the fixed P1 transition grid, qualification, DemandOnly/ForcedGrid/UnknownGrid, atomic prefetch, append-only events, and independent references.
- E0 must close before Development E1 is interpreted.
- Do not add E2/E3, confirmation statistics, asynchronous I/O, alternate predictors, RL, LLM, or a generic plugin framework without a new explicit decision.
- Production and reference paths must not share simulator, grid, ranking, or qualification helpers.

## M1 boundary

- M1 changes only the Predictor context key: P1 `current_page` versus P2 `(previous_demand_page, current_page)`.
- Abstention stays ON, Feedback stays OFF, and the World, LRU, thresholds, execution timing, and target remain fixed.
- The P2 implementation is a dedicated comparison path, not authorization for a generic Predictor framework or additional Predictor families.
- M1 production and reference paths may share data contracts only; they must not share Predictor, ranking, qualification, memory, or runner helpers.

## M3 boundary

- M3 keeps P1, Abstention, Qualification, LRU, and atomic execution fixed; only Feedback retention changes.
- CUMULATIVE inherits the qualified M0 path. ROW_WINDOW_4 retains the last four observations per current-page row.
- Window size four is a frozen development stress bound tied to `MIN_ROW_SUPPORT`, not a tuned optimum.
- B1 is the single bounded M3 counterexample World: a balanced warmup followed by repeated three-access burst reversals. Do not extend the Trace after observing results.
- M3 does not authorize adaptive window tuning, decay families, noisy-workload robustness claims, or production use.
- The new window production and reference paths may share data contracts only.

## C0 foundation boundary

- The qualified C0 slice is platform-neutral foundation evidence only: deterministic 4096-byte index pages, explicit request schedules, an independent Oracle, and prefix-only observer messages.
- It does not authorize claims about Linux execution, `mmap`, `readahead`, cgroup pressure, page-cache state, latency, throughput, net utility, a CapabilityCertificate, A0, or an AuthorityLease.
- Observer predecessors are keyed by the full `(run_id, world_id, query_id)` identity. Only consecutive ordinals form transitions; gaps, duplicates, reordering, and query completion break continuity.
- Future timing must distinguish observation opportunity from `readahead` issue lead. The next-demand timestamp is captured before first page touch, issue lead may be negative, and syscall return is not page readiness.
- Windows, WSL2, VM, cloud, and bare-metal results are distinct environment coordinates and require separate qualification.

## C0-D WSL preflight boundary

- The qualified WSL slice establishes only that one Ubuntu 24.04 ext4 environment can apply frozen memory/CPU/task limits, prepare a file-specific cold cache, issue one-page `readahead`, and observe target residency independently.
- The exact environment is qualified only at the source/config/plan coordinates published in `docs/evidence-index.md`.
- I/O authority is `ROOT_ACCOUNTING_ONLY`; do not claim child I/O enforcement or neighbor protection.
- Attempts 001 and 002 are development setup runs. Attempt 003 is the formal preflight run.
- Do not interpret preflight residency or syscall timing as query latency benefit.
- The preflight does not inherit the later Native/Adaptive result. Workload benefit and the real comparison have their own identities and evidence chain.

## C0-D Native/Adaptive Development boundary

- The formal comparison is bound only to source `58c0f23fd84982c6beff2665e1e44716ab67378d`, config `6c10faa7a2b1fd8a3d52d430835715085f7c64c703b78e87a476e5ba8e742e32`, dataset `196a4385d301d359e7eb2d757fac120eb70c3305cfc345cad7ad0341a451c798`, and sealed plan version 2.
- Attempt-003 is the successful pre-seal Development run. Attempt-004 is the formal post-seal replay. Its first VeriTrail evaluation is retained as `INCONCLUSIVE` because the adapter emitted subject identity as an undeclared variable; run-002 is `COMPLETED / PASS` after moving that identity without changing the plan or experiment.
- Both frozen Worlds are `CONSISTENT_NEGATIVE_SIGNAL`. This qualifies the measurement and negative Development observation, not the policy for use.
- Only 7,428 of 296,381 attributable actions were issued before the next demand; 288,953 were late. This timing is a diagnosis for this coordinate, not a universal causal proof.
- No CapabilityCertificate exists. A0, an AuthorityLease, Confirmation, neighbor protection, bare-metal claims, and production authority remain unauthorized.
- Do not tune the policy, workload, arrival rate, or timing against attempt-004 and then present the same Worlds as confirmation. Any follow-up is a new Development contract and must preserve this result.

## C0-D sidecar-decomposition Development boundary

- The diagnostic is bound only to source `c51e2698f3948bd7271fe48dd84f4edffd0f211c`, config `8df9410d0436d79a7ae0d681af00b2790c63fd151c4cddf5e69ceacb47cd9dcc`, dataset `196a4385d301d359e7eb2d757fac120eb70c3305cfc345cad7ad0341a451c798`, and sealed plan version 1.
- `SHADOW` executes the complete observed sidecar path but suppresses the action immediately before `readahead`. It is a mechanism-decomposition arm, not a deployment mode or third candidate policy.
- Attempt-001 contains twelve valid arms and four frozen Native/Shadow/Adaptive trios. VeriTrail run-001 and both independent reconciliations pass without missing evidence or contamination.
- In all four trios, Shadow regresses against Native, Adaptive improves against Shadow, and Adaptive still regresses against Native. The two Worlds are therefore `SIDECAR_OVERHEAD_CONSISTENT`, while action overhead is not consistent.
- This diagnostic does not uniquely identify queueing, scheduling, channel handoff, instrumentation, or any other internal sidecar component as the cause. It does not prove an inline path would win.
- No CapabilityCertificate exists. A0, Confirmation, inline execution, altered failure isolation, neighbor protection, bare-metal claims, and production authority remain unauthorized.
- This is the sole late-action follow-up authorized by the Native/Adaptive result. Any architectural move from sidecar to inline execution requires a new evidence-directed contract and explicit treatment of the changed fault-isolation boundary.

## C0-D observer-decomposition Development boundary

- The C0-D "sidecar" is a background thread behind a bounded non-blocking Rust channel in the same process. It is not process isolation. Describe its boundary as thread/panic containment and critical-path decoupling.
- The observer-decomposition candidate changes only the background-thread work: `OBSERVER_ONLY` retains event transport, identity checks, query-local continuity, and drain behavior but performs no Grid, ranking, residency, qualification, or action work.
- The frozen arms are Native, ObserverOnly, and Shadow. Adaptive and `readahead` are absent. No result can grant action authority.
- This is the only follow-up opened by `SIDECAR_OVERHEAD_CONSISTENT`. Do not add inline execution, tune the workload or policy, or search for a positive result inside this contract.
- The diagnostic is qualified only for source `c09e04f7c69afaad27ce70b1211e20d1583fd3c5`, config `f537d6121c93aa79d68f5817cd312e1094f314b93ee7e71800112507f4c81a27`, dataset `196a4385d301d359e7eb2d757fac120eb70c3305cfc345cad7ad0341a451c798`, and sealed plan version 1.
- Formal attempt-001 contains twelve valid arms, exact Rust/Python agreement, and VeriTrail `COMPLETED / PASS` with thirteen hard assertions, no missing evidence, and no contamination.
- Both formal Worlds are `COMBINED_OVERHEAD_CONSISTENT`. The pre-seal setup run has one negative ObserverOnly-minus-Native marginal, so do not generalize observer overhead across runs. `SHADOW - OBSERVER_ONLY` regresses in all eight retained trios and is the stable mechanism observation.
- No CapabilityCertificate exists. A0, inline execution, policy tuning, Confirmation, native-Linux claims, and production authority remain unauthorized.

## C0-D policy-stage-decomposition Development boundary

- This candidate is opened only by the retained observation that `SHADOW - OBSERVER_ONLY` regressed in all eight observer-decomposition trios.
- It changes only background-thread stage depth. `LEARN_ONLY` adds the unchanged cumulative first-order Grid update to `OBSERVER_ONLY`, but performs no mapping, ranking, residency check, qualification, proposal recording, or action.
- The frozen arms are Native, ObserverOnly, LearnOnly, and Shadow in two mirrored quartets per World. Adaptive and `readahead` are absent.
- Dataset, workload, schedule, environment, cgroup, cache preparation, policy parameters, event semantics, and channel capacity remain unchanged. Do not tune against earlier results or search for a positive result.
- The plan may assert identities, execution validity, arm semantics, independent agreement, and no authority. It must not preregister an effect direction.
- The first pre-seal run at source `774d48e5db09454eeab2b3d5f4e63027be263428` is invalid because the runtime emitted the old arm-report schema and the Rust reconciler rejected it. Its sixteen arm reports remain retained and are not effect evidence.
- The diagnostic is qualified only for source `b1ab5e0b27d7189c92d5828ba1a7d4467c899db6`, config `3b14f2d71ef5334243320250ff5ff4df9aff794f10531cbbc143a9bdc49662ff`, dataset `196a4385d301d359e7eb2d757fac120eb70c3305cfc345cad7ad0341a451c798`, and sealed plan version 2 with digest `70b3bafbf92d4878878d501b343761d37bc2a724c954c1abd1b09690c464f8fd`.
- Formal attempt-001 contains sixteen valid arms, exact Rust/Python agreement, and VeriTrail `COMPLETED / PASS` with fourteen hard assertions, no missing evidence, and no contamination. The retained bundle also passes independent byte and identity reconciliation.
- Stable locality is `MIXED_OR_NULL`. Frozen phase shift is `GRID_OVERHEAD_CONSISTENT`. The complete Shadow path regresses against Native in all four formal quartets, while the internal observer, Grid, and decision marginals do not support a universal-cause claim.
- No CapabilityCertificate exists. A0, inline execution, policy tuning, Confirmation, native-Linux claims, and production authority remain unauthorized.

## Read order

Read `README.md` and the relevant config/contract pair under `config/` and `docs/` before changing experiment semantics.


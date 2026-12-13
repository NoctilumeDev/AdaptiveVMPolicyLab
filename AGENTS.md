# Working on Adaptive VM Policy Lab

Read the [README](README.md) for the result and the [research report](docs/research-report.md) for the comparisons behind it. Use the [evidence index](docs/evidence-index.md) to find the source commit, inputs and run for a claim. The [reproduction guide](docs/reproduce-c0d.md) separates checks on existing measurements from collecting new ones.

## Current scope

M0, M1 and M3 cover the simulator. M2 remains deferred. C0-D covers one Linux query workload under WSL2 and three follow-up experiments. The full predictor with prefetching raised p99 in all four original comparisons.

These are Development results. All contracts remain candidates. Each harness was checked with the specific code, configuration and E0 results in the index. No CapabilityCertificate exists. The results do not authorize Confirmation, A0 admission, an AuthorityLease, production use or claims about other systems.

The user permits autonomous experiments up to M5. Let the evidence determine whether another experiment is worth running. Record ordinary engineering failures, fix them and repeat the checks. Keep negative results.

Return to the user if a concrete counterexample breaks the research question or a core invariant, if the next step needs new resources or exposes an unapproved risk, or if someone needs to choose between competing system goals.

## Before changing an experiment

1. Read the matching [configuration](config/) and [original contract](docs/archive/). Check the source, run and artifact identities against the index. Several configurations record the exact contract hashes.
2. Pick the smallest comparison that answers the question. Specify the change, inputs, checks and stopping point before collecting results.
3. Preserve the raw output and the first failure even if a retry succeeds. If a result contradicts a premise, version only the affected contract or configuration. Leave the earlier record intact.
4. Check implementation correctness, run completion, harness qualification, measured effects and permission to proceed separately. A valid run can show a slowdown.

## Branch lifecycle

- Use one `experiment/<one-question>` or `docs/<one-question>` branch per change. Open a pull request against `main` and use the protected merge process.
- After merge, check CI for the exact commit on `main` and read back the published files. Confirm that the pull request accounts for the branch tip before deleting the local and remote branches.
- Keep unmerged branches and investigate any unexplained commits. The pull request, commits, evidence index and artifacts preserve the history after branch cleanup.

## Simulation rules

**M0.** Keep demand paging deterministic. Use capacity-bounded LRU, the fixed P1 transition grid, qualification, DemandOnly, ForcedGrid, UnknownGrid, atomic prefetch and append-only events. Check E0 before interpreting E1. The original baseline excludes E2/E3, confirmation statistics, asynchronous I/O, alternate predictors, RL, LLMs and plugin frameworks unless separately approved. The reference implementation must compute simulation, counts, rankings and qualification independently.

**M1.** Change only the predictor key. P1 uses the current page, P2 the previous and current pages. Keep abstention on and feedback off. Hold the trace, LRU, thresholds, timing and target fixed. P2 is a dedicated comparison. Other predictor families and a plugin framework are outside this experiment. Production and reference paths may share data definitions only.

**M3.** Change only how much history P1 remembers. Keep abstention, qualification, LRU and atomic timing fixed. `CUMULATIVE` uses M0’s full history. `ROW_WINDOW_4` keeps the last four completed transitions per current page. Four matches `MIN_ROW_SUPPORT`. We chose it before testing. The window implementations may share data definitions only.

B1 tests a balanced warmup followed by repeated reversals every three visits. Stop at the declared end of that trace. The result leaves window tuning, decay, noisy workloads and production use outside M3.

## Query workload and Linux setup

**C0.** The portable tests cover deterministic 4 KiB pages, scheduled requests, an independent result checker and observation of past accesses. They do not exercise Linux I/O or establish workload benefit.

- Track the preceding access by `(run_id, world_id, query_id)`. Learn only from consecutive ordinals. Break continuity on gaps, duplicates, reordering or completion.
- Time the start of each demand before touching the page. Record the observation timestamp after the touch, before sending. Keep the observation window and actual issue lead separate. Issue lead may be negative. Successful `readahead` does not establish page readiness.
- Treat Windows, WSL2, virtual machines, cloud hosts and bare metal as distinct environments. Each needs its own checks.

**WSL preflight.** Attempts 001 and 002 were setup runs. Attempt 003 checked memory, CPU and task limits, file-specific cache preparation, one-page `readahead` and independent cache residency on Ubuntu 24.04 with ext4. The original setup had root I/O counters only (`ROOT_ACCOUNTING_ONLY`). We did not enforce child I/O limits or test neighboring workloads. A passing probe says nothing about query latency.

## Linux comparisons

Use the exact commits, configurations, dataset and plan versions in the [Linux evidence tables](docs/evidence-index.md#linux-query-experiments). The sidecar is a Rust thread in the worker process, connected by a bounded nonblocking channel. It can contain a thread panic and let the worker continue. It offers no process isolation.

Each follow-up answers the one question that prompted it. Keep the workload, inputs, scheduling, environment, resource limits, cache preparation, policy settings, events and channel capacity fixed. Do not tune for a positive result or reuse a run as Confirmation. Inline execution or a change to fault isolation requires a separate decision and contract.


<details>
<summary>Recorded inputs for the four Linux comparisons</summary>

All four use dataset SHA-256 `196a4385d301d359e7eb2d757fac120eb70c3305cfc345cad7ad0341a451c798`.

- [Native vs. Adaptive](docs/evidence-index.md#native-vs-adaptive), plan v2
  - Source `58c0f23fd84982c6beff2665e1e44716ab67378d`
  - Config `6c10faa7a2b1fd8a3d52d430835715085f7c64c703b78e87a476e5ba8e742e32`
  - Plan digest `cbcc1bc85896fb9ca39c8670fe7c6ecdc3593be5df140254583e346c83236b7d`
- [What the prefetch call changed](docs/evidence-index.md#what-the-prefetch-call-changed), plan v1
  - Source `c51e2698f3948bd7271fe48dd84f4edffd0f211c`
  - Config `8df9410d0436d79a7ae0d681af00b2790c63fd151c4cddf5e69ceacb47cd9dcc`
  - Plan digest `cd703a827794933634260e6f84047e67b977c0780632e3dd3e41564747480866`
- [The cost of collecting events](docs/evidence-index.md#the-cost-of-collecting-events), plan v1
  - Source `c09e04f7c69afaad27ce70b1211e20d1583fd3c5`
  - Config `f537d6121c93aa79d68f5817cd312e1094f314b93ee7e71800112507f4c81a27`
  - Plan digest `1dd2e0599ba975cc7046faff7de7e2143d1ff6bd8d79ef90fb204895c6da88ea`
- [The cost of learning and choosing](docs/evidence-index.md#the-cost-of-learning-and-choosing), plan v2
  - Source `b1ab5e0b27d7189c92d5828ba1a7d4467c899db6`
  - Config `3b14f2d71ef5334243320250ff5ff4df9aff794f10531cbbc143a9bdc49662ff`
  - Plan digest `70b3bafbf92d4878878d501b343761d37bc2a724c954c1abd1b09690c464f8fd`

</details>

### Native and Adaptive

Attempt 003 preceded the sealed plan. Attempt 004 is the formal replay. The first VeriTrail check reported `INCONCLUSIVE` because the adapter supplied subject identity as an undeclared variable. Run 002 passed after that field moved. The plan and experiment stayed the same.

Both patterns yielded `CONSISTENT_NEGATIVE_SIGNAL`. Of 296,381 calls with a following access, 7,428 went out at or before that access and 288,953 went out later. This prompted the sidecar comparison. Timing alone cannot explain the whole effect.

### Keeping the predictor but skipping the prefetch

`SHADOW` runs the full predictor and stops just before `readahead`. It is a diagnostic control. Attempt 001 contains 12 valid runs in four groups. The VeriTrail check and both independent checks passed with no missing evidence or contamination.

Native had the lowest p99 and Shadow the highest in every group. Both patterns yielded `SIDECAR_OVERHEAD_CONSISTENT`. The comparison leaves scheduling, channel handoff, queueing and instrumentation costs unresolved. It cannot show that inline execution would help. It led only to the event collection test.

### Collecting events

`OBSERVER_ONLY` transfers events, checks identity and continuity, and drains the queue. It skips learning, ranking, cache checks and actions. The three versions here are Native, ObserverOnly and Shadow. None issues adaptive reads.

Attempt 001 contains 12 valid runs. Rust and Python agreed. All 13 VeriTrail assertions passed, with no missing evidence or contamination. Both patterns yielded `COMBINED_OVERHEAD_CONSISTENT`. In an earlier trial ObserverOnly beat Native once. Shadow had higher p99 than ObserverOnly in all eight earlier and formal comparisons. That finding motivated the last test.

### Counting transitions

`LEARN_ONLY` adds cumulative first-order counts to ObserverOnly. It skips mapping the file for the policy, ranking, residency checks, qualification, proposals and prefetches. Compare Native, ObserverOnly, LearnOnly and Shadow in both orders for each pattern. Check identities, validity, behavior, independent agreement and the absence of runtime authority. Leave the direction of the effect open.

The first trial at `774d48e5db09454eeab2b3d5f4e63027be263428` wrote the wrong report schema. Keep its 16 rejected reports out of the performance results. Formal attempt 001 has 16 valid runs. Rust and Python agreed, all 14 VeriTrail assertions passed without missing or contaminated evidence, and the independent bundle check passed.

The stable pattern produced `MIXED_OR_NULL` and the changing pattern produced `GRID_OVERHEAD_CONSISTENT`. Shadow had higher p99 than Native in all four comparisons. The individual costs varied.


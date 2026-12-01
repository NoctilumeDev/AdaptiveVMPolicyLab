# AdaptiveVMPolicyLab project instructions

## Current state

This repository has a qualified `M0 DEVELOPMENT` baseline, an isolated `M1 DEVELOPMENT` Predictor witness, and an evidence-directed `M3 DEVELOPMENT` Feedback-retention witness. M2 is intentionally deferred. All contracts remain candidates. Each harness is qualified only for the exact source/config/E0 coordinates published in `README.md`; this does not authorize confirmation or universal strategy-effect claims.

The user authorizes autonomous, evidence-driven progress through M5. Stop and return to the user only when a concrete counterexample breaks the research question or a core invariant, when the next step requires an ungranted risk/resource boundary, or when system-level value trade-offs cannot be mechanically decided. Ordinary implementation failures and negative experimental results are retained and handled inside the loop.

## Working method

1. Reconstruct the exact code, config, run, and artifact identities before acting.
2. Choose the smallest experiment that can answer the current question.
3. Preserve first failures and raw outputs; a later pass does not erase them.
4. Keep implementation correctness, run completion, harness qualification, effect interpretation, and next-step authorization separate.
5. If practice breaks a premise, version only the affected contract/config boundary. Do not rewrite an old run.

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
- The exact environment is qualified only at the source/config/plan coordinates published in `README.md`.
- I/O authority is `ROOT_ACCOUNTING_ONLY`; do not claim child I/O enforcement or neighbor protection.
- Attempts 001 and 002 are development setup runs. Attempt 003 is the formal preflight run.
- Do not interpret preflight residency or syscall timing as query latency benefit.
- A real Native/Adaptive Development comparison still requires a separate frozen workload size, open-loop arrival process, cache protocol, arm order, drain/timeout rule, resource budget, and interpretation contract.

## Read order

Read `README.md` and the relevant config/contract pair under `config/` and `docs/` before changing experiment semantics.


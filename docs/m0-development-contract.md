# M0 development contract 0.1

Status: `DEVELOPMENT_ONLY / CANDIDATE`

Source design candidate: `M0_自适应内存策略实验基线_0.4.md`, SHA-256 `07707d7af98b264c05a456d48e058de04d50963d6645585e34b9928acb0d830e`.

This file is the executable subset for the first run, not a replacement for the source design.

## Fixed for this slice

- declared page universe and deterministic numeric page order;
- demand paging and capacity-bounded LRU;
- first-order empirical transition counts learned from warmup and, for Feedback arms only, evaluation demand observations;
- no probability renormalization after resident pages are filtered;
- inclusive support, frequency, and actionable-margin thresholds;
- P0 DemandOnly plus the F0-F3 Abstention × Feedback composition;
- atomic prefetch after a sealed decision and before the next demand;
- append-only event records and separately implemented reference evaluators;
- deterministic replay, future isolation, edge cases, and reconciliation as E0 gates.

## Not claimed

E0 passing means only that the declared development harness survived its frozen gates. E1-E3 and the T1-B/T3/T4/T5 World Matrix are constructed development diagnostics, not confirmation results. The World Matrix directly shows that no one M0 arm dominates every declared metric in every tested World.

If a run exposes a broken premise, retain that run, create a new contract/config identity, and rerun the affected qualification. Do not edit the historical artifact into compliance.


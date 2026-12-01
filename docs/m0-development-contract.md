# M0 development contract 0.1

Status: `DEVELOPMENT_ONLY / CANDIDATE`

Source design candidate: `M0_自适应内存策略实验基线_0.4.md`, SHA-256 `07707d7af98b264c05a456d48e058de04d50963d6645585e34b9928acb0d830e`.

This file is the executable subset for the first run, not a replacement for the source design.

## Fixed for this slice

- declared page universe and deterministic numeric page order;
- demand paging and capacity-bounded LRU;
- first-order empirical transition counts learned only from warmup;
- no probability renormalization after resident pages are filtered;
- inclusive support, frequency, and actionable-margin thresholds;
- P0 DemandOnly, F0 ForcedGrid, and F1 UnknownGrid;
- atomic prefetch after a sealed decision and before the next demand;
- append-only event records and separately implemented reference evaluators;
- deterministic replay, future isolation, edge cases, and reconciliation as E0 gates.

## Not claimed

E0 passing means only that the declared development harness survived its frozen gates. Development E1 is one constructed diagnostic world, not a confirmation result and not evidence that abstention is universally beneficial.

If a run exposes a broken premise, retain that run, create a new contract/config identity, and rerun the affected qualification. Do not edit the historical artifact into compliance.


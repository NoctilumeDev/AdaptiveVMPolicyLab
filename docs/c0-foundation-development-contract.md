# C0 foundation development contract 0.1

Status: `FOUNDATION_ONLY / DEVELOPMENT_CANDIDATE`

This contract prepares the platform-neutral part of C0. It does not execute Linux `mmap`, `readahead(2)`, cgroup control, page-cache preparation, timed Native/Adaptive arms, or capability evaluation.

## Future C0 question

Under a frozen request-arrival process, memory budget, cache preparation protocol, and workload World, does Native Linux plus a fixed `P1 + Abstention + CUMULATIVE` sidecar improve end-to-end query utility relative to Native Linux without violating correctness or resource bounds?

The foundation candidate answers only whether the workload bytes, independent query truth, request schedule, and prefix-only observation semantics are deterministic and internally reconcilable before Linux execution is introduced.

## Fixed foundation workload

- Page size is exactly 4096 bytes.
- The read-only dataset is a complete four-way tree with three routing levels and 85 pages.
- Each internal page contains four explicit selector-to-child entries.
- Each leaf contains a deterministic value salt.
- Every page contains a digest over its first 4064 bytes; the final 32 bytes store that digest.
- A query key selects two bits at each routing level. The terminal result is the SHA-256 digest of the leaf salt followed by the query key in big-endian form.
- Dataset generation and the independent Oracle use separate implementations and may share only serialized data contracts and frozen constants.

The small dataset is a format and semantics fixture. It is not a memory-pressure or performance workload.

## Worlds and arrival semantics

The config contains two independently reported Worlds:

1. `STABLE_LOCALITY`: all query keys select the same root branch while varying below it.
2. `FROZEN_PHASE_SHIFT`: the first half selects root branch zero and the second half selects root branch three.

Each World contains an explicit open-loop request schedule. `planned_offset_us` is relative to a monotonic run origin. Request IDs are unique within a World and offsets are nondecreasing. The foundation does not sleep or measure latency; it validates that the future Linux runner can consume the exact schedule without inventing or dropping requests.

## Observer contract

The only page observation is:

```plaintext
PageAccessObserved
├── run_id
├── world_id
├── query_id
├── ordinal_in_query
├── current_page
└── observed_at_mono_ns
```

It deliberately contains no query key, next page, full chain, hit/fault label, or future identity.

- An observation is emitted for every completed logical demand access, including accesses that will later be cache hits.
- Predecessors are tracked by the full `(run_id, world_id, query_id)` identity; different runs, Worlds, or queries are never joined into a transition even when their numeric query IDs are equal.
- A transition is formed only when `ordinal_in_query` is exactly one greater than the last accepted ordinal for that query. A duplicate, reordering, or gap clears the predecessor and cannot create a transition across missing facts.
- Query completion removes its predecessor state.
- The eventual worker must use a nonblocking observer path: queue full, send failure, timeout, or sidecar absence falls back to Native progress.

The Linux runner must distinguish two timing facts:

```plaintext
observation_opportunity_ns = next_demand_start - observation_sent
issue_lead_ns              = next_demand_start - readahead_issue
```

`next_demand_start` is captured immediately before the worker first touches the next page. It is not the later observation timestamp emitted after that demand completes. `issue_lead_ns` may be negative and `readahead(2)` return must not be treated as proof that the page is resident or ready.

## Deferred Linux boundary

The future C0-D runner must freeze a Linux environment identity, `.wslconfig` or VM resource identity where applicable, page-cache preparation protocol, cgroup v2 limits, swap/zswap state, dataset-to-budget ratio, worker count, request horizon, drain/timeout rule, and exact `readahead(fd, page_offset, 4096)` action. None of those facts may be inferred from this foundation qualification.

Windows, WSL2, VM, cloud, and bare-metal results are separate environment coordinates. A pass on one does not qualify another.

## Required foundation qualification

The exact source/config must pass:

1. config and contract-identity validation;
2. deterministic dataset bytes and manifest identity;
3. page digest, layout, and corruption rejection;
4. production query execution reconciled against an independent Oracle for every declared request and every one of the 64 possible root-to-leaf selector paths;
5. same-prefix/different-suffix observation isolation;
6. per-query transition scope under interleaving and explicit query completion;
7. request-schedule accounting and deterministic replay;
8. reference import isolation and retained M0/M1/M3 regression gates.

## Interpretation boundary

A foundation pass means only that C0's platform-neutral workload and evidence contracts are ready to be connected to a separately qualified Linux Development runner. It cannot establish wall-clock benefit, non-regression, a CapabilityCertificate, A0 applicability, or any runtime authority.

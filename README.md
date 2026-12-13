# Adaptive VM Policy Lab

Can we speed up index queries by asking Linux to load the next page early?

We ran a query service on Ubuntu 24.04 under WSL2. Its read-only index was twice the size of its memory budget (256 MiB vs. 128 MiB). We added a background thread that learned which pages tended to follow each other. When it saw a strong pattern, it asked Linux to fetch the next page in advance.

**The original service was faster.** Across [four paired tests](docs/research-report.md#did-queries-finish-sooner), adding the predictor and prefetching increased 99th-percentile query latency (p99) by **12.6% to 27.2%**. We saw the slowdown both when the access pattern stayed stable and when it changed halfway through the test.

## What if we keep predicting but skip the prefetch?

Queries got even slower. In a separate experiment, we kept the background thread running and skipped just the call to `readahead`. Here’s one comparison with a stable access pattern. In each run, 99% of queries finished within the time shown.

| What the service did | p99 query latency |
| --- | ---: |
| [Let Linux handle paging on its own](artifacts/development/c0d-sidecar-decomposition/attempt-001/runs/C0S-STABLE-LOCALITY-V1/00-NATIVE/arm-report.json) | 27.23 s |
| [Predict the next page but skip the prefetch](artifacts/development/c0d-sidecar-decomposition/attempt-001/runs/C0S-STABLE-LOCALITY-V1/01-SHADOW/arm-report.json) | 34.28 s |
| [Predict the next page and ask Linux to load it](artifacts/development/c0d-sidecar-decomposition/attempt-001/runs/C0S-STABLE-LOCALITY-V1/02-ADAPTIVE/arm-report.json) | 28.57 s |

[All four comparisons](docs/research-report.md#what-did-prefetching-buy-us) in this follow-up had the same ordering. Once we were paying to make predictions, using them helped. The original service still had the lowest p99.

**Why seconds?** We scheduled a query every millisecond. A single worker couldn’t keep up, so requests queued. We timed each query from its scheduled arrival until it finished, including the wait in that queue.

## How much time did the predictor have?

Each query followed a chain of 32 pages. The worker read the current page to find the next one. It passed page numbers to the background thread as it went, then continued without waiting.

We [checked when the thread called Linux](docs/research-report.md#did-the-predictor-get-a-head-start) in the first experiment. We could pair 296,381 calls with the next page access in the same query, including warmup. **In 97.5% of those cases, the worker had already started that next access.**

Would prefetching pay off if the worker had more useful work to do between page accesses? That’s still an open question.

## Explore the experiment

- [Read the research report](docs/research-report.md) for the simulations, the Linux workload and the follow-up measurements.
- [Follow one query through the Rust code](docs/reading-the-code.md) to see what the worker knows and what the predictor has to guess.
- [Check the numbers or run the workload](docs/reproduce-c0d.md). The first check needs only Python and the released files.
- [Find the code, data and checks for a result](docs/evidence-index.md) or browse the [original experiment contracts](docs/archive/).

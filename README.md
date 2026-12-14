# Adaptive VM Policy Lab

I was reading about page faults in an operating systems textbook when a question struck me. If we want to load a page before a program asks for it, we have to guess which page comes next.

**Can we guess more accurately? And can we say “I don’t know” when we’re unsure?**

I borrowed an idea from [Qingye’s four gates](https://github.com/NoctilumeDev/Qingye/blob/c02e222848d8408e072a96113eb6836ebef68c6d/README.md?plain=1#L33-L40). When a request is unclear, the assistant can ask for more information. A page predictor can leave memory alone and learn from the next request.

## Can a guess cause a page fault?

Our simulated program kept switching between pages `0` and `2`. Both fit in memory. It had everything it needed.

Then we forced the predictor to guess. It fetched `1` and threw out `2` to make room. The very next request was for `2`.

Over [eight accesses](docs/research-report.md#can-a-guess-cause-a-page-fault), forcing a guess caused **four faults and twelve reads**. Letting the predictor skip weak guesses brought both counts back to zero.

## What if only one page fits?

We tried [twelve more switches between two pages](docs/research-report.md#can-we-avoid-faults-without-doing-more-reads) in a one-page cache. This time the predictor kept learning as the program ran.

| What the simulator did | Page faults | Total reads |
| --- | ---: | ---: |
| Wait for each request | 12 | 12 |
| Always guess and fetch ahead | 1 | 13 |
| Fetch ahead only when the pattern is clear | 5 | 12 |

The cautious predictor avoided **seven faults without an extra read**. Would a real program run faster?

## What happened on Linux?

We ran a query service on Ubuntu under WSL2 with a 256 MiB index and 128 MiB of memory. A background thread learned which pages usually followed each other. When the pattern looked strong, it asked Linux to fetch the next page early.

**Queries got slower.** Across [four paired tests](docs/research-report.md#did-queries-finish-sooner), 99th-percentile latency (p99) rose by **12.6% to 27.2%**.

Was the prefetch call to blame? We kept the predictor running and turned off just that call. **Queries got slower still.** Here’s [one follow-up comparison](docs/research-report.md#what-did-prefetching-buy-us). In each run, 99% of queries finished within the time shown.

| What the service did | p99 query latency |
| --- | ---: |
| [Let Linux handle paging on its own](artifacts/development/c0d-sidecar-decomposition/attempt-001/runs/C0S-STABLE-LOCALITY-V1/00-NATIVE/arm-report.json#L4133-L4147) | 27.23 s |
| [Predict the next page but skip the prefetch](artifacts/development/c0d-sidecar-decomposition/attempt-001/runs/C0S-STABLE-LOCALITY-V1/01-SHADOW/arm-report.json#L4133-L4147) | 34.28 s |
| [Predict the next page and ask Linux to load it](artifacts/development/c0d-sidecar-decomposition/attempt-001/runs/C0S-STABLE-LOCALITY-V1/02-ADAPTIVE/arm-report.json#L4133-L4147) | 28.57 s |

Prefetching won back 5.71 seconds at p99, leaving the service 1.34 seconds slower than the original. The times include queuing because queries arrived every millisecond and one worker couldn’t keep up.

In the simulator every prefetch finished before the next request. On Linux we matched 296,381 prefetch calls to the next page access in the same query. [In 97.5% of those cases](docs/research-report.md#did-the-predictor-get-a-head-start), the worker had already started that access.

**I’d leave the predictor off here.** On another system I’d start with how much of the data in use fits in memory and how long the program spends between page accesses. Those answers help me pick a policy to try. Timing the whole job tells me whether to keep it.

## Explore the experiment

- [Read the research report](docs/research-report.md) to see what changed when the access pattern shifted.
- [Follow one query through the Rust code](docs/reading-the-code.md) to see what the worker knows and what the predictor has to guess.
- [Replay the simulations](docs/reproduce-c0d.md#replay-the-simulations) or [check the Linux timings](docs/reproduce-c0d.md#check-the-first-four-comparisons).
- [Find the raw data](docs/evidence-index.md) or browse the [original experiment contracts](docs/archive/).

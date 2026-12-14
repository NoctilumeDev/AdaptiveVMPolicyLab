# Adaptive VM Policy Lab

I was reading about page faults in an operating systems textbook when a question struck me. To fetch a page before a program needs it, we have to guess which page comes next.

**Can we get better at guessing? And when we’re unsure, can we say “I don’t know” and skip the read?**

I borrowed an idea from [Qingye’s four gates](https://github.com/NoctilumeDev/Qingye/blob/c02e222848d8408e072a96113eb6836ebef68c6d/README.md?plain=1#L33-L40). When a request is unclear, the assistant can ask for more information. A page predictor can wait and see what the program asks for next.

## Can a guess cause a page fault?

Our simulated program kept switching between pages `0` and `2`. Both fit in memory. Once they were there, the program could keep going without another disk read.

The predictor counted how often one page followed another. After `0`, it had seen `1` and `2` once each. We made it fetch a page despite the tie. Since `2` was already in memory, the predictor chose `1`. To make room, it threw out `2`.

The very next request was for `2`. The program had to read it back in. **Our own prefetch had caused a page fault.**

Over eight requests, **eight prefetches and four faults added up to twelve reads**. We tried again and let the predictor skip a prefetch when it was unsure. This time it left both pages alone. **Zero faults, zero reads.**

Did it guess any better? [Both versions put the right page first four times out of eight](docs/research-report.md#can-a-guess-cause-a-page-fault). **What changed was when the predictor acted.**

## What if only one page fits?

We tried [twelve more requests alternating between the two pages](docs/research-report.md#can-we-avoid-faults-without-doing-more-reads). With the counts frozen after warmup, the predictor ranked the right page first **6 times out of 12**. Updating the counts as it went raised that to **11 out of 12**.

| What the simulator did | Page faults | Total reads |
| --- | ---: | ---: |
| Wait for each request | 12 | 12 |
| Keep learning and always fetch ahead | 1 | 13 |
| Keep learning and prefetch only when confident | 5 | 12 |

The two learning strategies agreed on every guess. The cautious one skipped five prefetches, four of which would have helped. Compared with waiting for every request, it avoided **seven faults without an extra read**. Would a real program run faster?

## What happened on Linux?

We ran a query service on Ubuntu under WSL2 with a 256 MiB index and a 128 MiB memory limit. A background thread learned which pages usually followed each other. When the pattern looked strong, it asked Linux to fetch the next page early.

**Queries got slower.** Across [four paired tests](docs/research-report.md#did-queries-finish-sooner), 99th-percentile latency (p99) rose by **12.6% to 27.2%**. We timed each query from its scheduled arrival until the worker finished reading the last page.

Was the prefetch call to blame? In a [separate experiment](docs/research-report.md#what-did-prefetching-buy-us), we reran both versions and added a third that predicted without prefetching. Here’s one group of runs. Roughly 99% of queries in each run took the time shown or less.

| What the service did | p99 query latency |
| --- | ---: |
| [Let Linux handle paging on its own](artifacts/development/c0d-sidecar-decomposition/attempt-001/runs/C0S-STABLE-LOCALITY-V1/00-NATIVE/arm-report.json#L4133-L4147) | 27.23 s |
| [Predict the next page but skip the prefetch](artifacts/development/c0d-sidecar-decomposition/attempt-001/runs/C0S-STABLE-LOCALITY-V1/01-SHADOW/arm-report.json#L4133-L4147) | 34.28 s |
| [Predict the next page and ask Linux to load it](artifacts/development/c0d-sidecar-decomposition/attempt-001/runs/C0S-STABLE-LOCALITY-V1/02-ADAPTIVE/arm-report.json#L4133-L4147) | 28.57 s |

In this group, p99 with prefetching was **5.71 s lower** than with prediction alone. It was still **1.34 s higher (+4.9%)** than with Linux on its own. Why seconds? Queries arrived every millisecond. The single worker fell behind, and time in the queue counted too.

In the simulator every prefetch finished before the next access. Back in the first four Linux tests, we matched 296,381 prefetch calls to the next access in the same query. [In 97.5% of those cases](docs/research-report.md#did-the-predictor-get-a-head-start), the worker had already started that access. We checked the timing here, regardless of which page the predictor chose.

**I’d leave the predictor off here.** On another system I’d start with how much of the data in use fits in memory and how long the program spends between page accesses. Those answers help me pick a policy to try. Timing the whole job tells me whether to keep it.

## Explore the experiment

- [Read the research report](docs/research-report.md) to see what changed when the access pattern shifted.
- [Follow one query through the Rust code](docs/reading-the-code.md) to see what the worker knows and what the predictor has to guess.
- [Replay the simulations](docs/reproduce-c0d.md#replay-the-simulations) or [check the Linux timings](docs/reproduce-c0d.md#check-the-first-four-comparisons).
- [Find the raw data](docs/evidence-index.md) or browse the [original experiment contracts](docs/archive/).

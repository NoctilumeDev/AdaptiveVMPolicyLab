# Why our queries got slower with predictive prefetching

In our simulator, a page fault means the program asked for a page that wasn’t in memory. Fetching it early can prevent the fault. It still costs a read.

In one test, we cut page faults from **12 to 1** and read **one extra page**. Had we made the program faster, or just moved the work around?

We built a small read-only index service to find out. On our WSL2 machine, the service with predictive prefetching took longer to finish the same queries. The surprise came when we left the predictor running and stopped it from requesting pages. **Queries got slower still.**

[Check the published numbers](reproduce-c0d.md#check-the-first-four-comparisons) · [Find the raw data](evidence-index.md) · [See how the simulations worked](#what-the-simulations-taught-us)

## What a query does

A query starts at a page in a 256 MiB memory-mapped file. Each 4 KiB page contains four links. The request key tells the worker which link to follow, but the worker has to read the page to find out where that link goes. It visits 32 pages and returns a result that we check independently after timing the run.

The predictor runs on a second thread in the same Rust process. We call this thread the **sidecar**. It sees page numbers after the worker touches each page. It never sees the key or the links. If the worker visits A, B and C but the channel drops B, the predictor skips that transition. Learning A → C would teach it something that never happened.

For each page, the predictor keeps a running count of which pages followed it within the same query. It skips pages already in memory. It asks Linux to fetch one page with `readahead` only when all three conditions hold.

- It has seen at least four transitions from the current page.
- The most likely page outside the cache accounts for at least 60% of **all** transitions from that page.
- It leads the next eligible choice by at least 20 percentage points.

The experiment files call the Linux tests `C0-D`. The [protocol](archive/c0d-native-adaptive-development-contract.md) calls this predictor `P1 + Abstention + CUMULATIVE`.

[Follow one query through the Rust code](reading-the-code.md) to see why the worker can reach the next page before the predictor asks Linux for it.

## Did queries finish sooner?

We compared the same service with ordinary Linux paging (**Native**) and with the predictor and prefetching enabled (**Adaptive**). We tried two access patterns. In one, queries kept favoring the same link. In the other, the preferred link changed halfway through measurement. For each pattern, we ran Native first in one pair and Adaptive first in the other.

Each run included 4,096 warmup queries and 8,192 measured queries. After warmup we removed the index pages from the cache and checked that none remained. The predictor kept what it had learned.

**Why are these times in seconds?** We scheduled a query every millisecond, even when the only worker was busy. Requests piled up. We timed each query from scheduled arrival to completion, including time in the queue.

For p99, we sorted the 8,192 latencies from shortest to longest and took the 8,111th value. The completion span runs from the first scheduled arrival to the last completion.

| Access pattern | Pair | Native p99 | Adaptive p99 | Change in p99 | Change in completion span |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stable locality | 0 | `25.197 s` | `32.056 s` | `+27.224%` | `+20.595%` |
| Stable locality | 1 | `26.311 s` | `30.363 s` | `+15.401%` | `+11.803%` |
| Pattern changes | 0 | `27.654 s` | `31.132 s` | `+12.578%` | `+9.888%` |
| Pattern changes | 1 | `27.527 s` | `34.334 s` | `+24.731%` | `+19.168%` |

**The predictor increased p99 and the time to finish the batch in all four pairs.** The changes above compare each Adaptive run with its own Native run. Positive percentages mean longer waits. [Results and individual runs](evidence-index.md#native-vs-adaptive)

## What did prefetching buy us?

Were the prefetch calls slowing us down, or was it the work we did before making them?

In a new experiment we added a third version, **Shadow**. It received the same events, updated counts, chose a page and checked the cache just as Adaptive did. It recorded the proposal but skipped the call to `readahead`.

| Access pattern | Group | Shadow vs. Native | Adaptive vs. Shadow | Adaptive vs. Native |
| --- | ---: | ---: | ---: | ---: |
| Stable locality | 0 | `+25.910%` | `-16.669%` | `+4.922%` |
| Stable locality | 1 | `+30.875%` | `-10.099%` | `+17.658%` |
| Pattern changes | 0 | `+38.603%` | `-4.681%` | `+32.115%` |
| Pattern changes | 1 | `+38.210%` | `-2.412%` | `+34.877%` |

Take the first row. The [original service](../artifacts/development/c0d-sidecar-decomposition/attempt-001/runs/C0S-STABLE-LOCALITY-V1/00-NATIVE/arm-report.json) had a p99 of **27.23 s**. Running [the predictor alone](../artifacts/development/c0d-sidecar-decomposition/attempt-001/runs/C0S-STABLE-LOCALITY-V1/01-SHADOW/arm-report.json) raised it to **34.28 s**. [Letting it prefetch](../artifacts/development/c0d-sidecar-decomposition/attempt-001/runs/C0S-STABLE-LOCALITY-V1/02-ADAPTIVE/arm-report.json) brought it back down to **28.57 s**.

In that group, prediction alone added **7.05 s** to p99. Prefetching recovered **5.71 s**. That left a **1.34 s** penalty compared with the original service. All four groups finished in the same order, both for p99 and for the time to finish the batch. [Three-way results](evidence-index.md#what-the-prefetch-call-changed)

## Did the predictor get a head start?

In the first experiment, we matched each successful prefetch call to the next access in the same query, when one existed. Across warmup and measurement, the worker had already started that access in **288,953 of 296,381 cases (97.5%)**. The remaining 7,428 calls went out before or at the start of that access.

The clock matters here. The worker [recorded the observation](https://github.com/NoctilumeDev/AdaptiveVMPolicyLab/blob/58c0f23fd84982c6beff2665e1e44716ab67378d/src/c0d_runtime.rs#L250-L264) just after touching a page, **before** trying to send the event. The median time from that timestamp to the next access was about 10.4 microseconds. By the time the background thread issued the prefetch, the next access had typically started 5.7 to 6.0 microseconds earlier.

The [archived protocol](archive/c0d-native-adaptive-development-contract.md) describes a window starting at a successful send and suggests late calls are skipped. In the implementation, the window starts before sending and the code [checks for lateness afterward](https://github.com/NoctilumeDev/AdaptiveVMPolicyLab/blob/58c0f23fd84982c6beff2665e1e44716ab67378d/src/c0d_runtime.rs#L288-L333), so a late request can still go out. This comparison tracks the next access by position in the query. It cannot tell us whether the predictor guessed the correct page or when that page reached the cache.

## Where did the time go?

We took the prefetch call out of the next two experiments and changed how much work the background thread did. Each column below shows the percentage change in p99 relative to the version named after “vs.” Each row compares runs from the same group.

### Just passing page numbers

**ObserverOnly** sends and checks events, keeps track of which query they belong to and drains the queue. It never learns a pattern or picks a page.

| Access pattern | Group | ObserverOnly vs. Native | Shadow vs. ObserverOnly | Shadow vs. Native |
| --- | ---: | ---: | ---: | ---: |
| Stable locality | 0 | `+10.500%` | `+12.487%` | `+24.298%` |
| Stable locality | 1 | `+16.935%` | `+11.469%` | `+30.347%` |
| Pattern changes | 0 | `+14.015%` | `+14.702%` | `+30.777%` |
| Pattern changes | 1 | `+4.612%` | `+18.229%` | `+23.681%` |

In these four groups, even collecting events increased p99. The process used 34.9% to 49.8% more CPU time than Native. But in [an earlier trial](../artifacts/development/c0d-observer-decomposition/preseal-001/observer-decomposition-report.json), collecting events **lowered** p99 by 9.72% in one group, despite using more CPU time.

One result did hold across all eight comparisons. Adding the rest of the predictor to ObserverOnly always made p99 worse. [Event collection results](evidence-index.md#the-cost-of-collecting-events)

### Counting transitions and choosing pages

We added a fourth version, **LearnOnly**, that counts transitions but stops before choosing a page. The measurements below come from a new set of runs.

| Access pattern | Group | ObserverOnly vs. Native | LearnOnly vs. ObserverOnly | Shadow vs. LearnOnly | Shadow vs. Native |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stable locality | 0 | `+23.228%` | `+0.552%` | `-4.849%` | `+17.901%` |
| Stable locality | 1 | `-8.064%` | `+15.071%` | `-0.586%` | `+5.172%` |
| Pattern changes | 0 | `+9.215%` | `+19.947%` | `+3.388%` | `+35.437%` |
| Pattern changes | 1 | `+10.008%` | `+16.682%` | `-0.133%` | `+28.188%` |

When the access pattern changed, adding the counts raised p99 by 19.9% and 16.7%. With a stable pattern the same step cost 0.6% in one comparison and 15.1% in the other. Even the direction of the change from collecting events flipped between those two runs.

Maintaining the table took about 171–279 ms of additional background CPU time per run. It grew to about 65,000 rows and 138,000–166,000 distinct transitions. The full predictor was consistently slower than Native, but the cost of individual steps varied. We can’t pin the whole slowdown on any one of them. [Counting and decision results](evidence-index.md#the-cost-of-learning-and-choosing)

## What the simulations taught us

The Linux tests grew out of small, repeatable page access sequences. In the simulator a prefetch finishes before the next access. That makes it easy to count faults and reads, but it gives a prediction all the time it needs. On Linux the worker can reach the next page while the predictor is still deciding.

### Can we avoid faults without doing more reads?

In [the cold-start test](../artifacts/development/e3/attempt-001/development-e3-result.json), we compared waiting for a page request with four ways of predicting the next page. We changed whether the predictor could skip a weak guess and whether it kept learning during the test.

| Version | Can skip a weak guess? | Keeps learning? | Reads | Demand faults | Evictions |
| --- | --- | --- | ---: | ---: | ---: |
| P0, demand only | — | — | 12 | 12 | 12 |
| F0 | No | No | 18 | 6 | 18 |
| F1 | Yes | No | 12 | 12 | 12 |
| F2 | No | Yes | 13 | 1 | 13 |
| F3 | Yes | Yes | 12 | 5 | 12 |

**Where did the extra read come from?** The cache held one page. During warmup the program visited `0, 1, 0, 2, 0`. Page 0 had led to page 1 once and page 2 once. F2 had to choose. The [tie went to the lower page number](../src/qualification.rs#L140-L147), so it fetched page 1.

The program asked for page 2. The cache [threw away page 1 unused](../artifacts/development/e3/attempt-001/F2/event-ledger.jsonl#L19-L27) and loaded page 2. The next eleven predictions were right. That accounts for all 13 reads — **one wrong guess, one read on demand and eleven useful prefetches**.

F3 could skip a weak guess. It saved one read and one eviction at the price of four more faults than F2. The Linux version also kept learning and could skip weak guesses. [Replay this example](reproduce-c0d.md#replay-the-simulations).

<details>
<summary>How did these five versions behave on four other access patterns?</summary>

Each cell gives reads / demand faults / evictions. [Full results](../artifacts/development/world-matrix/attempt-001/)

| Access pattern | P0 | F0 | F1 | F2 | F3 |
| --- | --- | --- | --- | --- | --- |
| T1-B repeated loop | `24/24/24` | `24/0/24` | `24/24/24` | `24/0/24` | `24/12/24` |
| T3 first-order ambiguity | `24/24/24` | `30/6/30` | `24/24/24` | `30/6/30` | `24/18/24` |
| T4 cold goto | `2/2/2` | `4/2/4` | `3/2/3` | `4/2/4` | `3/2/3` |
| T5 phase shift | `40/40/40` | `60/20/60` | `60/40/60` | `47/7/47` | `43/22/43` |

On the repeated loop F0 eliminated faults at no extra read cost. On the phase shift F1 kept making confident predictions based on an old pattern. It read 20 extra pages without preventing a single fault.

</details>

### Does the previous page help?

Look at the repeating sequence `0, 1, 0, 2, 0, 1, 0, 2`. What comes after 0? If you only see the current page, 1 and 2 are equally likely. If you arrived from 1, the next page is 2. If you arrived from 2, it’s 1.

That’s the difference between our first-order predictor (P1) and our second-order predictor (P2). We trained both on the warmup and left the counts unchanged for the test. [On that sequence](../artifacts/development/m1/attempt-001/development-m1-result.json), P2 moved all 24 reads ahead of demand. It still read 24 pages.

Then we tried two more sequences.

| Sequence | Predictor | Correct guesses | Prefetches used / wasted | Reads | Faults | Evictions |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| [Simple loop](../artifacts/development/m1-worlds/attempt-001/s1/run/development-m1-result.json) | P1 | 20/20 | 20 / 0 | 20 | 0 | 20 |
| Simple loop | P2 | 20/20 | 20 / 0 | 20 | 0 | 20 |
| [Pattern changes](../artifacts/development/m1-worlds/attempt-001/s2/run/development-m1-result.json) | P1 | 20/40 | 0 / 20 | 60 | 40 | 60 |
| Pattern changes | P2 | 20/40 | 0 / 1 | 41 | 40 | 41 |

The simple loop gave P2 nothing to improve. When the pattern switched from `0, 1` to `0, 2`, P2 saw a pair of pages it hadn’t seen in training. It skipped more guesses. Both predictors got the same number of answers right, yet P2 avoided 19 wasted reads.

### How quickly should a predictor forget?

We went back to P1 and let it update its counts. One version remembered the full history. The other remembered only the last four transitions **from each page**.

| Access pattern | History | Correct guesses | Prefetches used / wasted | Reads | Faults | Evictions |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| [One lasting change](../artifacts/development/m3/attempt-001/development-m3-result.json) | All | 33/40 | 18 / 3 | 43 | 22 | 43 |
| One lasting change | Last four | 37/40 | 33 / 2 | 42 | 7 | 42 |
| [Repeated reversals](../artifacts/development/m3-worlds/attempt-002/b1/run/development-m3-result.json) | All | 36/48 | 24 / 0 | 48 | 24 | 48 |
| Repeated reversals | Last four | 30/48 | 24 / 14 | 62 | 24 | 62 |

When the change lasted, a short memory cut faults from 22 to 7. When the next page after 0 switched every three visits, the predictor kept catching up just as the pattern reversed. It wasted 14 reads and prevented no extra faults. We kept the full history in the Linux tests.

## Where the result applies

We ran the service on Ubuntu 24.04 under WSL2 with ext4 and one worker. The worker and predictor shared a 128 MiB memory limit, a 96 MiB reclaim threshold, one CPU’s worth of quota and no swap. We measured I/O at the root of the cgroup hierarchy. We didn’t measure the effect on a neighboring service.

For this workload we would leave the predictor off. These are development measurements on one machine. A longer gap between page accesses or a more expensive miss could change the answer. A search index, remote memory or a storage device with its own processor would each need a fresh comparison with its usual behavior.

[Check the numbers or rerun the workload](reproduce-c0d.md) · [Look up the source, original contracts and failed attempts](evidence-index.md)

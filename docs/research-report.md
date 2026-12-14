# We avoided seven page faults. Would the program run faster?

I was reading about virtual memory when I started wondering how much trouble a bad guess could cause. If we bring a page into memory early, we might spare the program a wait. If memory is full, we have to make room. What if we throw out the very page the program needs next?

In [Qingye’s four-gate design](https://github.com/NoctilumeDev/Qingye/blob/c02e222848d8408e072a96113eb6836ebef68c6d/README.md?plain=1#L33-L40), an assistant can ask for clarification when it has too little information to act. I wanted to try the same idea with a page predictor. Give it an **“I don’t know”** option. When it takes that option, skip the prefetch and let the program’s next access tell us what it needed.

[Replay the examples](reproduce-c0d.md#replay-the-simulations) · [Jump to the Linux results](#did-queries-finish-sooner) · [Find the measurements](evidence-index.md)

## What the simulations taught us

The first experiments were small enough to work through by hand. Our simulator counts a **fault** when the program asks for a page missing from memory. It counts a **read** whenever it loads a page, including a page fetched early. When memory fills up, the page used least recently leaves first.

The predictor keeps a tally for each page. Each time the program goes from `0` to `2`, for example, it adds one to the count for `0 → 2`. We can freeze those counts after warmup or keep updating them.

### Can a guess cause a page fault?

Give the simulator room for two pages. During warmup the program visits `0, 1, 0, 2, 0`. That leaves `0` and `2` in memory. Freeze the counts. The next eight requests are `2, 0, 2, 0, 2, 0, 2, 0`.

With no prefetching, all eight requests hit. Now make the predictor fetch a page before each request, starting at the end of warmup.

1. It has seen `0 → 1` and `0 → 2` once each. Page `2` is already in memory, so it [fetches page 1 and evicts page 2](../artifacts/development/e1/attempt-001/F0/event-ledger.jsonl#L14-L18).
2. The program asks for `2`. Loading it back [evicts page 0](../artifacts/development/e1/attempt-001/F0/event-ledger.jsonl#L19-L21).
3. The predictor [brings page 0 back](../artifacts/development/e1/attempt-001/F0/event-ledger.jsonl#L23-L30) just before the program uses it.

That last prefetch counts as useful. But page `0` would still have been in memory if we’d left the cache alone.

We saw that cycle four times. The predictor made [four useful prefetches and four wasted ones](../artifacts/development/e1/attempt-001/development-e1-result.json). Add four reads on demand and we’d done **twelve reads for a job that originally took none**.

We ran the same eight requests again and let the predictor [skip a prefetch](../artifacts/development/e1/attempt-001/F1/event-ledger.jsonl#L14-L22). It skipped all eight. **Faults fell from 4 to 0 and reads from 12 to 0.**

Did it guess any better? With the counts frozen, both versions ranked the same page first at every step. They were [right four times out of eight](../artifacts/development/e1/attempt-001/development-e1-result.json#L3-L40). We score the top choice across all pages, including pages already in memory. Only pages outside the cache can be fetched.

### Can we avoid faults without doing more reads?

In [the next test](../config/m0-feedback-development.json), only one page fit. After the same warmup, the program alternated between `2` and `0` for twelve accesses. Waiting for each request meant twelve faults and twelve reads.

We let both predictors skip a prefetch when unsure. With the counts frozen after warmup, the first predictor [ranked the right page first 6 times out of 12](../artifacts/development/e2/attempt-001/development-e2-result.json#L3-L44). It skipped every prefetch. Updating the counts after each access raised the second predictor’s score to **11 out of 12**.

After four measured accesses, the second predictor had seen `0 → 2` three times and `0 → 1` once, including warmup. That met both the four-observation minimum and the [75% frequency threshold](../config/m0-feedback-development.json#L18-L23). It [fetched page 2 in time for the fifth request](../artifacts/development/e2/attempt-001/F3/event-ledger.jsonl#L51-L57).

**Why did the sixth request still fault?** Every time we’d left `2`, we’d gone to `0`. But that had happened only three times. The predictor needed four observations **from that page**, so it [skipped the prefetch and missed on page 0](../artifacts/development/e2/attempt-001/F3/event-ledger.jsonl#L56-L65).

The first four requests and the sixth caused faults. The other seven found their pages waiting in memory. **Faults fell from 12 to 5. Reads stayed at 12.**

What if we kept learning and prefetched at every step? We [ran all five versions together](../artifacts/development/e3/attempt-001/development-e3-result.json) on that same sequence. The short labels match the result files.

| Version | Can skip a prefetch? | Keeps learning? | Reads | Demand faults | Evictions |
| --- | --- | --- | ---: | ---: | ---: |
| P0, demand only | — | — | 12 | 12 | 12 |
| F0 | No | No | 18 | 6 | 18 |
| F1 | Yes | No | 12 | 12 | 12 |
| F2 | No | Yes | 13 | 1 | 13 |
| F3 | Yes | Yes | 12 | 5 | 12 |

**Why did the version with just one fault read an extra page?** On its first choice, F2 saw a tie. Pages `1` and `2` were both outside the cache. The [lower page number won](../src/qualification.rs#L140-L147), so it fetched `1`. The program wanted `2`. The simulator [discarded page 1 unused](../artifacts/development/e3/attempt-001/F2/event-ledger.jsonl#L19-L27) and loaded `2` on demand. The next eleven guesses were right.

[F2 and F3 both ranked the right page first 11 times out of 12](../artifacts/development/e3/attempt-001/development-e3-result.json#L45-L86). F3 skipped five prefetches, including four that would have helped. It saved one read and one eviction at the price of four more faults. [Try both versions](reproduce-c0d.md#replay-the-simulations).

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

Sometimes the predictor hesitated because it had forgotten where the program came from. Look at the repeating sequence `0, 1, 0, 2, 0, 1, 0, 2`. What comes after 0? If you only see the current page, 1 and 2 are equally likely. If you arrived from 1, the next page is 2. If you arrived from 2, it’s 1.

That’s the difference between our first-order predictor (P1) and our second-order predictor (P2). We trained both on the warmup and left the counts unchanged for the test. [On that sequence](../artifacts/development/m1/attempt-001/development-m1-result.json), P1 saw 12 faults and P2 saw none. Both read 24 pages.

We tried two more sequences. In the next two tables, the [ranking score](../src/m1.rs#L175-L188) counts how often the top page matched the next request, including steps when the predictor skipped the prefetch. The column beside it counts only pages actually fetched ahead of time.

| Sequence | Predictor | Top choice correct / all steps | Prefetches used / wasted | Reads | Faults | Evictions |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| [Simple loop](../artifacts/development/m1-worlds/attempt-001/s1/run/development-m1-result.json) | P1 | 20/20 | 20 / 0 | 20 | 0 | 20 |
| Simple loop | P2 | 20/20 | 20 / 0 | 20 | 0 | 20 |
| [Pattern changes](../artifacts/development/m1-worlds/attempt-001/s2/run/development-m1-result.json) | P1 | 20/40 | 0 / 20 | 60 | 40 | 60 |
| Pattern changes | P2 | 20/40 | 0 / 1 | 41 | 40 | 41 |

Both predictors got the `0, 1, 2, 3` loop right every time. In a separate test, we trained them on `0, 1` and switched to `0, 2`. P1 kept fetching `1` after `0`. P2 did that once, then [skipped the next 39 prefetches](../artifacts/development/m1-worlds/attempt-001/s2/run/development-m1-result.json#L60-L74) because it had never seen the new pairs during training.

**How did both score 20/40 when every prefetch went to waste?** Each time the program reached `2`, both predictors had zero observations to guide them. Every page tied. The [lower page number wins ties](../src/qualification.rs#L140-L147), so `0` came first. The program went to `0` all twenty times. That accounts for every correct ranking in those two rows.

### How quickly should a predictor forget?

Both predictors still relied on the old counts after the switch. Would learning from recent visits help? We went back to P1 and let it update its counts. One version remembered the full history. The other remembered only the last four transitions **from each page**.

| Access pattern | History | Top choice correct / all steps | Prefetches used / wasted | Reads | Faults | Evictions |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| [One lasting change](../artifacts/development/m3/attempt-001/development-m3-result.json) | All | 33/40 | 18 / 3 | 43 | 22 | 43 |
| One lasting change | Last four | 37/40 | 33 / 2 | 42 | 7 | 42 |
| [Repeated reversals](../artifacts/development/m3-worlds/attempt-002/b1/run/development-m3-result.json) | All | 36/48 | 24 / 0 | 48 | 24 | 48 |
| Repeated reversals | Last four | 30/48 | 24 / 14 | 62 | 24 | 62 |

When the change lasted, a short memory cut faults from 22 to 7. Then we tried switching the next page after `0` every three visits. At each of seven reversals, the predictor using the last four transitions [fetched the old page twice](../artifacts/development/m3-worlds/attempt-002/b1/run/ROW_WINDOW_4/event-ledger.jsonl#L150-L178). That explains the 14 wasted reads. Both versions still saw 24 faults. We kept the simpler rule of counting every transition for the Linux tests.

## Would seven fewer faults save any time?

The one-page example looked promising. We did the same twelve reads and moved seven of them ahead of demand. Our simulator counted reads but charged no time for making a prediction. It also let every prefetch finish before the next access.

What if the program reached the next page while the predictor was still thinking? We built a small query service to find out. Linux managed the page cache. We timed each query with and without help from the predictor.

## What a query does

We ran a read-only index service on Ubuntu 24.04 under WSL2. The index occupied 256 MiB, twice the service’s 128 MiB memory budget. A query starts at one page in the memory-mapped index. Each 4 KiB page contains four links. The request key tells the worker which link to follow, but the worker has to read the page to find out where that link goes. The worker visits 32 pages per query. After each phase we check the results against an independent calculation.

The predictor runs on a second thread in the same Rust process. We call this thread the **sidecar**. It sees page numbers after the worker touches each page. It never sees the key or the links. If the worker visits A, B and C but the channel drops B, the predictor skips that transition. Learning A → C would teach it something that never happened.

As in F3, the predictor keeps learning and can skip a prefetch. The Linux version counts consecutive visits within a query, skips pages already in memory and asks Linux to fetch one page with `readahead` when all three conditions hold.

- It has seen at least four transitions from the current page.
- The most likely page outside the cache accounts for at least 60% of **all** transitions from that page.
- It leads the next eligible choice by at least 20 percentage points.

The experiment files call the Linux tests `C0-D`. The [protocol](archive/c0d-native-adaptive-development-contract.md) calls this predictor `P1 + Abstention + CUMULATIVE`.

[Follow one query through the Rust code](reading-the-code.md) to see why the worker can reach the next page before the predictor asks Linux for it.

## Did queries finish sooner?

We ran the same service with ordinary Linux paging (**Native**) and with the predictor and prefetching enabled (**Adaptive**). We tried two access patterns. In one, queries kept favoring the same link. In the other, the preferred link changed halfway through measurement. For each pattern, we ran Native first in one pair and Adaptive first in the other.

Each run included 4,096 warmup queries and 8,192 measured queries. After warmup we removed the index pages from the cache and checked that none remained. The predictor kept what it had learned.

**Why are these times in seconds?** We scheduled a query every millisecond, even when the only worker was busy. Requests piled up. Each query’s clock starts at its scheduled arrival, so it includes time in the queue. The worker [stops that clock after parsing the last page](https://github.com/NoctilumeDev/AdaptiveVMPolicyLab/blob/58c0f23fd84982c6beff2665e1e44716ab67378d/src/c0d_runtime.rs#L260-L285), before computing the result digest or sending any completion notification.

For p99, we sorted the 8,192 latencies from shortest to longest and took the 8,111th value. The completion span runs from the first scheduled arrival to the last query’s final page.

| Access pattern | Pair | Native p99 | Adaptive p99 | Change in p99 | Change in completion span |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stable locality | 0 | `25.197 s` | `32.056 s` | `+27.224%` | `+20.595%` |
| Stable locality | 1 | `26.311 s` | `30.363 s` | `+15.401%` | `+11.803%` |
| Pattern changes | 0 | `27.654 s` | `31.132 s` | `+12.578%` | `+9.888%` |
| Pattern changes | 1 | `27.527 s` | `34.334 s` | `+24.731%` | `+19.168%` |

**In all four pairs, the predictor raised p99 and delayed the last query in the batch.** Each percentage compares Adaptive with Native in that pair. [Results and individual runs](evidence-index.md#native-vs-adaptive)

## What did prefetching buy us?

Were the prefetch calls slowing us down, or was it the work we did before making them?

We ran Native and Adaptive again and added a third version, **Shadow**. It followed the same rules as Adaptive. It counted transitions, checked which pages were in memory and recorded which page it would fetch. Then it stopped just before the call to `readahead`. Each percentage below gives the change in p99 relative to the version named after “vs.”

| Access pattern | Group | Shadow vs. Native | Adaptive vs. Shadow | Adaptive vs. Native |
| --- | ---: | ---: | ---: | ---: |
| Stable locality | 0 | `+25.910%` | `-16.669%` | `+4.922%` |
| Stable locality | 1 | `+30.875%` | `-10.099%` | `+17.658%` |
| Pattern changes | 0 | `+38.603%` | `-4.681%` | `+32.115%` |
| Pattern changes | 1 | `+38.210%` | `-2.412%` | `+34.877%` |

Take the first row. The [original service](../artifacts/development/c0d-sidecar-decomposition/attempt-001/runs/C0S-STABLE-LOCALITY-V1/00-NATIVE/arm-report.json#L4133-L4147) had a p99 of **27.23 s**. Running [the predictor alone](../artifacts/development/c0d-sidecar-decomposition/attempt-001/runs/C0S-STABLE-LOCALITY-V1/01-SHADOW/arm-report.json#L4133-L4147) raised it to **34.28 s**. [Letting it prefetch](../artifacts/development/c0d-sidecar-decomposition/attempt-001/runs/C0S-STABLE-LOCALITY-V1/02-ADAPTIVE/arm-report.json#L4133-L4147) brought it back down to **28.57 s**.

In that group, Shadow’s p99 was **7.05 s higher** than Native’s. Adaptive’s was **5.71 s lower** than Shadow’s and **1.34 s higher** than Native’s. These gaps compare separate runs. In [all four groups](evidence-index.md#what-the-prefetch-call-changed), Native finished first, Adaptive second and Shadow last, both for p99 and for the time to finish the batch.

## Did the predictor get a head start?

The simulator let every prefetch finish before the next access. Did Linux get the same head start? We went back to the first four pairs and counted 305,873 successful prefetch calls across warmup and measurement. Of those, 9,492 came on the last step of a query, leaving no next step to compare against.

Of the remaining 296,381 calls, **288,953 (97.5%)** came after the worker had already started the next access in that query. The other 7,428 went out before or at the start of that access.

The clock matters here. The worker [recorded the observation](https://github.com/NoctilumeDev/AdaptiveVMPolicyLab/blob/58c0f23fd84982c6beff2665e1e44716ab67378d/src/c0d_runtime.rs#L250-L264) just after touching a page, **before** trying to send the event. The four runs had median gaps of 10.4 to 10.5 microseconds between that timestamp and the next access. The median delay from the start of that next access to the prefetch call ranged from 5.7 to 6.0 microseconds.

The [archived protocol](archive/c0d-native-adaptive-development-contract.md) describes a window starting at a successful send and suggests late calls are skipped. In the implementation, the window starts before sending and the code [checks for lateness afterward](https://github.com/NoctilumeDev/AdaptiveVMPolicyLab/blob/58c0f23fd84982c6beff2665e1e44716ab67378d/src/c0d_runtime.rs#L288-L333), so a late request can still go out. This comparison tracks the next access by position in the query. It cannot tell us whether the predictor guessed the correct page or when that page reached the cache.

## Where did the time go?

Shadow paid for everything up to the prefetch call. How much did it cost to pass page numbers to the thread? How much to count them? We left prefetching off and varied the work the background thread did. The tables below compare p99 within each group of runs.

### Just passing page numbers

**ObserverOnly** sends and checks events, keeps track of which query they belong to and drains the queue. It never learns a pattern or picks a page.

| Access pattern | Group | ObserverOnly vs. Native | Shadow vs. ObserverOnly | Shadow vs. Native |
| --- | ---: | ---: | ---: | ---: |
| Stable locality | 0 | `+10.500%` | `+12.487%` | `+24.298%` |
| Stable locality | 1 | `+16.935%` | `+11.469%` | `+30.347%` |
| Pattern changes | 0 | `+14.015%` | `+14.702%` | `+30.777%` |
| Pattern changes | 1 | `+4.612%` | `+18.229%` | `+23.681%` |

In these four groups, even collecting events increased p99. The process used 34.9% to 49.8% more CPU time than Native. But in [an earlier trial](../artifacts/development/c0d-observer-decomposition/preseal-001/observer-decomposition-report.json), collecting events **lowered** p99 by 9.72% in one group, despite using more CPU time.

In the four groups above and the four from the earlier trial, Shadow had a higher p99 than ObserverOnly [all eight times](evidence-index.md#the-cost-of-collecting-events).

### Counting transitions and choosing pages

We added a fourth version, **LearnOnly**, that counts transitions but stops before choosing a page. The measurements below come from a new set of runs.

| Access pattern | Group | ObserverOnly vs. Native | LearnOnly vs. ObserverOnly | Shadow vs. LearnOnly | Shadow vs. Native |
| --- | ---: | ---: | ---: | ---: | ---: |
| Stable locality | 0 | `+23.228%` | `+0.552%` | `-4.849%` | `+17.901%` |
| Stable locality | 1 | `-8.064%` | `+15.071%` | `-0.586%` | `+5.172%` |
| Pattern changes | 0 | `+9.215%` | `+19.947%` | `+3.388%` | `+35.437%` |
| Pattern changes | 1 | `+10.008%` | `+16.682%` | `-0.133%` | `+28.188%` |

When the access pattern changed, adding the counts raised p99 by 19.9% and 16.7%. With a stable pattern the same step cost 0.6% in one comparison and 15.1% in the other. Even the direction of the change from collecting events flipped between those two runs.

The background thread used 171–279 ms more CPU time per run in LearnOnly than in ObserverOnly. The table grew to about 65,000 rows and 138,000–166,000 distinct transitions.

In this experiment Shadow had a higher p99 than Native in all four groups. Compared with ObserverOnly, Shadow was 4.3% faster at p99 in the first stable group and slower in the other three. The costs varied too much to blame a single step for the slowdown. [Counting and decision results](evidence-index.md#the-cost-of-learning-and-choosing)

## Where the result applies

I started out asking how to avoid page faults without wasting reads. In the one-page simulator we managed exactly that. Then the Linux service had to pay for every observation and every decision, even when the decision was “I don’t know.”

**For this service, I’d leave the predictor off.** The program finished sooner when Linux handled paging on its own.

The worker and predictor shared one CPU’s worth of quota and a 128 MiB memory limit, with a 96 MiB reclaim threshold and no swap. We used ext4 on WSL2 and measured I/O at the root of the cgroup hierarchy. We didn’t measure a neighboring service.

For another workload I’d start with three questions. How much of its active data fits in memory? How long does it wait when a page is missing? How much useful work can it do before it needs the next page? The answers would tell me which policy to test. I’d still time the whole job against the version people already use.

[Replay the simulations](reproduce-c0d.md#replay-the-simulations) · [Check the Linux results](reproduce-c0d.md#check-the-first-four-comparisons) · [Look up the source, original contracts and failed attempts](evidence-index.md)

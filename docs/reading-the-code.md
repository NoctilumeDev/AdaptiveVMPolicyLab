# Follow one query through the Rust code

Open [`run_request`](../src/c0d_runtime.rs#L253-L300) first. Watch what happens to `current_page` inside the loop. With prediction enabled, the worker tries to pass the page number to a background thread, then figures out which page to read next. **It never waits for the thread’s guess.**

## How does the worker know where to go?

Here’s the start of the first measured query in the [stable access pattern](../config/c0d-native-adaptive-development.json#L56-L64). You can follow it without building the project.

| Page the worker reads | Four links stored on the page, in order | Link the query selects | Next page |
| ---: | --- | --- | ---: |
| 57729 | `112, 38846, 32694, 18366` | First | 112 |
| 112 | `8031, 12905, 40519, 55777` | Third | 40519 |

[`request_spec`](../src/c0d_dataset.rs#L110-L158) gives the worker a starting page and a key. To follow a link, the worker [touches the mapped file](../src/c0d_linux.rs#L40-L57), [reads the four links](../src/c0d_dataset.rs#L200-L236) and uses [`selector_for_hop`](../src/c0d_dataset.rs#L160-L172) to choose one. The 32nd and final page is `56642`. The [route test](../src/c0d_reference.rs#L115-L144) generates this query from the seeds at evaluation index `0` and checks the final page. You can work out the intermediate pages with [`page_links`](../src/c0d_dataset.rs#L245-L254).

## What can the predictor see?

Go back to [`session.observe`](../src/c0d_runtime.rs#L264-L284). The worker tries to send `57729` **before** it reads the links. The [message](../src/c0d_policy.rs#L117-L151) carries the page number, the query ID and the visit number. The key and links stay with the worker.

Meanwhile, the background thread tries to answer a different question. **When the worker visits page 57729, where does it usually go next?**

- [`run_policy_thread`](../src/c0d_policy.rs#L213-L274) pairs consecutive visits within a query. If the queue drops the visit to `112`, the gap in positions stops it from learning a false jump from `57729` to `40519`.
- [`update_knowledge`](../src/c0d_policy.rs#L314-L340) counts how often each page leads to another. When `112` arrives right after `57729`, the count for that pair goes up by one.
- [`decide_and_issue`](../src/c0d_policy.rs#L343-L425) looks up the page just reported, skips destinations [already in memory](../src/c0d_linux.rs#L59-L82) and [checks the strength of the pattern](research-report.md#what-a-query-does). Scroll to `if !issue_actions` to see where **Shadow** records a guess and returns. **Adaptive** can go on to [call Linux](../src/c0d_linux.rs#L113-L125). **Native** [never starts the thread](../src/c0d_runtime.rs#L167-L181).

## Where does the code say “I don’t know”?

Should the predictor fetch `112` when it sees `57729`? We can [reconstruct all 4,096 warmup queries](../src/c0d_dataset.rs#L110-L172). Only the queries with IDs `3698` and `4005` followed a link from `57729`. Both went to `112`.

**It skips this prefetch.** The [Linux settings](../config/c0d-native-adaptive-development.json#L19-L26) require at least four observations from the current page. Here `row.support` is only two, so [`decide_and_issue` returns early](../src/c0d_policy.rs#L356-L363). When the worker reports `112`, the count goes up to three.

Even with enough observations, the predictor can still skip a prefetch [after sorting candidates and checking the cache](../src/c0d_policy.rs#L364-L394). That work still costs time.

Compare this with the [two-page simulation](research-report.md#can-a-guess-cause-a-page-fault). Both versions get `Unknown` from [`qualify`](../src/qualification.rs#L66-L92). Look at the two [`Unknown` branches in `decide`](../src/qualification.rs#L110-L119). One leaves the cache alone. The other fetches the first available candidate anyway.

## Did the predictor get there in time?

The first hop from `57729` to `112` has no prefetch to time. When the predictor **does** issue a prefetch, [`correlate_actions`](../src/c0d_runtime.rs#L302-L348) looks one step ahead in the same query, regardless of which page the predictor chose. A prefetch on the final step has no next access to compare against.

Say the worker starts that next access at 20 microseconds and the predictor issues its request at 26. The lead time, `issue_lead`, is `20 − 26 = −6` microseconds. **Even a correct guess can arrive late.** In the first Linux experiment, [97.5% of the 296,381 calls we could match](research-report.md#did-the-predictor-get-a-head-start) came after the next access started. To check prediction accuracy we’d also have to compare the page numbers.

The worker [records the end of each query](../src/c0d_runtime.rs#L278-L299) after parsing the last page, before computing the result digest. [`build_phase_report`](../src/c0d_runtime.rs#L358-L425) subtracts the scheduled arrival time, so waiting behind earlier queries counts toward [p99](evidence-index.md#linux-query-experiments). It also checks each result against [an independent calculation](../src/c0d_reference.rs#L16-L80).

## Where to look next

| Question | Starting point |
| --- | --- |
| What runs the Linux tests (`C0-D`)? | [Choose a service version](../src/bin/c0d_run_arm.rs#L15-L62) → [warm up and reset the cache](../src/c0d_runtime.rs#L53-L92) → [schedule the queries](../src/c0d_runtime.rs#L150-L216). The earlier [C0 prototype](../src/c0.rs#L52-L90) used a small in-memory index. |
| How do skipped prefetches change faults and reads (`M0`)? | [Count page pairs](../src/grid.rs#L5-L22) → [choose whether to prefetch](../src/qualification.rs#L94-L119) → [load and evict pages](../src/simulator.rs#L310-L409). [Replay the example](reproduce-c0d.md#replay-the-simulations). |
| Does the previous page help (`M1`)? | [`SecondOrderGrid`](../src/m1.rs#L12-L44) counts what follows a pair of pages. |
| How quickly should old observations expire (`M3`)? | [`RowWindowGrid`](../src/m3.rs#L12-L43) keeps a separate recent history for each page. |
| Who schedules each Linux run? | The [first runner](../scripts/run_c0d_development.sh#L47-L100) reads the [memory limits and run order](../config/c0d-native-adaptive-development.json#L49-L73) and starts each version in its own systemd service. |
| Where does the first p99 comparison come from? | The [Rust calculation](../src/c0d_reconcile.rs) and the [Python check](../tools/reconcile_c0d_development.py) both read the [individual runs](../artifacts/development/c0d-native-adaptive/attempt-004/runs/). The [VeriTrail plan](../veritrail/c0d-native-adaptive-development-plan-v2.sealed.json) lists the checks in the [published report](../artifacts/development/c0d-native-adaptive/attempt-004/veritrail-run-002/report.md). |

These links open the code in this checkout. The [evidence index](evidence-index.md) links the exact commits used for the published runs.

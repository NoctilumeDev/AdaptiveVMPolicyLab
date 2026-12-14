# Follow one query through the Rust code

Open [`run_request`](../src/c0d_runtime.rs#L253-L300) first. Watch what happens to `current_page` inside the loop. With prediction enabled, the worker tries to pass the page number to a background thread, then figures out which page to read next. **It never waits for the thread’s guess.**

## How does the worker know where to go?

Here’s the start of the first measured query in the [stable access pattern](../config/c0d-native-adaptive-development.json#L56-L64). You can follow it without building the project.

| Page the worker reads | Four links stored on the page, in order | Link the query selects | Next page |
| ---: | --- | --- | ---: |
| 57729 | `112, 38846, 32694, 18366` | First | 112 |
| 112 | `8031, 12905, 40519, 55777` | Third | 40519 |

[`request_spec`](../src/c0d_dataset.rs#L110-L158) gives the worker a starting page and a key. To follow a link, the worker [touches the mapped file](../src/c0d_linux.rs#L40-L57), [reads the four links](../src/c0d_dataset.rs#L200-L236) and uses [`selector_for_hop`](../src/c0d_dataset.rs#L160-L172) to choose one. The 32nd and final page is `56642`. The [route test](../src/c0d_reference.rs#L115-L144) includes this query as index `0` in the evaluation phase.

## What can the predictor see?

Go back to [`session.observe`](../src/c0d_runtime.rs#L264-L284). The worker tries to send `57729` **before** it reads the links. The [message](../src/c0d_policy.rs#L117-L151) carries the page number, the query ID and the visit number. The key and links stay with the worker.

Meanwhile, the background thread tries to answer a different question. **When the worker visits page 57729, where does it usually go next?**

- [`run_policy_thread`](../src/c0d_policy.rs#L213-L274) pairs consecutive visits within a query. If the queue drops the visit to `112`, the gap in positions stops it from learning a false jump from `57729` to `40519`.
- [`update_knowledge`](../src/c0d_policy.rs#L314-L340) counts how often each page leads to another. When `112` arrives right after `57729`, the count for that pair goes up by one.
- [`decide_and_issue`](../src/c0d_policy.rs#L343-L425) looks up the page just reported, skips destinations [already in memory](../src/c0d_linux.rs#L59-L82) and [checks the strength of the pattern](research-report.md#what-a-query-does). Scroll to `if !issue_actions` to see where **Shadow** records a guess and returns. **Adaptive** can go on to [call Linux](../src/c0d_linux.rs#L113-L125). **Native** [never starts the thread](../src/c0d_runtime.rs#L167-L181).

## Where does the code say “I don’t know”?

In the [two-page simulation](research-report.md#can-a-guess-cause-a-page-fault), both versions make the same assessment. [`qualify`](../src/qualification.rs#L66-L92) returns `Unknown`. Look at the two [`Unknown` branches in `decide`](../src/qualification.rs#L110-L119). One leaves the cache alone. The other fetches the first available candidate anyway.

The Linux predictor [returns early when the evidence is weak](../src/c0d_policy.rs#L378-L394). See how much work happens [before that decision](../src/c0d_policy.rs#L356-L377). Even a guess the predictor skips can involve sorting pages and asking Linux which ones are in memory.

## Did the predictor get there in time?

[`correlate_actions`](../src/c0d_runtime.rs#L302-L348) compares the time of a prefetch request with the start of the worker’s next access. For the first step above, it uses the moment the worker started reading `112`, whatever page the predictor guessed.

**Even a correct guess can arrive late.** If the worker had already started reading `112` when the predictor asked Linux for it, `issue_lead` would be negative. In the first Linux comparison, we matched 296,381 prefetch calls to the next access in the same query. [97.5% came late](research-report.md#did-the-predictor-get-a-head-start). To check prediction accuracy, we would also have to compare the two page numbers.

Once all queries finish, [`build_phase_report`](../src/c0d_runtime.rs#L358-L425) checks each query against [an independent calculation](../src/c0d_reference.rs#L16-L80). It measures latency from the scheduled arrival, so time spent waiting behind other queries counts toward [p99](evidence-index.md#linux-query-experiments).

## Where to look next

| Question | Starting point |
| --- | --- |
| What runs the Linux tests (`C0-D`)? | [Choose a service version](../src/bin/c0d_run_arm.rs#L15-L62) → [warm up and reset the cache](../src/c0d_runtime.rs#L53-L92) → [schedule the queries](../src/c0d_runtime.rs#L150-L216). The earlier [C0 prototype](../src/c0.rs#L52-L90) used a small in-memory index. |
| How do skipped guesses change faults and reads (`M0`)? | [Count page pairs](../src/grid.rs#L5-L22) → [choose whether to prefetch](../src/qualification.rs#L94-L119) → [load and evict pages](../src/simulator.rs#L310-L409). [Replay the example](reproduce-c0d.md#replay-the-simulations). |
| Does the previous page help (`M1`)? | [`SecondOrderGrid`](../src/m1.rs#L12-L44) counts what follows a pair of pages. |
| How quickly should old observations expire (`M3`)? | [`RowWindowGrid`](../src/m3.rs#L12-L43) keeps a separate recent history for each page. |

These links open the code in this checkout. The [evidence index](evidence-index.md) links the exact commits used for the published runs.

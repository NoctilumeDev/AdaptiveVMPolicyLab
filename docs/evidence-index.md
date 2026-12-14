# Find the data behind a result

Start with the number you want to check. For the steps to recalculate it, see [Reproduce the experiments](reproduce-c0d.md).

| Result in the [report](research-report.md) | Where to look |
| --- | --- |
| Skipping prefetches prevented four faults with the same 4/8 ranking score | [Compare the two decisions](#simulations-and-setup) |
| Learning cut faults from 12 to 5 with the same 12 reads | [One-page cache](../artifacts/development/e2/attempt-001/development-e2-result.json) |
| Learning and prefetching every time cut faults from 12 to 1 and added a read | [All five versions](../artifacts/development/e3/attempt-001/development-e3-result.json) |
| Shorter history cut faults from 22 to 7 on one pattern and wasted 14 reads on another | [Two ways the pattern changed](#simulations-and-setup) |
| Query p99 rose by 12.6% to 27.2% | [Four pairs with and without the predictor](#native-vs-adaptive) |
| 27.23 s, 34.28 s and 28.57 s | [The first three-way comparison](#what-the-prefetch-call-changed) |
| Collecting events sometimes helped in an early trial | [Observer measurements](#the-cost-of-collecting-events) |
| The cost of counting changed with the access pattern | [Learning and decision measurements](#the-cost-of-learning-and-choosing) |
| A run failed, got rejected or preceded the final test | [Earlier attempts](#earlier-attempts) |

## Linux query experiments

To check the **27.23 s** on the [homepage](../README.md), open the [Native measurement](../artifacts/development/c0d-sidecar-decomposition/attempt-001/runs/C0S-STABLE-LOCALITY-V1/00-NATIVE/arm-report.json#L4133-L4147). The file lists p99 twice. The first value is for warmup. Under `evaluation`, `p99_latency_ns` is `27228980965`. Divide by a billion to get seconds. Compare [Shadow](../artifacts/development/c0d-sidecar-decomposition/attempt-001/runs/C0S-STABLE-LOCALITY-V1/01-SHADOW/arm-report.json#L4133-L4147) and [Adaptive](../artifacts/development/c0d-sidecar-decomposition/attempt-001/runs/C0S-STABLE-LOCALITY-V1/02-ADAPTIVE/arm-report.json#L4133-L4147) in the same group.

Each `arm-report.json` covers one run of one service version. To calculate p99 from scratch, sort `evaluation.latencies_ns` from smallest to largest and take the 8,111th value out of 8,192. [See how the code times a query](reading-the-code.md#did-the-predictor-get-there-in-time).

For each experiment below, **Results** links to the Rust comparison. **Python results** shows a separate calculation from the same measurements. VeriTrail checks the experiment against its plan. The bundle check verifies the saved files. The slower service passed these checks too.

<details>
<summary>Dataset and hash conventions</summary>

The SHA-256 of the generated dataset is `196a4385d301d359e7eb2d757fac120eb70c3305cfc345cad7ad0341a451c798`. The plan digest identifies the canonical plan that VeriTrail evaluated. The file hash identifies the exact bytes of the saved JSON. The two values differ.

</details>

### Native vs. Adaptive

The service took longer to finish the batch and p99 increased in all four pairs. To check [how often the predictor was late](research-report.md#did-the-predictor-get-a-head-start), add up `policy.actions_after_next_demand` and `policy.actions_with_next_demand` across the four Adaptive reports. The totals should be 288,953 and 296,381 respectively.

[Results](../artifacts/development/c0d-native-adaptive/attempt-004/development-report.json) · [Raw runs](../artifacts/development/c0d-native-adaptive/attempt-004/runs/) · [Python results](../artifacts/development/c0d-native-adaptive/attempt-004/independent-reconciliation.json) · [VeriTrail checks](../artifacts/development/c0d-native-adaptive/attempt-004/veritrail-run-002/report.md) · [Bundle check](../artifacts/development/c0d-native-adaptive/attempt-004/independent-bundle-reconciliation.json)

[Source `58c0f23f`](https://github.com/NoctilumeDev/AdaptiveVMPolicyLab/tree/58c0f23fd84982c6beff2665e1e44716ab67378d) · [Configuration](../config/c0d-native-adaptive-development.json) · [Contract](archive/c0d-native-adaptive-development-contract.md) · [Plan](../veritrail/c0d-native-adaptive-development-plan-v2.sealed.json) · [All files](../artifacts/development/c0d-native-adaptive/attempt-004/)

The [first plan](../veritrail/c0d-native-adaptive-development-plan-v1-rejected.json) used `A_B`. [VeriTrail required `SINGLE_VARIABLE`](../artifacts/history/0025-c0d-veritrail-plan-v1-experiment-type-failure.txt), so we corrected the plan before running the checks.

[VeriTrail finished all ten checks](../artifacts/development/c0d-native-adaptive/attempt-004/veritrail-run-001-rejected/report.md) and each passed. It returned `INCONCLUSIVE` because the adapter listed the source commit as an extra experimental variable. Moving the commit into the run description resolved the issue. We used the same measurements and plan.

<details>
<summary>Checksums and results for 8 runs and 10 checks</summary>

Both access patterns produced `CONSISTENT_NEGATIVE_SIGNAL`.

- Source commit `58c0f23fd84982c6beff2665e1e44716ab67378d`
- Configuration SHA-256 `6c10faa7a2b1fd8a3d52d430835715085f7c64c703b78e87a476e5ba8e742e32`
- Contract SHA-256 `a42789da6cef2b726546d855faaea036174ac50020ae3a59e8b61382003127f5`
- Canonical plan digest `cbcc1bc85896fb9ca39c8670fe7c6ecdc3593be5df140254583e346c83236b7d`
- Plan file SHA-256 `107e8accf676127b3c552d9ab9eba86f941d8819a8f1722b7f083a0777bb7176`

</details>

### What the prefetch call changed

Once the predictor was running, enabling prefetch lowered p99 in all four comparisons. Native still had the lowest p99.

[Results](../artifacts/development/c0d-sidecar-decomposition/attempt-001/sidecar-decomposition-report.json) · [Raw runs](../artifacts/development/c0d-sidecar-decomposition/attempt-001/runs/) · [Python results](../artifacts/development/c0d-sidecar-decomposition/attempt-001/independent-reconciliation.json) · [VeriTrail checks](../artifacts/development/c0d-sidecar-decomposition/attempt-001/veritrail-run-001/report.md) · [Bundle check](../artifacts/development/c0d-sidecar-decomposition/attempt-001/independent-bundle-reconciliation.json)

[Source `c51e2698`](https://github.com/NoctilumeDev/AdaptiveVMPolicyLab/tree/c51e2698f3948bd7271fe48dd84f4edffd0f211c) · [Configuration](../config/c0d-sidecar-decomposition-development.json) · [Contract](archive/c0d-sidecar-decomposition-development-contract.md) · [Plan](../veritrail/c0d-sidecar-decomposition-development-plan-v1.sealed.json) · [All files](../artifacts/development/c0d-sidecar-decomposition/attempt-001/)

<details>
<summary>Checksums and results for 12 runs and 12 checks</summary>

Both access patterns produced `SIDECAR_OVERHEAD_CONSISTENT`.

- Source commit `c51e2698f3948bd7271fe48dd84f4edffd0f211c`
- Configuration SHA-256 `8df9410d0436d79a7ae0d681af00b2790c63fd151c4cddf5e69ceacb47cd9dcc`
- Contract SHA-256 `b99eecb9fd144d81359424c595f76f44f4b9af29d5c95a47475d4105d5b1c7ff`
- Canonical plan digest `cd703a827794933634260e6f84047e67b977c0780632e3dd3e41564747480866`
- Plan file SHA-256 `2765eb4598b32f7878e13eace98df8fdf74a9230063497e81fa2f2372a8ac846`

</details>

### The cost of collecting events

In all four comparisons, sending and checking events raised p99. In one [earlier trial](../artifacts/development/c0d-observer-decomposition/preseal-001/observer-decomposition-report.json) it fell by 9.72%.

[Results](../artifacts/development/c0d-observer-decomposition/attempt-001/observer-decomposition-report.json) · [Raw runs](../artifacts/development/c0d-observer-decomposition/attempt-001/runs/) · [Python results](../artifacts/development/c0d-observer-decomposition/attempt-001/independent-reconciliation.json) · [VeriTrail checks](../artifacts/development/c0d-observer-decomposition/attempt-001/veritrail-run-001/report.md) · [Bundle check](../artifacts/development/c0d-observer-decomposition/attempt-001/independent-bundle-reconciliation.json)

[Source `c09e04f7`](https://github.com/NoctilumeDev/AdaptiveVMPolicyLab/tree/c09e04f7c69afaad27ce70b1211e20d1583fd3c5) · [Configuration](../config/c0d-observer-decomposition-development.json) · [Contract](archive/c0d-observer-decomposition-development-contract.md) · [Plan](../veritrail/c0d-observer-decomposition-development-plan-v1.sealed.json) · [All files](../artifacts/development/c0d-observer-decomposition/attempt-001/)

<details>
<summary>Checksums and results for 12 runs and 13 checks</summary>

Both formal access patterns produced `COMBINED_OVERHEAD_CONSISTENT`.

- Source commit `c09e04f7c69afaad27ce70b1211e20d1583fd3c5`
- Configuration SHA-256 `f537d6121c93aa79d68f5817cd312e1094f314b93ee7e71800112507f4c81a27`
- Contract SHA-256 `8b173a58a8309b4de2059afe2085d2ab26dbcceeae6073f5b28d4695c632c411`
- Canonical plan digest `1dd2e0599ba975cc7046faff7de7e2143d1ff6bd8d79ef90fb204895c6da88ea`
- Plan file SHA-256 `4181c219aa97e0ea6e357919ccb9671bf43460b99b12a35a7041ed1836eba90e`

</details>

### The cost of learning and choosing

Counting transitions had a more consistent cost when the preferred link changed midway through the run.

[Results](../artifacts/development/c0d-policy-stage-decomposition/attempt-001/policy-stage-decomposition-report.json) · [Raw runs](../artifacts/development/c0d-policy-stage-decomposition/attempt-001/runs/) · [Python results](../artifacts/development/c0d-policy-stage-decomposition/attempt-001/independent-reconciliation.json) · [VeriTrail checks](../artifacts/development/c0d-policy-stage-decomposition/attempt-001/veritrail-run-001/report.md) · [Bundle check](../artifacts/development/c0d-policy-stage-decomposition/attempt-001/independent-bundle-reconciliation.json)

[Source `b1ab5e0b`](https://github.com/NoctilumeDev/AdaptiveVMPolicyLab/tree/b1ab5e0b27d7189c92d5828ba1a7d4467c899db6) · [Configuration](../config/c0d-policy-stage-decomposition-development.json) · [Contract](archive/c0d-policy-stage-decomposition-development-contract.md) · [Plan](../veritrail/c0d-policy-stage-decomposition-development-plan-v2.sealed.json) · [All files](../artifacts/development/c0d-policy-stage-decomposition/attempt-001/)

The Rust checker rejected the [first trial](../artifacts/development/c0d-policy-stage-decomposition/preseal-001/) because it used an older report format. We kept those files alongside the [second trial](../artifacts/development/c0d-policy-stage-decomposition/preseal-002/). Only the final run contributed to the table in the report.

VeriTrail [rejected the first plan](../artifacts/history/0044-c0d-policy-stage-plan-v1-identifier-length-failure.txt) because its ID was 65 characters long, one over the limit. [Version 2](../veritrail/c0d-policy-stage-decomposition-development-plan.json) shortened the [original ID](../veritrail/c0d-policy-stage-decomposition-development-plan-v1.rejected.json) and kept all 14 checks.

<details>
<summary>Checksums and results for 16 runs and 14 checks</summary>

These [classifications](../src/c0d_policy_stage_reconcile.rs#L207-L243) describe the extra cost of counting transitions or choosing pages. The stable pattern produced `MIXED_OR_NULL` for those steps. Shadow’s p99 still exceeded Native’s by 17.9% and 5.2% in the two stable groups. The changing pattern produced `GRID_OVERHEAD_CONSISTENT` for counting transitions.

- Source commit `b1ab5e0b27d7189c92d5828ba1a7d4467c899db6`
- Configuration SHA-256 `3b14f2d71ef5334243320250ff5ff4df9aff794f10531cbbc143a9bdc49662ff`
- Contract SHA-256 `5e10f45f48b3556ea498f4fba1382599ec8db3a8f16b2aa1109ed9d822a1b880`
- Canonical plan digest `70b3bafbf92d4878878d501b343761d37bc2a724c954c1abd1b09690c464f8fd`
- Plan file SHA-256 `643c140211b4a84439a3d4324e083807877e7e274d7749ab9b3dd11f5f15b2d2`

</details>

## Simulations and setup

Open the first link in the last column for the measurements. The files marked **E0** check the simulator or test setup. You can [replay six examples](reproduce-c0d.md#replay-the-simulations) on Windows or Linux.

| Question | Original contract | Measurements and checks |
| --- | --- | --- |
| What if both pages already fit? | [M0](archive/m0-development-contract.md) | [E1](../artifacts/development/e1/attempt-001/development-e1-result.json) · [E0](../artifacts/development/e0/attempt-002/e0-result.json) |
| Can we cut faults from 12 to 5? | [M0](archive/m0-development-contract.md) | [E2](../artifacts/development/e2/attempt-001/development-e2-result.json) · [E0](../artifacts/development/feedback-e0/attempt-001/feedback-e0-result.json) |
| How did faults fall from 12 to 1? | [M0](archive/m0-development-contract.md) | [E3](../artifacts/development/e3/attempt-001/development-e3-result.json) · [E0](../artifacts/development/composition-e0/attempt-001/composition-e0-result.json) · [Four more patterns](../artifacts/development/world-matrix/attempt-001/) |
| Does remembering the previous page help? | [M1](archive/m1-predictor-development-contract.md) | [Repeating sequence](../artifacts/development/m1/attempt-001/development-m1-result.json) · [E0](../artifacts/development/m1-e0/attempt-001/m1-e0-result.json) |
| What if the sequence changes? | [M1 follow-up](archive/m1-predictor-worlds-development-contract.md) | [Simple loop](../artifacts/development/m1-worlds/attempt-001/s1/run/development-m1-result.json) · [Change after warmup](../artifacts/development/m1-worlds/attempt-001/s2/run/development-m1-result.json) |
| How did a short memory cut faults from 22 to 7? | [M3](archive/m3-feedback-retention-development-contract.md) | [Lasting change](../artifacts/development/m3/attempt-001/development-m3-result.json) · [E0](../artifacts/development/m3-e0/attempt-001/m3-e0-result.json) |
| Why did reads rise from 48 to 62? | [M3 follow-up](archive/m3-burst-counterexample-development-contract.md) | [Repeated reversals](../artifacts/development/m3-worlds/attempt-002/b1/run/development-m3-result.json) · [E0](../artifacts/development/m3-worlds/attempt-002/b1/e0/m3-e0-result.json) |
| Can we verify query results independently? | [C0](archive/c0-foundation-development-contract.md) | [Index and query checks](../artifacts/development/c0-foundation/attempt-002/c0-foundation-e0-result.json) |
| Could this machine run the experiment? | [WSL preflight](archive/c0d-wsl-preflight-development-contract.md) | [Environment report](../artifacts/development/c0d-wsl-preflight/attempt-003/c0d-linux-preflight-report.json) |

If you’re looking at the M1 follow-up folders, the first check returned `INCONCLUSIVE` because the plan hadn’t declared `run_class`. The second reports show the checks that passed for the [simple loop](../artifacts/development/m1-worlds/attempt-001/s1/veritrail-run-002/report.md) and the [pattern change](../artifacts/development/m1-worlds/attempt-001/s2/veritrail-run-002/report.md).

<details>
<summary>Source commits and configurations for these experiments</summary>

- M0 initial checks · [`27f1b2d33dbb0ddca8b1f17b10b72da5d19ba8cb`](https://github.com/NoctilumeDev/AdaptiveVMPolicyLab/tree/27f1b2d33dbb0ddca8b1f17b10b72da5d19ba8cb) · [Config](../config/m0-development.json) `63f0b901ad835515fff5e2472e05fd311ba94a29a1a4107dfb17590fdcb2ea10`
- M0 feedback · [`5cf066ea57acb5e8fffa125d6070b1e0f7e9a9ac`](https://github.com/NoctilumeDev/AdaptiveVMPolicyLab/tree/5cf066ea57acb5e8fffa125d6070b1e0f7e9a9ac) · [Config](../config/m0-feedback-development.json) `c4a04673820871a769a992a5e88705503517f5403b7046b2043067caad0df7ed`
- M0 combined policies · [`bee4050a6d0db90577dc2dd480baee7472c2168a`](https://github.com/NoctilumeDev/AdaptiveVMPolicyLab/tree/bee4050a6d0db90577dc2dd480baee7472c2168a) · [Config](../config/m0-composition-development.json) `50cff096f7837861f236bea607c95bbae0d81bfe2d7a73beb15184f0de6a0166`
- Four access patterns · [`cbff01a0c5d866c468de114e03c4c5af1ce011cf`](https://github.com/NoctilumeDev/AdaptiveVMPolicyLab/tree/cbff01a0c5d866c468de114e03c4c5af1ce011cf) · [T1-B](../config/m0-world-t1b-repeated-loop.json), [T3](../config/m0-world-t3-ambiguity.json), [T4](../config/m0-world-t4-cold-goto.json), [T5](../config/m0-world-t5-phase-shift.json)
- M1 predictor · [`1a7ce1b7d0f9b693b5eef4bbfbfdec6ed14336e8`](https://github.com/NoctilumeDev/AdaptiveVMPolicyLab/tree/1a7ce1b7d0f9b693b5eef4bbfbfdec6ed14336e8) · [Config](../config/m1-predictor-development.json) `ac444d04e9ac58272970c8904ca5ea792105569fb26ce1d5fa982bc9b688c231`
- M1 additional patterns · [`3b93c4dafa607ea96452cc24ae45c04863a4bdd6`](https://github.com/NoctilumeDev/AdaptiveVMPolicyLab/tree/3b93c4dafa607ea96452cc24ae45c04863a4bdd6) · [S1](../config/m1-world-s1-first-order-sufficient.json), [S2](../config/m1-world-s2-frozen-phase-shift.json)
- M3 lasting change · [`9de4462ed850de4c86568ce2aa11b6a451c148df`](https://github.com/NoctilumeDev/AdaptiveVMPolicyLab/tree/9de4462ed850de4c86568ce2aa11b6a451c148df) · [Config](../config/m3-feedback-retention-development.json) `b48230a7652ef99ef93d7a03386dd2b66a8f48583003795c3074379583833a52`
- M3 repeated reversals · [`4eca0dc13fd6e53379ed16bb764e723b4265db2c`](https://github.com/NoctilumeDev/AdaptiveVMPolicyLab/tree/4eca0dc13fd6e53379ed16bb764e723b4265db2c) · [Config](../config/m3-world-b1-burst-reversal.json) `635185aaad228fd3790520dfd0d37c414c5fd98ff5e34ec8d6bb461555e38723`
- C0 index and queries · [`a28ca80946664074da0bb425a7e6bada4afedc60`](https://github.com/NoctilumeDev/AdaptiveVMPolicyLab/tree/a28ca80946664074da0bb425a7e6bada4afedc60) · [Config](../config/c0-foundation-development.json) `6ff4819bc2dbde75c5fe25f6f20d23264e32621cb6db3c7f7bd05d7f08115d0c`
  - Dataset SHA-256 `2755fac96ea89add7ac9a364e0710d50f841c986f6da743441092a4df0a06480`
- WSL preflight · [`787a70601528cb16e5909fec360cbae4a5886511`](https://github.com/NoctilumeDev/AdaptiveVMPolicyLab/tree/787a70601528cb16e5909fec360cbae4a5886511) · [Config](../config/c0d-wsl-preflight-development.json) `2e38748bb1afb80cfbb1e0538c610364807939440fff7de8885ff716f88aad08`

The M0 file records the part of the original design used by the simulator. Its configuration refers to the original 0.4 design document, which the repository does not include. The experiment inputs and results are in the links above.

</details>

## Earlier attempts

The [first Linux comparison](../artifacts/development/c0d-native-adaptive/) includes a practice run and incomplete attempts. We used [attempt 004](../artifacts/development/c0d-native-adaptive/attempt-004/) for the published figures. A folder named `preseal` contains a trial from before we finalized the checks.

The [17 notes here](../artifacts/history/) explain problems with the experiments and the checks. The [release keeps all 47 original notes](https://github.com/NoctilumeDev/AdaptiveVMPolicyLab/tree/fbf6fac5bb24d46cd51764953b2df81fd391756e/artifacts/history), including routine build and setup errors.

<details>
<summary>What went wrong, and which results did it affect?</summary>

| What happened | How we handled it |
| --- | --- |
| [A report described the wrong access pattern.](../artifacts/history/0007-m3-b1-first-report-boundary-mismatch.txt) | The measurements were for repeated reversals. We corrected the description and repeated the run. |
| [Two tests reused the same query number.](../artifacts/history/0010-c0-foundation-observer-identity-counterexample.txt) | We included the run and the access pattern when matching visits, so the observer could no longer learn a jump between tests. |
| [The host reported I/O statistics but the service lacked an I/O weight setting.](../artifacts/history/0015-c0d-wsl-transient-cgroup-io-weight-failure.txt) | We reported the available counters and made no claim that the service had an I/O limit. |
| [Queries were still finishing after the 30-second deadline.](../artifacts/history/0022-c0d-development-attempt-002-drain-bound-failure.txt) | We set aside both runs, allowed 60 seconds and repeated all eight runs. |
| [All ten checks passed, but the comparison listed the source commit as an extra variable.](../artifacts/history/0026-c0d-veritrail-first-evaluation-contamination.txt) | We moved the commit to the description of the run and checked the same measurements again. |
| [Two files encoded the same JSON with different spacing.](../artifacts/history/0028-c0d-bundle-reconciler-canonical-byte-form-failure.txt) | We compared parsed values across formats and kept checking each saved file against its own checksum. |
| [Sixteen runs finished with the wrong report format.](../artifacts/history/0041-c0d-policy-stage-preseal-001-schema-reconciliation-failure.txt) | We corrected the format and reran all sixteen. |
| [A Windows command reported success without running Cargo.](../artifacts/history/0042-c0d-policy-stage-first-windows-gate-path-false-green.txt) | We checked that Cargo started and verified the exit code of each command. |

</details>

The [original contracts](archive/) preserve the text used during the experiments. The [report](research-report.md#did-the-predictor-get-a-head-start) explains where the recorded timestamps differ from the wording in the first Linux protocol.

The last experiment merged at [c30448f](https://github.com/NoctilumeDev/AdaptiveVMPolicyLab/commit/c30448fce9dc3eff3c666b1cde4af7559f18b288) ([CI run](https://github.com/NoctilumeDev/AdaptiveVMPolicyLab/actions/runs/46883181870)). The [C0-D release](https://github.com/NoctilumeDev/AdaptiveVMPolicyLab/releases/tag/c0d-development-v1) includes the results and the tools to check them at [fbf6fac](https://github.com/NoctilumeDev/AdaptiveVMPolicyLab/commit/fbf6fac5bb24d46cd51764953b2df81fd391756e) ([release CI](https://github.com/NoctilumeDev/AdaptiveVMPolicyLab/actions/runs/46895216205)). See the [workflow](../.github/workflows/ci.yml) for all checks.

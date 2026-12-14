# Check the numbers or run the workload

| I want to… | Start here | What I need |
| --- | --- | --- |
| Try the page predictor | [Replay the simulations](#replay-the-simulations) | Rust 1.100.1 on Windows or Linux |
| Recalculate the published p99 changes | [Check the first four comparisons](#check-the-first-four-comparisons) | Release ZIP and Python 3.10 or later |
| Verify all four experiments and the saved evidence | [Check all the published results](#check-all-the-published-results) | Current main branch, Python 3.10+ and Bash |
| Time queries on my machine | [Run the workload](#run-the-workload) | A Git clone, Rust and Ubuntu 24.04 on WSL2 |

If you’re using the [release ZIP](https://github.com/NoctilumeDev/AdaptiveVMPolicyLab/releases/tag/c0d-development-v1) on Windows, extract it near the root of a drive, such as `D:\avm`. Long paths can cause the unzip step to miss files deep under `artifacts/`. To collect new Linux timings, go to [Run the workload](#run-the-workload).

## Replay the simulations

Extract the [release ZIP](https://github.com/NoctilumeDev/AdaptiveVMPolicyLab/releases/tag/c0d-development-v1) to a short path or use a clone at `c0d-development-v1`. Open PowerShell or Bash in the folder containing `Cargo.toml`. You’ll need Rust 1.100.1 on Windows or Linux.

Each command takes a configuration, a **new** output directory and a saved check of the simulator. If you repeat a run, choose a different output directory. Each runner checks faults, reads and evictions against a separate implementation.

### Two pages fit. Can a bad guess cause a fault?

```sh
cargo run --locked --bin dev_e1 -- config/m0-development.json target/two-pages artifacts/development/e0/attempt-002/e0-result.json
```

Open `target/two-pages/development-e1-result.json`. Under `arms`, compare `demand_faults` and `backing_store_reads` with the [saved result](../artifacts/development/e1/attempt-001/development-e1-result.json).

| Strategy | Faults | Reads |
| --- | ---: | ---: |
| Wait for the program (P0) | 0 | 0 |
| Prefetch at every step (F0) | 4 | 12 |
| Prefetch only when confident (F1) | 0 | 0 |

For both F0 and F1, `global_top1_correct` is **4** and `global_top1_predictions` is **8**. Every step counts, even when the predictor leaves memory alone. To see why the fault counts differ, compare [what F0 threw out](../artifacts/development/e1/attempt-001/F0/event-ledger.jsonl#L14-L21) with [what F1 left in memory](../artifacts/development/e1/attempt-001/F1/event-ledger.jsonl#L14-L22). [Walk through the first two requests](research-report.md#can-a-guess-cause-a-page-fault).

### One page fits. Can the predictor learn when to act?

```sh
cargo run --locked --bin dev_e2 -- config/m0-feedback-development.json target/one-page artifacts/development/feedback-e0/attempt-001/feedback-e0-result.json
```

Open `target/one-page/development-e2-result.json`. Both versions can skip a prefetch. With fixed counts (F1), `global_top1_correct` is **6** and `demand_faults` is **12**. With continuous updates (F3), those counts are **11** and **5**. Look for `useful_prefetches` equal to **7**. Both versions read 12 pages. [Compare the saved result](../artifacts/development/e2/attempt-001/development-e2-result.json).

### What did we give up by skipping prefetches?

```sh
cargo run --locked --bin dev_e3 -- config/m0-composition-development.json target/cold-start artifacts/development/composition-e0/attempt-001/composition-e0-result.json
```

In `target/cold-start/development-e3-result.json`, compare the two versions that keep learning. Both rank the right page first **11 times out of 12**. Prefetching every time (F2) gives **1 fault and 13 reads**. Acting only on strong guesses (F3) gives **5 faults and 12 reads**. [See all five versions](../artifacts/development/e3/attempt-001/development-e3-result.json).

Open `target/cold-start/F2/event-ledger.jsonl` and [look at lines 19–27](../artifacts/development/e3/attempt-001/F2/event-ledger.jsonl#L19-L27). Just after warmup, F2 fetched page 1. The program asked for page 2, so it had to read again.

<details>
<summary>Try more context, a lasting change and repeated reversals</summary>

Run any of these three commands from the same directory. Each writes a result file and a subfolder for each strategy.

When reading `event-ledger.jsonl`, use the folder name to identify the strategy. The `arm` field in `DECISION_SEALED` tells you which prefetch rule it used. Both [M1 predictors](../src/m1.rs#L183-L193) use `F1`. Both [M3 learning strategies](../src/m3.rs#L148-L195) use `F3`.

```sh
cargo run --locked --bin dev_m1 -- config/m1-predictor-development.json target/context artifacts/development/m1-e0/attempt-001/m1-e0-result.json
cargo run --locked --bin dev_m3 -- config/m3-feedback-retention-development.json target/lasting-change artifacts/development/m3-e0/attempt-001/m3-e0-result.json
cargo run --locked --bin dev_m3 -- config/m3-world-b1-burst-reversal.json target/reversals artifacts/development/m3-worlds/attempt-002/b1/e0/m3-e0-result.json
```

| What changed? | Output to open | What to compare |
| --- | --- | --- |
| [Remember the previous page](research-report.md#does-the-previous-page-help) | `target/context/development-m1-result.json` | Faults fall from 12 to 0. Both predictors read 24 pages. |
| [The new pattern lasts](research-report.md#how-quickly-should-a-predictor-forget) | `target/lasting-change/development-m3-result.json` | With a shorter history, faults fall from 22 to 7. |
| [The pattern keeps reversing](../artifacts/development/m3-worlds/attempt-002/b1/run/development-m3-result.json) | `target/reversals/development-m3-result.json` | Both versions have 24 faults. The shorter history increases reads from 48 to 62. |

</details>

<details>
<summary>Why do some files differ from the originals?</summary>

Compare the [saved measurements](evidence-index.md#simulations-and-setup) first. The numbers should match. If you compare files line by line, you’ll see a few changes in what the programs record.

- `dev_e1` writes two extra counters, `feedback_updates` and `feedback_skipped_max_generation`. Both are zero. Its `summary.json` files also include the final table and generation.
- `dev_e2` adds `grid_content_sha256` to the twelve updates in F3’s event log and its copy in `summary.json`.
- In the lasting-change example, `dev_m3` uses [more general wording](../artifacts/history/0007-m3-b1-first-report-boundary-mismatch.txt) in `boundary`.

</details>

## Check the first four comparisons

This checker reads the saved Linux request timings from the [release ZIP](https://github.com/NoctilumeDev/AdaptiveVMPolicyLab/releases/tag/c0d-development-v1). Extract it and open a terminal in the directory containing `tools/`, `config/` and `artifacts/`. Python 3.10 or newer includes everything the checker needs. Each check writes a new file. Pick another filename if `p99-check.json` already exists.

**Bash**

```bash
run=artifacts/development/c0d-native-adaptive/attempt-004
python3 tools/reconcile_c0d_development.py \
  config/c0d-native-adaptive-development.json \
  "$run/dataset/dataset-manifest.json" "$run/runs" \
  "$run/development-report.json" p99-check.json
```

**PowerShell**

```powershell
$run = 'artifacts/development/c0d-native-adaptive/attempt-004'
python tools/reconcile_c0d_development.py `
  config/c0d-native-adaptive-development.json `
  "$run/dataset/dataset-manifest.json" "$run/runs" `
  "$run/development-report.json" p99-check.json
```

Look for `C0-D independent reconciliation PASS`. Open `p99-check.json` and check that `arms_reconciled` is 8 and `measurement_valid` is true. In the first pair under `worlds`, `p99_change_percent` should round to **27.224**. A positive value means the service took longer. [Compare all four rows](research-report.md#did-queries-finish-sooner).

## Check all the published results

Use a [fresh copy of the main branch](https://github.com/NoctilumeDev/AdaptiveVMPolicyLab/archive/refs/heads/main.zip) for this check. The release ZIP still reproduces the published numbers. The current tools also compare the source commit in each report with the one in the sealed plan. Every run must include all seven checks, each recorded once and marked as passed.

You can recalculate p99 from the saved request times. You can also divide the reported late count by the number of actions paired with a next access. For the first four comparisons, that gives 288,953 / 296,381, or about 97.5%. An action counts as late if it came after the next access in that query started, even when that access went to a different page.

We kept timing summaries rather than individual action timestamps. The tools check the totals and the signs of the median and p99 lead times. They compare each file with its original SHA-256 and check the [original reports’ checksums](../tools/c0d-receipts.sha256) too. That catches a changed count. It cannot tell us whether the original run classified every action correctly.

The next commands check six sets of measurements, including two earlier trials, and four saved VeriTrail bundles. Each bundle contains a plan, the evidence checked against that plan and the resulting report. You can inspect the files using Python alone. The commands use the saved inputs to verify the bundles, so you don’t need the VeriTrail CLI.

<details>
<summary>Run the ten Python checks in Bash</summary>

Run this block from the root of the main branch checkout or its extracted ZIP. If your Python 3 executable is named `python`, first run `export PYTHON=python`.

```bash
(
set -eu
py="${PYTHON:-python3}"
mkdir -p target
out=$(mktemp -d target/c0d-audit.XXXXXX)
echo "Writing reports to $out"

"$py" tools/reconcile_c0d_development.py \
  config/c0d-native-adaptive-development.json \
  artifacts/development/c0d-native-adaptive/attempt-004/dataset/dataset-manifest.json \
  artifacts/development/c0d-native-adaptive/attempt-004/runs \
  artifacts/development/c0d-native-adaptive/attempt-004/development-report.json \
  "$out/native-adaptive-result.json"
"$py" tools/reconcile_c0d_bundle.py \
  artifacts/development/c0d-native-adaptive/attempt-004/veritrail-run-002 \
  artifacts/development/c0d-native-adaptive/attempt-004/development-report.json \
  "$out/native-adaptive-result.json" \
  config/c0d-native-adaptive-development.json \
  veritrail/c0d-native-adaptive-development-plan-v2.sealed.json \
  artifacts/development/c0d-native-adaptive/attempt-004/veritrail-evidence-v2.json \
  "$out/native-adaptive-bundle.json"

"$py" tools/reconcile_c0d_sidecar_decomposition.py \
  config/c0d-sidecar-decomposition-development.json \
  artifacts/development/c0d-sidecar-decomposition/attempt-001/dataset/dataset-manifest.json \
  artifacts/development/c0d-sidecar-decomposition/attempt-001/runs \
  artifacts/development/c0d-sidecar-decomposition/attempt-001/sidecar-decomposition-report.json \
  "$out/sidecar-result.json"
"$py" tools/reconcile_c0d_sidecar_bundle.py \
  artifacts/development/c0d-sidecar-decomposition/attempt-001/veritrail-run-001 \
  artifacts/development/c0d-sidecar-decomposition/attempt-001/sidecar-decomposition-report.json \
  "$out/sidecar-result.json" \
  config/c0d-sidecar-decomposition-development.json \
  veritrail/c0d-sidecar-decomposition-development-plan-v1.sealed.json \
  artifacts/development/c0d-sidecar-decomposition/attempt-001/veritrail-evidence.json \
  "$out/sidecar-bundle.json"

for attempt in preseal-001 attempt-001; do
  root="artifacts/development/c0d-observer-decomposition/$attempt"
  "$py" tools/reconcile_c0d_observer_decomposition.py \
    config/c0d-observer-decomposition-development.json \
    "$root/dataset/dataset-manifest.json" \
    "$root/runs" \
    "$root/observer-decomposition-report.json" \
    "$out/observer-$attempt-result.json"
done
"$py" tools/reconcile_c0d_observer_bundle.py \
  artifacts/development/c0d-observer-decomposition/attempt-001/veritrail-run-001 \
  artifacts/development/c0d-observer-decomposition/attempt-001/observer-decomposition-report.json \
  "$out/observer-attempt-001-result.json" \
  config/c0d-observer-decomposition-development.json \
  veritrail/c0d-observer-decomposition-development-plan-v1.sealed.json \
  artifacts/development/c0d-observer-decomposition/attempt-001/veritrail-evidence.json \
  "$out/observer-bundle.json"

for attempt in preseal-002 attempt-001; do
  root="artifacts/development/c0d-policy-stage-decomposition/$attempt"
  "$py" tools/reconcile_c0d_policy_stage_decomposition.py \
    config/c0d-policy-stage-decomposition-development.json \
    "$root/dataset/dataset-manifest.json" \
    "$root/runs" \
    "$root/policy-stage-decomposition-report.json" \
    "$out/policy-stage-$attempt-result.json"
done
"$py" tools/reconcile_c0d_policy_stage_bundle.py \
  artifacts/development/c0d-policy-stage-decomposition/attempt-001/veritrail-run-001 \
  artifacts/development/c0d-policy-stage-decomposition/attempt-001/policy-stage-decomposition-report.json \
  "$out/policy-stage-attempt-001-result.json" \
  config/c0d-policy-stage-decomposition-development.json \
  veritrail/c0d-policy-stage-decomposition-development-plan-v2.sealed.json \
  artifacts/development/c0d-policy-stage-decomposition/attempt-001/veritrail-evidence.json \
  "$out/policy-stage-bundle.json"
)
```

Look for ten `PASS` messages. The files ending in `-result.json` contain recalculated results. The ones ending in `-bundle.json` list the files checked and the number of assertions that passed. For individual checks, open the corresponding VeriTrail `report.md`. The [evidence index](evidence-index.md) links to their published counterparts. Directory separators in recorded file paths can differ between Windows and Linux.

</details>

[CI](../.github/workflows/ci.yml) runs the Rust tests and checks deliberately altered copies of the reports on both Windows and Linux. The Linux job also maps and reads two pages through the real system calls. The Windows job checks the saved results for the simulations, query index and Linux setup.

## Run the workload

Use this route to **collect new timings**. The original run used Ubuntu 24.04 on WSL2, systemd, ext4, 4 KiB pages and cgroup v2. It could observe I/O at the root cgroup but could not set a child I/O weight. The preflight checks for that particular setup. A machine with different capabilities can fail even if it has more features.

You need Git, Bash, tar, jq, `runuser`, Python 3.10+, rustup, a C linker, and an `avmlab` account and group. Keep the checkout and the `avmlab` home directory on WSL’s ext4 filesystem. The commands below create the results directory under `$HOME`. The Windows virtual disk can live on any drive.

Run the following blocks in order in a fresh Bash subshell as `avmlab` (type `bash` to start one). A failed command with `exit 1` closes that subshell. The commands marked `sudo` require an administrator. They start temporary systemd services under `avmlab` and set limits on those services. The workload resets the cache for its own file. Record your host, kernel, storage, filesystem, WSL settings and background load before starting.

Generate the dataset on Linux. The Windows build supports the simulations and report checks. Running the dataset generator on Windows can exhaust the default thread stack.

### Keep a copy of the checking tools

The measurement code and the programs that checked its output were committed at different times. Save the current tools and sealed plans outside the checkout before switching commits. Use a new clone so the example leaves your usual working directory alone.

```bash
git clone https://github.com/NoctilumeDev/AdaptiveVMPolicyLab.git || exit 1
cd AdaptiveVMPolicyLab || exit 1
git fetch --tags origin || exit 1
test "$(git rev-parse 'c0d-development-v1^{commit}')" = \
  fbf6fac5bb24d46cd51764953b2df81fd391756e || exit 1
trial=$(mktemp -d "$HOME/c0d.XXXXXXXX") || exit 1
echo "Results and checking tools go in $trial"
git archive HEAD tools veritrail | tar -x -C "$trial" || exit 1
test -f "$trial/tools/c0d_checks.py" || exit 1

rustup toolchain install 1.100.1 --profile minimal --component clippy,rustfmt || exit 1
export CARGO_TARGET_DIR="$PWD/target"
```

The release pins Rust in `rust-toolchain.toml`. Earlier commits predate that file, so the examples select 1.100.1 explicitly.

### Check the Linux setup first

The original experiment branches have been merged. Fetching each pull request’s head also brings in the exact commit we ran. The ancestry check below stops if that commit is missing from the pull request.

```bash
checkout_experiment() {
  git fetch origin "refs/pull/$1/head" &&
    git merge-base --is-ancestor "$2" FETCH_HEAD &&
    git switch --detach "$2"
}

checkout_experiment 9 787a70601528cb16e5909fec360cbae4a5886511 || exit 1
cargo +1.100.1 build --release --locked || exit 1

sudo systemd-run --quiet --wait --collect --pipe \
  --unit "c0d-preflight-$$" \
  --property User=avmlab \
  --property "WorkingDirectory=$PWD" \
  --property MemoryHigh=67108864 \
  --property MemoryMax=134217728 \
  --property MemorySwapMax=0 \
  --property CPUQuota=50% \
  --property TasksMax=64 \
  "$PWD/target/release/c0d_linux_preflight" \
  "$PWD/config/c0d-wsl-preflight-development.json" \
  "$trial/preflight" "$(date -u +%Y-%m-%dT%H:%M:%SZ)" || exit 1
jq -e '.overall_pass' "$trial/preflight/c0d-linux-preflight-report.json" || exit 1
```

If the subshell exits, find the results directory printed earlier. If it contains `preflight/c0d-linux-preflight-report.json`, inspect `gates` and compare with the [original report](../artifacts/development/c0d-wsl-preflight/attempt-003/c0d-linux-preflight-report.json) and [preflight requirements](archive/c0d-wsl-preflight-development-contract.md). If the report is missing, start with the first error printed by `systemd-run`. The query runner sets its own CPU and memory limits.

### Choose an experiment

Start with `pr=10` for [the first four Native and Adaptive pairs](research-report.md#did-queries-finish-sooner). The other numbers select the follow-ups. Use the [evidence index](evidence-index.md#linux-query-experiments) to see the source, configuration and original results for each one.

| PR | What changes | Runs |
| --- | --- | ---: |
| [10](https://github.com/NoctilumeDev/AdaptiveVMPolicyLab/pull/10) | Turn prediction and prefetching on or off | 8 |
| [11](https://github.com/NoctilumeDev/AdaptiveVMPolicyLab/pull/11) | Add a version that predicts but never prefetches | 12 |
| [12](https://github.com/NoctilumeDev/AdaptiveVMPolicyLab/pull/12) | Compare collecting events with running the full predictor without prefetching | 12 |
| [13](https://github.com/NoctilumeDev/AdaptiveVMPolicyLab/pull/13) | Add a version that learns but never chooses a page | 16 |

```bash
pr=10
case "$pr" in
  10)
    source_ref=58c0f23fd84982c6beff2665e1e44716ab67378d
    name=c0d-native-adaptive
    runner=run_c0d_development.sh
    report=development-report.json
    checker=reconcile_c0d_development.py
    ;;
  11)
    source_ref=c51e2698f3948bd7271fe48dd84f4edffd0f211c
    name=c0d-sidecar-decomposition
    runner=run_c0d_sidecar_decomposition.sh
    report=sidecar-decomposition-report.json
    checker=reconcile_c0d_sidecar_decomposition.py
    ;;
  12)
    source_ref=c09e04f7c69afaad27ce70b1211e20d1583fd3c5
    name=c0d-observer-decomposition
    runner=run_c0d_observer_decomposition.sh
    report=observer-decomposition-report.json
    checker=reconcile_c0d_observer_decomposition.py
    ;;
  13)
    source_ref=b1ab5e0b27d7189c92d5828ba1a7d4467c899db6
    name=c0d-policy-stage-decomposition
    runner=run_c0d_policy_stage_decomposition.sh
    report=policy-stage-decomposition-report.json
    checker=reconcile_c0d_policy_stage_decomposition.py
    ;;
  *) echo "Choose PR 10, 11, 12 or 13" >&2; exit 1 ;;
esac
checkout_experiment "$pr" "$source_ref" || exit 1
```

### Build and measure

The runner verifies the Git commit, builds the dataset, runs the service versions in the recorded order, and writes a Rust report. The destination must be new. Keep earlier attempts so that a retry can’t hide a failure.

```bash
cargo +1.100.1 fmt --check || exit 1
cargo +1.100.1 clippy --locked --all-targets -- -D warnings || exit 1
cargo +1.100.1 test --locked --all-targets || exit 1
cargo +1.100.1 build --release --locked || exit 1
run="$trial/$name"
sudo "scripts/$runner" "$run" "$source_ref" || exit 1
jq -e '.overall_valid' "$run/$report" || exit 1
```

### Check the new measurements

Use the checker saved from the main branch, the configuration in the historical checkout and the files from **your run**. The current Rust and Python checkers expect the original file hashes by default. Use `--new-run` only for fresh measurements. It skips that comparison and still checks the source, run records and calculations.

```bash
python3 "$trial/tools/$checker" --new-run "config/$name-development.json" \
  "$run/dataset/dataset-manifest.json" "$run/runs" \
  "$run/$report" "$run/independent-reconciliation.json" || exit 1
jq '{status, measurement_valid, arms_reconciled, worlds}' \
  "$run/independent-reconciliation.json"
```

Expect `status` to be `PASS`, `measurement_valid` to be true and `arms_reconciled` to match the table. The Rust and Python calculations should agree with each other even when your timings differ from ours.

The current checker catches two cases that the original runners could miss.

- **Native vs. Adaptive (PR 10)** — The original runner calculated the timing result separately from the resource limits. The [current check](../tools/c0d_checks.py#L22-L30) requires all seven checks to pass, including the resource limit. All four published pairs met it.
- **Learning and decision costs (PR 13)** — The [protocol](archive/c0d-policy-stage-decomposition-development-contract.md?plain=1#L42-L49) requires every event to arrive. The [current check](../tools/c0d_checks.py#L116-L123) also enforces this for Shadow. In each of the twelve published runs with the observer on, it sent and processed 405,504 events.

**This completes the timing comparison.** The runner produces raw measurements and a Rust report. Creating a VeriTrail bundle is a separate step for a formal study.

Use the measurement checker selected above for fresh timings. The [Native/Adaptive](../tools/reconcile_c0d_bundle.py#L168-L173), [sidecar](../tools/reconcile_c0d_sidecar_bundle.py#L157-L164) and [observer](../tools/reconcile_c0d_observer_bundle.py#L157-L164) bundle checkers expect the outcomes of the published experiments. The [original evidence builder](../tools/build_c0d_veritrail_evidence.py) also records the published slowdown in its metadata.

## If your result goes the other way

First check that the run finished, the queries returned the expected answers and the two calculations agreed. For a failed check, keep the failing report and address that specific problem before comparing performance.

Next compare the source, dataset digest, cache preparation, service limits, request schedule and run order against the [original experiment](evidence-index.md). Repeat the pairs in both orders with the same settings. Report each access pattern separately, along with any differences in the machine or storage. A repeatable speedup on another setup would tell us something new about where this approach helps.

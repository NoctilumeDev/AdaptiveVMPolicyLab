# Check the numbers or run the workload

| I want to… | Start here | What I need |
| --- | --- | --- |
| Recalculate the published p99 changes | [Check the first four comparisons](#check-the-first-four-comparisons) | Release ZIP and Python 3.10 or later |
| Verify all four experiments and the saved evidence | [Check all the published results](#check-all-the-published-results) | The same files, Python and Bash |
| Replay the page-cache simulations | [Run two small examples](#replay-the-simulations) | Rust 1.100.1 on Windows or Linux |
| Time queries on my machine | [Run the workload](#run-the-workload) | A Git clone, Rust and Ubuntu 24.04 on WSL2 |

## Check the first four comparisons

Download the source ZIP from [the C0-D release](https://github.com/NoctilumeDev/AdaptiveVMPolicyLab/releases/tag/c0d-development-v1) and extract it. Open a terminal in the directory containing `tools/`, `config/` and `artifacts/`. If you already have a clone, you can use the files at the `c0d-development-v1` tag.

The checker reads the saved request timings. You can run it without Git, Linux or a Rust build. It uses only the [Python standard library](https://docs.python.org/3/library/functions.html#zip). Each check writes a new file. Pick another filename if `p99-check.json` already exists.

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

The next commands check six sets of measurements, including two earlier trials, and four saved VeriTrail bundles. Each bundle contains a plan, the evidence checked against that plan and the resulting report. You can inspect the files using Python alone. The commands use the saved inputs to verify the bundles, so you don’t need the VeriTrail CLI.

<details>
<summary>Run the ten Python checks in Bash</summary>

Run this block from the extracted release directory. If your Python 3 executable is named `python`, first run `export PYTHON=python`.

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
  artifacts/development/c0d-native-adaptive/attempt-004/independent-reconciliation.json \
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
  artifacts/development/c0d-sidecar-decomposition/attempt-001/independent-reconciliation.json \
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
  artifacts/development/c0d-observer-decomposition/attempt-001/independent-reconciliation.json \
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
  artifacts/development/c0d-policy-stage-decomposition/attempt-001/independent-reconciliation.json \
  config/c0d-policy-stage-decomposition-development.json \
  veritrail/c0d-policy-stage-decomposition-development-plan-v2.sealed.json \
  artifacts/development/c0d-policy-stage-decomposition/attempt-001/veritrail-evidence.json \
  "$out/policy-stage-bundle.json"
)
```

Look for ten `PASS` messages. The files ending in `-result.json` contain recalculated results. The ones ending in `-bundle.json` list the evidence files and assertions checked. The [evidence index](evidence-index.md) links to their published counterparts. Directory separators in recorded file paths can differ between Windows and Linux.

</details>

The [CI workflow](../.github/workflows/ci.yml) also checks the earlier simulations and runs the Rust tests.

## Replay the simulations

Start with the example where predictive reads [cut demand faults from 12 to 1](research-report.md#can-we-avoid-faults-without-doing-more-reads). You can run it on Windows or Linux with Rust 1.100.1. From the project directory, run the command below in PowerShell or Bash. It works with a clone or the extracted C0-D release.

```sh
cargo run --locked --bin dev_e3 -- config/m0-composition-development.json target/cold-start artifacts/development/composition-e0/attempt-001/composition-e0-result.json
```

The first argument gives the page sequence and cache size. The second names a **new** output directory. The last is the saved simulator check for those inputs. The runner compares each policy with an independent calculation.

Open `target/cold-start/development-e3-result.json` and look under `arms`. Compare these two entries with the [saved result](../artifacts/development/e3/attempt-001/development-e3-result.json).

| Version | `demand_faults` | `backing_store_reads` |
| --- | ---: | ---: |
| P0, wait until a page is requested | 12 | 12 |
| F2, keep learning and always make a choice when possible | 1 | 13 |

Open `target/cold-start/F2/event-ledger.jsonl` and [look at lines 19–27](../artifacts/development/e3/attempt-001/F2/event-ledger.jsonl#L19-L27). Just after warmup, F2 fetched page 1. The program asked for page 2, so it had to read again.

### Try a pattern that keeps reversing

Does a shorter memory help when the next page changes every three visits? Run the [repeated reversals example](research-report.md#how-quickly-should-a-predictor-forget) with its own settings and simulator check.

```sh
cargo run --locked --bin dev_m3 -- config/m3-world-b1-burst-reversal.json target/reversals artifacts/development/m3-worlds/attempt-002/b1/e0/m3-e0-result.json
```

In `target/reversals/development-m3-result.json`, compare `CUMULATIVE` with `ROW_WINDOW_4`. Both should have 24 demand faults. The short history should raise reads from 48 to 62. [Compare the saved result](../artifacts/development/m3-worlds/attempt-002/b1/run/development-m3-result.json).

<details>
<summary>Run the other simulations</summary>

Use the same argument order and a fresh directory for each run. The [simulation index](evidence-index.md#simulations-and-setup) links the original results.

| Question | Cargo binary | Configuration | Saved simulator check |
| --- | --- | --- | --- |
| When should the predictor skip a guess? | `dev_e1` | [Weak predictions](../config/m0-development.json) | [E1 check](../artifacts/development/e0/attempt-002/e0-result.json) |
| Does learning after warmup help? | `dev_e2` | [Online updates](../config/m0-feedback-development.json) | [E2 check](../artifacts/development/feedback-e0/attempt-001/feedback-e0-result.json) |
| Does the previous page help? | `dev_m1` | [Ambiguous sequence](../config/m1-predictor-development.json) | [M1 check](../artifacts/development/m1-e0/attempt-001/m1-e0-result.json) |
| What if a change lasts? | `dev_m3` | [Lasting change](../config/m3-feedback-retention-development.json) | [M3 check](../artifacts/development/m3-e0/attempt-001/m3-e0-result.json) |

If you compare whole files, expect two differences in these older results. `dev_e1` now writes two extra counters, `feedback_updates` and `feedback_skipped_max_generation`. Both are zero. In the lasting-change example, `dev_m3` uses [more general wording](../artifacts/history/0007-m3-b1-first-report-boundary-mismatch.txt) in `boundary`. The numerical results should match.

</details>

## Run the workload

Use this route to **collect new timings**. The original run used Ubuntu 24.04 on WSL2, systemd, ext4, 4 KiB pages and cgroup v2. It could observe I/O at the root cgroup but could not set a child I/O weight. The preflight checks for that particular setup. A machine with different capabilities can fail even if it has more features.

You need Git, Bash, tar, jq, Python 3.10+, rustup, a C linker, and an `avmlab` account and group. Use a fresh directory on the Linux filesystem, such as `/home/avmlab`. The location of the Windows virtual disk can differ from ours. Keep the checkout, binaries and results off `/mnt/c` and `/mnt/d`.

Run the following blocks in order in a fresh Bash subshell as `avmlab` (type `bash` to start one). A failed command with `exit 1` closes that subshell. The commands marked `sudo` require an administrator. They start temporary systemd services under `avmlab` and set limits on those services. The workload resets the cache for its own file. Record your host, kernel, storage, filesystem, WSL settings and background load before starting.

### Keep a copy of the checking tools

The measurement code and the programs that checked its output were committed at different times. Save the release tools outside the checkout before switching commits. Use a new clone so the example leaves your usual working directory alone.

```bash
git clone https://github.com/NoctilumeDev/AdaptiveVMPolicyLab.git || exit 1
cd AdaptiveVMPolicyLab || exit 1
git fetch --tags origin || exit 1
test "$(git rev-parse 'c0d-development-v1^{commit}')" = \
  fbf6fac5bb24d46cd51764953b2df81fd391756e || exit 1
trial=$(mktemp -d "$HOME/c0d.XXXXXXXX") || exit 1
echo "Results and checking tools go in $trial"
git archive c0d-development-v1 tools | tar -x -C "$trial"
test -f "$trial/tools/reconcile_c0d_development.py" || exit 1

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

If a check fails, look at the `gates` array in `$trial/preflight/c0d-linux-preflight-report.json`. Compare it with the [original report](../artifacts/development/c0d-wsl-preflight/attempt-003/c0d-linux-preflight-report.json) and [preflight requirements](archive/c0d-wsl-preflight-development-contract.md). A successful preflight shows that the machine can run this test. The query runner sets its own CPU and memory limits.

### Choose an experiment

Start with `pr=10` for the four pairs in the first table. The other numbers select the follow-ups. Use the [evidence index](evidence-index.md#linux-query-experiments) to see the source, configuration and original results for each one.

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

Use the Python checker you saved from the release, the configuration in the historical checkout and the files from **your run**.

```bash
python3 "$trial/tools/$checker" "config/$name-development.json" \
  "$run/dataset/dataset-manifest.json" "$run/runs" \
  "$run/$report" "$run/independent-reconciliation.json" || exit 1
jq '{status, measurement_valid, arms_reconciled, worlds}' \
  "$run/independent-reconciliation.json"
```

Expect `status` to be `PASS`, `measurement_valid` to be true and `arms_reconciled` to match the table. The Rust and Python calculations should agree with each other even when your timings differ from ours.

**This completes the timing comparison.** The runner produces raw measurements and a Rust report. Creating a VeriTrail bundle is a separate step for a formal study.

The [original evidence builder](../tools/build_c0d_veritrail_evidence.py) records the published slowdown in its metadata, and the [bundle checker](../tools/reconcile_c0d_bundle.py) expects the same outcome. Reserve those tools for the original record. A new study needs its own plan and checks that can accept a speedup, a slowdown or an inconclusive result.

## If your result goes the other way

First check that the run finished, the queries returned the expected answers and the two calculations agreed. For a failed check, keep the failing report and address that specific problem before comparing performance.

Next compare the source, dataset digest, cache preparation, service limits, request schedule and run order against the [original experiment](evidence-index.md). Repeat the pairs in both orders with the same settings. Report each access pattern separately, along with any differences in the machine or storage. A repeatable speedup on another setup would tell us something new about where this approach helps.

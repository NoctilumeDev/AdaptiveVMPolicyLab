# Reproducing C0-D

C0-D has three different reproduction targets. They must not be collapsed into one claim.

| Target | What it establishes | Required source form |
| --- | --- | --- |
| Evidence reconciliation | Recomputes the retained conclusions from the retained reports, identities, plans, and raw arm evidence. It does not rerun the workload. | The `c0d-development-v1` release tag or its source archive is sufficient. |
| Exact protocol rerun | Executes one frozen C0-D protocol again from its exact historical source into a fresh output root. | A Git clone and the slice-specific source ref are required. |
| Cross-environment replication | Repeats the question in a new hardware, host, kernel, storage, or virtualization coordinate. | A Git clone, a newly qualified environment coordinate, paired runs, and independent reconciliation are required. |

The original retained evidence remains bound to the coordinates in the [evidence index](evidence-index.md). A new run creates a new observation. It does not inherit the qualification or verdict of the retained run.

## Release archive or Git clone?

The GitHub Release ZIP and TAR archives contain the tagged source, retained artifacts, sealed plans, and reconciliation tools. They are sufficient for an evidence audit.

They do not contain `.git`, pull-request refs, or historical commits. Use a Git clone for an exact protocol rerun:

```bash
git clone https://github.com/NoctilumeDev/AdaptiveVMPolicyLab.git
cd AdaptiveVMPolicyLab
git fetch --tags origin
```

Deleting a merged experiment branch does not remove its pull request, commits, or retained evidence. The exact source commits below remain recoverable through GitHub pull-request refs.

## Audit retained evidence

Check out the released research coordinate:

```bash
git switch --detach c0d-development-v1
rustup toolchain install 1.100.1 --profile minimal --component clippy,rustfmt
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
```

The tag contains `rust-toolchain.toml`, so normal Cargo commands select Rust 1.100.1. The explicit `rustup` command makes the prerequisite visible instead of relying on an already installed local toolchain.

The maintained full audit is [`.github/workflows/ci.yml`](../.github/workflows/ci.yml). It independently reconciles every retained qualified slice. The following commands rerun the four C0-D result and bundle reconciliations into a fresh directory under the ignored `target/` tree:

```bash
mkdir -p target/reproduction-audit/c0d-development-v1
python_cmd="${PYTHON:-python3}"

"$python_cmd" tools/reconcile_c0d_development.py \
  config/c0d-native-adaptive-development.json \
  artifacts/development/c0d-native-adaptive/attempt-004/dataset/dataset-manifest.json \
  artifacts/development/c0d-native-adaptive/attempt-004/runs \
  artifacts/development/c0d-native-adaptive/attempt-004/development-report.json \
  target/reproduction-audit/c0d-development-v1/native-adaptive-result.json
"$python_cmd" tools/reconcile_c0d_bundle.py \
  artifacts/development/c0d-native-adaptive/attempt-004/veritrail-run-002 \
  artifacts/development/c0d-native-adaptive/attempt-004/development-report.json \
  artifacts/development/c0d-native-adaptive/attempt-004/independent-reconciliation.json \
  config/c0d-native-adaptive-development.json \
  veritrail/c0d-native-adaptive-development-plan-v2.sealed.json \
  artifacts/development/c0d-native-adaptive/attempt-004/veritrail-evidence-v2.json \
  target/reproduction-audit/c0d-development-v1/native-adaptive-bundle.json

"$python_cmd" tools/reconcile_c0d_sidecar_decomposition.py \
  config/c0d-sidecar-decomposition-development.json \
  artifacts/development/c0d-sidecar-decomposition/attempt-001/dataset/dataset-manifest.json \
  artifacts/development/c0d-sidecar-decomposition/attempt-001/runs \
  artifacts/development/c0d-sidecar-decomposition/attempt-001/sidecar-decomposition-report.json \
  target/reproduction-audit/c0d-development-v1/sidecar-result.json
"$python_cmd" tools/reconcile_c0d_sidecar_bundle.py \
  artifacts/development/c0d-sidecar-decomposition/attempt-001/veritrail-run-001 \
  artifacts/development/c0d-sidecar-decomposition/attempt-001/sidecar-decomposition-report.json \
  artifacts/development/c0d-sidecar-decomposition/attempt-001/independent-reconciliation.json \
  config/c0d-sidecar-decomposition-development.json \
  veritrail/c0d-sidecar-decomposition-development-plan-v1.sealed.json \
  artifacts/development/c0d-sidecar-decomposition/attempt-001/veritrail-evidence.json \
  target/reproduction-audit/c0d-development-v1/sidecar-bundle.json

for attempt in preseal-001 attempt-001; do
  root="artifacts/development/c0d-observer-decomposition/$attempt"
  "$python_cmd" tools/reconcile_c0d_observer_decomposition.py \
    config/c0d-observer-decomposition-development.json \
    "$root/dataset/dataset-manifest.json" \
    "$root/runs" \
    "$root/observer-decomposition-report.json" \
    "target/reproduction-audit/c0d-development-v1/observer-$attempt-result.json"
done
"$python_cmd" tools/reconcile_c0d_observer_bundle.py \
  artifacts/development/c0d-observer-decomposition/attempt-001/veritrail-run-001 \
  artifacts/development/c0d-observer-decomposition/attempt-001/observer-decomposition-report.json \
  artifacts/development/c0d-observer-decomposition/attempt-001/independent-reconciliation.json \
  config/c0d-observer-decomposition-development.json \
  veritrail/c0d-observer-decomposition-development-plan-v1.sealed.json \
  artifacts/development/c0d-observer-decomposition/attempt-001/veritrail-evidence.json \
  target/reproduction-audit/c0d-development-v1/observer-bundle.json

for attempt in preseal-002 attempt-001; do
  root="artifacts/development/c0d-policy-stage-decomposition/$attempt"
  "$python_cmd" tools/reconcile_c0d_policy_stage_decomposition.py \
    config/c0d-policy-stage-decomposition-development.json \
    "$root/dataset/dataset-manifest.json" \
    "$root/runs" \
    "$root/policy-stage-decomposition-report.json" \
    "target/reproduction-audit/c0d-development-v1/policy-stage-$attempt-result.json"
done
"$python_cmd" tools/reconcile_c0d_policy_stage_bundle.py \
  artifacts/development/c0d-policy-stage-decomposition/attempt-001/veritrail-run-001 \
  artifacts/development/c0d-policy-stage-decomposition/attempt-001/policy-stage-decomposition-report.json \
  artifacts/development/c0d-policy-stage-decomposition/attempt-001/independent-reconciliation.json \
  config/c0d-policy-stage-decomposition-development.json \
  veritrail/c0d-policy-stage-decomposition-development-plan-v2.sealed.json \
  artifacts/development/c0d-policy-stage-decomposition/attempt-001/veritrail-evidence.json \
  target/reproduction-audit/c0d-development-v1/policy-stage-bundle.json
```

These commands use Python 3; set `PYTHON=python` if that is the Python 3 executable on the local system. They must agree with the retained independent reconciliations. They do not grant a CapabilityCertificate or convert Development evidence into Confirmation.

## Prepare a Linux coordinate

The retained C0-D workload runs require Linux. The original environment was Ubuntu 24.04 under WSL2, with the repository and experiment files on ext4, systemd enabled, cgroup v2 controllers available, a 4096-byte base page, and Rust 1.100.1. The orchestration scripts also require `git`, `jq`, `python3`, and an `avmlab` user.

The original VHD path and host settings identify the original evidence; a third party does not need to reproduce the same Windows drive path. A different machine or VHD is a new environment coordinate and must record its own host, kernel, filesystem, storage, cgroup, and cache-preparation facts.

The [WSL preflight contract](c0d-wsl-preflight-development-contract.md) defines the minimum environment gates. Recover its exact source before using it as a qualification witness:

```bash
git fetch origin refs/pull/9/head:refs/remotes/origin/pr/9
git merge-base --is-ancestor 787a70601528cb16e5909fec360cbae4a5886511 origin/pr/9 || exit 1
git switch --detach 787a70601528cb16e5909fec360cbae4a5886511
rustup toolchain install 1.100.1 --profile minimal --component clippy,rustfmt
cargo +1.100.1 build --release --locked
```

Run `target/release/c0d_linux_preflight` inside a new transient systemd service with the limits frozen in the contract. Write its output to a new directory:

```bash
sudo install -d -o avmlab -g avmlab /home/avmlab/c0d-reproduction
preflight_output="/home/avmlab/c0d-reproduction/preflight-$(date -u +%Y%m%dT%H%M%SZ)"
captured_at="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
sudo systemd-run \
  --quiet --wait --collect --pipe \
  --unit "c0d-reproduction-preflight-$$" \
  --property User=avmlab \
  --property "WorkingDirectory=$PWD" \
  --property MemoryHigh=67108864 \
  --property MemoryMax=134217728 \
  --property MemorySwapMax=0 \
  --property CPUQuota=50% \
  --property TasksMax=64 \
  "$PWD/target/release/c0d_linux_preflight" \
  "$PWD/config/c0d-wsl-preflight-development.json" \
  "$preflight_output" \
  "$captured_at"
```

Do not reuse the retained formal artifact path. A passing preflight qualifies only the newly recorded environment facts; it does not establish workload benefit.

## Recover an exact experiment source

Each formal C0-D slice has its own source identity:

| Slice | PR ref | Exact source ref | Runner |
| --- | --- | --- | --- |
| Native / Adaptive | `refs/pull/10/head` | `58c0f23fd84982c6beff2665e1e44716ab67378d` | `scripts/run_c0d_development.sh` |
| Sidecar decomposition | `refs/pull/11/head` | `c51e2698f3948bd7271fe48dd84f4edffd0f211c` | `scripts/run_c0d_sidecar_decomposition.sh` |
| Observer decomposition | `refs/pull/12/head` | `c09e04f7c69afaad27ce70b1211e20d1583fd3c5` | `scripts/run_c0d_observer_decomposition.sh` |
| Policy-stage decomposition | `refs/pull/13/head` | `b1ab5e0b27d7189c92d5828ba1a7d4467c899db6` | `scripts/run_c0d_policy_stage_decomposition.sh` |

For example:

```bash
git fetch origin refs/pull/10/head:refs/remotes/origin/pr/10
git merge-base --is-ancestor 58c0f23fd84982c6beff2665e1e44716ab67378d origin/pr/10 || exit 1
git switch --detach 58c0f23fd84982c6beff2665e1e44716ab67378d
```

The historical source commits predate `rust-toolchain.toml`. Pin the toolchain explicitly instead of setting a persistent directory override:

```bash
rustup toolchain install 1.100.1 --profile minimal --component clippy,rustfmt
cargo +1.100.1 fmt --check
cargo +1.100.1 clippy --locked --all-targets -- -D warnings
cargo +1.100.1 test --locked --all-targets
cargo +1.100.1 build --release --locked
```

## Rerun into fresh output

The runners enforce exact `HEAD == source_ref`, require root only for transient systemd cgroup and cache-control operations, execute the workload as `avmlab`, and refuse to overwrite an existing output root.

For the Native / Adaptive slice:

```bash
source_ref=58c0f23fd84982c6beff2665e1e44716ab67378d
output_root=/home/avmlab/c0d-reproduction/native-adaptive-attempt-001
sudo scripts/run_c0d_development.sh "$output_root" "$source_ref"
```

Use the matching source ref and runner from the table for another slice. Keep every new output outside the retained `artifacts/development/` tree until its identity and status have been independently reconciled. Never replace a retained formal, rejected, pre-seal, or first-failure artifact.

After the runner completes, execute the matching independent result reconciler and bundle reconciler against the new output. The exact argument order is maintained in [CI](../.github/workflows/ci.yml); substitute only the new output root where the retained artifact root appears.

## Interpret a replication difference

Do not compare raw P99 values across machines and call equality the target. CPU, storage, Windows host, WSL kernel, virtual disk, scheduler noise, and cache state can all change the absolute values.

A different direction is not automatically a counterexample and is not automatically a formal `INCONCLUSIVE` verdict. Apply this order:

1. Check source, config, plan, dataset, arm order, and output identities.
2. Check the environment preflight, cgroup limits, filesystem, cache preparation, and required tools.
3. Repeat the frozen paired runs without tuning against the first result.
4. Run the independent result and bundle reconciliations.
5. Freeze the new environment coordinate and only then interpret the replication result.

If an input or qualification gate fails, retain that specific failure and issue no effect verdict. If the gates pass but the frozen effect boundaries cannot decide a direction, the result may be `INCONCLUSIVE`. If the qualified result differs from the original WSL2 result, both coordinates remain valid evidence inside their own definition domains.

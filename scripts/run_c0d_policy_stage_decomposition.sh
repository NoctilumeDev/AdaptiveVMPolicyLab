#!/usr/bin/env bash
set -euo pipefail

if [[ $# -ne 2 ]]; then
  echo "usage: sudo scripts/run_c0d_policy_stage_decomposition.sh <new-output-root> <source-ref>" >&2
  exit 2
fi

if [[ $(id -u) -ne 0 ]]; then
  echo "C0-D policy-stage orchestration requires root only for transient systemd cgroups" >&2
  exit 2
fi

output_root=$1
source_ref=$2
script_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)
repo_root=$(cd -- "$script_dir/.." && pwd -P)
actual_ref=$(runuser -u avmlab -- git -C "$repo_root" rev-parse HEAD)
config="$repo_root/config/c0d-policy-stage-decomposition-development.json"
prepare="$repo_root/target/release/c0d_prepare"
run_arm="$repo_root/target/release/c0d_run_arm"
reconcile="$repo_root/target/release/c0d_policy_stage_reconcile"

if [[ $actual_ref != "$source_ref" ]]; then
  echo "source mismatch: expected $source_ref, checkout is $actual_ref" >&2
  exit 2
fi
if [[ -e $output_root ]]; then
  echo "refusing to overwrite retained output root: $output_root" >&2
  exit 2
fi
for binary in "$prepare" "$run_arm" "$reconcile"; do
  if [[ ! -x $binary ]]; then
    echo "missing release binary: $binary" >&2
    exit 2
  fi
done

mkdir -p "$output_root"
chown avmlab:avmlab "$output_root"
runuser -u avmlab -- "$prepare" "$config" "$output_root/dataset"
mkdir -p "$output_root/runs"
chown avmlab:avmlab "$output_root/runs"

manifest="$output_root/dataset/dataset-manifest.json"
dataset="$output_root/dataset/dataset.bin"
memory_high=$(jq -r '.cgroup.memory_high_bytes' "$config")
memory_max=$(jq -r '.cgroup.memory_max_bytes' "$config")
swap_max=$(jq -r '.cgroup.memory_swap_max_bytes' "$config")
cpu_quota=$(jq -r '.cgroup.cpu_quota_percent' "$config")
tasks_max=$(jq -r '.cgroup.tasks_max' "$config")
arm_timeout=$(jq -r '.schedule.arm_timeout_seconds' "$config")
attempt_name=$(basename "$output_root")

world_count=$(jq '.worlds | length' "$config")
for ((world_index=0; world_index<world_count; world_index++)); do
  world_id=$(jq -r ".worlds[$world_index].world_id" "$config")
  arm_count=$(jq ".worlds[$world_index].arm_order | length" "$config")
  world_root="$output_root/runs/$world_id"
  mkdir -p "$world_root"
  chown avmlab:avmlab "$world_root"
  for ((order_index=0; order_index<arm_count; order_index++)); do
    arm=$(jq -r ".worlds[$world_index].arm_order[$order_index]" "$config")
    arm_parent="$world_root/$(printf '%02d' "$order_index")-$arm"
    run_id="c0p-${attempt_name}-${world_index}-${order_index}"
    captured_at=$(date -u +%Y-%m-%dT%H:%M:%SZ)
    unit="c0p-${attempt_name}-${world_index}-${order_index}"
    systemd-run \
      --quiet \
      --wait \
      --collect \
      --pipe \
      --unit "$unit" \
      --property "User=avmlab" \
      --property "WorkingDirectory=$repo_root" \
      --property "MemoryHigh=$memory_high" \
      --property "MemoryMax=$memory_max" \
      --property "MemorySwapMax=$swap_max" \
      --property "CPUQuota=${cpu_quota}%" \
      --property "TasksMax=$tasks_max" \
      --property "RuntimeMaxSec=${arm_timeout}s" \
      "$run_arm" \
      "$config" \
      "$manifest" \
      "$dataset" \
      "$world_id" \
      "$arm" \
      "$order_index" \
      "$run_id" \
      "$source_ref" \
      "$captured_at" \
      "$arm_parent"
  done
done

runuser -u avmlab -- "$reconcile" --new-run \
  "$config" \
  "$manifest" \
  "$output_root/runs" \
  "$source_ref" \
  "$output_root/policy-stage-decomposition-report.json"

echo "C0-D policy-stage Development run complete: $output_root/policy-stage-decomposition-report.json"

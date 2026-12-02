#!/usr/bin/env python3
"""Independently reconcile the C0-D policy-stage mechanism diagnostic."""

from __future__ import annotations

import hashlib
import json
import sys
from pathlib import Path
from typing import Any


EXPECTED_GATE_IDS = {
    "C0D-CONTRACT-IDENTITY",
    "C0D-LINUX-ENVIRONMENT",
    "C0D-CACHE-BOUNDARY",
    "C0D-REQUEST-ACCOUNTING",
    "C0D-RESULT-CORRECTNESS",
    "C0D-DRAIN-BOUND",
    "C0D-POLICY-RESOURCE-BOUND",
}


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as source:
        for chunk in iter(lambda: source.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def load_json(path: Path) -> dict[str, Any]:
    with path.open("r", encoding="utf-8") as source:
        value = json.load(source)
    if not isinstance(value, dict):
        raise ValueError(f"expected JSON object: {path}")
    return value


def require(condition: bool, message: str) -> None:
    if not condition:
        raise ValueError(message)


def arm_name(arm: str) -> str:
    require(
        arm in {"NATIVE", "OBSERVER_ONLY", "LEARN_ONLY", "SHADOW"},
        f"unexpected arm: {arm}",
    )
    return arm


def nearest_rank(values: list[int], percentile: int) -> int:
    require(bool(values), "latency vector is empty")
    ordered = sorted(values)
    rank = max(1, (percentile * len(ordered) + 99) // 100)
    return ordered[rank - 1]


def process_cpu_ns(report: dict[str, Any]) -> int:
    return int(report["resources"]["process_user_cpu_ns"]) + int(
        report["resources"]["process_system_cpu_ns"]
    )


def percent_change(baseline: int, treatment: int) -> float:
    return 0.0 if baseline == 0 else (treatment - baseline) * 100.0 / baseline


def compare(baseline: dict[str, Any], treatment: dict[str, Any]) -> dict[str, Any]:
    return {
        "p99_change_percent": percent_change(
            int(baseline["evaluation"]["p99_latency_ns"]),
            int(treatment["evaluation"]["p99_latency_ns"]),
        ),
        "completion_span_change_percent": percent_change(
            int(baseline["evaluation"]["completion_span_ns"]),
            int(treatment["evaluation"]["completion_span_ns"]),
        ),
        "process_cpu_change_percent": percent_change(
            process_cpu_ns(baseline), process_cpu_ns(treatment)
        ),
        "max_rss_change_percent": percent_change(
            int(baseline["resources"]["process_max_rss_kib"]),
            int(treatment["resources"]["process_max_rss_kib"]),
        ),
        "cgroup_peak_change_percent": percent_change(
            int(baseline["resources"]["cgroup_memory_peak_bytes"]),
            int(treatment["resources"]["cgroup_memory_peak_bytes"]),
        ),
        "policy_thread_cpu_delta_ns": int(treatment["policy"]["thread_cpu_ns"])
        - int(baseline["policy"]["thread_cpu_ns"]),
    }


def regresses(comparison: dict[str, Any]) -> bool:
    return (
        comparison["p99_change_percent"] > 1.0
        and comparison["completion_span_change_percent"] > 1.0
    )


def no_decision_or_action(policy: dict[str, Any]) -> bool:
    zero_fields = (
        "unknown_decisions",
        "resident_candidate_skips",
        "qualification_passes",
        "shadow_actions_suppressed",
        "readahead_attempts",
        "readahead_successes",
        "readahead_failures",
        "prefetch_bytes",
        "actions_with_next_demand",
        "actions_before_next_demand",
        "actions_after_next_demand",
    )
    return all(int(policy[field]) == 0 for field in zero_fields)


def no_grid_decision_or_action(policy: dict[str, Any]) -> bool:
    return (
        int(policy["metadata_rows"]) == 0
        and int(policy["metadata_edges"]) == 0
        and int(policy["metadata_rejections"]) == 0
        and no_decision_or_action(policy)
    )


def arm_semantics(report: dict[str, Any]) -> bool:
    arm = str(report["arm"])
    policy = report["policy"]
    if arm == "NATIVE":
        return (
            int(policy["observer_events_sent"]) == 0
            and int(policy["observer_events_processed"]) == 0
            and no_grid_decision_or_action(policy)
        )
    if arm == "OBSERVER_ONLY":
        return (
            int(policy["observer_events_sent"]) > 0
            and int(policy["observer_events_dropped"]) == 0
            and int(policy["observer_events_processed"])
            == int(policy["observer_events_sent"])
            and int(policy["contiguous_transitions"]) > 0
            and int(policy["gap_resets"]) == 0
            and int(policy["stale_resets"]) == 0
            and no_grid_decision_or_action(policy)
        )
    if arm == "LEARN_ONLY":
        return (
            int(policy["observer_events_sent"]) > 0
            and int(policy["observer_events_dropped"]) == 0
            and int(policy["observer_events_processed"])
            == int(policy["observer_events_sent"])
            and int(policy["contiguous_transitions"]) > 0
            and int(policy["gap_resets"]) == 0
            and int(policy["stale_resets"]) == 0
            and int(policy["metadata_rows"]) > 0
            and int(policy["metadata_edges"]) > 0
            and int(policy["metadata_rejections"]) == 0
            and no_decision_or_action(policy)
        )
    if arm == "SHADOW":
        return (
            int(policy["observer_events_sent"]) > 0
            and int(policy["readahead_attempts"]) == 0
            and int(policy["readahead_successes"]) == 0
            and int(policy["readahead_failures"]) == 0
            and int(policy["prefetch_bytes"]) == 0
            and int(policy["shadow_actions_suppressed"])
            == int(policy["qualification_passes"])
            and int(policy["metadata_rows"]) > 0
            and int(policy["metadata_edges"]) > 0
        )
    return False


def exactly_one(quartet: list[dict[str, Any]], arm: str) -> dict[str, Any]:
    matches = [report for report in quartet if report["arm"] == arm]
    require(len(matches) == 1, f"quartet must contain exactly one {arm}")
    return matches[0]


def reconcile(
    config_path: Path,
    manifest_path: Path,
    runs_root: Path,
    rust_report_path: Path,
) -> dict[str, Any]:
    config = load_json(config_path)
    manifest = load_json(manifest_path)
    rust_report = load_json(rust_report_path)
    config_digest = sha256(config_path)

    require(
        config["schema_version"] == "c0d-policy-stage-decomposition-development/0.1",
        "unexpected config schema",
    )
    require(config["run_class"] == "DEVELOPMENT_ONLY", "not a Development run")
    require(config["capability_certificate_allowed"] is False, "config grants authority")
    require(manifest["config_sha256"] == config_digest, "manifest config mismatch")

    reports: list[dict[str, Any]] = []
    report_identities: list[dict[str, Any]] = []
    for world in config["worlds"]:
        for order_index, arm in enumerate(world["arm_order"]):
            relative = Path(world["world_id"]) / f"{order_index:02d}-{arm_name(arm)}" / "arm-report.json"
            path = runs_root / relative
            report = load_json(path)
            require(report["schema_version"] == "c0d-arm-report/0.3", f"schema mismatch: {relative}")
            require(report["run_class"] == "DEVELOPMENT_ONLY", f"run class mismatch: {relative}")
            require(report["config_sha256"] == config_digest, f"config mismatch: {relative}")
            require(
                report["contract_source_sha256"] == config["contract_source_sha256"],
                f"contract mismatch: {relative}",
            )
            require(
                report["dataset_sha256"] == manifest["dataset_sha256"],
                f"dataset mismatch: {relative}",
            )
            require(report["world_id"] == world["world_id"], f"World mismatch: {relative}")
            require(report["world_kind"] == world["world_kind"], f"kind mismatch: {relative}")
            require(report["order_index"] == order_index, f"order mismatch: {relative}")
            require(report["arm"] == arm, f"arm mismatch: {relative}")
            require(report["capability_certificate_allowed"] is False, f"authority mismatch: {relative}")
            require(report["overall_valid"] is True, f"invalid arm: {relative}")
            require(report["gates_failed"] == 0, f"failed arm gate: {relative}")
            require(
                {gate["gate_id"] for gate in report["gates"]} == EXPECTED_GATE_IDS,
                f"unexpected gate set: {relative}",
            )
            require(all(gate["passed"] for gate in report["gates"]), f"failed gate: {relative}")
            latencies = [int(value) for value in report["evaluation"]["latencies_ns"]]
            require(
                nearest_rank(latencies, 50) == report["evaluation"]["p50_latency_ns"],
                f"P50 mismatch: {relative}",
            )
            require(
                nearest_rank(latencies, 99) == report["evaluation"]["p99_latency_ns"],
                f"P99 mismatch: {relative}",
            )
            require(arm_semantics(report), f"arm semantics mismatch: {relative}")
            reports.append(report)
            report_identities.append(
                {"path": relative.as_posix(), "sha256": sha256(path), "size": path.stat().st_size}
            )

    require(len(reports) == 16, "expected sixteen arm reports")
    require(len({report["source_ref"] for report in reports}) == 1, "source refs differ")
    source_ref = str(reports[0]["source_ref"])

    worlds: list[dict[str, Any]] = []
    for world in config["worlds"]:
        ordered = sorted(
            [report for report in reports if report["world_id"] == world["world_id"]],
            key=lambda report: int(report["order_index"]),
        )
        require([report["arm"] for report in ordered] == world["arm_order"], "frozen order mismatch")
        quartets: list[dict[str, Any]] = []
        for quartet_index in range(2):
            quartet = ordered[quartet_index * 4 : quartet_index * 4 + 4]
            native = exactly_one(quartet, "NATIVE")
            observer = exactly_one(quartet, "OBSERVER_ONLY")
            learn = exactly_one(quartet, "LEARN_ONLY")
            shadow = exactly_one(quartet, "SHADOW")
            quartets.append(
                {
                    "quartet_index": quartet_index,
                    "native_order_index": native["order_index"],
                    "observer_only_order_index": observer["order_index"],
                    "learn_only_order_index": learn["order_index"],
                    "shadow_order_index": shadow["order_index"],
                    "observer_vs_native": compare(native, observer),
                    "learn_vs_observer": compare(observer, learn),
                    "shadow_vs_learn": compare(learn, shadow),
                    "shadow_vs_native": compare(native, shadow),
                }
            )
        observer_overhead = all(
            regresses(quartet["observer_vs_native"]) for quartet in quartets
        )
        grid_overhead = all(
            regresses(quartet["learn_vs_observer"]) for quartet in quartets
        )
        decision_overhead = all(
            regresses(quartet["shadow_vs_learn"]) for quartet in quartets
        )
        total_regression = all(
            regresses(quartet["shadow_vs_native"]) for quartet in quartets
        )
        if grid_overhead and decision_overhead:
            classification = "GRID_AND_DECISION_OVERHEAD_CONSISTENT"
        elif grid_overhead:
            classification = "GRID_OVERHEAD_CONSISTENT"
        elif decision_overhead:
            classification = "DECISION_OVERHEAD_CONSISTENT"
        else:
            classification = "MIXED_OR_NULL"
        worlds.append(
            {
                "world_id": world["world_id"],
                "arm_order": world["arm_order"],
                "quartets": quartets,
                "observer_overhead_consistent": observer_overhead,
                "grid_overhead_consistent": grid_overhead,
                "decision_overhead_consistent": decision_overhead,
                "total_regression_reproduced": total_regression,
                "classification": classification,
            }
        )

    require(rust_report["overall_valid"] is True, "Rust reconciliation invalid")
    require(rust_report["gates_failed"] == 0, "Rust reconciliation gates failed")
    require(rust_report["source_ref"] == source_ref, "Rust source mismatch")
    require(rust_report["config_sha256"] == config_digest, "Rust config mismatch")
    require(rust_report["dataset_sha256"] == manifest["dataset_sha256"], "Rust dataset mismatch")
    require(rust_report["worlds"] == worlds, "Rust and independent World results differ")

    return {
        "schema_version": "c0d-policy-stage-independent-reconciliation/0.1",
        "status": "PASS",
        "run_class": "DEVELOPMENT_ONLY",
        "source_ref": source_ref,
        "config_sha256": config_digest,
        "dataset_sha256": manifest["dataset_sha256"],
        "rust_report_sha256": sha256(rust_report_path),
        "arm_reports": report_identities,
        "arms_reconciled": len(reports),
        "measurement_valid": True,
        "worlds": worlds,
        "capability_certificate_allowed": False,
        "boundary": "Independent policy-stage diagnostic only; no tuning, Confirmation, capability, A0, inline execution, readahead action, or universal-cause claim.",
    }


def main() -> int:
    if len(sys.argv) != 6:
        print(
            "usage: reconcile_c0d_policy_stage_decomposition.py "
            "<config> <manifest> <runs-root> <rust-report> <new-output>",
            file=sys.stderr,
        )
        return 2
    output = Path(sys.argv[5])
    if output.exists():
        print(f"refusing to overwrite {output}", file=sys.stderr)
        return 2
    try:
        result = reconcile(Path(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3]), Path(sys.argv[4]))
        output.parent.mkdir(parents=True, exist_ok=True)
        with output.open("x", encoding="utf-8", newline="\n") as destination:
            json.dump(result, destination, indent=2, sort_keys=True)
            destination.write("\n")
    except (OSError, KeyError, TypeError, ValueError, json.JSONDecodeError) as error:
        print(f"C0-D policy-stage independent reconciliation failed: {error}", file=sys.stderr)
        return 1
    print(f"C0-D policy-stage independent reconciliation PASS: {output}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

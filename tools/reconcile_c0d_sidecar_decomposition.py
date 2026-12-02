#!/usr/bin/env python3
"""Independent reconciliation for the C0-D Native/Shadow/Adaptive diagnostic."""

from __future__ import annotations

import hashlib
import json
import math
import sys
from pathlib import Path
from typing import Any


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
        raise ValueError(f"expected object: {path}")
    return value


def require(condition: bool, message: str) -> None:
    if not condition:
        raise ValueError(message)


def percentile(values: list[int], percentile_value: int) -> int:
    if not values:
        return 0
    ordered = sorted(values)
    rank = max(1, math.ceil(percentile_value * len(ordered) / 100))
    return ordered[rank - 1]


def percent_change(baseline: int, treatment: int) -> float:
    if baseline == 0:
        return 0.0
    return (treatment - baseline) * 100.0 / baseline


def comparison(baseline: dict[str, Any], treatment: dict[str, Any]) -> dict[str, float]:
    return {
        "p99_change_percent": percent_change(
            baseline["evaluation"]["p99_latency_ns"],
            treatment["evaluation"]["p99_latency_ns"],
        ),
        "completion_span_change_percent": percent_change(
            baseline["evaluation"]["completion_span_ns"],
            treatment["evaluation"]["completion_span_ns"],
        ),
    }


def regresses(delta: dict[str, float]) -> bool:
    return (
        delta["p99_change_percent"] > 1.0
        and delta["completion_span_change_percent"] > 1.0
    )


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
        config["schema_version"] == "c0d-sidecar-decomposition-development/0.1",
        "unexpected config schema",
    )
    require(config["capability_certificate_allowed"] is False, "authority changed")
    require(manifest["config_sha256"] == config_digest, "manifest/config mismatch")
    require(rust_report["config_sha256"] == config_digest, "report/config mismatch")
    require(
        rust_report["dataset_sha256"] == manifest["dataset_sha256"],
        "report/dataset mismatch",
    )

    reports: list[dict[str, Any]] = []
    report_identities: list[dict[str, Any]] = []
    for world in config["worlds"]:
        require(len(world["arm_order"]) == 6, "World must contain six arms")
        for order_index, arm in enumerate(world["arm_order"]):
            relative = Path(world["world_id"]) / f"{order_index:02}-{arm}" / "arm-report.json"
            path = runs_root / relative
            report = load_json(path)
            require(report["schema_version"] == "c0d-arm-report/0.2", "arm schema mismatch")
            require(report["world_id"] == world["world_id"], "World identity mismatch")
            require(report["arm"] == arm, "arm identity mismatch")
            require(report["order_index"] == order_index, "order identity mismatch")
            require(report["config_sha256"] == config_digest, "arm config mismatch")
            require(
                report["contract_source_sha256"] == config["contract_source_sha256"],
                "arm contract mismatch",
            )
            require(
                report["dataset_sha256"] == manifest["dataset_sha256"],
                "arm dataset mismatch",
            )
            require(report["capability_certificate_allowed"] is False, "arm grants authority")
            require(report["overall_valid"] is True, "arm is invalid")
            require(report["gates_failed"] == 0, "arm contains failed gates")
            require(all(gate["passed"] for gate in report["gates"]), "arm gate failed")
            require(
                percentile(report["evaluation"]["latencies_ns"], 99)
                == report["evaluation"]["p99_latency_ns"],
                "P99 mismatch",
            )
            require(
                percentile(report["evaluation"]["latencies_ns"], 50)
                == report["evaluation"]["p50_latency_ns"],
                "P50 mismatch",
            )
            policy = report["policy"]
            if arm == "NATIVE":
                require(policy["observer_events_sent"] == 0, "Native observed events")
                require(policy["prefetch_bytes"] == 0, "Native issued prefetch")
                require(policy["shadow_actions_suppressed"] == 0, "Native suppressed action")
            elif arm == "SHADOW":
                require(policy["readahead_attempts"] == 0, "Shadow attempted readahead")
                require(policy["readahead_successes"] == 0, "Shadow succeeded readahead")
                require(policy["readahead_failures"] == 0, "Shadow failed readahead")
                require(policy["prefetch_bytes"] == 0, "Shadow issued bytes")
                require(
                    policy["shadow_actions_suppressed"] == policy["qualification_passes"],
                    "Shadow did not suppress every qualified action",
                )
                require(policy["issue_lead_p50_ns"] == 0, "Shadow has issue timing")
            elif arm == "ADAPTIVE":
                require(policy["shadow_actions_suppressed"] == 0, "Adaptive suppressed action")
                require(
                    policy["readahead_attempts"]
                    == policy["readahead_successes"] + policy["readahead_failures"],
                    "Adaptive action accounting mismatch",
                )
                require(policy["proposal_lead_p50_ns"] == 0, "Adaptive has proposal timing")
            else:
                raise ValueError(f"unknown arm: {arm}")
            reports.append(report)
            report_identities.append(
                {"path": relative.as_posix(), "sha256": sha256(path), "size": path.stat().st_size}
            )

    worlds: list[dict[str, Any]] = []
    for world in config["worlds"]:
        world_reports = sorted(
            (report for report in reports if report["world_id"] == world["world_id"]),
            key=lambda report: report["order_index"],
        )
        trios: list[dict[str, Any]] = []
        for trio_index in range(2):
            trio_reports = world_reports[trio_index * 3 : trio_index * 3 + 3]
            by_arm = {report["arm"]: report for report in trio_reports}
            require(set(by_arm) == {"NATIVE", "SHADOW", "ADAPTIVE"}, "invalid trio")
            native = by_arm["NATIVE"]
            shadow = by_arm["SHADOW"]
            adaptive = by_arm["ADAPTIVE"]
            trios.append(
                {
                    "trio_index": trio_index,
                    "native_order_index": native["order_index"],
                    "shadow_order_index": shadow["order_index"],
                    "adaptive_order_index": adaptive["order_index"],
                    "shadow_vs_native": comparison(native, shadow),
                    "adaptive_vs_shadow": comparison(shadow, adaptive),
                    "adaptive_vs_native": comparison(native, adaptive),
                }
            )
        sidecar = all(regresses(trio["shadow_vs_native"]) for trio in trios)
        action = all(regresses(trio["adaptive_vs_shadow"]) for trio in trios)
        total = all(regresses(trio["adaptive_vs_native"]) for trio in trios)
        classification = (
            "COMBINED_OVERHEAD_CONSISTENT"
            if sidecar and action
            else "SIDECAR_OVERHEAD_CONSISTENT"
            if sidecar
            else "ACTION_OVERHEAD_CONSISTENT"
            if action
            else "MIXED_OR_NULL"
        )
        worlds.append(
            {
                "world_id": world["world_id"],
                "trios": trios,
                "sidecar_overhead_consistent": sidecar,
                "action_overhead_consistent": action,
                "total_regression_reproduced": total,
                "classification": classification,
            }
        )

    require(rust_report["overall_valid"] is True, "Rust reconciliation invalid")
    require(rust_report["gates_failed"] == 0, "Rust reconciliation gates failed")
    require(len(rust_report["worlds"]) == len(worlds), "Rust World count mismatch")
    for expected in worlds:
        actual = next(
            world for world in rust_report["worlds"] if world["world_id"] == expected["world_id"]
        )
        require(actual["classification"] == expected["classification"], "classification mismatch")
        require(
            actual["sidecar_overhead_consistent"] == expected["sidecar_overhead_consistent"],
            "sidecar marginal mismatch",
        )
        require(
            actual["action_overhead_consistent"] == expected["action_overhead_consistent"],
            "action marginal mismatch",
        )
        require(
            actual["total_regression_reproduced"] == expected["total_regression_reproduced"],
            "total effect mismatch",
        )
        for actual_trio, expected_trio in zip(actual["trios"], expected["trios"], strict=True):
            for marginal in ("shadow_vs_native", "adaptive_vs_shadow", "adaptive_vs_native"):
                for metric in ("p99_change_percent", "completion_span_change_percent"):
                    require(
                        abs(actual_trio[marginal][metric] - expected_trio[marginal][metric]) < 1e-9,
                        f"{marginal} {metric} mismatch",
                    )

    return {
        "schema_version": "c0d-sidecar-independent-reconciliation/0.1",
        "status": "PASS",
        "run_class": "DEVELOPMENT_ONLY",
        "source_ref": rust_report["source_ref"],
        "config_sha256": config_digest,
        "dataset_sha256": manifest["dataset_sha256"],
        "rust_report_sha256": sha256(rust_report_path),
        "arm_reports": report_identities,
        "arms_reconciled": len(reports),
        "measurement_valid": True,
        "worlds": worlds,
        "capability_certificate_allowed": False,
        "boundary": "Independent diagnostic reconciliation only; no tuning, Confirmation, capability, A0, or universal-cause claim.",
    }


def main() -> int:
    if len(sys.argv) != 6:
        print(
            "usage: reconcile_c0d_sidecar_decomposition.py "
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
        print(f"C0-D sidecar independent reconciliation failed: {error}", file=sys.stderr)
        return 1
    print(f"C0-D sidecar independent reconciliation PASS: {output}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

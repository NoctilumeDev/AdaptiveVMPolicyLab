#!/usr/bin/env python3
"""Independently reconcile retained C0-D Development arm reports."""

from __future__ import annotations

import hashlib
import json
import math
import sys
from pathlib import Path
from typing import Any


def load(path: Path) -> Any:
    return json.loads(path.read_text(encoding="utf-8"))


def sha256(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def percentile(values: list[int], percent: int) -> int:
    if not values:
        return 0
    ordered = sorted(values)
    rank = max(1, math.ceil(percent * len(ordered) / 100))
    return ordered[rank - 1]


def change_percent(native: int, adaptive: int) -> float:
    if native == 0:
        return 0.0
    return (adaptive - native) * 100.0 / native


def policy_resource_passed(report: dict[str, Any]) -> bool:
    return any(
        gate["gate_id"] == "C0D-POLICY-RESOURCE-BOUND" and gate["passed"]
        for gate in report["gates"]
    )


def measurement_valid(report: dict[str, Any]) -> bool:
    return all(
        gate["passed"]
        for gate in report["gates"]
        if gate["gate_id"] != "C0D-POLICY-RESOURCE-BOUND"
    )


def fail(message: str) -> None:
    raise ValueError(message)


def main() -> int:
    if len(sys.argv) != 6:
        print(
            "usage: reconcile_c0d_development.py <config> <manifest> "
            "<runs-root> <rust-report> <new-output>",
            file=sys.stderr,
        )
        return 2
    config_path, manifest_path, runs_root, rust_report_path, output_path = map(
        Path, sys.argv[1:]
    )
    if output_path.exists():
        fail(f"refusing to overwrite {output_path}")
    config = load(config_path)
    manifest = load(manifest_path)
    rust_report = load(rust_report_path)
    config_sha = sha256(config_path)
    reports: dict[tuple[str, int], dict[str, Any]] = {}
    report_files: list[dict[str, Any]] = []

    for world in config["worlds"]:
        world_id = world["world_id"]
        for order_index, arm in enumerate(world["arm_order"]):
            path = runs_root / world_id / f"{order_index:02}-{arm}" / "arm-report.json"
            report = load(path)
            if report["schema_version"] != "c0d-arm-report/0.1":
                fail(f"unexpected arm schema: {path}")
            if report["config_sha256"] != config_sha:
                fail(f"config identity mismatch: {path}")
            if report["contract_source_sha256"] != config["contract_source_sha256"]:
                fail(f"contract identity mismatch: {path}")
            if report["dataset_sha256"] != manifest["dataset_sha256"]:
                fail(f"dataset identity mismatch: {path}")
            if report["world_id"] != world_id or report["order_index"] != order_index:
                fail(f"World/order mismatch: {path}")
            if report["arm"] != arm or report["capability_certificate_allowed"]:
                fail(f"arm or authority mismatch: {path}")
            latencies = report["evaluation"]["latencies_ns"]
            if len(latencies) != config["schedule"]["evaluation_requests"]:
                fail(f"latency accounting mismatch: {path}")
            if percentile(latencies, 50) != report["evaluation"]["p50_latency_ns"]:
                fail(f"P50 mismatch: {path}")
            if percentile(latencies, 99) != report["evaluation"]["p99_latency_ns"]:
                fail(f"P99 mismatch: {path}")
            if report["evaluation"]["result_mismatches"] != 0:
                fail(f"query correctness mismatch: {path}")
            if (
                report["evaluation"]["results_sha256"]
                != report["evaluation"]["reference_results_sha256"]
            ):
                fail(f"result digest mismatch: {path}")
            reports[(world_id, order_index)] = report
            report_files.append(
                {
                    "path": str(path.relative_to(runs_root.parent)),
                    "sha256": sha256(path),
                    "size": path.stat().st_size,
                }
            )

    all_measurement_valid = all(measurement_valid(report) for report in reports.values())
    worlds = []
    for world in config["worlds"]:
        world_id = world["world_id"]
        pairs = []
        for pair_index in range(2):
            left = reports[(world_id, pair_index * 2)]
            right = reports[(world_id, pair_index * 2 + 1)]
            native, adaptive = (left, right) if left["arm"] == "NATIVE" else (right, left)
            if native["arm"] != "NATIVE" or adaptive["arm"] != "ADAPTIVE":
                fail(f"invalid pair composition: {world_id} pair {pair_index}")
            pair = {
                "pair_index": pair_index,
                "native_order_index": native["order_index"],
                "adaptive_order_index": adaptive["order_index"],
                "p99_change_percent": change_percent(
                    native["evaluation"]["p99_latency_ns"],
                    adaptive["evaluation"]["p99_latency_ns"],
                ),
                "completion_span_change_percent": change_percent(
                    native["evaluation"]["completion_span_ns"],
                    adaptive["evaluation"]["completion_span_ns"],
                ),
                "adaptive_resource_gate_passed": policy_resource_passed(adaptive),
            }
            pairs.append(pair)
        if not all_measurement_valid:
            classification = "INCONCLUSIVE_INVALID_RUN"
        elif all(
            pair["adaptive_resource_gate_passed"]
            and pair["p99_change_percent"] < -1.0
            and pair["completion_span_change_percent"] < -1.0
            for pair in pairs
        ):
            classification = "CONSISTENT_POSITIVE_SIGNAL"
        elif all(
            not pair["adaptive_resource_gate_passed"]
            or (
                pair["p99_change_percent"] > 1.0
                and pair["completion_span_change_percent"] > 1.0
            )
            for pair in pairs
        ):
            classification = "CONSISTENT_NEGATIVE_SIGNAL"
        else:
            classification = "MIXED_OR_NULL_SIGNAL"
        rust_world = next(item for item in rust_report["worlds"] if item["world_id"] == world_id)
        if classification != rust_world["classification"]:
            fail(f"classification mismatch for {world_id}")
        for independent, rust_pair in zip(pairs, rust_world["pairs"], strict=True):
            for field in ("p99_change_percent", "completion_span_change_percent"):
                if not math.isclose(independent[field], rust_pair[field], abs_tol=1e-12):
                    fail(f"{field} mismatch for {world_id}")
        worlds.append(
            {
                "world_id": world_id,
                "classification": classification,
                "pairs": pairs,
            }
        )

    output = {
        "schema_version": "c0d-independent-reconciliation/0.1",
        "status": "PASS",
        "run_class": "DEVELOPMENT_ONLY",
        "source_ref": rust_report["source_ref"],
        "config_sha256": config_sha,
        "dataset_sha256": manifest["dataset_sha256"],
        "rust_report_sha256": sha256(rust_report_path),
        "arm_reports": report_files,
        "arms_reconciled": len(reports),
        "measurement_valid": all_measurement_valid,
        "worlds": worlds,
        "capability_certificate_allowed": False,
        "boundary": "Independent byte and metric reconciliation only; no Confirmation or capability claim.",
    }
    output_path.parent.mkdir(parents=True, exist_ok=True)
    output_path.write_text(json.dumps(output, indent=2) + "\n", encoding="utf-8")
    print(f"C0-D independent reconciliation PASS: {output_path}")
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except Exception as error:
        print(f"C0-D independent reconciliation failed: {error}", file=sys.stderr)
        raise SystemExit(1) from error

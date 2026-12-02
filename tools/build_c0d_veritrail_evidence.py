#!/usr/bin/env python3
"""Build VeriTrail evidence from an already reconciled C0-D Development run.

This adapter does not decide whether the strategy is beneficial. It checks that
the retained Rust report, independent reconciliation, and all eight arm reports
agree on the frozen identities and qualification gates, then emits the narrow
test-summary evidence consumed by the pre-sealed VeriTrail plan.
"""

from __future__ import annotations

import json
import sys
from datetime import datetime, timezone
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


def load_json(path: Path) -> dict[str, Any]:
    with path.open("r", encoding="utf-8") as handle:
        value = json.load(handle)
    if not isinstance(value, dict):
        raise ValueError(f"expected a JSON object: {path}")
    return value


def gate_passed(report: dict[str, Any], gate_id: str) -> bool:
    matches = [gate for gate in report["gates"] if gate["gate_id"] == gate_id]
    return len(matches) == 1 and matches[0]["passed"] is True


def main() -> int:
    if len(sys.argv) != 6:
        print(
            "usage: build_c0d_veritrail_evidence.py "
            "<attempt-root> <rust-report> <independent-report> <sealed-plan> <output>",
            file=sys.stderr,
        )
        return 2

    attempt_root = Path(sys.argv[1])
    rust_report = load_json(Path(sys.argv[2]))
    independent = load_json(Path(sys.argv[3]))
    sealed_plan = load_json(Path(sys.argv[4]))
    output = Path(sys.argv[5])

    if sealed_plan.get("seal", {}).get("digest") is None:
        raise ValueError("the supplied VeriTrail plan is not sealed")
    if rust_report["source_ref"] != sealed_plan["subject"]["source_ref"]:
        raise ValueError("Rust report source_ref does not match the sealed plan")
    if independent["source_ref"] != rust_report["source_ref"]:
        raise ValueError("independent source_ref does not match the Rust report")
    if independent["config_sha256"] != rust_report["config_sha256"]:
        raise ValueError("independent config identity does not match the Rust report")
    if independent["dataset_sha256"] != rust_report["dataset_sha256"]:
        raise ValueError("independent dataset identity does not match the Rust report")

    arm_reports: list[dict[str, Any]] = []
    for entry in independent["arm_reports"]:
        relative = Path(str(entry["path"]).replace("\\", "/"))
        report = load_json(attempt_root / relative)
        report_gate_ids = {gate["gate_id"] for gate in report["gates"]}
        if report_gate_ids != EXPECTED_GATE_IDS:
            raise ValueError(f"unexpected gate set in {relative}")
        if report["source_ref"] != rust_report["source_ref"]:
            raise ValueError(f"source_ref mismatch in {relative}")
        if report["config_sha256"] != rust_report["config_sha256"]:
            raise ValueError(f"config identity mismatch in {relative}")
        if report["dataset_sha256"] != rust_report["dataset_sha256"]:
            raise ValueError(f"dataset identity mismatch in {relative}")
        arm_reports.append(report)

    all_arm_gates_pass = all(
        report["overall_valid"] is True
        and report["gates_failed"] == 0
        and all(gate["passed"] is True for gate in report["gates"])
        for report in arm_reports
    )
    independent_pass = (
        independent["status"] == "PASS"
        and independent["measurement_valid"] is True
        and independent["arms_reconciled"] == len(arm_reports)
    )
    rust_pass = (
        rust_report["overall_valid"] is True
        and rust_report["gates_failed"] == 0
        and rust_report["interpretation"] == "DEVELOPMENT_OBSERVATION_ONLY"
    )
    query_correctness = all(
        gate_passed(report, "C0D-RESULT-CORRECTNESS") for report in arm_reports
    )
    cache_boundary = all(
        gate_passed(report, "C0D-CACHE-BOUNDARY") for report in arm_reports
    )
    development_only = (
        rust_report["run_class"] == "DEVELOPMENT_ONLY"
        and independent["run_class"] == "DEVELOPMENT_ONLY"
        and all(report["run_class"] == "DEVELOPMENT_ONLY" for report in arm_reports)
    )
    no_capability = (
        rust_report["capability_certificate_allowed"] is False
        and independent["capability_certificate_allowed"] is False
        and all(
            report["capability_certificate_allowed"] is False
            for report in arm_reports
        )
    )

    failures = sum(
        (
            not rust_pass,
            not independent_pass,
            not all_arm_gates_pass,
            not query_correctness,
            not cache_boundary,
            not development_only,
            not no_capability,
            len(arm_reports) != 8,
            len(independent["worlds"]) != 2,
        )
    )
    classifications = {
        world["world_id"]: world["classification"] for world in independent["worlds"]
    }
    pair_deltas = {
        world["world_id"]: [
            {
                "p99_change_percent": pair["p99_change_percent"],
                "completion_span_change_percent": pair[
                    "completion_span_change_percent"
                ],
            }
            for pair in world["pairs"]
        ]
        for world in independent["worlds"]
    }

    adaptive_reports = [report for report in arm_reports if report["arm"] == "ADAPTIVE"]
    actions_with_next = sum(
        report["policy"]["actions_with_next_demand"] for report in adaptive_reports
    )
    actions_before_next = sum(
        report["policy"]["actions_before_next_demand"] for report in adaptive_reports
    )
    actions_after_next = sum(
        report["policy"]["actions_after_next_demand"] for report in adaptive_reports
    )

    suite_passed = failures == 0
    evidence = {
        "captured_at": datetime.now(timezone.utc).isoformat().replace("+00:00", "Z"),
        "evidence_type": "automated.test-summary",
        "facts": {
            "suite_passed": suite_passed,
            "failures": failures,
            "arms_reconciled": len(arm_reports),
            "worlds_reconciled": len(independent["worlds"]),
            "measurement_valid": rust_pass and independent_pass and all_arm_gates_pass,
            "independent_reconciliation_passed": independent_pass,
            "query_correctness": query_correctness,
            "cache_boundary": cache_boundary,
            "development_only": development_only,
            "capability_certificate_allowed": not no_capability,
        },
        "metadata": {
            "effect_interpretation": "DEVELOPMENT_CONSISTENT_NEGATIVE_SIGNAL_NO_CAPABILITY",
            "subject_source_ref": rust_report["source_ref"],
            "sealed_plan_sha256": sealed_plan["seal"]["digest"],
            "rust_report_sha256": independent["rust_report_sha256"],
            "classifications": classifications,
            "pair_deltas": pair_deltas,
            "policy_timing_diagnostic": {
                "actions_with_next_demand": actions_with_next,
                "actions_before_next_demand": actions_before_next,
                "actions_after_next_demand": actions_after_next,
            },
        },
        "observed_variables": {
            "config_sha256": rust_report["config_sha256"],
            "dataset_sha256": rust_report["dataset_sha256"],
            "run_class": rust_report["run_class"],
            "environment_class": arm_reports[0]["environment_class"],
            "io_control_mode": arm_reports[0]["io_control_mode"],
        },
        "schema_version": "0.1",
        "source": "AdaptiveVMPolicyLab C0-D formal Development replay",
    }

    output.parent.mkdir(parents=True, exist_ok=True)
    with output.open("x", encoding="utf-8", newline="\n") as handle:
        json.dump(evidence, handle, indent=2, sort_keys=True)
        handle.write("\n")
    print(f"C0-D VeriTrail evidence suite_passed={suite_passed}: {output}")
    return 0 if suite_passed else 1


if __name__ == "__main__":
    raise SystemExit(main())

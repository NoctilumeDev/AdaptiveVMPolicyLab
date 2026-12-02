#!/usr/bin/env python3
"""Build narrow VeriTrail evidence for a reconciled C0-D policy-stage diagnostic."""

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
    with path.open("r", encoding="utf-8") as source:
        value = json.load(source)
    if not isinstance(value, dict):
        raise ValueError(f"expected JSON object: {path}")
    return value


def gate_passed(report: dict[str, Any], gate_id: str) -> bool:
    matches = [gate for gate in report["gates"] if gate["gate_id"] == gate_id]
    return len(matches) == 1 and matches[0]["passed"] is True


def no_decision_or_action(policy: dict[str, Any]) -> bool:
    return all(
        int(policy[field]) == 0
        for field in (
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
    )


def no_grid_decision_or_action(policy: dict[str, Any]) -> bool:
    return (
        int(policy["metadata_rows"]) == 0
        and int(policy["metadata_edges"]) == 0
        and int(policy["metadata_rejections"]) == 0
        and no_decision_or_action(policy)
    )


def main() -> int:
    if len(sys.argv) != 6:
        print(
            "usage: build_c0d_policy_stage_veritrail_evidence.py "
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
        raise ValueError("the supplied plan is not sealed")
    if rust_report["source_ref"] != sealed_plan["subject"]["source_ref"]:
        raise ValueError("Rust source_ref does not match sealed subject")
    for identity in ("source_ref", "config_sha256", "dataset_sha256"):
        if independent[identity] != rust_report[identity]:
            raise ValueError(f"independent {identity} mismatch")

    arm_reports: list[dict[str, Any]] = []
    for entry in independent["arm_reports"]:
        relative = Path("runs") / Path(str(entry["path"]).replace("\\", "/"))
        report = load_json(attempt_root / relative)
        if {gate["gate_id"] for gate in report["gates"]} != EXPECTED_GATE_IDS:
            raise ValueError(f"unexpected gate set in {relative}")
        for identity in ("source_ref", "config_sha256", "dataset_sha256"):
            if report[identity] != rust_report[identity]:
                raise ValueError(f"{identity} mismatch in {relative}")
        arm_reports.append(report)

    native = [report for report in arm_reports if report["arm"] == "NATIVE"]
    observer = [report for report in arm_reports if report["arm"] == "OBSERVER_ONLY"]
    learn = [report for report in arm_reports if report["arm"] == "LEARN_ONLY"]
    shadow = [report for report in arm_reports if report["arm"] == "SHADOW"]

    rust_pass = rust_report["overall_valid"] is True and rust_report["gates_failed"] == 0
    independent_pass = (
        independent["status"] == "PASS" and independent["measurement_valid"] is True
    )
    all_arm_gates = all(
        report["overall_valid"] is True
        and report["gates_failed"] == 0
        and all(gate["passed"] for gate in report["gates"])
        for report in arm_reports
    )
    query_correctness = all(
        gate_passed(report, "C0D-RESULT-CORRECTNESS") for report in arm_reports
    )
    cache_boundary = all(gate_passed(report, "C0D-CACHE-BOUNDARY") for report in arm_reports)
    observer_only_semantics = len(observer) == 4 and all(
        report["policy"]["observer_events_sent"] > 0
        and report["policy"]["observer_events_dropped"] == 0
        and report["policy"]["observer_events_processed"]
        == report["policy"]["observer_events_sent"]
        and report["policy"]["contiguous_transitions"] > 0
        and report["policy"]["gap_resets"] == 0
        and report["policy"]["stale_resets"] == 0
        and no_grid_decision_or_action(report["policy"])
        for report in observer
    )
    learn_only_semantics = len(learn) == 4 and all(
        report["policy"]["observer_events_sent"] > 0
        and report["policy"]["observer_events_dropped"] == 0
        and report["policy"]["observer_events_processed"]
        == report["policy"]["observer_events_sent"]
        and report["policy"]["contiguous_transitions"] > 0
        and report["policy"]["gap_resets"] == 0
        and report["policy"]["stale_resets"] == 0
        and report["policy"]["metadata_rows"] > 0
        and report["policy"]["metadata_edges"] > 0
        and report["policy"]["metadata_rejections"] == 0
        and no_decision_or_action(report["policy"])
        for report in learn
    )
    no_actions_issued = all(
        report["policy"]["readahead_attempts"] == 0
        and report["policy"]["readahead_successes"] == 0
        and report["policy"]["readahead_failures"] == 0
        and report["policy"]["prefetch_bytes"] == 0
        for report in arm_reports
    )
    arm_semantics = (
        len(native) == 4
        and len(observer) == 4
        and len(learn) == 4
        and len(shadow) == 4
        and all(
            report["policy"]["observer_events_sent"] == 0
            and report["policy"]["observer_events_processed"] == 0
            and no_grid_decision_or_action(report["policy"])
            for report in native
        )
        and all(
            report["policy"]["shadow_actions_suppressed"]
            == report["policy"]["qualification_passes"]
            and report["policy"]["metadata_rows"] > 0
            and report["policy"]["metadata_edges"] > 0
            for report in shadow
        )
        and observer_only_semantics
        and learn_only_semantics
    )
    diagnostic_only = (
        rust_report["interpretation"] == "DEVELOPMENT_MECHANISM_DIAGNOSTIC_ONLY"
        and rust_report["run_class"] == "DEVELOPMENT_ONLY"
        and independent["run_class"] == "DEVELOPMENT_ONLY"
        and all(report["run_class"] == "DEVELOPMENT_ONLY" for report in arm_reports)
    )
    no_capability = (
        rust_report["capability_certificate_allowed"] is False
        and independent["capability_certificate_allowed"] is False
        and all(report["capability_certificate_allowed"] is False for report in arm_reports)
    )

    failures = sum(
        (
            not rust_pass,
            not independent_pass,
            not all_arm_gates,
            not query_correctness,
            not cache_boundary,
            not observer_only_semantics,
            not learn_only_semantics,
            not no_actions_issued,
            not arm_semantics,
            not diagnostic_only,
            not no_capability,
            len(arm_reports) != 16,
            len(independent["worlds"]) != 2,
        )
    )
    suite_passed = failures == 0
    classifications = {
        world["world_id"]: world["classification"] for world in independent["worlds"]
    }
    marginals = {world["world_id"]: world["quartets"] for world in independent["worlds"]}

    evidence = {
        "captured_at": datetime.now(timezone.utc).isoformat().replace("+00:00", "Z"),
        "evidence_type": "automated.test-summary",
        "facts": {
            "suite_passed": suite_passed,
            "failures": failures,
            "arms_reconciled": len(arm_reports),
            "worlds_reconciled": len(independent["worlds"]),
            "measurement_valid": rust_pass and independent_pass and all_arm_gates,
            "independent_reconciliation_passed": independent_pass,
            "query_correctness": query_correctness,
            "cache_boundary": cache_boundary,
            "observer_only_semantics": observer_only_semantics,
            "learn_only_semantics": learn_only_semantics,
            "no_actions_issued": no_actions_issued,
            "arm_semantics": arm_semantics,
            "diagnostic_only": diagnostic_only,
            "capability_certificate_allowed": not no_capability,
        },
        "metadata": {
            "effect_interpretation": "DEVELOPMENT_POLICY_STAGE_DECOMPOSITION_NO_CAPABILITY",
            "subject_source_ref": rust_report["source_ref"],
            "sealed_plan_sha256": sealed_plan["seal"]["digest"],
            "rust_report_sha256": independent["rust_report_sha256"],
            "classifications": classifications,
            "marginals": marginals,
        },
        "observed_variables": {
            "background_work_mode": "NATIVE_VS_OBSERVER_ONLY_VS_LEARN_ONLY_VS_SHADOW",
            "run_class": "DEVELOPMENT_ONLY",
            "environment_class": arm_reports[0]["environment_class"],
            "io_control_mode": arm_reports[0]["io_control_mode"],
            "config_sha256": rust_report["config_sha256"],
            "contract_source_sha256": arm_reports[0]["contract_source_sha256"],
            "dataset_sha256": rust_report["dataset_sha256"],
            "planned_interval_us": 1000,
            "arm_order": "STABLE:NOLSSLON;PHASE:SLONNOLS",
            "capability_certificate_allowed": False,
        },
        "schema_version": "0.1",
        "source": "AdaptiveVMPolicyLab C0-D policy-stage decomposition formal Development run",
    }

    output.parent.mkdir(parents=True, exist_ok=True)
    with output.open("x", encoding="utf-8", newline="\n") as destination:
        json.dump(evidence, destination, indent=2, sort_keys=True)
        destination.write("\n")
    print(f"C0-D policy-stage VeriTrail evidence suite_passed={suite_passed}: {output}")
    return 0 if suite_passed else 1


if __name__ == "__main__":
    raise SystemExit(main())

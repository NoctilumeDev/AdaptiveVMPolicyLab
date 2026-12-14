"""Checks common to the four independent Python comparisons of C0-D runs."""

import argparse
from hashlib import sha256
import json
from pathlib import Path
import sys


TOOLS = Path(__file__).resolve().parent
ARM_GATES = {
    "C0D-CONTRACT-IDENTITY",
    "C0D-LINUX-ENVIRONMENT",
    "C0D-CACHE-BOUNDARY",
    "C0D-REQUEST-ACCOUNTING",
    "C0D-RESULT-CORRECTNESS",
    "C0D-DRAIN-BOUND",
    "C0D-POLICY-RESOURCE-BOUND",
}


def check_gates(report, expected, path):
    gates = report["gates"]
    if (len(gates) != len(expected)
            or {g["gate_id"] for g in gates} != expected
            or any(g["passed"] is not True for g in gates)
            or report["gates_passed"] != len(expected)
            or report["gates_failed"] != 0
            or report["overall_valid"] is not True):
        raise ValueError(f"missing, duplicate, failed or inconsistent checks in {path}")


def sealed_source(config_digest, manifest, summary, prefix):
    """Use the plan as the reference even if every report agrees on the wrong commit."""
    matches = []
    for path in (TOOLS.parent / "veritrail").glob("c0d-*.sealed.json"):
        plan = json.loads(path.read_bytes())
        if plan["baseline"]["fingerprint"] == config_digest:
            matches.append(plan)
    if len(matches) != 1:
        raise ValueError("expected one sealed plan for this configuration")
    plan = matches[0]
    seal = plan.pop("seal")
    payload = json.dumps(plan, ensure_ascii=False, separators=(",", ":"), sort_keys=True)
    if seal != {"algorithm": "sha256", "digest": sha256(payload.encode()).hexdigest()}:
        raise ValueError("invalid C0-D plan seal")
    source = plan["subject"]["source_ref"]
    datasets = [v["value"] for v in plan["variables"] if v["name"] == "dataset_sha256"]
    if summary["source_ref"] != source:
        raise ValueError("Rust report source_ref differs from the sealed plan")
    for record in (manifest, summary):
        if record["config_sha256"] != config_digest or datasets != [record["dataset_sha256"]]:
            raise ValueError("configuration or dataset differs from the sealed plan")

    checks = {"ARM-COUNT", "IDENTITIES", "FROZEN-ORDER", "LATENCIES", "MEASUREMENT-VALIDITY"}
    if prefix != "C0D":
        checks.add("ARM-SEMANTICS")
    if prefix == "C0S":
        checks.add("TIMING-SEMANTICS")
    check_gates(summary, {f"{prefix}-RECONCILE-{g}" for g in checks}, "Rust report")
    return source


def check_timing(arm, policy, path):
    # Only counts and quantiles survived. A zero lead belongs to the early bucket.
    early = policy["actions_before_next_demand"]
    late = policy["actions_after_next_demand"]
    total = policy["actions_with_next_demand"]
    calls = policy["readahead_successes"]
    proposals = policy.get("shadow_actions_suppressed", 0)
    if (any(type(n) is not int or n < 0 for n in (early, late, total, calls, proposals))
            or early + late != total
            or total > (proposals if arm == "SHADOW" else calls)
            or policy["readahead_attempts"] != calls + policy["readahead_failures"]):
        raise ValueError(f"inconsistent action counts in {path}")
    if total:
        lead = "proposal_lead" if arm == "SHADOW" else "issue_lead"
        for percentile in (50, 99):
            value = policy[f"{lead}_p{percentile}_ns"]
            if (value < 0) != (100 * late >= percentile * total):
                raise ValueError(f"late count contradicts p{percentile} in {path}")


def read_arm(path, relative, config, source):
    raw = path.read_bytes()
    report = json.loads(raw)
    if report["source_ref"] != source:
        raise ValueError(f"source_ref differs from the sealed plan in {path}")
    check_gates(report, ARM_GATES, path)
    if (report["cache_resident_pages_before_warmup"] != 0
            or report["cache_resident_pages_before_evaluation"] != 0):
        raise ValueError(f"cache was not cold in {path}")
    schedule = config["schedule"]
    hops = config["dataset"]["query_hops"]
    for name in ("warmup", "evaluation"):
        phase = report[name]
        n = schedule[f"{name}_requests"]
        times = phase["latencies_ns"]
        start = phase["first_planned_arrival_ns"]
        last = start + (n - 1) * schedule["planned_interval_us"] * 1000
        if (phase["phase"] != name.upper()
                or phase["scheduled_requests"] != n or phase["completed_requests"] != n
                or phase["logical_demand_pages"] != n * hops
                or phase["result_mismatches"] != 0
                or phase["results_sha256"] != phase["reference_results_sha256"]
                or len(times) != n or any(type(t) is not int or t < 0 for t in times)
                or phase["max_latency_ns"] != max(times)
                or phase["last_planned_arrival_ns"] != last
                or phase["last_completion_ns"] != last + times[-1]
                or phase["completion_span_ns"] != last + times[-1] - start):
            raise ValueError(f"inconsistent {name} request records in {path}")
    if report["evaluation"]["latencies_ns"][-1] > schedule["max_drain_seconds"] * 10**9:
        raise ValueError(f"drain time exceeded in {path}")
    policy = report["policy"]
    check_timing(report["arm"], policy, path)
    if config["schema_version"].startswith("c0d-policy-stage-") and report["arm"] != "NATIVE":
        requests = schedule["warmup_requests"] + schedule["evaluation_requests"]
        if (policy["observer_events_sent"] != requests * (hops + 1)
                or policy["observer_events_processed"] != policy["observer_events_sent"]
                or policy["contiguous_transitions"] != requests * (hops - 1)
                or policy["observer_events_dropped"] or policy["gap_resets"]
                or policy["stale_resets"] or policy["thread_failed"]):
            raise ValueError(f"incomplete policy-stage observation stream in {path}")
    return report, {"path": relative.as_posix(), "sha256": sha256(raw).hexdigest(), "size": len(raw)}


def check_original(summary_path, result, *, verify_files=False):
    # The release includes the hash of each arm file in its original Python report.
    raw = summary_path.with_name("independent-reconciliation.json").read_bytes()
    digests = (TOOLS / "c0d-receipts.sha256").read_text(encoding="ascii").splitlines()
    if sha256(raw).hexdigest() not in {line.split()[0] for line in digests}:
        raise ValueError("original reconciliation differs from c0d-development-v1")
    original = json.loads(raw)
    for record in (original, result):
        for arm in record["arm_reports"]:
            arm["path"] = arm["path"].replace("\\", "/")
    if original["arm_reports"] != result["arm_reports"]:
        raise ValueError("arm paths, sizes or SHA-256 digests differ from the original run")
    if original != result:
        raise ValueError("Rust report or recalculated results differ from the original run")
    # A standalone bundle check may have received the old Python report. Check
    # the files it describes so a stale PASS cannot hide changed measurements.
    if verify_files:
        if sha256(summary_path.read_bytes()).hexdigest() != original["rust_report_sha256"]:
            raise ValueError("Rust report digest mismatch")
        for arm in original["arm_reports"]:
            path = summary_path.parent / "runs" / arm["path"].removeprefix("runs/")
            if sha256(path.read_bytes()).hexdigest() != arm["sha256"]:
                raise ValueError(f"original arm digest mismatch in {path}")


def check_result(summary, result, new_run):
    if new_run:
        result["boundary"] = "New measurements. No comparison with the original file digests."
    else:
        check_original(summary, result)
    return result


def run_checker(reconcile, title):
    parser = argparse.ArgumentParser(description=title, allow_abbrev=False)
    parser.add_argument("--new-run", action="store_true",
                        help="check new measurements without comparing bytes to the release")
    for name in ("config", "manifest", "runs", "summary", "output"):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    try:
        result = reconcile(
            args.config, args.manifest, args.runs, args.summary, new_run=args.new_run
        )
        args.output.parent.mkdir(parents=True, exist_ok=True)
        with args.output.open("x", encoding="utf-8", newline="\n") as dest:
            json.dump(result, dest, indent=2, sort_keys=True)
            dest.write("\n")
    except (OSError, KeyError, TypeError, ValueError, IndexError) as error:
        print(f"{title} failed: {error}", file=sys.stderr)
        return 1
    scope = "new measurements" if args.new_run else "published files"
    print(f"{title} PASS ({scope}): {args.output}")
    return 0

#!/usr/bin/env python3
"""Verify the published observer bundle and its recorded overhead classification.

Use reconcile_c0d_observer_decomposition.py for new measurements.
"""

from __future__ import annotations

import hashlib
import json
import sys
from pathlib import Path
from typing import Any

if sys.flags.isolated or getattr(sys.flags, "safe_path", False):
    sys.path.insert(0, str(Path(__file__).resolve().parent))
from c0d_checks import check_original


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


def variable_value(plan: dict[str, Any], name: str) -> Any:
    values = [variable["value"] for variable in plan["variables"] if variable["name"] == name]
    require(len(values) == 1, f"expected one plan variable named {name}")
    return values[0]


def reconcile(
    bundle_dir: Path,
    diagnostic_path: Path,
    independent_path: Path,
    config_path: Path,
    canonical_plan_path: Path,
    canonical_evidence_path: Path,
) -> dict[str, Any]:
    root = bundle_dir.resolve(strict=True)
    manifest = load_json(root / "bundle-manifest.json")
    checked_files: list[dict[str, Any]] = []
    for entry in manifest["files"]:
        relative = Path(entry["path"])
        require(not relative.is_absolute() and ".." not in relative.parts, "unsafe path")
        artifact = (root / relative).resolve(strict=True)
        require(root in artifact.parents, "manifest path escapes bundle")
        actual_size = artifact.stat().st_size
        actual_digest = sha256(artifact)
        require(actual_size == entry["size"], f"size mismatch for {relative}")
        require(actual_digest == entry["sha256"], f"digest mismatch for {relative}")
        checked_files.append(
            {"path": relative.as_posix(), "size": actual_size, "sha256": actual_digest}
        )

    report = load_json(root / "report.json")
    bundle_plan_path = root / "sealed-plan.json"
    bundle_plan = load_json(bundle_plan_path)
    evidence_manifest = load_json(root / "evidence-manifest.json")
    diagnostic = load_json(diagnostic_path.resolve(strict=True))
    independent = load_json(independent_path.resolve(strict=True))
    check_original(diagnostic_path, independent, verify_files=True)
    canonical_plan_path = canonical_plan_path.resolve(strict=True)
    canonical_plan = load_json(canonical_plan_path)
    canonical_evidence_path = canonical_evidence_path.resolve(strict=True)
    canonical_evidence = load_json(canonical_evidence_path)
    config_digest = sha256(config_path.resolve(strict=True))

    require(manifest["run_id"] == report["run_id"], "bundle run identity mismatch")
    require(report["execution_status"] == "COMPLETED", "execution not completed")
    require(report["verdict"] == "PASS", "VeriTrail verdict is not PASS")
    require(not report["missing_evidence"], "missing evidence present")
    require(not report["contamination"], "contamination present")
    require(len(report["assertions"]) == 13, "unexpected assertion count")
    require(
        all(assertion["status"] == "PASS" for assertion in report["assertions"]),
        "not every assertion passed",
    )

    require(sha256(bundle_plan_path) == sha256(canonical_plan_path), "plan bytes differ")
    require(bundle_plan == canonical_plan, "plan objects differ")
    require(bundle_plan["plan_id"] == report["plan"]["id"], "plan id mismatch")
    require(bundle_plan["version"] == report["plan"]["version"], "plan version mismatch")
    require(
        bundle_plan["seal"]["digest"] == report["plan"]["sha256"],
        "logical plan digest mismatch",
    )

    require(len(evidence_manifest["artifacts"]) == 1, "unexpected evidence count")
    evidence_entry = evidence_manifest["artifacts"][0]
    bundled_evidence_path = root / evidence_entry["path"]
    bundled_evidence = load_json(bundled_evidence_path)
    require(
        sha256(bundled_evidence_path) == evidence_entry["sha256"],
        "bundled evidence digest mismatch",
    )
    require(bundled_evidence == canonical_evidence, "canonical evidence object differs")
    require(
        evidence_entry["sha256"] == report["evidence"][0]["sha256"],
        "evidence manifest/report mismatch",
    )
    facts = canonical_evidence["facts"]
    require(facts["suite_passed"] is True, "suite not passed")
    require(facts["failures"] == 0, "evidence has failures")
    require(facts["observer_only_semantics"] is True, "observer semantics changed")
    require(facts["no_actions_issued"] is True, "action appeared in diagnostic")
    require(facts["diagnostic_only"] is True, "boundary changed")
    require(facts["capability_certificate_allowed"] is False, "evidence grants capability")
    require(
        canonical_evidence["metadata"]["effect_interpretation"]
        == "DEVELOPMENT_OBSERVER_DECOMPOSITION_NO_CAPABILITY",
        "unexpected effect interpretation",
    )

    require(diagnostic["overall_valid"] is True, "diagnostic report invalid")
    require(diagnostic["gates_failed"] == 0, "diagnostic gates failed")
    require(
        diagnostic["interpretation"] == "DEVELOPMENT_MECHANISM_DIAGNOSTIC_ONLY",
        "diagnostic interpretation changed",
    )
    require(diagnostic["capability_certificate_allowed"] is False, "diagnostic grants authority")
    require(independent["status"] == "PASS", "independent diagnostic check failed")
    require(independent["measurement_valid"] is True, "measurement invalid")
    require(independent["arms_reconciled"] == 12, "unexpected arm count")
    require(independent["capability_certificate_allowed"] is False, "independent grants authority")

    require(config_digest == diagnostic["config_sha256"], "config identity mismatch")
    require(config_digest == report["baseline"]["fingerprint"], "baseline mismatch")
    require(
        diagnostic["source_ref"] == bundle_plan["subject"]["source_ref"],
        "subject source mismatch",
    )
    require(
        diagnostic["dataset_sha256"] == variable_value(bundle_plan, "dataset_sha256"),
        "dataset identity mismatch",
    )

    diagnostic_worlds = {world["world_id"]: world for world in diagnostic["worlds"]}
    independent_worlds = {world["world_id"]: world for world in independent["worlds"]}
    evidence_classes = canonical_evidence["metadata"]["classifications"]
    require(set(diagnostic_worlds) == set(independent_worlds), "World identities differ")
    for world_id, world in diagnostic_worlds.items():
        independent_world = independent_worlds[world_id]
        require(world == independent_world, "Rust and independent World results differ")
        require(world["classification"] == evidence_classes[world_id], "evidence class mismatch")
        require(world["classification"] == "COMBINED_OVERHEAD_CONSISTENT", "unexpected class")
        require(world["observer_overhead_consistent"] is True, "observer marginal missing")
        require(world["policy_overhead_consistent"] is True, "policy marginal missing")
        require(world["total_regression_reproduced"] is True, "total regression not reproduced")

    return {
        "schema_version": "c0d-observer-bundle-independent-reconciliation/0.1",
        "status": "PASS",
        "bundle_run_id": report["run_id"],
        "verdict": report["verdict"],
        "plan_sha256": report["plan"]["sha256"],
        "evidence_sha256": evidence_entry["sha256"],
        "config_sha256": config_digest,
        "source_ref": diagnostic["source_ref"],
        "dataset_sha256": diagnostic["dataset_sha256"],
        "checked_bundle_files": checked_files,
        "assertions_passed": len(report["assertions"]),
        "diagnostic_gates_passed": diagnostic["gates_passed"],
        "arms_reconciled": independent["arms_reconciled"],
        "classifications": {
            world_id: world["classification"] for world_id, world in diagnostic_worlds.items()
        },
        "capability_certificate_allowed": False,
        "boundary": "Byte and identity reconciliation only; no tuning, Confirmation, capability, A0, inline execution, readahead action, or universal-cause claim.",
    }


def main() -> int:
    if len(sys.argv) != 8:
        print(
            "usage: reconcile_c0d_observer_bundle.py <bundle-dir> <diagnostic-report> "
            "<independent-report> <config> <sealed-plan> <evidence> <new-output>",
            file=sys.stderr,
        )
        return 2
    output = Path(sys.argv[7])
    if output.exists():
        print(f"refusing to overwrite {output}", file=sys.stderr)
        return 2
    try:
        result = reconcile(
            Path(sys.argv[1]),
            Path(sys.argv[2]),
            Path(sys.argv[3]),
            Path(sys.argv[4]),
            Path(sys.argv[5]),
            Path(sys.argv[6]),
        )
        output.parent.mkdir(parents=True, exist_ok=True)
        with output.open("x", encoding="utf-8", newline="\n") as destination:
            json.dump(result, destination, indent=2, sort_keys=True)
            destination.write("\n")
    except (OSError, KeyError, TypeError, ValueError, json.JSONDecodeError) as error:
        print(f"C0-D observer bundle reconciliation failed: {error}", file=sys.stderr)
        return 1
    print(f"C0-D observer bundle reconciliation PASS: {output}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

#!/usr/bin/env python3
"""Verify the published Native/Adaptive bundle, including its negative result.

Use reconcile_c0d_development.py to evaluate a new run in either direction.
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
        raise ValueError(f"{path} must contain a JSON object")
    return value


def require(condition: bool, message: str) -> None:
    if not condition:
        raise ValueError(message)


def variable_value(plan: dict[str, Any], name: str) -> Any:
    matches = [item["value"] for item in plan["variables"] if item["name"] == name]
    require(len(matches) == 1, f"expected exactly one plan variable named {name}")
    return matches[0]


def reconcile(
    bundle_dir: Path,
    development_path: Path,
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
    development = load_json(development_path.resolve(strict=True))
    independent = load_json(independent_path.resolve(strict=True))
    check_original(development_path, independent, verify_files=True)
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
    require(len(report["assertions"]) == 10, "unexpected assertion count")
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
    require(
        bundled_evidence == canonical_evidence,
        "canonical evidence object differs from bundled evidence",
    )
    require(
        evidence_entry["sha256"] == report["evidence"][0]["sha256"],
        "evidence manifest/report identity mismatch",
    )
    require(canonical_evidence["facts"]["suite_passed"] is True, "suite not passed")
    require(canonical_evidence["facts"]["failures"] == 0, "evidence has failures")
    require(
        canonical_evidence["facts"]["capability_certificate_allowed"] is False,
        "evidence improperly grants capability",
    )
    require(
        canonical_evidence["metadata"]["effect_interpretation"]
        == "DEVELOPMENT_CONSISTENT_NEGATIVE_SIGNAL_NO_CAPABILITY",
        "unexpected effect interpretation",
    )

    require(development["overall_valid"] is True, "Development report invalid")
    require(development["gates_failed"] == 0, "Development gates failed")
    require(
        development["interpretation"] == "DEVELOPMENT_OBSERVATION_ONLY",
        "Development interpretation changed",
    )
    require(
        development["capability_certificate_allowed"] is False,
        "Development report improperly grants capability",
    )
    require(independent["status"] == "PASS", "independent experiment check failed")
    require(independent["measurement_valid"] is True, "measurement invalid")
    require(independent["arms_reconciled"] == 8, "unexpected reconciled arm count")
    require(
        independent["capability_certificate_allowed"] is False,
        "independent check improperly grants capability",
    )

    require(config_digest == development["config_sha256"], "config identity mismatch")
    require(config_digest == report["baseline"]["fingerprint"], "baseline mismatch")
    require(
        development["source_ref"] == bundle_plan["subject"]["source_ref"],
        "subject source mismatch",
    )
    require(
        development["dataset_sha256"] == variable_value(bundle_plan, "dataset_sha256"),
        "dataset identity mismatch",
    )

    development_classes = {
        world["world_id"]: world["classification"] for world in development["worlds"]
    }
    independent_classes = {
        world["world_id"]: world["classification"] for world in independent["worlds"]
    }
    evidence_classes = canonical_evidence["metadata"]["classifications"]
    require(development_classes == independent_classes, "world classifications differ")
    require(development_classes == evidence_classes, "evidence classifications differ")
    require(
        set(development_classes.values()) == {"CONSISTENT_NEGATIVE_SIGNAL"},
        "unexpected Development classification",
    )

    return {
        "schema_version": "c0d-bundle-independent-reconciliation/0.1",
        "status": "PASS",
        "bundle_run_id": report["run_id"],
        "verdict": report["verdict"],
        "plan_sha256": report["plan"]["sha256"],
        "evidence_sha256": evidence_entry["sha256"],
        "config_sha256": config_digest,
        "source_ref": development["source_ref"],
        "dataset_sha256": development["dataset_sha256"],
        "checked_bundle_files": checked_files,
        "assertions_passed": len(report["assertions"]),
        "development_gates_passed": development["gates_passed"],
        "arms_reconciled": independent["arms_reconciled"],
        "classifications": development_classes,
        "capability_certificate_allowed": False,
        "boundary": "Byte and identity reconciliation only; no Confirmation or capability claim.",
    }


def main() -> int:
    if len(sys.argv) != 8:
        print(
            "usage: reconcile_c0d_bundle.py <bundle-dir> <development-report> "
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
        print(f"C0-D bundle reconciliation failed: {error}", file=sys.stderr)
        return 1
    print(f"C0-D bundle reconciliation PASS: {output}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

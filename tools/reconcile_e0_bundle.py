"""Independent E0 bundle reconciliation using only the Python standard library."""

from __future__ import annotations

import hashlib
import json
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
        raise ValueError(f"{path} must contain a JSON object")
    return value


def require(condition: bool, message: str) -> None:
    if not condition:
        raise ValueError(message)


def reconcile(bundle_dir: Path, e0_result_path: Path, config_path: Path) -> dict[str, Any]:
    root = bundle_dir.resolve(strict=True)
    manifest = load_json(root / "bundle-manifest.json")
    checked_files: list[dict[str, Any]] = []
    for entry in manifest["files"]:
        relative = Path(entry["path"])
        require(not relative.is_absolute() and ".." not in relative.parts, "unsafe manifest path")
        artifact = (root / relative).resolve(strict=True)
        require(artifact == root or root in artifact.parents, "manifest path escapes bundle")
        actual_size = artifact.stat().st_size
        actual_sha256 = sha256(artifact)
        require(actual_size == entry["size"], f"size mismatch for {relative}")
        require(actual_sha256 == entry["sha256"], f"digest mismatch for {relative}")
        checked_files.append(
            {"path": relative.as_posix(), "size": actual_size, "sha256": actual_sha256}
        )

    report = load_json(root / "report.json")
    sealed_plan = load_json(root / "sealed-plan.json")
    evidence_manifest = load_json(root / "evidence-manifest.json")
    e0_result = load_json(e0_result_path.resolve(strict=True))

    require(manifest["run_id"] == report["run_id"], "run identity mismatch")
    require(report["execution_status"] == "COMPLETED", "execution was not completed")
    require(report["verdict"] == "PASS", "VeriTrail verdict was not PASS")
    require(not report["missing_evidence"], "report contains missing evidence")
    require(not report["contamination"], "report contains contamination")
    require(len(report["assertions"]) > 0, "report has no assertions")
    require(
        all(assertion["status"] == "PASS" for assertion in report["assertions"]),
        "not every assertion passed",
    )
    require(sealed_plan["plan_id"] == report["plan"]["id"], "plan id mismatch")
    require(sealed_plan["version"] == report["plan"]["version"], "plan version mismatch")
    require(
        sealed_plan["seal"]["digest"] == report["plan"]["sha256"],
        "logical plan digest mismatch",
    )
    require(len(evidence_manifest["artifacts"]) == 1, "unexpected evidence count")
    evidence_entry = evidence_manifest["artifacts"][0]
    require(
        evidence_entry["sha256"] == report["evidence"][0]["sha256"],
        "evidence identity mismatch",
    )

    config_sha256 = sha256(config_path.resolve(strict=True))
    require(e0_result["overall_pass"] is True, "Rust E0 result was not PASS")
    require(len(e0_result["gates"]) > 0, "Rust E0 result has no gates")
    require(
        e0_result["gates_passed"] == len(e0_result["gates"]),
        "Rust E0 gate count mismatch",
    )
    require(e0_result["gates_failed"] == 0, "Rust E0 contains failed gates")
    require(e0_result["config_sha256"] == config_sha256, "E0/config identity mismatch")
    require(
        report["baseline"]["fingerprint"] == config_sha256,
        "VeriTrail baseline/config identity mismatch",
    )

    return {
        "schema_version": "e0-independent-reconciliation/0.1",
        "status": "PASS",
        "bundle_run_id": report["run_id"],
        "verdict": report["verdict"],
        "plan_sha256": report["plan"]["sha256"],
        "evidence_sha256": evidence_entry["sha256"],
        "config_sha256": config_sha256,
        "checked_bundle_files": checked_files,
        "assertions_passed": len(report["assertions"]),
        "rust_e0_gates_passed": e0_result["gates_passed"],
        "boundary": "Reconciles retained bytes and identities; does not extend strategy-effect claims.",
    }


def main() -> int:
    if len(sys.argv) != 5:
        print(
            "usage: reconcile_e0_bundle.py <bundle-dir> <e0-result.json> <config.json> <new-output.json>",
            file=sys.stderr,
        )
        return 2
    output = Path(sys.argv[4])
    if output.exists():
        print(f"refusing to overwrite {output}", file=sys.stderr)
        return 2
    try:
        result = reconcile(Path(sys.argv[1]), Path(sys.argv[2]), Path(sys.argv[3]))
        output.parent.mkdir(parents=True, exist_ok=True)
        with output.open("x", encoding="utf-8", newline="\n") as destination:
            json.dump(result, destination, indent=2, sort_keys=True)
            destination.write("\n")
    except (OSError, KeyError, TypeError, ValueError, json.JSONDecodeError) as error:
        print(f"independent reconciliation failed: {error}", file=sys.stderr)
        return 1
    print(f"independent reconciliation PASS: {output}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())


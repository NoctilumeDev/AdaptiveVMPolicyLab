"""Exercise both C0-D checkers on copies. Run cargo build --locked --bins first."""

from itertools import count
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory
import unittest


ROOT = Path(__file__).resolve().parents[1]
BIN = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")) / "debug"
CASES = {
    "native-adaptive": "c0d_reconcile",
    "sidecar-decomposition": "c0d_shadow_reconcile",
    "observer-decomposition": "c0d_observer_reconcile",
    "policy-stage-decomposition": "c0d_policy_stage_reconcile",
}
WRONG_REF = "0" * 40


def load(path):
    return json.loads(path.read_bytes())


class ReportChecks(unittest.TestCase):
    def copy_run(self, name):
        scratch = TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.run_dir = Path(scratch.name)
        self.outputs = count()
        first = name == "native-adaptive"
        attempt = "attempt-004" if first else "attempt-001"
        saved = ROOT / "artifacts" / "development" / f"c0d-{name}" / attempt
        self.saved = saved
        stem = "development" if first else name
        self.rust = BIN / (CASES[name] + (".exe" if os.name == "nt" else ""))
        self.python = ROOT / "tools" / f"reconcile_c0d_{stem.replace('-', '_')}.py"
        self.summary = self.run_dir / f"{stem}-report.json"
        self.receipt = self.run_dir / "independent-reconciliation.json"
        for path in (self.summary, self.receipt):
            shutil.copyfile(saved / path.name, path)
        self.runs = shutil.copytree(saved / "runs", self.run_dir / "runs")
        self.inputs = [
            ROOT / "config" / f"c0d-{name}-development.json",
            saved / "dataset" / "dataset-manifest.json",
            self.runs,
        ]
        self.source = load(self.summary)["source_ref"]

    def check(self, *, valid=False, fresh=False, engines=("rust", "python"), reason=None):
        for engine in engines:
            with self.subTest(engine=engine, fresh=fresh):
                output = self.run_dir / f"{engine}-{next(self.outputs)}.json"
                flags = ["--new-run"] if fresh else []
                if engine == "rust":
                    cmd = [self.rust, *flags, *self.inputs, self.source, output]
                else:
                    cmd = [
                        sys.executable, "-I", "-B", self.python, *flags,
                        *self.inputs, self.summary, output,
                    ]
                result = subprocess.run(
                    cmd, capture_output=True, encoding="utf-8", errors="replace", timeout=30
                )
                self.assertEqual(result.returncode, 0 if valid else 1, result.stderr)
                self.assertNotIn("Traceback", result.stderr)
                if reason:
                    self.assertIn(reason, result.stderr)
                if output.exists():
                    record = load(output)
                    passed = record.get("overall_valid", record.get("status") == "PASS")
                    self.assertEqual(passed, valid)
                    if valid and engine == "rust":
                        self.assertEqual(record, load(self.summary))
                else:
                    self.assertFalse(valid, result.stderr)

    def test_original_and_corrupt_arm_reports(self):
        for name in CASES:
            with self.subTest(experiment=name):
                self.copy_run(name)
                self.check(valid=True)
                self.check(valid=True, fresh=True)
                native = next(self.runs.glob("*STABLE*/00-NATIVE/arm-report.json"))
                original = native.read_bytes()
                for fault in ("wrong source", "empty", "duplicate", "unknown",
                              "failed", "wrong count", "wrong p99"):
                    with self.subTest(fault=fault):
                        arm = json.loads(original)
                        if fault == "wrong source":
                            arm["source_ref"] = WRONG_REF
                        elif fault == "empty":
                            arm.update(gates=[], gates_passed=0)
                        elif fault == "duplicate":
                            arm["gates"].append(arm["gates"][0])
                            arm["gates_passed"] += 1
                        elif fault == "unknown":
                            arm["gates"][0]["gate_id"] = "OTHER"
                        elif fault == "failed":
                            arm["gates"][-1]["passed"] = False
                        elif fault == "wrong count":
                            arm["gates_passed"] -= 1
                        else:
                            arm["evaluation"]["p99_latency_ns"] += 1
                        native.write_text(json.dumps(arm), encoding="utf-8")
                        # No saved hashes in this mode. The checks must find the fault.
                        self.check(fresh=True)
                native.write_bytes(original)

    def test_consistent_but_unsealed_source(self):
        self.copy_run("native-adaptive")
        for path in [self.summary, *self.runs.glob("*/*/arm-report.json")]:
            path.write_bytes(path.read_bytes().replace(self.source.encode(), WRONG_REF.encode()))
        self.source = WRONG_REF
        self.check(fresh=True, reason="sealed plan")

    def test_summary_checks_cannot_be_omitted(self):
        self.copy_run("observer-decomposition")
        summary = load(self.summary)
        summary.update(gates=[], gates_passed=0)
        self.summary.write_text(json.dumps(summary), encoding="utf-8")
        self.check(fresh=True, engines=("python",), reason="Rust report")

    def test_timing_totals_and_original_bytes(self):
        self.copy_run("native-adaptive")
        path = next(self.runs.glob("*STABLE*/01-ADAPTIVE/arm-report.json"))
        arm = load(path)
        policy = arm["policy"]
        before, after = "actions_before_next_demand", "actions_after_next_demand"
        policy[before], policy[after] = policy[after], policy[before]
        path.write_text(json.dumps(arm), encoding="utf-8")
        self.check(reason="late count")
        policy[before], policy[after] = policy[after], policy[before]
        policy[before] += 1
        path.write_text(json.dumps(arm), encoding="utf-8")
        self.check(fresh=True, reason="action counts")
        # Moving just one event preserves the total and both quantile signs.
        policy[after] -= 1
        path.write_text(json.dumps(arm), encoding="utf-8")
        self.check(reason="digest")
        self.check(valid=True, fresh=True)

    def test_missing_original_digests(self):
        self.copy_run("sidecar-decomposition")
        self.receipt.unlink()
        self.check(reason="independent-reconciliation.json")
        self.check(valid=True, fresh=True)

    def test_replacing_the_saved_receipt_is_detected(self):
        self.copy_run("native-adaptive")
        saved = load(self.receipt)
        saved["arm_reports"][0]["sha256"] = "0" * 64
        self.receipt.write_text(json.dumps(saved), encoding="utf-8")
        self.check(reason="c0d-development-v1")

    def test_bundle_cannot_use_a_stale_pass(self):
        self.copy_run("native-adaptive")
        cmd = [
            sys.executable, "-I", "-B", ROOT / "tools/reconcile_c0d_bundle.py",
            self.saved / "veritrail-run-002", self.summary, self.receipt, self.inputs[0],
            ROOT / "veritrail/c0d-native-adaptive-development-plan-v2.sealed.json",
            self.saved / "veritrail-evidence-v2.json",
        ]
        subprocess.run([*cmd, self.run_dir / "original.json"], check=True, capture_output=True)
        arm = next(self.runs.glob("*STABLE*/01-ADAPTIVE/arm-report.json"))
        arm.write_bytes(arm.read_bytes() + b"\n")
        output = self.run_dir / "changed.json"
        result = subprocess.run([*cmd, output], capture_output=True)
        self.assertEqual(result.returncode, 1)
        self.assertIn(b"digest mismatch", result.stderr)
        self.assertFalse(output.exists())

    def test_bad_request_and_cache_records(self):
        self.copy_run("native-adaptive")
        path = next(self.runs.glob("*STABLE*/00-NATIVE/arm-report.json"))
        original = path.read_bytes()
        for fault in ("cache", "completion", "negative latency"):
            with self.subTest(fault=fault):
                arm = json.loads(original)
                if fault == "cache":
                    arm["cache_resident_pages_before_evaluation"] = 1
                elif fault == "completion":
                    arm["evaluation"]["last_completion_ns"] = 0
                else:
                    arm["evaluation"]["latencies_ns"][0] = -1
                path.write_text(json.dumps(arm), encoding="utf-8")
                self.check(fresh=True)

    def test_lost_shadow_event(self):
        self.copy_run("policy-stage-decomposition")
        path = next(self.runs.glob("*STABLE*/03-SHADOW/arm-report.json"))
        arm = load(path)
        arm["policy"].update(observer_events_dropped=1, gap_resets=1)
        path.write_text(json.dumps(arm), encoding="utf-8")
        self.check(fresh=True, reason="observation stream")


if __name__ == "__main__":
    unittest.main()

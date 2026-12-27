#!/usr/bin/env python3
"""Unit, property, and end-to-end tests for FW-75.10 (`check_composite_parity.py`).

Run with: python3 -IB -Werror docs/delivery/FW-75/test_composite_parity.py -v
"""
from __future__ import annotations

import json
import os
from pathlib import Path
import subprocess
import sys
import unittest

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path[:0] = [str(HERE)]
import check_composite_parity as cp  # noqa: E402


class TestFW7510CompositeParity(unittest.TestCase):
    def test_xtask_override_is_shared_and_anchored_before_changing_directories(self) -> None:
        fallback = ROOT / "target/local/debug/xtask"
        for value in (None, "", "worker artifacts/xtask", str(ROOT / "target/debug/xtask")):
            with self.subTest(value=value):
                env = os.environ.copy()
                env.pop("FCHEM_XTASK_BIN", None)
                if value is not None:
                    env["FCHEM_XTASK_BIN"] = value
                paths = subprocess.check_output(
                    [
                        sys.executable, "-IB", "-c",
                        "import sys; sys.path.insert(0, sys.argv[1]); "
                        "import check_composite_parity as cp; "
                        "print(cp.DEFAULT_XTASK); print(cp.bc.DEFAULT_XTASK_BIN)",
                        str(HERE),
                    ],
                    cwd=ROOT, env=env, text=True, timeout=30,
                )
                expected = str(ROOT / value if value else fallback)
                self.assertEqual(paths.splitlines(), [expected, expected])

    def test_independent_4096_table_exact_counts(self) -> None:
        res = cp.check_independent_4096_table()
        self.assertTrue(res["ok"])
        self.assertEqual(res["total_states"], 4096)
        self.assertEqual(
            res["counts"],
            {"CriterionMet": 1, "Pending": 63, "CriterionNotMet": 4032},
        )

    def test_python_exit_record_matches_all_4096_states_absent_masks_and_perms(self) -> None:
        er = cp.load_exit_record()
        res = cp.check_python_4096_parity(er)
        self.assertTrue(res["ok"], res)
        self.assertEqual(res["mismatch_count"], 0)
        self.assertEqual(res["absent_mismatches"], 0)
        self.assertEqual(res["perm_mismatches"], 0)
        self.assertEqual(
            res["counts"],
            {"CriterionMet": 1, "Pending": 63, "CriterionNotMet": 4032},
        )

    def test_synthetic_rust_and_python_parity_all_challenges(self) -> None:
        if not cp.DEFAULT_XTASK.is_file():
            self.skipTest(f"xtask unavailable at {cp.DEFAULT_XTASK}")
        er = cp.load_exit_record()
        cases = cp.run_synthetic_cli_challenges(er, cp.DEFAULT_XTASK)
        self.assertEqual(len(cases), 16)
        for c in cases:
            self.assertTrue(c["ok"], f"case failed: {c}")

    def test_cli_end_to_end_and_section_56_log(self) -> None:
        if not cp.DEFAULT_XTASK.is_file():
            self.skipTest(f"xtask unavailable at {cp.DEFAULT_XTASK}")
        with cp.bc.staged_fixture("fchem-fw75-10-log-") as td:
            log_path = Path(td) / "fw75_10_log.jsonl"
            p = subprocess.run(
                [
                    sys.executable,
                    "-IB",
                    str(HERE / "check_composite_parity.py"),
                    "--rev",
                    "HEAD",
                    "--log",
                    str(log_path),
                    "--json",
                ],
                capture_output=True,
                text=True,
                # One invocation exercises 27 cases including full Rust
                # and Python reviews on separate read-only exports. Leave
                # room for those subprocesses within the one-hour run cap.
                timeout=2160,
            )
            self.assertEqual(p.returncode, 0, p.stdout + p.stderr)
            payload = cp.bc.loads_strict(p.stdout, "parity_stdout")
            self.assertTrue(payload["ok"])
            self.assertEqual(payload["passed"], payload["total"])
            self.assertEqual(payload["total"], 27)
            # Confirm reusable-digest mode actually ran Rust check-gates (no skipped-debug-reuse)
            # and all 7 FW-75.11 handoff composite cases passed!
            handoff_cases = [c for c in payload["cases"] if c["case"].startswith("handoff/")]
            self.assertEqual(len(handoff_cases), 7)
            for hc in handoff_cases:
                self.assertTrue(hc["ok"], f"handoff case failed: {hc}")
            cand_reuse = next(c for c in payload["cases"] if c["case"].endswith("/reusable-digest"))
            self.assertNotEqual(cand_reuse["actual_rust"], "skipped-debug-reuse")
            # Check §56.0 log passes xtask check-log.
            chk = subprocess.run(
                [str(cp.DEFAULT_XTASK), "check-log", str(log_path)],
                capture_output=True,
                text=True,
                timeout=60,
            )
            self.assertEqual(chk.returncode, 0, chk.stdout + chk.stderr)
            self.assertIn("PASS check-log", chk.stdout)


if __name__ == "__main__":
    unittest.main(verbosity=2)

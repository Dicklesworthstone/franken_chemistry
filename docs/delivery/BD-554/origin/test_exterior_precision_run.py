"""Exercise the real solver inputs and the pre-solver refusals without running PySCF."""

import os
import subprocess
import sys
import unittest
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import exterior_precision_check as audit
import exterior_precision_run as run
import test_exterior_precision_check as independent
import triple
from study import DomainError, read_json


class PrecisionRun(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.plan = run.prepare()

    def test_actual_solver_order(self):
        count = 0
        for job in self.plan["jobs"]:
            mode, i, r = job
            tight = mode in ("tight", "dz_tight")
            basis = "dz" if mode.startswith("dz") else "tz"
            self.assertEqual(triple.MODES[mode], (basis, "tight" if tight else "main"))
            for fragment, pair in zip(triple.fragments(self.plan, job), audit.FRAGMENTS, strict=True):
                expected = independent.coordinates(self.plan, i, r, tight, pair)
                self.assertEqual([s for s, _ in fragment], [row[0] for row in expected])
                np.testing.assert_allclose(
                    [point for _, point in fragment], [row[1:] for row in expected], atol=5e-12, rtol=0
                )
                count += 1
        self.assertEqual(count, 180)

    def test_prior_charges_and_excess_startup(self):
        self.assertEqual(run.charge(self.plan, 11, 0), 11)
        self.assertEqual(run.charge(self.plan, 11, 20), 11)
        self.assertEqual(run.charge(self.plan, 11, 20.1), 12)
        self.assertEqual(run.charge(self.plan, 11, 21), 12)
        for spent, startup in [(-1, 0), (True, 0), (0, -1), (0, float("nan")), (1300, 0), (1299, 20.1)]:
            self.assertRaises(DomainError, run.charge, self.plan, spent, startup)

    def test_dry_run_and_refusals(self):
        base = [sys.executable, "-IB", "-Werror", str(HERE / "exterior_precision_run.py")]

        def invoke(*args):
            return subprocess.run([*base, *args], capture_output=True, timeout=40, check=False)

        dry = invoke()
        self.assertEqual(dry.returncode, 0, dry.stderr)
        info = read_json(dry.stdout)
        self.assertTrue(info["dry_run"])
        self.assertEqual(info["schedule_sha256"], run.SCHEDULE)
        self.assertEqual((info["jobs"], info["fragments"], info["max_solver_s"]), (60, 180, 1480))
        for args, text in (
            (["--directory", str(HERE)], "arguments"),
            (["--resume"], "arguments"),
            (["--directory=first", "--directory=second"], "repeated"),
            (["--schedule-sha256", run.SCHEDULE, "--schedule-sha256=other"], "repeated"),
            (
                [
                    "--directory",
                    str(HERE),
                    "--schedule-sha256",
                    run.SCHEDULE,
                    "--spent-s=1300",
                    "--spent-s",
                    "0",
                ],
                "repeated",
            ),
            (["--schedule-sha256", "0" * 64, "--spent-s", "0", "--directory", str(HERE)], "digest"),
            (["--schedule-sha256", run.SCHEDULE, "--spent-s", "1300", "--directory", str(HERE)], "budget"),
            (["--schedule-sha256", run.SCHEDULE, "--spent-s", "0", "--directory", str(HERE)], "fresh"),
        ):
            with self.subTest(args=args):
                result = invoke(*args)
                self.assertEqual((result.returncode, result.stdout), (2, b""))
                error = read_json(result.stderr)
                self.assertEqual(error["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
                self.assertIn(text, error["cause"])
                self.assertFalse(error["admitted"])

    def test_changed_order_cannot_enter_calculation(self):
        changed = {**self.plan, "jobs": self.plan["jobs"][::-1]}
        self.assertRaisesRegex(
            DomainError, "schedule digest", run.calculate, changed, HERE, 0, run.SCHEDULE
        )

    def test_wrong_thread_budget_stops_before_directory_creation(self):
        target = HERE / "precision-output-must-never-be-created"
        self.assertFalse(os.path.lexists(target))
        result = subprocess.run(
            [
                sys.executable,
                "-IB",
                "-Werror",
                str(HERE / "exterior_precision_run.py"),
                "--schedule-sha256",
                run.SCHEDULE,
                "--spent-s",
                "0",
                "--directory",
                str(target),
            ],
            capture_output=True,
            env={**os.environ, "OMP_THREAD_LIMIT": "2", "VECLIB_MAXIMUM_THREADS": "1"},
            timeout=40,
            check=False,
        )
        self.assertEqual(result.returncode, 2)
        self.assertIn("thread limits", read_json(result.stderr)["cause"])
        self.assertFalse(os.path.lexists(target))


if __name__ == "__main__":
    unittest.main()

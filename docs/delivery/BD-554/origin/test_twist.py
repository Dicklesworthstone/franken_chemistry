"""Check the reduced angular rule without fitting to the six other twists."""

import math
import sys
import unittest
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import triple
import triple_check
import twist
from study import DomainError


class Angular(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.cfg = triple.protocol()
        cls.grid = cls.cfg["orientations"]
        cls.data = triple_check.archived()
        cls.rows = [x for x in cls.data["comparison"]["rows"] if x["r_A"] == 3.32]
        cls.report = twist.evaluate()

    def test_only_right_angles_affect_offsets(self):
        original = self.report["rows"]
        changed = [
            {**row, "actual_K": row["actual_K"] + (0 if row["pose"] in (2, 5, 8) else row["pose"])}
            for row in reversed(self.rows)
        ]
        altered = twist.analyze(changed, self.grid)
        self.assertEqual([x["pose"] for x in original if x["anchor"]], [2, 5, 8])
        for a, b in zip(original, altered["rows"], strict=True):
            self.assertEqual(
                (a["pose"], a["pooled_K"], a["polar_K"]), (b["pose"], b["pooled_K"], b["polar_K"])
            )
        self.assertGreater(altered["methods"]["polar_K"]["six_MAE_K"], 1)

    def test_variance_and_omitted_twists(self):
        w = np.array(self.grid)[:, 3]
        shifts = np.array([x["actual_K"] - x["forecast_K"] for x in self.rows])
        within = shifts.reshape(3, 3).var(axis=1)
        total = w @ (shifts - w @ shifts) ** 2
        self.assertAlmostEqual(self.report["within_K2"], w.reshape(3, 3).sum(axis=1) @ within, places=14)
        self.assertAlmostEqual(total, self.report["between_K2"] + self.report["within_K2"], places=14)
        for method, expected in (
            ("forecast_K", np.zeros(9)),
            ("pooled_K", np.full(9, np.average(shifts[1::3], weights=w[1::3]))),
            ("polar_K", np.repeat(shifts[1::3], 3)),
        ):
            stats = self.report["methods"][method]
            errors = (expected - shifts).reshape(3, 3)[:, ::2]
            self.assertAlmostEqual(stats["six_MAE_K"], np.abs(errors).mean())
            self.assertAlmostEqual(stats["six_max_K"], np.abs(errors).max())
            self.assertAlmostEqual(stats["mean_error_K"], w @ (expected - shifts), places=13)

    def test_integrands(self):
        w = np.array(self.grid)[:, 3]
        cc = np.array([x["interaction_K"][2] for x in self.rows])
        for method, stats in self.report["methods"].items():
            shifts = np.array([x[method] for x in self.report["rows"]])
            for x, direct in zip(
                stats["classical_cm3_mol_A"], self.data["classical_change_at_well_cm3_mol_A"], strict=True
            ):
                t = x["T_K"]
                self.assertEqual(t, direct["T_K"])
                self.assertAlmostEqual(x["direct"], direct["using_TZ"], places=13)
                delta = w @ (np.exp(-cc / t) - np.exp(-(cc + shifts) / t))
                self.assertAlmostEqual(
                    x["estimate"], 2 * math.pi * 3.32**2 * 0.602214076 * delta, places=12
                )

    def test_partial_data(self):
        for rows in (
            self.rows[:-1],
            self.rows[1:] + self.rows[1:2],
            [{**self.rows[0], "r_A": 4.55}] + self.rows[1:],
        ):
            self.assertRaises(DomainError, twist.reconstruct, rows, self.grid)
        self.assertRaises(DomainError, twist.reconstruct, self.rows, self.grid[:8])
        self.assertFalse(self.report["admitted"])
        self.assertEqual(self.report["grants"], [])
        self.assertTrue(self.report["post_reveal"])


if __name__ == "__main__":
    unittest.main()

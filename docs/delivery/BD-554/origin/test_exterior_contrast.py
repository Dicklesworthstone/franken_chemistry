"""Independent checks of the exposed 5.10 to 6.70 Å transfer. No electronic calculations."""

import copy
import json
import subprocess
import sys
import unittest
from itertools import product
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import exterior
import exterior_contrast as trial
import exterior_gas as gas
import score
import tilt
from study import DomainError
from test_exterior_grid import direct_nodes, direct_shifts, direct_values
from test_exterior_ledger import recalculate


class Outer(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.plan = exterior.protocol()
        cls.study = score.load_diagnostic(exterior.SCORE)
        cls.output = score.load_diagnostic(trial.ARCHIVE)
        cls.direct = cls.output["coefficients"]
        cls.weights = np.asarray([x[3] for x in cls.plan["orientations"]])
        cls.points = np.asarray(
            [[pose["D_K"] for pose in s["rows"]] for s in cls.study["radii"] if s["r_A"] in (5.10, 6.70)]
        ).T

    def test_decimal_fragments_and_signs(self):
        values = recalculate(self.plan, score.load_diagnostic(exterior.RAW))
        records = self.direct["poses"]
        self.assertEqual([p["pose"] for p in records], list(range(1, 10)))
        for i, record in enumerate(records, 1):
            for j, r in enumerate((5.1, 6.7)):
                d = values["tz", i, r] - values["dz", i, r]
                self.assertAlmostEqual(self.points[i - 1, j], d, delta=5e-10)
                self.assertAlmostEqual(record[("X", "Y")[j]] / r**6, d, delta=5e-10)
            x, y = self.points[i - 1]
            self.assertGreater(min(abs(x), abs(y)), 2e-5)
            self.assertIs(record["sign_change"], bool(x * y < 0))
            corners = [
                (x + s * 2e-5) * 5.1**6 - (y + t * 2e-5) * 6.7**6 for s, t in product((-1, 1), repeat=2)
            ]
            self.assertAlmostEqual(record["low"], min(corners), delta=1e-11)
            self.assertAlmostEqual(record["high"], max(corners), delta=1e-11)
            self.assertEqual(
                record["sign"],
                "negative" if max(corners) < 0 else "positive" if min(corners) > 0 else "unresolved",
            )
        self.assertEqual([p["pose"] for p in records if p["sign_change"]], [7])
        self.assertEqual([p["pose"] for p in records if p["sign"] == "unresolved"], [8])

    def test_all_262144_direct_corners_and_distinct_limits(self):
        offsets = np.asarray(list(product((-1, 1), repeat=9))) * 2e-5
        x = ((self.points[:, 0] + offsets) @ self.weights) * 5.1**6
        y = ((self.points[:, 1] + offsets) @ self.weights) * 6.7**6
        gaps = x[:, None] - y[None, :]
        self.assertEqual(gaps.size, 262144)
        self.assertGreater(gaps.min(), -60)
        self.assertLess(gaps.max(), -30)
        self.assertTrue(self.direct["carry_below_negative_limit"])
        self.assertTrue(self.direct["two_mean_bands_always_overlap"])
        for key, value in (("low", gaps.min()), ("signed", gaps.mean()), ("high", gaps.max())):
            self.assertAlmostEqual(self.direct[key], value, delta=1e-10)
        # Intersect the two acceptable intervals at each vertex. One common
        # coefficient could still lie in both even though using X itself misses.
        self.assertTrue(np.all(np.maximum(x[:, None], y) - 30 <= np.minimum(x[:, None], y) + 30))
        midpoint = (x[:, None] + y) / 2
        worst = np.maximum(abs(x[:, None] - midpoint), abs(y - midpoint))
        np.testing.assert_allclose(
            self.direct["smallest_worst_mean_error_range"], [worst.min(), worst.max()], rtol=0, atol=1e-10
        )
        width = self.direct["threshold_to_reach_limit_K"]
        contact = 5.1**6 * ((self.points[:, 0] + width) @ self.weights) - 6.7**6 * (
            (self.points[:, 1] - width) @ self.weights
        )
        self.assertAlmostEqual(contact, -30, delta=1e-10)
        self.assertGreater(width, 2e-5)

    def test_independent_boltzmann_subtraction_and_all_endpoint_choices(self):
        cfg, data, _ = score.hydrogen_excitation()
        knots = np.asarray(cfg["r_A"])
        bounds = np.array([5.10, 6.70])
        r, vol = direct_nodes(knots, *bounds, panels=4, order=21)
        self.assertTrue(np.all((r > 5.10) & (r < 6.70)))
        count = 0
        for row, (t, fields) in zip(self.output["rows"], gas.references(cfg, data), strict=True):
            self.assertEqual(t, row["T_K"])
            for key, name in (("native", "ci"), ("transfer", "post")):
                case = row[key]
                self.assertGreater(case["derivative_margin"], 0)
                self.assertLess(case["max_quadrature_difference"], 1e-9)
                differences = []
                for a, b in [(0, 0), *product((-1, 1), repeat=2)]:
                    shifted = self.points + 2e-5 * np.array([a, b])
                    repeated = shifted[:, 0, None] * (5.1 / r) ** 6
                    interpolated = direct_values(r, bounds, shifted, scaled=True)
                    args = r, vol, knots, fields[name], self.weights, t
                    base = direct_shifts(*args, delta=interpolated).sum(axis=1)
                    carried = direct_shifts(*args, delta=repeated).sum(axis=1)
                    if a == b == 0:
                        self.assertAlmostEqual(case["interpolated"], base.sum(), delta=1e-10)
                        self.assertAlmostEqual(case["carried"], carried.sum(), delta=1e-10)
                    differences.append(carried - base)
                low, mid, high = np.min(differences, axis=0), differences[0], np.max(differences, axis=0)
                np.testing.assert_allclose(
                    case["by_pose"], np.stack([low, mid, high], axis=1), rtol=0, atol=1e-10
                )
                for value, field in zip([low, mid, high], ["low", "difference", "high"], strict=True):
                    self.assertAlmostEqual(case[field], value.sum(), delta=1e-10)
                self.assertLess(high.sum(), -trial.GUARD)
                self.assertTrue(case["negative"])
                count += 1
        self.assertEqual(count, 12)

    def test_refuse_missing_or_incompatible_columns(self):
        for key, value in (
            ("new", False),
            ("pose", True),
            ("r_A", 4.55),
            ("noise_K", 0.001),
            ("D_K", float("nan")),
        ):
            changed = copy.deepcopy(self.study)
            changed["radii"][0]["rows"][0][key] = value
            with self.subTest(field=key):
                self.assertRaises(DomainError, trial.contrast, changed, self.plan)
        study = copy.deepcopy(self.study)
        plan = copy.deepcopy(self.plan)
        row = study["radii"][0]["rows"][0]
        row["forecast_K"] += 1e-4
        target = next(x for x in plan["forecasts"] if x["pose"] == 1 and x["r_A"] == 5.1)
        target["D_K"] = row["forecast_K"]
        self.assertRaises(DomainError, trial.contrast, study, plan)
        self.assertRaises(DomainError, trial.monotonicity, np.full(9, 5.10**6 * 100), np.zeros(9), 100)
        self.assertRaises(DomainError, trial.monotonicity, np.zeros(9), np.zeros(9), 0)

    def test_retrospective_only(self):
        self.assertEqual(tilt.encode(trial.evaluate()), (HERE / "diagnostics" / trial.ARCHIVE).read_bytes())
        self.assertFalse(self.output["original_forecast_passed"])
        self.assertTrue(self.output["registered_after_scoring"] and self.output["numerical_only"])
        self.assertTrue(self.output["post_reveal"])
        self.assertFalse(
            self.output["grants"] or self.output["admitted"] or self.output["writes_to_chemdb"]
        )
        self.assertEqual(self.output["colour"], "Estimated")
        self.assertTrue(all(self.output["tests"].values()))
        refused = subprocess.run(
            [sys.executable, "-IB", "-Werror", HERE / "exterior_contrast.py", "--output"],
            timeout=20,
            capture_output=True,
            check=False,
        )
        self.assertEqual(refused.returncode, 2)
        self.assertEqual(refused.stdout, b"")
        self.assertEqual(json.loads(refused.stderr)["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")


if __name__ == "__main__":
    unittest.main()

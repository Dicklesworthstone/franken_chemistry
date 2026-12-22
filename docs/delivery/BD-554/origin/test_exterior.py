"""Independent controls for the rigid hydrogen exterior calculation and its sign decisions."""

import math
import sys
import unittest
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import exterior
import exterior_check as audit
import exterior_gas as gas
import score
import tilt
import triple
from study import DomainError


class Design(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.plan = exterior.protocol()

    def test_no_exposed_target_enters_the_score(self):
        prior = set()
        for name in (triple.LOCK, tilt.LOCK):
            for mode, i, r in score.load_diagnostic(name)["jobs"]:
                if mode == "tz":
                    self.assertNotIn((i, r), prior)
                    prior.add((i, r))
        jobs = self.plan["jobs"]
        self.assertEqual(len(jobs), 92)
        self.assertEqual(len(set(map(tuple, jobs))), 92)
        grid = {(i, r) for i in range(9) for r in (2.4, 2.7, 2.95, 3.32, 3.96, 4.55, 5.1, 6.7)}
        heldout = grid - prior
        self.assertEqual((len(prior), len(heldout)), (33, 39))
        for key in ("dz", "tz"):
            self.assertEqual({(i, r) for mode, i, r in jobs if mode == key}, heldout)
        repeats = {(i, r) for i in (1, 4, 7) for r in (5.1, 6.7)} | {(4, 2.4)}
        for key in ("dz_tight", "tight"):
            self.assertEqual({(i, r) for mode, i, r in jobs if mode == key}, repeats)
        self.assertEqual(
            [(i + 1, r) for mode, i, r in jobs if mode == "tz"],
            [(x["pose"], x["r_A"]) for x in self.plan["forecasts"]],
        )
        self.assertEqual(self.plan["max_s"], 3100)
        self.assertEqual(self.plan["max_MiB"], 13000)
        self.assertEqual(self.plan["workers"], 1)
        self.assertEqual(self.plan["blas_threads"], 5)

    def test_recreate_without_the_exterior_results(self):
        rows = score.load_diagnostic(triple.SCORE)["comparison"]["rows"]
        # The signed residual of the old prediction is minus D.
        old = {(x["pose"], x["r_A"]): -x["error_K"] for x in rows}
        for x in self.plan["forecasts"]:
            p, r = x["pose"], x["r_A"]
            k = 2 + 3 * ((p - 1) // 3)
            edge = 4.55 if r > 4 else 2.7
            pred = old[k, edge] * (edge / r) ** 6 + (old[p, 3.32] - old[k, 3.32]) * (3.32 / r) ** 6
            self.assertAlmostEqual(pred, x["D_K"], delta=1e-14)
        for i, r in ((1, 2.7), (0, 6.71), (9, 4.55), (0, 3.96)):
            with self.assertRaises(DomainError):
                exterior.prediction({(1, 2.7): 0.1}, i, r)

    def test_noise_threshold_and_absent_pairs(self):
        def evaluate(shift, ghost=0, symmetry=0):
            values = {tuple(job): [0, 0, -1, -1] for job in self.plan["jobs"]}
            values["tight", 1, 5.1][-1] += shift
            values["dz_tight", 1, 5.1][-1] -= shift
            controls = {"max_monomer_K": ghost, "max_symmetry_K": symmetry}
            audit.corrections(values, self.plan, controls)
            return values, controls

        vals, low = evaluate(0)
        self.assertEqual(low["noise_K"], 2e-5)
        self.assertAlmostEqual(evaluate(1e-4)[1]["noise_K"], 4e-4)
        self.assertAlmostEqual(evaluate(1e-4, 2e-4)[1]["noise_K"], 1.6e-3)
        self.assertAlmostEqual(evaluate(1e-4, 2e-4, 3e-4)[1]["noise_K"], 2.4e-3)
        for mode in ("tight", "dz_tight", "tz", "dz"):
            incomplete = {k: v for k, v in vals.items() if k != (mode, 1, 5.1)}
            self.assertRaises(DomainError, audit.corrections, incomplete, self.plan, {})
        for sign, word in [(-1, "negative"), (1, "positive")]:
            for x in (0, 2e-5):
                self.assertEqual(audit.direction(sign * x, 2e-5), "unresolved")
            self.assertEqual(audit.direction(sign * math.nextafter(2e-5, math.inf), 2e-5), word)

    def test_only_new_poses_scored(self):
        grid = {(x["pose"] - 1, x["r_A"]): (0, x["D_K"]) for x in self.plan["forecasts"]}
        report = audit.score_targets(grid, self.plan, 2e-5)
        self.assertEqual([r["count"] for r in report], [9, 9, 9, 6, 6])
        for shell in report:
            self.assertTrue(shell["passed"])
            self.assertEqual(shell["mae_K"], 0)
            for row in shell["rows"]:
                self.assertEqual(row["new"], row["error_K"] is not None)
        grid[1, 2.7] = (0, 0)
        self.assertRaises(DomainError, audit.score_targets, grid, self.plan, 2e-5)

    def test_individual_failure_modes(self):
        weights = [1 / 9] * 9
        r = 2.4

        def judge(errors, actual=-200, noise=0):
            rows = [
                {
                    "pose": i + 1,
                    "r_A": r,
                    "new": True,
                    "D_K": actual / r**6,
                    "noise_K": noise,
                    "error_K": e / r**6,
                    "forecast_K": (actual + e) / r**6,
                    "sign": "negative",
                }
                for i, e in enumerate(errors)
            ]
            return audit.compare(rows, r, weights, self.plan["limits"])["tests"]

        for reason, verdict in (
            ("maximum", judge([101] + [0] * 8)),
            ("mae", judge([50, -50] * 4 + [50])),
            ("improvement", judge([20] * 9, actual=-30)),
            ("mean", judge([31] * 9)),
            ("negative", judge([0] * 9, actual=-0.1, noise=0.001)),
        ):
            self.assertEqual([key for key, ok in verdict.items() if not ok], [reason])
        self.assertRaises(DomainError, judge, [2] * 8)
        for invalid in (float("nan"), float("inf")):
            self.assertRaises(DomainError, judge, [invalid] * 9)
        for invalid in (float("nan"), float("inf"), True, "nan", None):
            self.assertRaises(DomainError, audit.direction, invalid, 2e-5)
            self.assertRaises(DomainError, audit.direction, 0, invalid)
        self.assertRaises(DomainError, audit.direction, 0, -1e-5)


class Integration(unittest.TestCase):
    def test_exact_scaled_interpolant_and_no_continuation(self):
        points = np.linspace(2.4, 6.7, 123)
        factors = np.arange(-4, 5)[:, None]

        def law(r):
            return (factors + 12 / r) / r**6

        np.testing.assert_allclose(
            gas.interpolate(law(gas.R), points, "scaled"), law(points), atol=1e-16, rtol=0
        )
        for m in gas.METHODS:
            for bad in (2.39999999999, 6.7000000001, np.nan, np.inf):
                self.assertRaises(DomainError, gas.interpolate, law(gas.R), np.array([3.0, bad]), m)
            self.assertRaises(DomainError, gas.interpolate, law(gas.R)[:-1], points, m)
        self.assertRaises(DomainError, gas.interpolate, law(gas.R), points, "continue")

    def test_signed_constant_per_pose_and_band(self):
        u = np.zeros((9, 8))
        weights = np.arange(1, 10) / 45
        values = np.arange(-4, 5)[:, None] + u
        noise = u + 0.2
        result = gas.summarize(gas.R, u, weights, 200, values, noise, "linear", 1e-9)
        for name, (a, b) in gas.BANDS.items():
            row = result["bands"][name]
            factor = 2 * math.pi * 0.602214076 * (b**3 - a**3) / 3
            for sign, key in [(-1, "low"), (0, "signed"), (1, "high")]:
                poses = weights * factor * (1 - np.exp(-(values[:, 0] + sign * 0.2) / 200))
                self.assertAlmostEqual(row[key], sum(poses), delta=1e-13)
                if sign == 0:
                    np.testing.assert_allclose(row["poses"], poses, rtol=0, atol=2e-14)
            self.assertEqual(row["pose_signs"], ["negative"] * 4 + ["unresolved"] + ["positive"] * 4)
        for bad in ([2.4, 6.7], gas.R[::-1], gas.R[:-1]):
            self.assertRaises(DomainError, gas.nodes, np.array(bad), 32)
        for invalid in (-noise, noise[:1], np.full_like(noise, np.nan)):
            self.assertRaises(
                DomainError, gas.integrate, gas.R, u, weights, 200, values, invalid, "linear", 32
            )
        for temp in [0, -1, np.nan]:
            self.assertRaises(DomainError, gas.kernel, gas.R, u, weights, temp, 32)

    def test_noise_bracket_and_ordering(self):
        bands = {
            "inner": {"sign": "negative", "low": -2, "high": -1},
            "outer": {"sign": "negative", "low": -4, "high": -3},
        }
        self.assertTrue(gas.ordering(bands, 100))
        self.assertFalse(gas.ordering(bands, 400))
        bands["outer"]["high"] = -2
        self.assertFalse(gas.ordering(bands, 100))
        bands["outer"].update(sign="unresolved", high=0.1)
        self.assertFalse(gas.ordering(bands, 100))
        self.assertFalse(gas.ordering(bands, 400))
        self.assertRaises(DomainError, gas.ordering, bands, 300)
        rng = np.random.default_rng(610)
        u = rng.normal(0, 20, (9, 8))
        w = np.ones(9) / 9
        noise = rng.uniform(0, 0.1, u.shape)
        for method in gas.METHODS:
            both = gas.integrate(gas.R, u, w, 100, u, noise, method, 32)
            mix = u + noise * rng.choice([1, -1], u.shape)
            alt = gas.integrate(gas.R, u, w, 100, mix, noise * 0, method, 64)
            for name in gas.BANDS:
                self.assertTrue(np.all(both[name][0] <= alt[name][1] + 1e-13))
                self.assertTrue(np.all(alt[name][1] <= both[name][2] + 1e-13))


if __name__ == "__main__":
    unittest.main()

"""Tests for the confined pressure prediction and the independent 21.5 Å vapor trajectories."""

import copy
import math
import sys
import unittest
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import anchor
import explore
import fluid
import grand
import score
import vapor
import vapor_check as test
import vapor_lock as lock
import windows
from study import DomainError, read_json


class GasLaw(unittest.TestCase):
    def test_ideal_truncated(self):
        # Give N>59 arbitrary weight. It must never enter the confined sum.
        volume = 21.5**3
        t = 92.0
        means = np.ones((100, 2))
        odds = windows.PARAMS["activity"] * volume / np.arange(1, 60)
        means[:59, 0] = np.minimum(1, odds)
        means[1:60, 1] = np.minimum(1, 1 / odds)
        for x in (1.0, 9.0, 60.0):
            hist = np.array([x**n / math.factorial(n) for n in range(60)])
            scale = fluid.PA_PER_K_A3 * t / volume
            target = math.log(hist.sum())
            self.assertAlmostEqual(lock.prediction(means, t, x / volume) / scale, target)
            for q in ([1, 1], [1, 1, 0.5, 1 / 6]):
                self.assertAlmostEqual(test.pressure(20 * hist, q, x, scale) / scale, target)
        self.assertRaises(DomainError, lock.prediction, means[:59], t, 0.001)
        self.assertRaises(DomainError, test.pressure, np.array([0, 0, 3]), [1, 1], 1.0, 1.0)

    def test_truncated_spheres(self):
        # At zV=3, choose q2 and q3 analytically from excluded volume.
        s = 0.05
        expected = [1, 1, (1 - s) / 2, (1 - 3 * s + 81 * s * s / 32) / 6]
        hist = np.array([w * 3**n for n, w in enumerate(expected)] + [2, 5])
        q = anchor.partition(1.0, s / (2 * fluid.MOLAR), 5 * s * s / (32 * fluid.MOLAR**2))
        self.assertAlmostEqual(test.pressure(hist, q, 3, 1.0), math.log(hist.sum()))

    def test_trigger_failures(self):
        spec = score.load_diagnostic("vapor-lock.json")
        p = spec["pressure_Pa"]
        self.assertTrue(test.criterion(spec, p, 100, 0.8, 0, 1)["within"])
        for fields in (
            (1.03 * p, 100, 0.5, 0, 1),
            (p, 0, 0.5, 0, 1),
            (p, 0.02 * p, 0.5, 0, 1),
            (p, 100, 0.81, 0, 1),
            (p, 100, 0.5, 4, 1),
            (p + 16000, 100, 0.5, 0, 1),
        ):
            self.assertFalse(test.criterion(spec, *fields)["within"])
        for invalid in (-1, 0, False, 1401):
            self.assertRaises(DomainError, grand.simulate, None, [], timeout=invalid)


class FreshGas(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.header, cls.grid = vapor.protocol()
        cls.raw = score.load_diagnostic("N2.vapor.json")
        cls.result = score.load_diagnostic("vapor-score.json")
        cls.plan = score.load_diagnostic("vapor-lock.json")

    def test_schedule(self):
        self.assertEqual(self.plan, lock.design()[0])
        jobs = self.plan["jobs"]
        self.assertEqual(len(jobs), 64)
        seeds = {j["seed"] for j in jobs}
        self.assertEqual(len(seeds), 64)
        for name in ("N2.grand", "N2.grand-repeat", "N2.crossing"):
            previous = read_json((HERE / "diagnostics" / (name + ".json")).read_bytes())
            self.assertTrue(seeds.isdisjoint(j["seed"] for j in previous["jobs"]))
        self.assertEqual([j["initial"] for j in jobs], [0, 8] * 32)
        self.assertEqual(self.result["sweeps"], 1024000)
        self.assertTrue(all(j["upper"] == 59 and j["lower"] == 0 and j["length"] == 21.5 for j in jobs))
        self.assertFalse(self.result["admitted"] or self.result["grants"] or self.result["writes_to_chemdb"])
        self.assertTrue(
            self.result["post_reveal"] and self.result["numerical_only"] and self.result["finite_boxes_only"]
        )

    def test_trajectory(self):
        self.assertEqual(grand.simulate(self.grid, self.plan["jobs"][:2], timeout=180), self.raw["rows"][:2])

    def test_ledger(self):
        for key, value in (
            ("removed", 0),
            ("drift_K", 1.0),
            ("end", 60),
            ("start", -1),
            ("counts", [1000] * 60),
        ):
            sample = copy.deepcopy(self.raw)
            sample["rows"][0]["records"][0][key] = value
            self.assertRaises(DomainError, test.counts, sample, self.header)
        for change in (
            {"lock_sha256": "other"},
            {"rows": self.raw["rows"][1:]},
            {"rows": list(reversed(self.raw["rows"]))},
        ):
            self.assertRaises(DomainError, test.counts, {**self.raw, **change}, self.header)

    def test_geometry_and_precision(self):
        gas = score.load_diagnostic("dilute.json")
        draws = anchor.periodic_draws(gas, 21.5)
        self.assertRaises(DomainError, anchor.periodic_draws, gas, 20.0)
        for method, values in draws.items():
            self.assertAlmostEqual(values[:, 1].mean(), gas["boxes"][1]["periodic_" + method]["mean"])
        boxes = list(reversed(gas["boxes"]))
        self.assertRaises(DomainError, anchor.periodic_draws, {**gas, "boxes": boxes}, 21.5)
        counts = test.counts(self.raw, self.header).sum(axis=1)
        scale = fluid.PA_PER_K_A3 * self.plan["T_K"] / 21.5**3
        for method in self.result["methods"].values():
            # The known sums cancel from the deletion variance of the paired shift.
            retained = counts.sum(axis=0) - counts
            log_ratio = np.log(retained[:, :2].sum(axis=1) / retained[:, :4].sum(axis=1))
            se = scale * np.std(log_ratio) * math.sqrt(31)
            self.assertAlmostEqual(math.hypot(se, method["integration_se_Pa"]), method["paired_se_Pa"])

    def test_replay(self):
        self.assertEqual(test.diagnose(), self.result)
        view = explore.dilute_series()
        self.assertEqual(view["transfer"], self.result["numerical_transfer"])
        for i, key in enumerate(("A", "B")):
            m = self.result["methods"][key]
            self.assertEqual(view["confined"][i]["new"], m["pressure_Pa"])
            self.assertEqual(m["within"], all(m["checks"].values()))
            self.assertEqual(view["confined"][i]["canonical"], self.plan["pressure_Pa"])


if __name__ == "__main__":
    unittest.main()

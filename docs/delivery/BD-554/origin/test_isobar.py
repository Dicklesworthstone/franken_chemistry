"""Independent pressure inversion tests including a soluble finite partition sum."""

import copy
import hashlib
import json
import math
import sys
import unittest
from itertools import pairwise
from pathlib import Path

import numpy as np
from scipy.constants import Boltzmann, R

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import explore
import isobar
import isobar_check
import isobar_windows
import matched_fluid
import score
import windows
from study import DomainError, read_json

DATA = HERE / "diagnostics"


class Inverse(unittest.TestCase):
    def test_exact_finite_partition(self):
        # Two narrow count distributions at the known crossing, with one energy per N.
        # The relative weights at T0 are obtained by inverting the canonical Boltzmann ratio.
        n = np.arange(120, dtype=float)
        k = 38
        counts = np.r_[np.exp(-(((n[:k] - 6) / 4) ** 2)), np.exp(-(((n[k:] - 84) / 6) ** 2))]
        counts[k:] *= sum(counts[:k]) / sum(counts[k:])
        counts /= counts[0]
        u = -3 * n * (n - 1)
        t = 95.0
        shift = -0.23
        z0 = counts * np.exp((1 / t - 1 / 100) * u - shift * n)
        model = isobar.Isotherm(np.log(z0), u, np.zeros_like(n))
        v = isobar.L**3
        pressure = Boltzmann * 1e30 * t * math.log(sum(counts[:k])) / v
        r = model.solve(pressure)
        self.assertAlmostEqual(r["T_K"], t, places=9)
        self.assertAlmostEqual(r["activity_A3_inv"], windows.PARAMS["activity"] * math.exp(shift))
        low, high = counts[:k], counts[k:]
        g, l = low @ n[:k] / sum(low), high @ n[k:] / sum(high)
        a, b = low @ u[:k] / (low @ n[:k]), high @ u[k:] / (high @ n[k:])
        heat = R * (a - b + t * math.log(sum(low)) * (1 / g - 1 / l))
        self.assertAlmostEqual(r["enthalpy_gap_J_mol"], heat, places=7)

    def test_local_derivatives(self):
        x = isobar.input_blocks()[2]
        means = x.reshape(len(x), -1, x.shape[-1]).mean(axis=1)
        model = isobar.Isotherm.from_means(means)
        ref = score.load_diagnostic("isobar.json")["reference_derivatives"]
        h = 0.005
        lo, mid, hi = (model.at(t) for t in (100 - h, 100, 100 + h))
        for name, key in [
            ("pressure_Pa", "dP_Pa_K"),
            ("low_mol_L", "dlow_mol_L_K"),
            ("high_mol_L", "dhigh_mol_L_K"),
        ]:
            np.testing.assert_allclose((hi[name] - lo[name]) / (2 * h), ref[key], rtol=1e-6)
        for field, first, second in (
            ("pressure_Pa", "dP_Pa_K", "ddP_Pa_K2"),
            ("activity_A3_inv", "dlogz_K", "ddlogz_K2"),
        ):
            values = np.array([r[field] for r in [lo, mid, hi]])
            if field == "activity_A3_inv":
                values = np.log(values)
            np.testing.assert_allclose((values[2] - values[0]) / (2 * h), ref[first], rtol=1e-6)
            np.testing.assert_allclose(np.diff(values, n=2)[0] / h**2, ref[second], rtol=1e-5)
        for p in isobar.TARGETS:
            row = model.solve(p)
            t = row["T_K"]
            derivative = (model.at(t + h)["pressure_Pa"] - model.at(t - h)["pressure_Pa"]) / (2 * h)
            np.testing.assert_allclose(derivative, row["dP_Pa_K"], rtol=1e-6)

    def test_refusals(self):
        zero = np.zeros(128)
        for bad in (-1, np.nan, np.inf):
            v = zero.copy()
            v[50] = bad
            self.assertRaises(DomainError, isobar.Isotherm, zero, zero, v)
        gas = isobar.Isotherm(zero, zero, zero)
        for t in (True, None, 84, 111, float("inf")):
            self.assertRaises(DomainError, gas.at, t)
        for p in (-1, 0, True, 1e12, gas.at(98)["pressure_Pa"]):
            self.assertRaises(DomainError, gas.solve, p)

    def test_prediction_lock(self):
        frozen = score.load_diagnostic("isobar.json")
        self.assertEqual(read_json(json.dumps(isobar.freeze(), allow_nan=False)), frozen)
        self.assertEqual(len(frozen["predictions"]), 2)
        self.assertTrue(frozen["post_reveal"] and frozen["finite_boxes_only"])
        self.assertFalse(frozen["admitted"] or frozen["grants"] or frozen["writes_to_chemdb"])
        for r in frozen["predictions"]:
            self.assertLess(r["SE_fixed_pressure"]["pressure_Pa"], 1e-6)
            self.assertGreater(r["SE_fixed_temperature"]["pressure_Pa"], 1)
            self.assertGreater(r["SE_fixed_pressure"]["T_K"], 0)

    def test_streams(self):
        old = {j["seed"] for t in (131, 135, 139) for j in windows.tasks(t)}
        old.update(j["seed"] for _, _, _, jobs in matched_fluid.cases() for j in jobs)
        fresh = {j["seed"] for _, jobs, *_ in isobar_windows.cases() for j in jobs}
        self.assertEqual(len(fresh), 512)
        self.assertFalse(old & fresh)

    def test_user_pressures(self):
        for invalid in [True, None, float("nan"), 499999, 1250001]:
            self.assertRaises(DomainError, isobar.query, invalid)
        rows = explore.isobar_series()
        self.assertEqual(len(rows), 76)
        self.assertTrue(all(a["T"] < b["T"] for a, b in pairwise(rows)))
        for i, row in enumerate(rows):
            self.assertEqual(row["target"], 500000 + i * 10000)
            self.assertAlmostEqual(row["target"], row["prediction"]["pressure_Pa"], places=5)
            self.assertEqual("tests" in row, i in (0, 75))
        for value in (500000, 800000, 827345.6, 1250000):
            report = isobar.query(value)
            self.assertEqual(report["schema"], "fchem.n2.isobar-query.v1")
            self.assertTrue(report["numerical_only"] and report["finite_boxes_only"])
            self.assertFalse(report["admitted"] or report["grants"] or report["writes_to_chemdb"])
            state = report["predictions"][0]["prediction"]
            self.assertAlmostEqual(state["pressure_Pa"], value, places=5)
            if value == 800000:
                self.assertEqual(state["T_K"], rows[30]["T"])


class Holdout(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.blob = (DATA / "N2.isobar.windows.json").read_bytes()
        cls.raw = read_json(cls.blob)
        cls.first = next(isobar_windows.cases())

    def test_score(self):
        report = isobar_check.compare(self.blob)
        self.assertEqual(report, score.load_diagnostic("isobar-test.json"))
        self.assertEqual(report["input_sha256"], hashlib.sha256(self.blob).hexdigest())
        self.assertTrue(report["post_reveal"] and report["finite_boxes_only"] and report["numerical_only"])
        self.assertFalse(report["admitted"] or report["writes_to_chemdb"] or report["grants"])
        self.assertEqual(len(report["cases"]), 2)
        for row in report["cases"]:
            self.assertEqual(set(row["comparisons"]), set(isobar.LIMITS))
            self.assertEqual(row["simulation"]["jackknife_resolved_count"], 16)
            for k, comparison in row["comparisons"].items():
                self.assertEqual(comparison["relative_limit"], isobar.LIMITS[k])
                self.assertEqual(
                    comparison["within"], abs(comparison["signed_pct"]) <= 100 * isobar.LIMITS[k]
                )
                self.assertGreater(comparison["SE_difference"], row["simulation"]["block_SE"][k])

    def test_independent_replay(self):
        for sample, (_, jobs, _, _, grid) in zip(self.raw, isobar_windows.cases(), strict=True):
            for i in (5, 162, 206):
                observed = windows.run(grid, [jobs[i]])[0]
                np.testing.assert_allclose(
                    sample["rows"][i]["blocks"], observed["blocks"], rtol=1e-11, atol=1e-9
                )

    def test_cannot_swap(self):
        self.assertRaises(DomainError, isobar_check.challenge, self.raw[1], self.first)
        self.assertRaises(DomainError, isobar_check.compare, b"[]")
        for key, value in [
            ("prediction_sha256", "changed"),
            ("admitted", 0),
            ("offset", 3584),
            ("target_Pa", 500001),
        ]:
            self.assertRaises(DomainError, isobar_check.challenge, {**self.raw[0], key: value}, self.first)
        sample = copy.deepcopy(self.raw[0])
        sample["parameters"]["temperature"] += 1e-7
        self.assertRaises(DomainError, isobar_check.challenge, sample, self.first)
        sample = copy.deepcopy(self.raw[0])
        sample["rows"][1]["seed"] = self.raw[1]["rows"][1]["seed"]
        self.assertRaises(DomainError, isobar_check.challenge, sample, self.first)

    def test_gate(self):
        self.assertTrue(isobar_check.evaluate(103, 100, 0, 0, 0.03)["within"])
        self.assertFalse(isobar_check.evaluate(96, 100, 10, 10, 0.03)["within"])
        self.assertRaises(DomainError, isobar_check.evaluate, 10, 0, 0, 0, 0.03)


if __name__ == "__main__":
    unittest.main()

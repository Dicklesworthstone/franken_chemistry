"""Tests for the separate post-reveal analysis. No measured data."""

import hashlib
import json
import math
import sys
import unittest
from pathlib import Path

import numpy as np
from scipy.stats import qmc

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import correlation
import forecast
import score
import surface
import triangle
from thermal_estimates import DomainError


class Comparisons(unittest.TestCase):
    def test_one_vote_per_work_and_boundary(self):
        item = score.compare(115.0, {"A": [2, 3, 3], "B": [100], "C": [101]}, 0.15)
        self.assertEqual(item["reference"], 100)
        self.assertEqual(item["range"], [2, 101])
        self.assertTrue(item["within"])
        self.assertIsNone(score.compare(None, {"A": [10]}, 0.15)["within"])
        self.assertRaises(DomainError, score.compare, 1, {"A": [float("nan")]})

    def test_absent_reference_and_no_substitution(self):
        for name, digest in score.FROZEN.items():
            blob = (HERE / "frozen" / name / "forecast.json").read_bytes()
            self.assertEqual(hashlib.sha256(blob).hexdigest(), digest)
            example = json.loads(blob)["predictions"]["primary"]
            records = {
                "species": name,
                "phase": {
                    "Tc_K": {"test": [example["critical"]["T_K"]]},
                    "Pc_bar": {"test": [example["critical"]["pressure_Pa"] / 1.0e5]},
                    "Tb_K": {},
                },
                "supplemental_Tb_K": {"test": [example["normal"]["T_K"]]},
            }
            result = score.score(blob, records)["results"]
            self.assertEqual(result["primary"]["hits"], 2)
            self.assertFalse(result["primary"]["passed"])
            self.assertEqual(result["hf"]["hits"], 0)
            self.assertRaises(DomainError, score.score, blob + b" ", records)

    def test_dilute_no_extrapolation(self):
        data = [[10, -3], [20, 1]]
        result = score.dilute({"5": -10, "10": -3, "15": 1, "20": 1, "25": 7}, data)
        self.assertEqual(result["coverage"], [3, 5])
        self.assertEqual(result["MAE"], 2 / 3)
        self.assertTrue(result["rows"]["15"]["sign_error"])
        self.assertFalse(result["rows"]["10"]["interpolated"])
        self.assertRaises(DomainError, score.dilute, {}, data + data)

    def test_replay_against_freeze(self):
        for name in score.FROZEN:
            folder = HERE / "frozen" / name
            inputs = [folder / (g + ".cp.json") for g in surface.GRIDS]
            calc = forecast.forecast(inputs)
            original = json.loads((folder / "forecast.json").read_bytes())
            self.assertEqual(calc["input_sha256"], original["input_sha256"])
            for key, values in calc["predictions"].items():
                ref = original["predictions"][key]
                for block in ("critical", "normal"):
                    if ref[block] is None:
                        self.assertIsNone(values[block])
                    else:
                        for prop, val in ref[block].items():
                            self.assertTrue(math.isclose(values[block][prop], val, rel_tol=1e-8))
        self.assertRaises(
            DomainError,
            forecast.forecast,
            [HERE / "frozen/N2/primary.cp.json", HERE / "frozen/H2/angular.cp.json"],
        )


class ElectronicControl(unittest.TestCase):
    def test_matched_poses(self):
        for name in score.FROZEN:
            raw = json.loads((HERE / "frozen" / name / "basis.cp.json").read_bytes())
            output = json.loads((HERE / "diagnostics" / (name + ".cc.json")).read_bytes())
            self.assertEqual(output["species"], name)
            self.assertEqual(output["basis"], raw["basis"])
            self.assertEqual(output["pyscf"], raw["pyscf"])
            self.assertEqual(output["grants"], [])
            self.assertFalse(output["admitted"])
            self.assertTrue(output["post_reveal"])
            self.assertEqual(len(output["rows"]), 3)
            for row, (rank, i, j) in zip(output["rows"], correlation.selected(raw), strict=True):
                self.assertEqual((row["rank"], row["angle_index"], row["r_A"]), (rank, i, raw["r_A"][j]))
                ref = raw["curves"][i]["energies_K"][j][1]
                self.assertAlmostEqual(row["MP2_K"], ref, delta=0.01)
                self.assertAlmostEqual(row["MP2_K"] - ref, row["MP2_replay_error_K"])
                self.assertAlmostEqual(row["CCSD_K"] + row["triples_K"], row["CCSD_T_K"])
                self.assertAlmostEqual(row["CCSD_T_K"] - row["MP2_K"], row["shift_K"])


class Triangles(unittest.TestCase):
    def test_hard_spheres(self):
        for diameter in (1.0, 2.72):
            exact = 5 * math.pi**2 * diameter**6 / 18
            value = triangle.radial(np.r_[-np.ones(800), np.zeros(200)], diameter / 800)
            self.assertAlmostEqual(value / exact, 1.0, delta=3.0e-6)

    def test_prefix_sum_against_all_triangles(self):
        dr = 0.25
        f = np.array([-1.0, -0.7, 0.2, 0.5, 0.3, 0.1])
        r = dr * (np.arange(len(f)) + 0.5)
        total = 0.0
        for i, x in enumerate(r):
            for j, y in enumerate(r):
                for k, z in enumerate(r):
                    if abs(x - y) < z < x + y:
                        total += x * y * z * f[i] * f[j] * f[k]
        self.assertAlmostEqual(triangle.radial(f, dr), triangle.FACTOR * total * dr**3)

    def test_angular_bins_preserve_weights_and_exchange(self):
        pts = qmc.Sobol(4, seed=9).random_base2(16)
        a, b = triangle.unit_vectors(pts[:, :2]), triangle.unit_vectors(pts[:, 2:])
        ab = np.array([0.0, 0.0, 1.0])
        for _, n, m in surface.GRIDS.values():
            bins = triangle.angular_bins(n, m)
            index = triangle.cells(a, b, ab, *bins)
            np.testing.assert_array_equal(index, triangle.cells(b, -a, -ab, *bins))
            weights = np.array(list(surface.orientations(n, m)))[:, -1]
            np.testing.assert_allclose(np.bincount(index) / len(pts), weights, rtol=0, atol=0.001)

    def test_isotropic_correction_is_zero(self):
        pts = qmc.Sobol(9, seed=8).random_base2(12)
        f = np.array([-1.0, -0.5, 0.25, 0.75])
        got = triangle.correction(
            pts, np.tile(f, (24, 1)), f, 0.5, triangle.angular_bins(3, 4), np.arange(1, 5) / 4, np.ones(4)
        )
        self.assertEqual(got, 0.0)

    def test_direct_triangle_integral(self):
        # At 110 K the very short cutoff removes enough attraction to change the sign.
        # Check the full product in another frame, with no variance subtraction.
        for cutoff in (6, 14):
            with self.subTest(cutoff=cutoff):
                self.compare_estimators(cutoff)

    def compare_estimators(self, cutoff):
        data = json.loads((HERE / "frozen/N2/primary.cp.json").read_bytes())
        grid = triangle.angular_bins(3, 4)
        radii = np.array(data["r_A"])
        u = np.array([row["energies_K"] for row in data["curves"]])[:, :, 1]
        r = (np.arange(10 * cutoff) + 0.5) * 0.1
        f = -np.ones((24, len(r)))
        f[:, 24:] = np.expm1(-triangle.PchipInterpolator(radii, u, axis=1)(r[24:]) / 110)
        mean = np.array([row["orientation"][-1] for row in data["curves"]]) @ f
        cdf = np.arange(1, len(r) + 1) / len(r)
        # Independent proposal based on the maximum magnitude over orientations.
        proposal = r * np.max(abs(f), axis=0)
        proposal /= proposal.sum()
        cumulative = proposal.cumsum()
        cumulative[-1] = 1.0
        factor = r * 0.1 / proposal
        estimates = []
        direct = []
        for seed in range(8):
            x = qmc.Sobol(9, seed=100 + seed).random_base2(17)
            estimates.append(
                triangle.radial(mean, 0.1) + triangle.correction(x, f, mean, 0.1, grid, cdf, r * cutoff)
            )
            y = qmc.Sobol(9, seed=200 + seed).random_base2(17)
            i, j, k = np.searchsorted(cumulative, y[:, :3]).T
            live = (abs(i - j) <= k) & (k <= i + j)
            i, j, k = i[live], j[live], k[live]
            a, b, c = (triangle.unit_vectors(y[live, p : p + 2]) for p in (3, 5, 7))
            along = (r[i] ** 2 + r[j] ** 2 - r[k] ** 2) / (2 * r[i])
            high = np.sqrt(np.maximum(0, r[j] ** 2 - along**2))
            ac = np.column_stack((along, high, np.zeros_like(high)))
            ab = np.array([1.0, 0.0, 0.0])
            bc = ac - r[i, None] * ab
            abf = f[triangle.cells(a, b, ab, *grid), i]
            acf = f[triangle.cells(a, c, ac / r[j, None], *grid), j]
            bcf = f[triangle.cells(b, c, bc / r[k, None], *grid), k]
            terms = factor[i] * factor[j] * factor[k] * abf * acf * bcf
            direct.append(triangle.FACTOR * np.sum(terms) / len(y))
        self.assertEqual(np.mean(direct) < 0, cutoff == 14)
        self.assertAlmostEqual(np.mean(direct) / np.mean(estimates), 1.0, delta=0.12)


if __name__ == "__main__":
    unittest.main(verbosity=2)

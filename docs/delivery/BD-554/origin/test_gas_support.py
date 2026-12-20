"""Check sparse reconstruction, conditional exterior bounds and archived paired controls."""

import copy
import math
import statistics
import sys
import unittest
from pathlib import Path

import numpy as np
from scipy.interpolate import PchipInterpolator
from scipy.special import roots_legendre

sys.path.insert(0, str(Path(__file__).resolve().parent))
import gas_support as support
import score
import tilt
from study import DomainError

R = support.RADII


class Controls(unittest.TestCase):
    def test_exact_scaled_law_and_omissions(self):
        # Different, constant scaled twist contrasts. No omitted radius may enter either endpoint.
        points = {(i, r): (10 * i + 5 / r) / r**6 for i in range(9) for r in R}
        for missing in R[1:-1]:
            keep = tuple(r for r in R if r != missing)
            available = {
                (i, r): v
                for (i, r), v in points.items()
                if r in keep and (r in keep[1:-1] or i in (1, 4, 7))
            }
            fn = support.infer(available, keep)
            for x in np.linspace(R[0], R[-1], 51):
                np.testing.assert_allclose(fn(x), [(10 * i + 5 / x) / x**6 for i in range(9)], rtol=1e-14)
            for x in (2.69, 4.56, np.nan):
                with self.assertRaises(DomainError):
                    fn(x)
        with self.assertRaises(DomainError):
            support.infer(points, R[1:])

    def test_constant_shift_and_tail_integral(self):
        knots = np.array([1.8, 2.4, *R, 5.5, 7.7, 19.0])
        u = np.zeros((1, len(knots)))
        w = np.ones(1)
        for shift in (0.0, -3.0, 4.0):
            res = support.measure(knots, w, u, u + shift, 200, {}, (abs(shift), 83.0))
            k = 2 * math.pi * 0.602214076 / 3
            self.assertAlmostEqual(
                res["total"], k * (19**3 - 1.8**3) * (1 - math.exp(-shift / 200)), places=10
            )
            bound = res["conditional"]["1"]
            # The extra correction acts on the shifted field up to 19 Å, then on a zero field.
            weight = math.exp(-shift / 200)
            self.assertAlmostEqual(
                bound["core"], k * (2.7**3 - 1.8**3) * math.expm1(abs(shift) / 200) * weight
            )
            tail = k * 4.55**3 * math.expm1(83 / 200 / 4.55**6)
            self.assertAlmostEqual(bound["tail_to_19"], tail * (1 - (4.55 / 19) ** 3) * weight)
            self.assertAlmostEqual(bound["tail_beyond_19"], tail * (4.55 / 19) ** 3)
        with self.assertRaises(DomainError):
            support.outer_limits(knots, u, w * 2, 200, 1, 2)
        with self.assertRaises(DomainError):
            support.measure(knots, w, u, u, 0, {}, (1, 1))

    def test_conditional_bound_extreme_signs(self):
        knots = np.array([1.8, 2.7, 4.55, 7.7, 19.0])
        grid = np.array([[120.0, 100.0, -19.0, -25.0, 0.0], [160.0, -25.0, 10.0, -11.0, 0.0]])
        w = np.array([0.3, 0.7])
        bounds = support.outer_limits(knots, grid, w, 100.0, 5.0, 600.0)
        for a, b, name in [(1.8, 2.7, "core"), (4.55, 19.0, "tail_to_19")]:
            dx = (b - a) / 10000
            x = a + (np.arange(10000) + 0.5) * dx
            baseline = PchipInterpolator(knots, grid, axis=1)(x)
            for sign in (-1, 1):
                d = sign * (5 if a < 2 else 600 / x**6)
                difference = np.exp(-(baseline + d) / 100) - np.exp(-baseline / 100)
                integral = 2 * math.pi * 0.602214076 * dx * np.sum(x**2 * (w @ abs(difference)))
                self.assertLess(integral, bounds[name])


class Replay(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.result = score.load_diagnostic(support.ARCHIVE)
        cls.cfg, cls.raw, cls.gas = score.hydrogen_excitation()

    def test_full_replay(self):
        self.assertEqual(self.result, score.read_json(tilt.encode(support.evaluate())))
        self.assertEqual(self.result["original_primary"], support.prior_curves())
        self.assertFalse(
            self.result["admitted"] or self.result["grants"] or self.result["writes_to_chemdb"]
        )

    def test_independent_quadrature(self):
        knots = np.array(self.cfg["r_A"])
        weights = np.array(self.cfg["orientations"])[:, 3]
        u = np.array(self.raw["interaction_K"])
        # Double the order, subtract the exponentials directly, integrate by interval.
        x, w = roots_legendre(64)
        half = np.diff(knots) / 2
        r = knots[:-1, None] + half[:, None] * (1 + x)
        old, new = (PchipInterpolator(knots, u[:, :, k], axis=1)(r) for k in (7, 8))
        for row in self.result["rows"]:
            t = row["T_K"]
            delta = np.exp(-old / t) - np.exp(-new / t)
            per_radius = (
                np.einsum("i,ijk,jk,k,j->j", weights, delta, r**2, w, half) * 2 * math.pi * 0.602214076
            )
            v = row["native"]
            for a, b, name in [(1.8, 2.7, "core"), (2.7, 4.55, "window"), (4.55, 19, "tail")]:
                self.assertAlmostEqual(
                    sum(per_radius[(knots[:-1] >= a) & (knots[1:] <= b)]),
                    v["bands"][name]["signed"],
                    places=11,
                )
            self.assertAlmostEqual(
                v["known"]["window"]["five"] - v["bands"]["window"]["signed"],
                v["known"]["error"],
                places=12,
            )
            self.assertGreaterEqual(v["known"]["absolute_error"], abs(v["known"]["error"]))
            for k in ("native", "transfer"):
                target = row[k]
                self.assertAlmostEqual(
                    sum(item["signed"] for item in target["exterior"])
                    + target["bands"]["window"]["signed"],
                    target["total"],
                    places=12,
                )
                self.assertAlmostEqual(
                    sum(target["additional"]["pieces"]), target["additional"]["window"]["five"], places=12
                )

    def test_paired_paths(self):
        for reference, row in zip(self.gas["rows"], self.result["rows"], strict=True):
            for k, (old, new) in support.MODELS.items():
                q = row[k]["quantum"]
                diffs = [
                    b[-1] - a[-1]
                    for a, b in zip(reference["blocks"][old], reference["blocks"][new], strict=True)
                ]
                self.assertEqual(diffs, q["differences"])
                self.assertAlmostEqual(statistics.mean(diffs), q["shift"])
                self.assertAlmostEqual(statistics.stdev(diffs) / math.sqrt(8), q["SE"])
        changed = copy.deepcopy(self.gas["rows"][0])
        changed["blocks"]["ci"].reverse()
        with self.assertRaises(DomainError):
            support.paired(changed, "native")

    def test_omitted_points_and_limits(self):
        small, extra = support.observations(self.cfg, self.raw)
        for key, points in (("known", small), ("additional", extra)):
            for dropped in self.result["omitted"][key]:
                r = dropped["r_A"]
                remaining = {k: v for k, v in points.items() if k[1] != r}
                fn = support.infer(remaining, tuple(x for x in R if x != r))
                self.assertEqual(dropped["errors_K"], (fn(r) - [points[i, r] for i in range(9)]).tolist())
        core, tail = support.scales(small)
        for side in ("core", "tail"):
            ratios = [
                abs(y) / (core if side == "core" else tail / r**6)
                for values in self.raw["errors"]["excitation"]["actual_K"]
                for r, y in zip(self.cfg["r_A"], values, strict=True)
                if (r < 2.7 if side == "core" else r > 4.55)
            ]
            result = self.result["dz_test"][side]
            self.assertAlmostEqual(result["max_ratio"], max(ratios))
            self.assertEqual(result["outside"], [sum(x > m for x in ratios) for m in (1, 2)])


if __name__ == "__main__":
    unittest.main()

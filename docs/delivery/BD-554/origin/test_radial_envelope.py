"""Check the shell estimate against direct cubics, translated shells and signed rotor sums."""

import itertools
import math
import sys
import unittest
from pathlib import Path

import numpy as np
from scipy.integrate import quad

sys.path.insert(0, str(Path(__file__).resolve().parent))
import radial_envelope as study
import score
from study import DomainError


class Envelope(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.lock, _, cls.base, cls.points = score.hydrogen_radial()

    def test_cubics_and_difference_every_interval(self):
        context = study.stretch_angles.inputs()
        for j, row in enumerate(self.base["rows"]):
            pair = study.radial_mean.Paired(context, self.lock, j).base.surfaces
            for name in ("corrected", "rotating"):
                surface = pair[name]
                controls = study.hull(surface)
                for t in [0, 0.2, 0.5, 0.9, 1]:
                    weights = [math.comb(3, k) * t**k * (1 - t) ** (3 - k) for k in range(4)]
                    values = np.einsum("i,ijk->jk", weights, controls)
                    r = surface.r[:-1] + t * np.diff(surface.r)
                    np.testing.assert_allclose(values, surface.spline(r).T, atol=1e-10, rtol=1e-13)
                    self.assertGreaterEqual(values.min(), row["floor_K"])
            # Maxima of the cubic contrast occur at a knot or a zero of its derivative.
            diff = pair["rotating"].coeff - pair["corrected"].coeff
            for h, interval in zip(np.diff(surface.r), diff.transpose(1, 2, 0), strict=True):
                for c in interval:
                    roots = np.roots(np.polyder(c))
                    xs = [0, h, *(x.real for x in roots if x.imag == 0 and 0 < x.real < h)]
                    self.assertLessEqual(max(abs(np.polyval(c, xs))), row["max_rotation_K"])

    def test_rotor_parity_and_absolute_product(self):
        for row in self.base["rows"]:
            t = row["T_K"]
            tau = (study.nuclear.scale(self.lock["molecular_g_mol"], t) / self.lock["effective_A"]) ** 2
            bridge = study.rotor_paths.Bridge(tau, 64)
            for odd in (0, 0.25, 0.75, 1):
                weights = {s: p * bridge.weight(s, odd) for s, p in [(-1, bridge.flip), (1, 1 - bridge.flip)]}
                joint = [a * b for a, b in itertools.product(weights.values(), repeat=2)]
                self.assertAlmostEqual(sum(joint), 1)
                self.assertAlmostEqual(sum(map(abs, joint)), study.variation(bridge.mean_sign, odd) ** 2)
                if odd == self.lock["odd_fraction"]:
                    self.assertAlmostEqual(sum(map(abs, joint)), row["variation"] ** 2)
        self.assertAlmostEqual(study.variation(1.0, 1.0), 1)
        self.assertGreater(self.base["rows"][0]["variation"], 1.5)

    def test_shell_translation(self):
        # Independent cylindrical integral with the bridge offset along the z axis.
        a, b = self.base["shell_A"]
        unit = study.coefficients(100, [a, b], 0, 0, 1)
        self.assertEqual(unit["estimator"], 3 * unit["classical"])
        for shift in (0, 1, 7, 21):

            def slice_area(z, shift=shift):
                return math.pi * sum(
                    sign * max(radius**2 - (z - shift) ** 2, 0) for sign, radius in [(1, b), (-1, a)]
                )

            c = b + shift
            integral = quad(slice_area, -c, c, points=[shift - b, shift - a, shift + a])[0]
            self.assertAlmostEqual(integral / (2 * study.fluid.MOLAR), unit["classical"], places=10)

    def test_adverse_shifts_and_common_factor(self):
        factors = study.coefficients(100, [2, 3], -50, 0, 1)
        self.assertEqual(study.bounds(100, factors, 1, 0)["estimator"]["rotation"], 0)
        self.assertEqual(study.bounds(100, factors, 0, 0)["path"]["B2"], 0)
        for row in self.base["rows"]:
            t, floor, d = row["T_K"], row["floor_K"], row["max_rotation_K"]
            # Larger synthetic changes make loss of the exponential cross term detectable.
            g, h = 15, 8
            bound = study.bounds(t, row["factors"], g, h)["classical"]
            volume = study.coefficients(t, self.base["shell_A"], 0, 0, 1)["classical"]
            for f, s, q, swap in itertools.product([0, 1 / 64, 0.5, 1], [-1, 1], [-1, 1], [0, 1]):
                u, v = floor + swap * d, floor + (1 - swap) * d

                def shift(x, y, f=f, t=t):
                    return math.exp(-(x + f * y) / t) - math.exp(-x / t)

                gas = shift(v, s * g + q * h)
                contrast = gas - shift(u, s * g)
                for metric, delta in [("B2", gas), ("rotation", contrast)]:
                    self.assertLessEqual(volume * abs(delta), f * bound[metric] + 1e-12)
                    if f == 1 and s == q == -1 and swap == 1:
                        self.assertAlmostEqual(volume * abs(delta), bound[metric], places=11)

    def test_thresholds_and_refusals(self):
        for base, point in zip(self.base["rows"], self.points["rows"], strict=True):
            for row in (base, point):
                for metric, scale in row["scale_to_margin"].items():
                    value = study.bounds(
                        row["T_K"], base["factors"], row["ground_cap_K"] * scale, row["thermal_cap_K"] * scale
                    )["estimator"][metric]
                    self.assertAlmostEqual(value, base["margins"][metric], places=11)
        f = study.coefficients(100, [1, 2], 0, 0, 1)
        self.assertIsNone(study.threshold(100, f, 1, 0, "rotation", 1))
        self.assertEqual(study.threshold(100, f, 1, 1, "B2", -1), 0)
        for bad in (0, -0.1, 1.01, math.inf, math.nan):
            self.assertRaises(DomainError, study.variation, bad, 0.75)
        self.assertRaises(DomainError, study.coefficients, 300, [2, 1], 0, 0, 1)
        self.assertRaises(DomainError, study.bounds, 100, f, 1, -1)
        self.assertRaises(DomainError, study.threshold, 100, f, 1, 0, "other", 1)

    def test_direct_cell_challenge(self):
        a, b = score.hydrogen_polar_radius()
        c, _, d = score.hydrogen_sparse_trial()
        for i in range(7):
            values = [
                abs(x[i][2] - y[i][2])
                for x, y in [
                    *zip(a["coarse_K"], b["direct_coarse_K"], strict=True),
                    *zip(c["original_K"], d["direct_K"], strict=True),
                ]
            ]
            self.assertEqual(len(values), self.points["poses"])
            j = max(0, i - 1)
            key = "thermal_cap_K" if i else "ground_cap_K"
            self.assertEqual(max(values), self.points["rows"][j][key])
            self.assertEqual(sum(x > self.base["rows"][j][key] for x in values), self.points["violations"][i])
        self.assertEqual(self.points["violations"], [9, 6, 6, 6, 6, 6, 6])
        self.assertEqual(self.base, study.evaluate())
        self.assertEqual(self.points, study.pointwise())
        self.assertTrue(all(self.points["checks"].values()))


if __name__ == "__main__":
    unittest.main()

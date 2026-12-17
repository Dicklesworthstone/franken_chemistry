"""Independent checks on conditional free-energy examples. No measured inputs."""

import sys
import unittest
from math import fsum, log, prod
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_twins as twins
from thermal_estimates import DomainError

T = twins.T_STAR
TERMS = ({"entropy": 9000}, {"heat": 10000}, {"transverse": 9000})


class TestTwins(unittest.TestCase):
    def test_binary_face_and_trace_insertion(self):
        for i in range(3):
            n = [2, 3, 4]
            n[i] = 0
            g, h, mu = twins.shifts(n, T, entropy=9000)
            self.assertEqual((g, h), (0, 0))
            self.assertGreater(mu[i], 0)
            self.assertEqual(sum(mu), mu[i])
        self.assertEqual(twins.shifts((1, 1, 5), T, transverse=9000)[2], (0, 0, 0))

    def test_extensive_derivatives_and_euler(self):
        n = [0.31, 0.24, 0.08]
        for term in TERMS:
            for temp in (T, T + 12):
                g, _, mu = twins.shifts(n, temp, **term)
                self.assertAlmostEqual(g * sum(n), sum(a * b for a, b in zip(n, mu, strict=True)), places=10)
                for i in range(3):
                    def extensive(step, i=i, temp=temp, term=term):
                        w = n.copy()
                        w[i] += step
                        return sum(w) * twins.shifts(w, temp, **term)[0]

                    eps = 1e-6
                    self.assertAlmostEqual(mu[i], (extensive(eps) - extensive(-eps)) / (2 * eps), places=5)

    def test_temperature_derivative_at_fixed_composition(self):
        n = (4, 3, 1)
        eps = 0.01
        for term in TERMS:
            g, h, _ = twins.shifts(n, T, **term)
            left, right = (twins.shifts(n, t, **term)[0] for t in (T - eps, T + eps))
            self.assertAlmostEqual(h, g - T * (right - left) / (2 * eps), places=7)
            self.assertEqual(twins.shifts(n, T + 10, **term)[1], h)
        self.assertEqual(twins.shifts(n, T, heat=10000)[2], (0, 0, 0))
        self.assertEqual(twins.shifts(n, T, heat=10000)[1], 10000 * 12 / 512)

    def test_exact_curvature_threshold(self):
        # Independent cross terms, including all placements of the sharp equality case.
        for n in [(1, 1, 2), (4, 1, 6), (1, 2, 1000), (3, 9, 5)]:
            x = [w / sum(n) for w in n]
            for v in ((1, -1, 0), (0, -1, 1), (2, -3, 1)):
                ideal = twins.mw.R * T * sum(b * b / a for a, b in zip(x, v, strict=True))
                cross = 2 * sum(x[i] * v[i - 1] * v[i - 2] for i in range(3))
                calc = twins.curvature(n, v, T, 18000)
                self.assertGreater(calc, 0)
                self.assertAlmostEqual(calc, ideal + 18000 * cross, places=7)
        for i in range(3):
            n = [1, 1, 1]
            n[i] = 2
            v = [1, 1, 1]
            v[i], v[i - 1] = 0, -1
            self.assertAlmostEqual(twins.curvature(n, v, T, twins.SHARP_LIMIT), 0, places=9)
            self.assertLess(twins.curvature(n, v, T, twins.SHARP_LIMIT + 1), 0)

    def test_above_limit_demixing_really_lowers_g(self):
        def energy(d, k):
            x = (0.25 + d, 0.25 - d, 0.5)
            return twins.mw.R * T * fsum(y * log(y) for y in x) + k * prod(x)

        for k in (18000, 19000):
            midpoint_gap = (energy(0.01, k) + energy(-0.01, k)) / 2 - energy(0, k)
            self.assertEqual(midpoint_gap < 0, k > twins.SHARP_LIMIT)

    def test_different_actions_and_identical_observations(self):
        result = twins.compare((0.33, 0.24, 0.08), 100, 140)
        for row in result["phase_witnesses"]:
            self.assertLess(row["solid_minus_liquid_J_mol"], 0)
            self.assertEqual(row["homogeneous_heat_shift_J_mol"], 0)
        self.assertGreater(result["heat_witness"]["homogeneous_heat_J_g"]["shift"], 1)
        self.assertFalse(result["admitted"])
        self.assertEqual(result["grants"], [])
        self.assertFalse(twins.separator(-20, 10)["disjoint_at_supplied_error"])
        self.assertTrue(twins.separator(-20, 9)["disjoint_at_supplied_error"])

    def test_refuse_unsupported_conclusions(self):
        for fn, args in [(twins.shifts, ((0, 0, 0), T)), (twins.shifts, ((1, -1, 2), T)),
                         (twins.curvature, ((1, 2, 3), (1, 1, 1), T, 9000)),
                         (twins.curvature, ((1, 0, 3), (1, 0, -1), T, 9000)),
                         (twins.compare, ((1, 1, 1), 100, 10000)), (twins.separator, (100, -1))]:
            with self.subTest(args=args), self.assertRaises(DomainError):
                fn(*args)


if __name__ == "__main__":
    unittest.main()

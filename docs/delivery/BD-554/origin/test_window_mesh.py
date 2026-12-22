"""Independent angular interpolation and separable Boltzmann traces for the finite hydrogen correction."""

import math
import sys
import unittest
from pathlib import Path

import numpy as np
from scipy.interpolate import PchipInterpolator

sys.path.insert(0, str(Path(__file__).resolve().parent))
import fluid
import surface
import well_predict
import window_mesh as mesh
import window_paths as paths


def interpolated(grid, poses, a, b, twist):
    """Tensor Lagrange interpolation of twist Fourier coefficients in squared tilts."""
    lo, hi = poses[0][0], poses[-1][0]

    def low(x):
        return (hi**2 - x**2) / (hi**2 - lo**2)

    x, y = low(a), low(b)
    parts = (x * y, x * (1 - y) + y * (1 - x), (1 - x) * (1 - y))
    z = math.sqrt((1 - a**2) * (1 - b**2))
    answer = 0.0
    for j, weight in enumerate(parts):
        for k in range(3):
            s, t, phi, _ = poses[3 * j + k]
            norm = math.sqrt((1 - s**2) * (1 - t**2))
            first = math.cos(twist) * math.cos(phi) * a * b * z / (s * t * norm)
            second = math.cos(2 * twist) * math.cos(2 * phi) * (z / norm) ** 2
            answer += weight * grid[3 * j + k] * (1 + 2 * (first + second)) / 3
    return answer


class Angles(unittest.TestCase):
    def setUp(self):
        self.poses = [list(row) for row in surface.orientations(2, 3)]
        self.mapping = mesh.Map(self.poses)

    def test_independent_cardinal_at_nodes_and_poles(self):
        data = np.array([-3.0, 0.0, 2.0, 0.6, 1.1, -1.4, 5.0, -0.7, 3.3])
        cases = self.poses + [
            [a, b, phi, 1] for a in (0, 0.49, 1) for b in (0, 0.93, 1) for phi in (0, 0.8, math.pi)
        ]
        u, v, axis, _ = well_predict.directions(cases)
        m = self.mapping.weights(u, v, axis)
        direct = [interpolated(data, self.poses, *pose[:3]) for pose in cases]
        np.testing.assert_allclose(m["I"] @ data, direct, rtol=0, atol=1e-13)
        np.testing.assert_allclose(m["I"][:9], np.eye(9), rtol=0, atol=1e-13)
        self.assertGreater(np.max(abs(m["P"][:9] @ data - data)), 1)
        for name in ("I", "P"):
            for args in ((-u, v, axis), (u, -v, axis), (v, u, axis), (v, u, -axis)):
                np.testing.assert_allclose(self.mapping.weights(*args)[name], m[name], rtol=0, atol=1e-13)

    def test_split_means_and_exact_five_products(self):
        u, v, axis, weights = well_predict.directions(self.poses)
        reduced = well_predict.harmonics(u, v, axis)
        np.testing.assert_allclose(self.mapping.projected @ reduced, reduced, atol=1e-13)
        for order, size in ((8, 3264), (12, 10800)):
            maps, q = mesh.quadrature(self.mapping, order)
            self.assertEqual(q.shape, (size,))
            for m in maps.values():
                np.testing.assert_allclose(q @ m, weights, rtol=0, atol=1e-13)
                np.testing.assert_allclose(m.sum(axis=1), 1, rtol=0, atol=1e-13)

    def test_exact_separable_mixed_angular_integrals(self):
        # Each rotor contributes exp(-a u²) with u either continuous or fixed in its cell.
        # Integrate it with erf before squaring the one-rotor trace.
        knots = mesh.gas.R
        t = 120.0
        field = np.array([a * a + b * b for a, b, _, _ in self.poses])[:, None] * np.ones_like(knots)
        u, d = 0.73, 0.42
        spline = PchipInterpolator(knots, field * (t * u), axis=1)
        result = mesh.classical(knots, spline, field * (t * d), t, mesh.quadrature(self.mapping, 8), 32)
        nodes, weights = np.polynomial.legendre.leggauss(4)
        radii = paths.EDGES
        volume = 2 * math.pi * np.diff(radii**3) / (3 * fluid.MOLAR)

        def moment(constant, smooth):
            def integral(x):
                if not smooth:
                    return x
                return math.sqrt(math.pi) * math.erf(x * math.sqrt(smooth)) / (2 * math.sqrt(smooth))

            start = value = 0
            for x, length in zip(nodes[2:], weights[2:], strict=True):
                value += math.exp(-constant * x**2) * (integral(start + length) - integral(start))
                start += length
            return value**2

        for pair, got in result["linear"].items():
            base = u if pair[0] == "C" else 0
            shift = d if pair[1] == "C" else 0
            expected = moment(base, u - base) - moment(base + shift, u - base + d - shift)
            np.testing.assert_allclose(got, volume * expected, rtol=1e-11, atol=1e-12)

    def test_invalid_geometry_and_rule(self):
        u, v, axis, _ = well_predict.directions(self.poses)
        for bad in (u[1:], u * 0.95, u * np.nan):
            with self.assertRaises(ValueError):
                self.mapping.weights(bad, v, axis)
        with self.assertRaises(ValueError):
            mesh.Map(self.poses[::-1])
        with self.assertRaises(ValueError):
            mesh.quadrature(self.mapping, 5)

    def test_odd_twist_against_closed_integral(self):
        # The cell multiplier has signs +, 0, - across the three twists.
        # Integral of a sqrt(1-a²) on [0,1] is 1/3. Its product with the
        # second tilt and the signed cosine integral gives sqrt(3)/(9 pi).
        signs = np.tile([1, 0, -1], 3)
        values = np.array(
            [a * b * math.sqrt((1 - a * a) * (1 - b * b)) * math.cos(phi) for a, b, phi, _ in self.poses]
        )

        def error(rule):
            maps, volume = rule
            value = volume @ ((maps["C"] @ signs) * (maps["I"] @ values))
            return abs(value - math.sqrt(3) / (9 * math.pi))

        for n in (8, 12):
            self.assertGreater(error(mesh.quadrature(self.mapping, n)), 1e-7)
            self.assertLess(error(mesh.quadrature(self.mapping, n, polar=True)), 1e-12)
        self.assertLess(error(mesh.independent_rule(self.mapping)), 1e-12)


if __name__ == "__main__":
    unittest.main()

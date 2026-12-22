"""Brute force checks of seven interval mixtures and all shared-knot perturbations."""

import sys
import unittest
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import exterior_gas as gas
import window_panels as panels
from study import DomainError


class Interpolation(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        rng = np.random.default_rng(5542141)
        cls.r = np.vstack([rng.uniform(2.1, 7.1, (7, 16)), np.tile(gas.R, 2)])
        cls.cells = rng.integers(0, 9, cls.r.shape)
        cls.u = rng.uniform(-0.4, 2, cls.r.shape)
        cls.u[1, 1] = np.inf
        cls.u[5, 8] = np.inf
        cls.w = rng.normal(size=8)
        cls.g = rng.uniform(-12, 10, (9, 8))
        cls.e = rng.uniform(0, 0.2, (9, 8))
        cls.p = panels.Panels(cls.r, cls.cells, 100, cls.g, cls.e)
        cls.result = panels.path(cls.p, cls.u, cls.w)
        cls.direct = panels.single(cls.p, np.broadcast_to(cls.w[:, None], cls.r.shape))

    def brute(self, blend, node):
        # Compute the two formulae directly, including the boundary at 6.70.
        x = np.zeros_like(self.r)
        grid = self.g + self.e * node
        for k, (lo, hi) in enumerate(zip(gas.R[:-1], gas.R[1:], strict=True)):
            mask = (self.r >= lo) & (self.r < hi)
            r = self.r[mask]
            left, right = grid[self.cells[mask], k], grid[self.cells[mask], k + 1]
            a = (1 / r - 1 / lo) / (1 / hi - 1 / lo)
            s = ((1 - a) * left * lo**6 + a * right * hi**6) / r**6
            linear = left + (r - lo) / (hi - lo) * (right - left)
            x[mask] = ((1 - blend[k]) * s + blend[k] * linear) / 100
        c = ((self.r >= 4.55) & (self.r < 6.7)).astype(float) - ((self.r >= 2.4) & (self.r < 2.7))
        m = x.mean(axis=1)
        # A separate quadrature avoids using switch_average in the oracle.
        t, w = np.polynomial.legendre.leggauss(8)
        f = np.exp(-m[:, None] * (1 + t) / 2) @ w / 2
        raw = np.exp(-self.u.mean(axis=1)) * f * (x * c).mean(axis=1)
        control = (np.exp(-self.u) * c * (1 - np.exp(-x))).mean(axis=1)
        return self.w @ (raw - control), self.w @ (c * (1 - np.exp(-x))).sum(axis=1)

    def test_every_vertex_and_exact_knots(self):
        for i, blend in enumerate(panels.VERTICES):
            self.assertEqual(i, sum(2**k for k, x in enumerate(blend) if x))
            self.assertEqual(panels.weights(blend)[i], 1)
            direct = self.brute(blend, 0)
            self.assertAlmostEqual(self.result.values[i], direct[0], places=13)
            self.assertAlmostEqual(self.direct.values[i], direct[1], places=13)
        for trace in (self.result, self.direct):
            trace.verify()

    def test_blends_and_shared_nodes_stay_inside_both_remainders(self):
        rng = np.random.default_rng(135)
        for _ in range(35):
            h = rng.random(7)
            p = panels.weights(h)
            self.assertAlmostEqual(p.sum(), 1)
            self.assertTrue((p >= 0).all())
            a = rng.choice([-1, 1], (9, 8))
            center = self.brute(h, 0)
            shifted = self.brute(h, a)
            for j, trace in enumerate((self.result, self.direct)):
                linear = (np.r_[1.0, h] @ trace.gradient) @ a.ravel()
                self.assertLessEqual(abs(center[j] - p @ trace.values), trace.chord + 1e-14)
                self.assertLessEqual(abs(shifted[j] - center[j] - linear), trace.remainder + 1e-14)

    def test_midpoint_directional_derivatives(self):
        h = np.full(7, 0.5)
        g = np.r_[1.0, h]
        for j, trace in enumerate((self.result, self.direct)):
            for k, unit in enumerate(np.eye(72)):
                e = unit.reshape(9, 8) * 1e-3
                slopes = (self.brute(h, e)[j] - self.brute(h, -e)[j]) / 0.002
                self.assertAlmostEqual(slopes, g @ trace.gradient[:, k], places=10)

    def test_zero_change_core_and_refusals(self):
        grid = np.zeros_like(self.g)
        p = panels.Panels(self.r, self.cells, 100, grid, grid)
        zero = panels.path(p, self.u, self.w)
        self.assertFalse(zero.values.any())
        self.assertEqual(zero.verify(), (0, 0))
        self.assertEqual(zero.chord + zero.remainder, 0)
        self.assertRaises(DomainError, panels.path, p, self.u, -np.ones(7))
        self.assertRaises(DomainError, panels.Panels, self.r, self.cells, 100, grid, -self.e)
        self.assertRaises(DomainError, panels.weights, np.ones(7) + 1e-5)
        self.assertRaises(DomainError, panels.weights, np.full(7, np.nan))
        zero.probes[2] = 1e-7
        self.assertRaises(DomainError, zero.verify)


if __name__ == "__main__":
    unittest.main()

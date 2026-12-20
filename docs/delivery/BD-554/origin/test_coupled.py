"""Quantum rotor checks independent of fluid data, including finite-slice diagonalization."""

import math
import sys
import unittest
from pathlib import Path

import numpy as np
from scipy.special import gammaln, lpmv

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import angular
import coupled
import hydrogen
import nuclear
import rotor_paths
import score
import triangle
from study import DomainError


def field_trace(t, slices, strength, limit):
    """Independent spherical harmonic trace in the field U/kT = strength P₂(cos θ).

    Axial symmetry preserves m. Exponentiate the half-step kinetic operator in J
    space and project the Boltzmann factor by Gauss-Legendre quadrature. Count ±m.
    """
    x, w = np.polynomial.legendre.leggauss(80)
    w *= np.exp(-strength * (3 * x**2 - 1) / (2 * slices))
    result = np.zeros(2)
    free = np.zeros(2)
    for m in range(limit + 1):
        j = np.arange(m, limit + 1)
        norm = np.sqrt((2 * j + 1) / 2 * np.exp(gammaln(j - m + 1) - gammaln(j + m + 1)))
        basis = lpmv(m, j[:, None], x[None, :]) * (norm * np.exp(-t * j * (j + 1) / (2 * slices)))[:, None]
        for parity in range(2):
            mask = j % 2 == parity
            if not mask.any():
                continue
            a = basis[mask]
            eig = np.linalg.eigvalsh((a * w) @ a.T)
            count = 1 if m == 0 else 2
            result[parity] += count * (eig**slices).sum()
            free[parity] += count * np.exp(-t * j[mask] * (j[mask] + 1)).sum()
    return result / free


class Rotor(unittest.TestCase):
    def within_sampling(self, obs, reference):
        samples = np.array(obs)
        self.assertLess(
            abs(samples.mean() - reference), 5 * samples.std(ddof=1) / math.sqrt(len(samples)) + 0.0001
        )

    def test_kernel(self):
        x, w = np.polynomial.legendre.leggauss(180)
        for t in (0.003, 0.012, 0.11, 0.425):
            k = rotor_paths.Midpoint(t)
            y = np.linspace(-1, 1, 32001)
            expected = np.polynomial.legendre.legval(y, rotor_paths.spectrum(t))
            self.assertLess(np.max(abs(k.density(y) - expected)) / k.top, 2e-7)
            # A normalized free heat kernel and its semigroup at both poles.
            pdf = k.density(x)
            self.assertAlmostEqual(w @ pdf / 2, 1, delta=1e-6)
            c = rotor_paths.spectrum(2 * t)
            for sign in (1, -1):
                exact = np.polynomial.legendre.legval(sign, c)
                self.assertAlmostEqual(w @ (pdf * k.density(sign * x)) / 2, exact, delta=1e-6 * c.sum())

    def test_midpoint_law(self):
        time = 0.83
        bridge = rotor_paths.Bridge(time, 8)
        rng = np.random.default_rng(1092)
        axes, sign = bridge.draw(8192, rng)
        self.assertGreater((sign < 0).sum(), 500)
        np.testing.assert_allclose(triangle.dot(axes[:, 0], axes[:, 0]), 1, atol=1e-13)
        np.testing.assert_allclose(np.linalg.norm(axes, axis=2), 1, rtol=0, atol=1e-13)
        self.within_sampling(sign, bridge.mean_sign)
        c = rotor_paths.spectrum(time / 2)
        x, w = np.polynomial.legendre.leggauss(60)
        dot = triangle.dot(axes[:, 0], axes[:, 4])
        for s in (1, -1):
            v = w * np.polynomial.legendre.legval(x, c) * np.polynomial.legendre.legval(s * x, c)
            self.within_sampling(dot[sign == s] ** 2, v @ (x * x) / v.sum())
        self.within_sampling(bridge.weight(sign, 1), 1)

    def test_even_odd_field_trace(self):
        time = 0.84
        slices = 16
        strength = 2.0
        exact = field_trace(time, slices, strength, 24)
        np.testing.assert_allclose(exact, field_trace(time, slices, strength, 32), rtol=1e-10)
        np.testing.assert_allclose(field_trace(time, slices, 0, 24), 1, rtol=1e-11)
        bridge = rotor_paths.Bridge(time, slices)
        rng = np.random.default_rng(112)
        values = []
        for _ in range(8):
            axes, sign = bridge.draw(4096, rng)
            u = strength * (3 * axes[:, :, 2] ** 2 - 1) / 2
            shift = np.expm1(-u.mean(axis=1))
            values.append([1 + bridge.weight(sign, frac) * shift for frac in (0, 1, 0.75)])
        for col, reference in zip(
            np.concatenate(values, axis=1), [*exact, exact @ [0.25, 0.75]], strict=True
        ):
            self.within_sampling(col, reference)

    def test_unresolved_domain(self):
        for t in [0, -1, True, 2, math.nan]:
            self.assertRaises(DomainError, rotor_paths.Bridge, t)
        for n in [0, True, 12, 256]:
            self.assertRaises(DomainError, rotor_paths.Bridge, 0.84, n)
        bridge = rotor_paths.Bridge(0.84)
        for fraction in [-1, 1.1, True, None]:
            self.assertRaises(DomainError, bridge.weight, 1, fraction)


class Interaction(unittest.TestCase):
    def test_scalar_control_and_limits(self):
        rng = np.random.default_rng(742)
        r, axis, weight = coupled.separation(rng, 512, 0.7)
        a, b = (triangle.unit_vectors(rng.random((r.size, 2))) for _ in range(2))
        radii = np.array([1.8, 3.0, 6.5, 19.0])
        energies = np.broadcast_to([2000, -40, -1, 0.0], (24, 4))
        ordinary = angular.Surface(radii, energies, 3, 4)
        smooth = angular.Surface(radii, energies, 3, 4, smooth=True)
        for s in (ordinary, smooth):
            u = s.energy(r.ravel(), a, b, axis)
            np.testing.assert_allclose(u, s.energy(r.ravel(), -b, a, -axis), rtol=1e-11, atol=1e-10)
            np.testing.assert_allclose(u, s.energy(r.ravel(), b, a, axis), rtol=1e-11, atol=1e-10)
            reference = ordinary.spline(r.ravel().clip(1.8, 19.0))[0]
            expected = np.where(r.ravel() < 1.8, np.inf, np.where(r.ravel() >= 19, 0.0, reference))
            np.testing.assert_allclose(u, expected, rtol=1e-12, atol=1e-10)
            np.testing.assert_allclose(
                weight @ coupled.gap(u.reshape(r.shape) / 100),
                weight @ coupled.gap(expected.reshape(r.shape) / 100),
                atol=1e-12,
            )
        self.assertAlmostEqual(ordinary.classical(100), smooth.classical(100), places=10)
        np.testing.assert_array_equal(coupled.gap(np.zeros_like(r)), 0)
        self.assertAlmostEqual(nuclear.scale(2, 100) / nuclear.scale(2, 400), 2)
        self.assertAlmostEqual(nuclear.scale(2, 100) / nuclear.scale(8, 100), 2)

    def test_original_angular_cells_and_reversal(self):
        _, mesh = coupled.surfaces()
        rng = np.random.default_rng(2833)
        a, b, d = (triangle.unit_vectors(rng.random((2000, 2))) for _ in range(3))
        r = rng.uniform(1.8, 19, len(a))
        for s in mesh.values():
            u = s.energy(r, a, b, d)
            for x, y, z in ((-a, b, d), (a, -b, d), (b, a, -d), (a, b, -d)):
                np.testing.assert_allclose(u, s.energy(r, x, y, z), rtol=1e-12, atol=1e-10)
        fine = mesh["cells"]
        idx = triangle.cells(a, b, d, *triangle.angular_bins(3, 4))
        np.testing.assert_allclose(
            fine.energy(r, a, b, d), fine.spline(r)[idx, np.arange(len(a))], atol=1e-10
        )
        self.assertAlmostEqual(
            fine.classical(100), score.load_diagnostic("virial.json")["H2"]["composite"]["full"][0]
        )
        self.assertRaises(DomainError, angular.Surface, hydrogen.RADII, np.ones((9, 26)), 2, 3, smooth=True)

    def test_contrast(self):
        self.assertFalse(coupled.contrast(np.full(8, 0.05))["resolved_change"])
        self.assertFalse(coupled.contrast(np.array([1.0, -2.0] * 4))["resolved_change"])
        self.assertTrue(coupled.contrast(np.full(8, -0.15))["resolved_change"])
        self.assertRaises(DomainError, coupled.summary, np.zeros(7))


if __name__ == "__main__":
    unittest.main()

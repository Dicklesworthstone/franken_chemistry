"""Perturb exact electronic inputs, including opposing node changes and cancellation at zero."""

import itertools
import math
import sys
import unittest
from pathlib import Path

import numpy as np
from scipy.integrate import quad

sys.path.insert(0, str(Path(__file__).resolve().parent))
import exterior_gas as gas
import score
import window_check
import window_noise as noise
import window_paths as paths
from study import DomainError


class Coefficients(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        data = score.load_diagnostic(gas.ARCHIVE)
        cls.grid = np.array(data["D_K"])
        cls.e = np.array(data["noise_K"])
        radii = [0.0, 2.4, 2.57, 2.7, 2.77, 2.99, 3.42, 3.96, 4.55, 4.83, 5.1, 6.1, 6.699, 6.7, 7.7, 19.0]
        cls.r = np.array([np.roll(radii, i + 2) for i in range(9)])
        cls.cells = np.broadcast_to(np.arange(9)[:, None], cls.r.shape)
        cls.u = np.cos(cls.r)
        cls.u[2, 3] = np.inf
        cls.w = np.array([1.3, -0.9, 0.2, 0.6, -0.2, 0.9, -1.1, 1.0, 0.7])

    def test_stable_coupling_derivative(self):
        x = np.array([-2.0, -0.1, -0.099, -1e-5, -1e-17, 0.0, 1e-17, 0.099, 0.1, 0.5, 2.0])
        for v, y in zip(x, noise.derivative(x), strict=True):
            target = quad(lambda u, v=v: -u * math.exp(-u * v), 0, 1)[0]
            self.assertAlmostEqual(y, target, delta=2e-15)

    def test_coefficient_map_and_adjoint(self):
        for method in gas.METHODS:
            inputs = noise.Inputs(self.r, self.cells, 100, method, self.grid, self.e)
            bands, d = paths.perturbations(self.r, self.cells, self.grid, self.e, method)
            np.testing.assert_array_equal(inputs.c, np.array([-1, 0, 1, 1, 0])[bands])
            np.testing.assert_allclose(inputs.x, d[1] / 100, rtol=0, atol=1e-15)
            np.testing.assert_allclose(inputs.e, (d[2] - d[0]) / 200, rtol=0, atol=1e-16)
            z = np.sin(self.r)
            grad = inputs.gradient(z)
            for index, vec in enumerate(np.eye(72)):
                np.testing.assert_allclose(
                    grad[index], (inputs.interpolate(vec * self.e.ravel()) * z).sum(), rtol=0, atol=1e-18
                )
        for t, method in ((0, "scaled"), (math.nan, "scaled"), (100, "spline")):
            with self.assertRaises(DomainError):
                noise.Inputs(self.r, self.cells, t, method, self.grid, self.e)

    def reference(self, grid, method):
        band, d = paths.perturbations(self.r, self.cells, grid, self.e, method)
        gap, direct, anchor = paths.split(self.u, d / 100, band, self.w)

        def contrast(a):
            return a[2] + a[3] - a[0]

        return np.array([contrast(direct), contrast(anchor), contrast(gap[1]) - contrast(direct)])

    def test_directional_and_box_errors_against_direct_switch(self):
        rng = np.random.default_rng(2130)
        shifts = rng.choice([-1.0, 1.0], size=(50, 72))
        for method in gas.METHODS:
            inputs = noise.Inputs(self.r, self.cells, 100, method, self.grid, self.e)
            terms = noise.path_terms(inputs, self.u, self.w)
            center = self.reference(self.grid, method)
            np.testing.assert_allclose([t.values[1] for t in terms], center, rtol=0, atol=2e-16)
            for index in range(72):
                direction = np.eye(72)[index].reshape(9, 8) * self.e
                up = self.reference(self.grid + direction * 0.01, method)
                down = self.reference(self.grid - direction * 0.01, method)
                np.testing.assert_allclose(
                    [t.gradient[index] for t in terms], (up - down) / 0.02, rtol=0, atol=1e-14
                )
            for shift in [*shifts, *(np.sign(t.gradient) for t in terms)]:
                truth = self.reference(self.grid + shift.reshape(9, 8) * self.e, method)
                for value, t in zip(truth, terms, strict=True):
                    self.assertLessEqual(abs(value - t.values[1] - shift @ t.gradient), t.remainder + 1e-16)


class Margins(unittest.TestCase):
    def test_joint_margins_from_independent_block_statistics(self):
        study = noise.archived()
        primary = window_check.archived()
        self.assertTrue(study["passed"])
        self.assertEqual(study["registration"], "fc-bd-001-ewjc3 #2130")
        losses, unresolved = [], []
        count = 0
        for row, base in zip(study["rows"], primary["rows"], strict=True):
            self.assertEqual(row["T_K"], base["T_K"])
            self.assertLess(row["max_error"], 1e-10)
            for model, method in itertools.product(("native", "transfer"), ("scaled", "linear")):
                ref = base[model][method]
                for label, case in row[model][method].items():
                    count += 1
                    actual = (
                        ref["scenarios"]["signed"]["quantum"]["outer_minus_inner"]
                        if label == "controlled"
                        else ref["raw64"]["outer_minus_inner"][label]
                    )
                    for key in ("mean", "SE"):
                        self.assertAlmostEqual(case[key], actual[key], delta=1e-15)
                    nominal = abs(actual["mean"]) - 3 * actual["SE"]
                    self.assertAlmostEqual(case["margin"], nominal, delta=1e-15)
                    coeff = np.array(case["mean_coefficients"])
                    self.assertEqual(coeff.shape, (9, 8))
                    loss = math.fsum(map(abs, coeff.flat))
                    self.assertAlmostEqual(case["mean_loss"], loss, delta=1e-15)
                    self.assertGreaterEqual(case["nonlinear_loss"], 0)
                    self.assertGreaterEqual(case["SE_loss"], 0)
                    lower = nominal - loss - 3 * case["SE_loss"] - case["nonlinear_loss"] - 1e-12
                    self.assertAlmostEqual(case["lower_margin"], lower, delta=1e-15)
                    if lower > 0:
                        self.assertEqual(case["status"], "retained")
                    elif nominal <= 0:
                        self.assertEqual(case["status"], "unresolved_at_center")
                        unresolved.append((row["T_K"], model, method, label))
                    else:
                        self.assertEqual(case["status"], "lost_margin")
                        corner = case["corner"]
                        shifts = np.array(corner["unit_shifts"])
                        self.assertEqual(shifts.shape, (9, 8))
                        self.assertLessEqual(np.max(abs(shifts)), 1)
                        z = np.array(corner["linear_blocks"])
                        self.assertAlmostEqual(
                            z.mean(), actual["mean"] + np.sum(shifts * coeff), delta=1e-15
                        )
                        upper = (
                            case["direction"] * z.mean()
                            - 3 * z.std(ddof=1) / math.sqrt(8)
                            + case["nonlinear_loss"]
                            + 1e-12
                        )
                        self.assertAlmostEqual(corner["upper_margin"], upper, delta=1e-15)
                        self.assertLess(upper, 0)
                        losses.append((row["T_K"], model, method, label))
        self.assertEqual(count, 96)
        self.assertEqual(unresolved, [(250, "transfer", "scaled", k) for k in ("controlled", "direct")])
        self.assertEqual(
            losses, [(300, "transfer", "scaled", "anchor"), (300, "transfer", "linear", "direct")]
        )

    @staticmethod
    def samples(z, g, r):
        data = []
        for x, coeff, rem in zip(z, g, r, strict=True):
            row = np.zeros(72)
            row[: len(coeff)] = coeff
            data.append(noise.Response(np.array([x - row.sum(), x, x + row.sum()]), row, rem))
        return data

    def test_loss_bounds_all_shared_corners_including_block_noise(self):
        z = np.linspace(1.0, 1.2, 8)
        g = np.random.default_rng(2127).normal(0, 0.03, size=(8, 3))
        r = np.linspace(0, 0.015, 8)
        stats = noise.assess(self.samples(z, g, r))
        self.assertEqual(stats["status"], "retained")
        for direction in itertools.product((-1.0, 1.0), repeat=3):
            base = z + g @ direction
            for signs in itertools.product((-1.0, 1.0), repeat=8):
                self.assertGreaterEqual(noise.margin(base + r * signs, 1), stats["lower_margin"])

    def test_statuses_and_witness(self):
        z = np.full(8, 0.15)
        g = np.array([[0.1, -0.09]] * 8)
        r = np.zeros(8)
        stats = noise.assess(self.samples(z, g, r))
        self.assertEqual(stats["status"], "lost_margin")
        corner = stats["corner"]
        self.assertEqual(corner["unit_shifts"][0][:2], [-1, 1])
        self.assertLess(corner["upper_margin"], 0)
        self.assertGreater((z - g.sum(axis=1)).min(), 0)
        self.assertGreater((z + g.sum(axis=1)).min(), 0)
        self.assertEqual(noise.assess(self.samples(z, g, r + 0.06))["status"], "inconclusive")
        self.assertEqual(noise.assess(self.samples(z * 0, g, r))["status"], "unresolved_at_center")
        bad = self.samples(z, g, r)
        with self.assertRaises(DomainError):
            noise.assess(bad[:-1])
        bad[0].values[0] += 1e-5
        with self.assertRaises(DomainError):
            noise.assess(bad)
        with self.assertRaises(DomainError):
            noise.assess(self.samples(z, g, r - 1))


if __name__ == "__main__":
    unittest.main()

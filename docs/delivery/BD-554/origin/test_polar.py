"""Check projection invariants and the retrospective polar split."""

import math
import sys
import unittest
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import polar
import score
import stretch_basis as plan
from study import DomainError


class PolarTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.lock, cls.direct = score.hydrogen_offgrid()
        cls.grid = np.array(cls.lock["orientations"][:12])
        cls.saved = score.load_diagnostic(polar.ARCHIVE)

    def test_symmetries_and_mean(self):
        a, b, *_ = np.array(plan.protocol()["orientations"]).T
        np.testing.assert_allclose(polar.features(a, b), 0, atol=1e-14)
        x, w = np.polynomial.legendre.leggauss(10)
        a, b = np.meshgrid(x, x)
        f = polar.features(a, b)
        np.testing.assert_allclose(f, polar.features(-b, a), atol=1e-14)
        np.testing.assert_allclose(f, polar.features(b, -a), atol=1e-14)
        np.testing.assert_allclose(np.einsum("i,j,ijc->c", w, w, f), 0, atol=1e-14)

    def test_independent_coefficients_and_rank(self):
        grid = self.grid[self.grid[:, 1] < 1]
        a, b = grid[:, :2].T

        def p4(x):
            return (35 * x**4 - 30 * x**2 + 3) / 8

        x = p4(a) + p4(b)
        y = p4(a) * (3 * b**2 - 1) / 2 + p4(b) * (3 * a**2 - 1) / 2
        truth = np.arange(28).reshape(2, 7, 2) - 13
        values = x[:, None, None] * truth[0] + y[:, None, None] * truth[1]
        result, condition = polar.fit(grid, values)
        self.assertLess(condition, 3)
        np.testing.assert_allclose(result, truth, atol=1e-13)
        self.assertRaises(DomainError, polar.fit, np.repeat(grid[:1], 9, axis=0), values)
        self.assertRaises(DomainError, polar.fit, self.grid[:9], values)

    def test_no_pole_leakage(self):
        for i, row in enumerate(self.direct["rows"]):
            baseline = np.asarray(self.lock["transferred_K"])[:, i]
            measured = np.asarray(row["direct_K"])
            old = self.saved["rows"][i]
            for k in (6, 10, 11):
                changed = measured.copy()
                changed[k, :, 0] += 1
                changed[k, :, 2] += 1
                new = polar.compare(self.grid, baseline, changed)
                self.assertEqual(new["coefficients_K"], old["coefficients_K"])
                self.assertNotEqual(new["halved"], old["halved"])
                for key in ("original_errors_K", "corrected_errors_K"):
                    diff = np.subtract(new[key], old[key])
                    target = np.zeros_like(diff)
                    target[[6, 10, 11].index(k)] = [-1, 0, -1]
                    np.testing.assert_allclose(diff, target, atol=1e-13)

    def test_replay_and_conditional_weights(self):
        self.assertEqual(self.saved, polar.evaluate())
        self.assertTrue(self.saved["retrospective"])
        self.assertEqual(self.saved["held"], [6, 10, 11])
        w = [self.grid[i, 3] for i in (6, 10, 11)]
        for record in self.saved["rows"]:
            for name in ("original", "corrected"):
                for t, row in enumerate(record[name + "_rms_K"]):
                    for c, value in enumerate(row):
                        errors = record[name + "_errors_K"]
                        ms = sum(weight * e[t][c] ** 2 for weight, e in zip(w, errors, strict=True)) / sum(w)
                        self.assertAlmostEqual(value, math.sqrt(ms), places=13)
            self.assertEqual(record["halved"], [True] * 7)
        self.assertEqual(self.saved["hits"], 14)


if __name__ == "__main__":
    unittest.main()

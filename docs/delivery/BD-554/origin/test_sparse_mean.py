"""Verify the five-direction correction independently of the residuals used to score it."""

import math
import sys
import unittest
from itertools import combinations
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import score
import sparse_mean as sparse
from study import DomainError


class SparseMean(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.lock, cls.result = score.hydrogen_polar_radius()
        cls.archive = score.load_diagnostic(sparse.ARCHIVE)
        cls.grid = np.array(cls.lock["orientations"][12:])
        cls.rule = sparse.quadrature(cls.grid)
        a, b, phi, cls.w = cls.grid.T
        z = np.sqrt((1 - a**2) * (1 - b**2))
        cls.x = np.column_stack(
            (np.ones(9), a**2 + b**2, a**2 * b**2, a * b * z * np.cos(phi), z**2 * np.cos(2 * phi))
        )

    def test_minimum_support_and_norm(self):
        # Uniform axes have E[a^2]=1/3. Both nonconstant Fourier modes integrate to zero.
        exact = [1, 2 / 3, 1 / 9, 0, 0]
        np.testing.assert_allclose(self.w @ self.x, exact, atol=1e-14)
        for size in range(1, 5):
            for subset in combinations(range(9), size):
                x = self.x[list(subset)].T
                self.assertGreater(np.linalg.norm(x @ np.linalg.pinv(x) @ exact - exact), 1e-8)
        possible = []
        for subset in combinations(range(9), 5):
            x = self.x[list(subset)].T
            if np.linalg.matrix_rank(x) == 5:
                weights = np.linalg.solve(x, exact)
                if min(weights) > 0:
                    possible.append((round(sum(weights**2 / self.w[list(subset)]) - 1, 12), list(subset)))
        self.assertEqual(len(possible), self.rule["candidates"])
        self.assertEqual(min(possible), (self.rule["norm_squared"], self.rule["indices"]))
        self.assertEqual(self.rule["indices"], [0, 1, 3, 5, 8])
        np.testing.assert_allclose(self.rule["weights"] @ self.x[self.rule["indices"]], exact, atol=1e-14)
        self.assertEqual((self.rule["displacements"], self.rule["full_displacements"]), (17, 30))

    def test_exact_mode_and_omitted_directions(self):
        index = self.rule["indices"]
        rng = np.random.default_rng(8234)
        prediction = rng.normal(size=(9, 7, 3))
        field = (self.x @ rng.normal(size=(5, 21))).reshape(9, 7, 3)
        target = prediction + field
        first = sparse.comparison(self.rule, self.w, prediction, target)
        np.testing.assert_allclose(first["sparse_error_K"], 0, atol=1e-13)
        for i in set(range(9)) - set(index):
            changed = target.copy()
            changed[i] += 100
            after = sparse.comparison(self.rule, self.w, prediction, changed)
            self.assertNotEqual(first["direct_K"], after["direct_K"])
            self.assertEqual(first["sparse_offset_K"], after["sparse_offset_K"])

    def test_omitted_radius(self):
        radii = [2.25, 2.70, 3.32, 4.12, 5.50, 7.70]
        weights = np.array(self.lock["weights"])
        delta = np.random.default_rng(910).normal(size=(9, 6, 2, 2, 2))
        prior = np.ones((9, 2, 2, 2))
        for i in range(1, 5):
            predicted = sparse.predict(radii, delta, prior, weights, radii[i])
            altered = delta.copy()
            altered[:, i] = np.nan
            np.testing.assert_array_equal(predicted, sparse.predict(radii, altered, prior, weights, radii[i]))
        for r in (2, 2.25, 7.7, 8, np.nan):
            self.assertRaises(DomainError, sparse.predict, radii, delta, prior, weights, r)

    def test_unresolved_inputs(self):
        self.assertRaises(DomainError, sparse.quadrature, self.grid[:8])
        self.assertRaises(DomainError, sparse.quadrature, np.tile(self.grid[:1], (9, 1)))
        for invalid in ({"indices": [0] * 5}, {"weights": [0, 0, 0, 0, 1]}, {"weights": [0.21] * 5}):
            self.assertRaises(
                DomainError, sparse.correction, self.rule | invalid, np.zeros((9, 7, 3)), np.zeros((5, 7, 3))
            )

    def test_local_from_independent_offsets(self):
        held = self.archive["rows"][-1]
        self.assertEqual(held["r_A"], 3.15)
        shift = np.subtract(self.result["direct_coarse_K"], self.lock["coarse_K"])
        trace = self.archive["local_cm3_per_mol_A"]
        self.assertEqual(trace["original"], self.result["local_cm3_per_mol_A"]["corrected"])
        scale = 2 * math.pi * held["r_A"] ** 2 * 0.602214076
        reference = self.result["local_cm3_per_mol_A"]["direct"]
        for method in ("sparse", "full"):
            if method == "sparse":
                offset = np.average(shift[self.rule["indices"]], axis=0, weights=self.rule["weights"])
                np.testing.assert_allclose(held["sparse_offset_K"], offset, atol=1e-13)
            else:
                offset = np.average(shift, axis=0, weights=self.w)
                np.testing.assert_allclose(held["original_error_K"], -offset, atol=1e-13)
            # A constant energy shift factors out of each angular partition sum.
            for j, t in enumerate(self.lock["T_K"]):
                new = []
                for k in ("ground", "rotation"):
                    total = reference[k][j] + trace["original"][k][j]
                    dx = offset[0, 2]
                    if k == "rotation":
                        total += reference["ground"][j] + trace["original"]["ground"][j]
                        dx += offset[j + 1, 2]
                    new.append(scale + (total - scale) * math.exp(-dx / t))
                self.assertAlmostEqual(trace[method]["ground"][j], new[0] - reference["ground"][j], places=12)
                self.assertAlmostEqual(
                    trace[method]["rotation"][j], new[1] - new[0] - reference["rotation"][j], places=12
                )

    def test_replay(self):
        self.assertEqual(sparse.evaluate(), self.archive)
        self.assertTrue(self.archive["retrospective"])
        self.assertFalse(self.archive["admitted"])
        self.assertFalse(self.archive["writes_to_chemdb"])
        hits = np.zeros(3, dtype=int)
        for row in self.archive["rows"]:
            old, new = abs(np.array(row["original_error_K"])), abs(np.array(row["sparse_error_K"]))
            hits += (new <= old / 2).sum(axis=0)
            np.testing.assert_array_equal(row["worse"], new > old)
        np.testing.assert_array_equal(hits, self.archive["hits"])
        self.assertEqual(self.archive["mean_target"], hits[2] >= 28)
        local = self.archive["local_cm3_per_mol_A"]
        for method in ("sparse", "full"):
            count = sum(
                2 * abs(a) <= abs(b)
                for key in ["rotation", "ground"]
                for a, b in zip(local[method][key], local["original"][key], strict=True)
            )
            self.assertEqual(local[method + "_hits"], count)
        self.assertEqual(self.archive["local_target"], local["sparse_hits"] >= 10)


if __name__ == "__main__":
    unittest.main()

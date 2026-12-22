"""Check the raw origin audit by explicitly assigning every possible first slice."""

import math
import sys
import unittest
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import score
import window_anchor as audit
import window_check
import window_noise
from study import DomainError


class Origins(unittest.TestCase):
    def test_origin_exchanges_and_direct_corners(self):
        record = score.load_diagnostic(audit.ARCHIVE)
        noise = window_noise.archived()
        primary = window_check.archived()
        self.assertEqual(audit.tests(record["rows"]), record["tests"])
        self.assertTrue(record["passed"])
        self.assertIs(record["admitted"], False)
        self.assertIs(record["writes_to_chemdb"], False)
        self.assertEqual(record["grants"], [])
        self.assertEqual(record["colour"], "Estimated")
        self.assertIs(record["post_reveal"], True)
        self.assertIs(record["numerical_only"], True)
        count, substitutions = 0, 0
        for row, study, prior in zip(record["rows"], noise["rows"], primary["rows"], strict=True):
            self.assertEqual(row["T_K"], study["T_K"])
            self.assertLess(row["max_error"], 1e-10)
            for model in ("native", "transfer"):
                for method in ("scaled", "linear"):
                    d = row[model][method]
                    stats = prior[model][method]["raw64"]["outer_minus_inner"]
                    for tag, label in (("first", "anchor"), ("direct", "direct")):
                        for k in ("mean", "SE"):
                            self.assertAlmostEqual(d[tag][k], stats[label][k], delta=1e-15)
                    for assignment in ("first", "cyclic"):
                        table = np.array(d[assignment + "_matrix"])
                        self.assertEqual(table.shape, (5, 3))
                        columns = table.sum(axis=0)
                        origins = table.sum(axis=1)
                        self.assertAlmostEqual(columns[2] - columns[0], d["direct"]["mean"], delta=1e-15)
                        self.assertAlmostEqual(origins[3] - origins[1], d[assignment]["mean"], delta=1e-15)
                    self.assertAlmostEqual(
                        math.fsum(x["mean"] for x in d["flows"].values()),
                        d["cyclic"]["mean"] - d["direct"]["mean"],
                        delta=1e-15,
                    )
                    count += int(d["direct"]["mean"] * d["cyclic"]["mean"] < 0)
                    if "substitution" in d:
                        v = d["substitution"]
                        case = study[model][method][v["target"]]
                        z = np.array(v["blocks"])
                        self.assertAlmostEqual(z.mean(), v["mean"], delta=1e-15)
                        se = z.std(ddof=1) / math.sqrt(8)
                        self.assertAlmostEqual(se, v["SE"], delta=1e-15)
                        self.assertAlmostEqual(
                            v["margin"], case["direction"] * z.mean() - 3 * se, delta=1e-15
                        )
                        self.assertLess(v["margin"], 0)
                        self.assertGreater(v["mean"] * case["mean"], 0)
                        self.assertLessEqual(v["error"], case["nonlinear_loss"] + 1e-12)
                        substitutions += 1
        self.assertEqual((count, substitutions), (3, 2))

    def test_all_rotations(self):
        groups = np.array([[0, 1, 1, 2, 3, 4], [3, 3, 2, 1, 2, 1], [1, 2, 4, 3, 1, 0]])
        x = np.array(
            [[0, -0.2, 0.2, -0.3, 0.04, 0], [0.1, 0.1, 0.2, -0.1, -0.2, -0.1], [0.1, -0.1, 0, 0.2, 0.2, 0]]
        )
        energy = np.array(
            [[0.1, 0.2, 0, 0, 0.3, 0], [0.3, -0.1, 0.5, 0.3, -0.5, 0.1], [0.2, 0.3, 0, 0, 0.2, math.inf]]
        )
        w = np.array([1.3, -0.6, 0.7])
        first, cyclic, covariance = audit.matrices(groups, x, energy, w)
        explicit = []
        for j in range(6):
            matrix = np.zeros((5, 3))
            for group, row, u, weight in zip(groups, x, energy, w, strict=True):
                mean = math.fsum(row) / 6
                f = -math.expm1(-mean) / mean if mean else 1.0
                for band, change in zip(group, row, strict=True):
                    if band in (1, 2, 3):
                        matrix[group[j], band - 1] += weight * math.exp(-math.fsum(u) / 6) * f * change / 6
            explicit.append(matrix)
        np.testing.assert_allclose(first, explicit[0], atol=1e-15)
        np.testing.assert_allclose(cyclic, np.mean(explicit, axis=0), atol=1e-15)
        self.assertAlmostEqual(
            sum(audit.contrast(m)[1] for m in explicit) / 6 - audit.contrast(first)[0], covariance
        )
        self.assertAlmostEqual(first.sum(), cyclic.sum())
        # The two inner terms of the first path cancel. Its window term survives.
        self.assertEqual(cyclic[0, 0], 0)
        self.assertGreater(abs(cyclic[0, 1]), 1e-4)

    def test_single_band_has_no_transfer(self):
        group = np.full((2, 4), 3)
        x = np.array([[0.1, -0.1, 0.2, 0.3], [-0.01, 0.02, -0.01, 0.04]])
        first, cyclic, shift = audit.matrices(group, x, x, np.array([0.3, -1]))
        np.testing.assert_array_equal(first, cyclic)
        self.assertEqual(shift, 0.0)
        self.assertEqual(np.count_nonzero(first), 1)

    def test_refuse_unpaired_or_incomplete_matrices(self):
        g = np.array([[0, 1, 2, 3, 4]])
        x = np.zeros_like(g, dtype=float)
        with self.assertRaises(DomainError):
            audit.matrices(g, x + 1, x, np.ones(1))
        with self.assertRaises(DomainError):
            audit.matrices(g, x, x, np.ones(2))
        with self.assertRaises(DomainError):
            audit.verify(np.ones((5, 3)), np.zeros((5, 3)), 0, {"direct": [0.0] * 4, "anchor": [0.0] * 5})
        with self.assertRaises(DomainError):
            audit.substitute({"corner": None, "status": "retained"}, np.ones(8))


if __name__ == "__main__":
    unittest.main()

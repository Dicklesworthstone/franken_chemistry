"""Independent checks on the finite gas, the geometry and the archived comparison."""

import math
import sys
import unittest
from pathlib import Path

import numpy as np
from scipy.integrate import quad
from scipy.stats import qmc

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import dilute as d
import matched_fluid
import score
import triangle
from study import DomainError


class Geometry(unittest.TestCase):
    def test_partition(self):
        for length in (12, 18.5, 21.5):
            for radius in (0, 2.3, length / 3):
                row = d.partition_check(length, radius)
                self.assertAlmostEqual(row["B2"], row["exact_B2"], delta=1e-10)
                self.assertAlmostEqual(row["B3"], row["exact_B3"], delta=1e-7)
                if not radius:
                    np.testing.assert_equal(row["Q_over_Vn"], [1, 1, 0.5, 1 / 6])
                else:
                    value = triangle.radial(-np.ones(900), radius / 900) / d.M**2
                    self.assertAlmostEqual(value / row["B3"], 1, delta=2e-6)
        self.assertRaises(DomainError, d.partition_check, 18.5, 7)

    def test_shells(self):
        self.assertEqual(d.shells(27, 9), [])
        self.assertEqual(d.shells(21.5, 9), [(21.5, 6)])
        self.assertEqual(d.shells(18.5, 9), [(18.5, 6), (18.5 * math.sqrt(2), 12)])
        self.assertRaises(DomainError, d.shells, 18, 9)
        self.assertRaises(DomainError, d.shells, 10, 9)
        self.assertRaises(DomainError, d.image_geometry, None, 27, 9)
        self.assertEqual(d.sphere_image(27, 9), 0)

    def test_winding_hard_sphere(self):
        # Independent integral. At distance x from the origin, intersect the
        # overlap of two balls with the solid angle subtended by the image.
        pts = qmc.Sobol(5, seed=84313).random_base2(16)
        for distance in (18.5, 21.5, math.sqrt(2) * 18.5):

            def shell(x, distance=distance):
                lens = math.pi * (36 + x) * (18 - x) ** 2 / 12
                return lens * (math.pi * x / distance) * (81 - (distance - x) ** 2)

            truth = quad(shell, distance - 9, 18)[0] / (3 * d.M**2)
            self.assertAlmostEqual(truth / d.sphere_image(distance, 9), 1, places=12)
            edges, weights = d.image_geometry(pts, distance, 9)
            for r, direction in edges:
                np.testing.assert_allclose(np.linalg.norm(direction, axis=1), 1.0, atol=2e-13)
                self.assertTrue(np.all((r > 0) & (r < 9)))
            path = sum(r[:, None] * direction for r, direction in edges)
            np.testing.assert_allclose(np.linalg.norm(path, axis=1), distance, atol=2e-13)
            self.assertAlmostEqual(weights.mean() / (3 * d.M**2 * truth), 1, delta=0.0005)


class Interaction(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.identity, cls.temp, cls.state, cls.spline, cls.weights, cls.bins, cls.direct = d.inputs()
        cls.archive = score.load_diagnostic("dilute.json")

    def test_cell_weights(self):
        limits, cells = self.bins
        w = np.diff(np.r_[0, limits, 1])
        mass = np.broadcast_to(np.outer(w, w)[:, :, None] / 4, cells.shape)
        np.testing.assert_allclose(np.bincount(cells.ravel(), mass.ravel()), self.weights, atol=1e-15)

    def test_projection_and_cutoff(self):
        points = qmc.Sobol(7, seed=84314).random_base2(12)
        n, a, b = (triangle.unit_vectors(points[:, k : k + 2]) for k in (0, 2, 4))
        r = 2.4 + 6.6 * points[:, -1]
        cells = triangle.cells(a, b, n, *self.bins)
        ref = np.expm1(self.spline(r)[cells, np.arange(len(r))])
        for axis, u, v in ((n, a, b), (-n, b, a), (n, a, -b)):
            np.testing.assert_allclose(self.direct.edge(axis * r[:, None], u, v), ref, atol=2e-12)
        r = np.array([0.0, self.spline.x[0] - 0.01, 9.0, 20.0])
        np.testing.assert_equal(self.direct.mayer(r, 0), [-1, -1, 0, 0])
        for i in range(24):
            x = self.spline.x[:-1]
            np.testing.assert_allclose(self.direct.mayer(x, i), np.expm1(self.spline(x)[i]), atol=1e-13)

    def test_proposal(self):
        c = self.direct
        p = np.zeros((len(c.prob), 3))
        p[:, 0] = c.cdf - c.prob / 2
        xyz, weight = c.position(p)
        np.testing.assert_allclose(np.linalg.norm(xyz, axis=1) ** 3, c.lower + c.vol / 2, atol=1e-10)
        self.assertAlmostEqual(c.prob @ weight, 4 * math.pi * 9**3 / 3, places=9)

    def test_direct_hard_sphere(self):
        _, _, grid, _ = list(matched_fluid.cases())[1]
        for diameter in (0, 3.6):
            hard = {**grid, "knots": [diameter, 9.0], "polynomials": np.zeros((24, 1, 4))}
            calc = d.Cartesian(hard, self.temp, self.weights)
            values = calc.sample(qmc.Sobol(12, seed=84315).random_base2(16))
            row = d.partition_check(18.5, diameter)
            self.assertAlmostEqual(values[0], row["exact_B2"], delta=0.005)
            self.assertAlmostEqual(values[1], row["exact_B3"], delta=0.01 * row["exact_B3"])
            np.testing.assert_equal(values[2:], [0.0, 0.0])

    def test_replicate_reconstruction(self):
        result = self.archive
        self.assertEqual(result["interaction"], self.identity)
        self.assertEqual(result["crossing_sha256"], score.DIAGNOSTICS["crossing.json"])
        self.assertEqual(result["T_K"], self.temp)
        self.assertAlmostEqual(result["closure_B3"], 10 * (self.state.volume / d.M) ** 2)
        self.assertAlmostEqual(result["gauss_B2"], self.state.b2 / d.M)
        self.assertEqual(result["colour"], "Estimated")
        self.assertTrue(result["post_reveal"] and result["numerical_only"])
        self.assertFalse(result["admitted"] or result["writes_to_chemdb"] or result["grants"])
        self.assertEqual(len(result["checks"]), 9)
        self.assertTrue(result["numerical_agreement"])
        x = np.array(result["direct"]["replicates"])
        self.assertEqual(x.shape, (16, 4))
        for i, box in enumerate(result["boxes"]):
            # Rebuild the two finite coefficients independently from raw paired draws.
            a = np.array(result["meshes"][-1]["replicate_B3"]) + sum(
                np.array(r["replicate_B3"]) for r in box["shells"]
            )
            b = x[:, 1] + x[:, i + 2]
            self.assertEqual(d.stats(a), box["periodic_A"])
            self.assertEqual(d.stats(b), box["periodic_B"])
            self.assertAlmostEqual(box["periodic_B"]["se"], np.std(b, ddof=1) / 4)
        self.assertEqual(result["meshes"][0]["B3"], d.stats(result["meshes"][0]["replicate_B3"]))

    def test_limits_and_budget(self):
        self.assertRaises(DomainError, d.stats, [1])
        self.assertRaises(DomainError, d.stats, [1, np.nan])
        self.assertRaises(DomainError, self.direct.integrate, 0)
        self.assertRaises(DomainError, next, d.draws(2, 0, 3, 0))
        self.assertFalse(d.contrast(0, 251)["pass"])
        self.assertFalse(d.contrast(3.01, 1)["pass"])
        self.assertTrue(d.contrast(3, 1)["pass"])
        r = self.archive
        values = np.array(r["direct"]["replicates"])
        values[:, 2] += 100
        out = d.summarize(r["meshes"], [b["shells"] for b in r["boxes"]], values, r["gauss_B2"])
        self.assertFalse(out["numerical_agreement"])
        self.assertFalse(out["checks"]["shift_A_minus_B_18.5"]["pass"])
        self.assertTrue(out["checks"]["isolated_A_minus_B"]["pass"])


if __name__ == "__main__":
    unittest.main()

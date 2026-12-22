"""Independent slice and coupling checks for the finite-range hydrogen response."""

import math
import os
import subprocess
import sys
import unittest
from pathlib import Path

import numpy as np
from scipy.integrate import quad

ROOT = Path(__file__).resolve().parent
sys.path.insert(0, str(ROOT))
import exterior_gas
import score
import tilt
import window_paths as paths
from study import DomainError


class Window(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        gas = score.load_diagnostic(exterior_gas.ARCHIVE)
        cls.grid, cls.noise = [np.asarray(gas[k]) for k in ("D_K", "noise_K")]

    def test_schedule_and_custody(self):
        lock = paths.protocol()
        self.assertEqual(tilt.encode(lock), (ROOT / "diagnostics" / paths.LOCK).read_bytes())
        self.assertEqual(lock["models"], {"native": "ci", "transfer": "post"})
        self.assertEqual(lock["registration"], "fc-bd-001-gycjk #2127")
        self.assertEqual(lock["sources"], {k: score.DIAGNOSTICS[k] for k in paths.SOURCES})
        self.assertEqual(lock["colour"], "Estimated")
        self.assertIs(lock["post_reveal"], True)
        self.assertIs(lock["admitted"], False)
        self.assertEqual(lock["grants"], [])
        self.assertIs(lock["writes_to_chemdb"], False)
        self.assertEqual(lock["limits"]["slices"], 0.001)

    def test_interpolation_all_cells_and_half_open_edges(self):
        radii = np.array(
            [
                0.0,
                1.8,
                2.3999,
                2.4,
                2.7,
                2.95,
                3.2,
                3.32,
                3.96,
                4.55,
                5.1,
                5.3,
                np.nextafter(6.7, 0),
                6.7,
                8,
                20,
            ]
        )
        r = np.tile(radii, (9, 1))
        cells = np.broadcast_to(np.arange(9)[:, None], r.shape)
        for method in ("scaled", "linear"):
            bands, d = paths.perturbations(r, cells, self.grid, self.noise, method)
            np.testing.assert_array_equal(
                bands, np.tile([4, 4, 4, 0, 1, 1, 1, 1, 1, 2, 3, 3, 3, 4, 4, 4], (9, 1))
            )
            np.testing.assert_array_equal(d[:, bands == 4], 0)
            for delta, sign in zip(d, (-1, 0, 1), strict=True):
                expected = exterior_gas.interpolate(self.grid + sign * self.noise, radii[3:13], method)
                np.testing.assert_allclose(delta[:, 3:13], expected, rtol=0, atol=2e-15)

    def test_invalid_slice_inputs(self):
        for r, i in ((-1, 0), (math.nan, 0), (math.inf, 0), (3, -1), (3, 9), (3, 1.0)):
            with self.assertRaises(DomainError):
                paths.perturbations(np.array([[r]]), np.array([[i]]), self.grid, self.noise, "scaled")
        for grid, noise, method in (
            (self.grid[:, 1:], self.noise, "scaled"),
            (self.grid, -self.noise, "linear"),
            (self.grid, self.noise, "fit"),
        ):
            with self.assertRaises(DomainError):
                paths.perturbations(np.array([[3.0]]), np.array([[0]]), grid, noise, method)

    def test_caps_and_fresh_path(self):
        plan = paths.protocol()
        for spent in (-1, 3600, True, 0.01):
            with self.assertRaises(DomainError):
                paths.budget(plan, spent)
        with self.assertRaises(DomainError):
            paths.guard(0, plan)
        env = {**os.environ, **dict.fromkeys(paths.THREAD_CAPS, "1")}
        code = f"import sys;sys.path.insert(0,{str(ROOT)!r});import window_paths as w;print(w.budget(w.protocol(),3597))"
        out = subprocess.run(
            [sys.executable, "-IB", "-Werror", "-c", code],
            capture_output=True,
            timeout=60,
            env=env,
            check=True,
        )
        self.assertEqual(out.stdout.strip(), b"3")
        lock = ROOT / "diagnostics" / paths.LOCK
        before = lock.read_bytes()
        out = subprocess.run(
            [sys.executable, "-IB", "-Werror", paths.__file__, "--output", lock],
            check=False,
            capture_output=True,
            timeout=60,
        )
        self.assertEqual(out.returncode, 2)
        self.assertIn(b"FCHEM-", out.stderr)
        self.assertEqual(lock.read_bytes(), before)


class Attribution(unittest.TestCase):
    def test_single_slice_and_zero_response(self):
        u = np.array([[1.0], [np.inf], [-0.3]])
        w = np.array([-2.0, 3.0, 0.1])
        d = np.broadcast_to(np.array([[-0.002], [0.001], [0.01]]), (3, 3, 1))
        for perturbation in (d, 0 * d):
            gap, direct, anchor = paths.split(u, perturbation, np.array([[0], [1], [2]]), w)
            np.testing.assert_allclose(gap, 0, rtol=0, atol=2e-18)
            np.testing.assert_allclose(anchor[:4], direct, rtol=0, atol=2e-18)
            self.assertEqual(anchor[4], 0)
            self.assertEqual(direct[1], 0)
        np.testing.assert_array_equal(direct, 0)

    def test_common_switch_against_scalar_quadrature(self):
        # One anchor outside the correction, one hard-core path, one exact cancellation.
        u = np.array([[0.0, 0.2, -0.3, 2.0], [np.inf, -0.1, 1.0, 0.0], [1.0, 1.0, 1.0, 1.0]])
        d = np.array([[0.0, -0.12, 0.3, -0.2], [0.0, 0.1, -0.05, 0.0], [0.4, -0.4, 0.0, 0.0]])
        b = np.array([[4, 0, 1, 3], [4, 2, 0, 4], [3, 1, 2, 2]])
        w = np.array([1.2, -0.6, -0.3])
        values = np.stack((d - 0.02 * (b < 4), d, d + 0.02 * (b < 4)))
        parts, raw, anchors = paths.split(u, values, b, w)
        for n, case in enumerate(values):
            for j in range(4):

                def slope(lam, case=case, j=j):
                    total = 0.0
                    for i, weight in enumerate(w):
                        a = u[i] + lam * case[i]
                        path = math.exp(-sum(a) / 4)
                        for k in range(4):
                            if b[i, k] == j:
                                total += weight * case[i, k] * (path - math.exp(-a[k])) / 4
                    return total

                self.assertAlmostEqual(parts[n, j], quad(slope, 0.0, 1.0)[0], delta=1e-15)
        self.assertAlmostEqual(raw.sum(), anchors.sum(), delta=1e-15)
        self.assertAlmostEqual(
            anchors[4], w[0] * (math.exp(-u[0].mean()) - math.exp(-(u[0] + d[0]).mean()))
        )
        self.assertGreater(abs(anchors[4]), 1e-4)
        self.assertTrue(np.any(abs(anchors[:4] - raw) > 1e-3))
        self.assertEqual(paths.switch_average(np.array([0.0]))[0], 1.0)

    def test_partitioned_gap_matches_independent_difference(self):
        rng = np.random.default_rng(512)
        u = rng.normal(size=(20, 64))
        b = rng.integers(0, 5, size=u.shape)
        delta = 0.02 * rng.normal(size=(3, *u.shape)) * (b < 4)
        weights = rng.normal(size=len(u))
        u[2, 7] = np.inf
        result, error = paths.measure(u, delta, b, weights, 1e-11)
        self.assertLess(error, 1e-13)
        for i, step in enumerate((4, 2, 1)):

            def gap(a, step=step):
                return np.array(
                    [
                        np.mean([math.exp(-x) for x in row]) - math.exp(-sum(row) / len(row))
                        for row in a[:, ::step]
                    ]
                )

            for j, d in enumerate(delta):
                self.assertAlmostEqual(
                    result["parts"][j, i].sum(), weights @ (gap(u + d) - gap(u)), delta=1e-13
                )

    def test_reject_outside_perturbations_and_invalid_weights(self):
        x = np.array([[1.0]])
        d = np.zeros((3, 1, 1))
        b = np.array([[4]])
        w = np.array([1.0])
        for args in (
            (x, d + 1, b, w),
            (x, d, b + 1, w),
            (x, d, b, w * math.nan),
            (x, d[1:], b, w),
            (-np.inf * x, d, b, w),
            (x, d, b, np.ones(2)),
        ):
            with self.assertRaises(DomainError):
                paths.split(*args)


if __name__ == "__main__":
    unittest.main()

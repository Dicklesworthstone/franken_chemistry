"""Independent checks on the absolute molecular exchange estimate for the cell models."""

import math
import sys
import unittest
from pathlib import Path

import numpy as np
from scipy.constants import Avogadro, Boltzmann, h, proton_mass
from scipy.integrate import quad
from scipy.interpolate import PchipInterpolator
from scipy.linalg import expm
from scipy.special import gammaincc

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import exchange
import fluid
import score
from study import DomainError


class Exchange(unittest.TestCase):
    def test_free_kernel_and_ideal_statistics(self):
        mass = 2000 * Avogadro * proton_mass
        k = exchange.constants(mass)
        for t in (100, 127.3, 400):
            # Use one molecule's thermal wavelength in SI, independent of the relative path code.
            wavelength = h / math.sqrt(2 * math.pi * 2 * proton_mass * Boltzmann * t)
            expected = Avogadro * 1e6 * wavelength**3 / 2**2.5
            integral = quad(lambda r, t=t: r * r * math.exp(-2 * t * r * r / k), 0, np.inf, epsabs=1e-14)[0]
            self.assertAlmostEqual(2 * math.pi * integral / fluid.MOLAR, expected, places=12)
            self.assertAlmostEqual(exchange.ideal(k, t), expected, places=12)

    def test_gaussian_tail_and_finite_core(self):
        for t in range(100, 401, 5):
            ideal = exchange.ideal(exchange.K, t)
            for energy in (0, 125, 400, 600, 1500, 7000):
                self.assertLess(ideal * math.exp(-energy / t), exchange.core_bound(energy, 100, 400))
            for a in (0.03, 0.75, 1.8, 2.25, 4.55, 19.0):
                # Exact tail for a hard sphere at one slice.
                free = gammaincc(1.5, 2 * t * a * a / exchange.K)
                for floor in (-80, 0, 50, 1500, 6300):
                    actual = ideal * free * math.exp(-floor / t)
                    limit = exchange.kernel_tail(a, floor, 100, 400)
                    self.assertLess(actual, limit)
                    self.assertLessEqual(exchange.kernel_tail(a, floor, t, t), limit * (1 + 1e-14))

    def test_step_well_at_one_and_two_slices(self):
        # Relative bridge r -> -r has an independent midpoint with the same Gaussian law
        # as its initial endpoint under the free swap trace.
        r = np.array([0.6, 1.0, 1.8, 2.6])
        u = np.array([[140.0, -160.0, -60.0, 0.0]])
        for t in (100, 200, 400):
            tail = gammaincc(1.5, 2 * t * r * r / exchange.K)
            prob = np.append(tail[:-1] - tail[1:], tail[-1])
            one = prob @ np.exp(-u[0] / t)
            two = (prob @ np.exp(-u[0] / (2 * t))) ** 2
            self.assertLess(two, one)
            upper = exchange.bounds(r, u, t, t)
            self.assertLess(one * exchange.ideal(exchange.K, t), upper["hard"])
            self.assertLess(two * exchange.ideal(exchange.K, t), upper["hard"])

    def test_discrete_position_and_signed_rotor_trace(self):
        # Direct trace over four sites with a reflection, coupled to two internal systems.
        # Compare with the one-site envelope after applying both permutation operators.
        rng = np.random.default_rng(9851)
        laplacian = np.diag([1.0, 2.0, 2.0, 1.0]) - np.eye(4, k=1) - np.eye(4, k=-1)
        reverse = np.eye(4)[::-1]
        full = expm(-0.8 * laplacian)
        for states in (2, 3):
            swap = np.eye(states**2).reshape(states, states, -1).transpose(1, 0, 2).reshape(states**2, -1)
            permutation = np.kron(reverse, swap)
            q, _ = np.linalg.qr(rng.normal(size=(states, states)))
            levels = np.arange(states) * 0.63
            unit = q @ np.diag(np.exp(-levels)) @ q.T
            z = np.trace(unit)
            for slices in (1, 2, 3, 8):
                k = expm(-0.8 * laplacian / slices)
                internal = q @ np.diag(np.exp(-levels / slices)) @ q.T
                free = np.kron(k, np.kron(internal, internal))
                exact = np.trace(permutation @ np.linalg.matrix_power(free, slices)) / z**2
                expected = np.trace(reverse @ full) * np.trace(unit @ unit) / z**2
                self.assertAlmostEqual(exact, expected, places=12)
                for _ in range(5):
                    positive = rng.uniform(-1.5, 4, size=(2, states, states))
                    energy = np.concatenate((positive, positive[::-1].transpose(0, 2, 1)))
                    step = free * np.exp(-energy.ravel() / slices)
                    trace = np.trace(permutation @ np.linalg.matrix_power(step, slices)) / z**2
                    bound = np.diag(reverse @ full) @ np.exp(-energy.min(axis=(1, 2)))
                    self.assertLess(abs(trace), bound)

    def test_assumptions_and_nontrivial_failures(self):
        r = np.array([1.8, 3.5, 19.0])
        deep = [[-800.0, -300.0, 0.0]]
        self.assertGreater(exchange.bounds(r, deep)["hard"], 1e-5)
        self.assertGreater(exchange.core_bound(0, 100, 400), 0.001)
        self.assertRaises(DomainError, exchange.kernel_tail, 0, 0, 100, 400)
        self.assertRaises(DomainError, exchange.kernel_tail, 1.8, 0, 10, 100)
        self.assertRaises(DomainError, exchange.kernel_tail, 1.8, -1e9, 100, 400)
        self.assertRaises(DomainError, exchange.constants, 1.0)
        self.assertRaises(DomainError, exchange.bounds, r[::-1], deep)
        self.assertRaises(DomainError, exchange.bounds, r, [[1, 1, np.nan]])
        self.assertRaises(DomainError, exchange.bounds, r, [[1, 1]])

    def test_actual_cell_envelopes(self):
        lock, grids = exchange.models(True)
        r = np.array(lock["r_A"])
        t0 = exchange.constants(lock["molecular_g_mol"])
        # Integrate the actual worst cell Boltzmann factor over radius by a different rule.
        x, w = np.polynomial.legendre.leggauss(96)
        dr = np.diff(r)[:, None] / 2
        nodes = r[:-1, None] + dr * (1 + x)
        for grid in grids.values():
            u = PchipInterpolator(r, grid, axis=1)(nodes)
            self.assertTrue(np.all(u >= np.minimum(grid[:, :-1], grid[:, 1:])[:, :, None] - 1e-10))
            floors = u.min(axis=0)
            limits = exchange.bounds(r, grid)
            for t in (*lock["T_K"], 167.4, 356.8):
                volume = np.sum(dr * w * nodes**2 * np.exp(-2 * t * nodes**2 / t0 - floors / t))
                outer = exchange.ideal(t0, t) * gammaincc(1.5, 2 * t * r[-1] ** 2 / t0)
                direct = 2 * np.pi * volume / fluid.MOLAR + outer
                self.assertLess(direct, exchange.bounds(r, grid, t, t)["hard"])
                self.assertLess(direct, limits["hard"])


class Published(unittest.TestCase):
    def test_all_exposed_curves(self):
        saved = score.load_diagnostic("H2.exchange.json")
        self.assertEqual(saved, exchange.evaluate())
        proof = score.load_diagnostic("H2.stretch-basis-score.json")
        self.assertEqual("corrected" in saved["models"], proof["integrate"])
        self.assertEqual("corrected_rotating_400" in saved["models"], proof["rotation"])
        previous = set(score.load_diagnostic("H2.stretch-paths.json")["rows"][0]["quantum"])
        previous -= {"high_averaged", "rotating"}
        self.assertTrue(previous | {"transfer", "rotating_400"} <= set(saved["models"]))
        for key in ("global", "hard", "shells", "finite"):
            self.assertEqual(saved["maxima"][key], max(v[key] for v in saved["models"].values()))
            self.assertLessEqual(max(row[key] for row in saved["rows"]), saved["maxima"][key])
        self.assertEqual(
            saved["checks"],
            {
                "global": saved["maxima"]["global"] < 1e-5,
                "shells": saved["maxima"]["shells"] < 1e-8,
                "finite": saved["maxima"]["finite"] < 0.001,
            },
        )


if __name__ == "__main__":
    unittest.main()

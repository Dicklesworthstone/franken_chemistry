"""Numerical tests and optional replay of all frozen molecular estimates. No experimental values."""

import argparse
import copy
import json
import math
import sys
import unittest
from pathlib import Path

import numpy as np
from scipy.constants import Avogadro, Boltzmann
from scipy.integrate import quad
from scipy.optimize import minimize_scalar

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import fluid
import forecast
import surface
from thermal_estimates import DomainError

FILES = []


def check_tangent(test, state):
    """Global numerical free-energy check independent of the pressure root finding."""
    g, l = state.coexist()
    mu = state.mu(g)
    p = state.pressure(g)
    test.assertTrue(0 < g < fluid.ETA_C < l < 1)
    test.assertAlmostEqual(state.mu(l), mu, places=9)
    test.assertAlmostEqual(state.pressure(l), p, places=10)
    test.assertGreater(min(state.stiffness(g), state.stiffness(l)), 0)
    for e in np.linspace(0.00001, 0.89, 1300):
        test.assertGreaterEqual(e * (math.log(e) - 1 + state.free(e) - mu) + p, -1e-10)
    # Maxwell area in specific volume coordinates, evaluated using log packing.
    area = quad(lambda u: (state.pressure(math.exp(u)) - p) / math.exp(u), math.log(g), math.log(l))[0]
    test.assertAlmostEqual(area, 0.0, places=7)


def check_clapeyron(test, model, t):
    result = fluid.sat(model, t)

    def pressure(temp):
        s = model.state(temp)
        return s.pascals(s.coexist()[0])

    dt = 0.0001 * t
    derivative = (pressure(t + dt) - pressure(t - dt)) / (2 * dt)
    dv = 0.001 * (1 / result["vapor_mol_L"] - 1 / result["liquid_mol_L"])
    test.assertGreater(result["heat_J_mol"], 0.0)
    test.assertAlmostEqual(t * dv * derivative / result["heat_J_mol"], 1.0, delta=2e-5)


class Physics(unittest.TestCase):
    def test_frozen_cores(self):
        self.assertEqual(surface.frozen_cores([("N", None)] * 4), 4)
        self.assertEqual(surface.frozen_cores([("N", None)] * 2 + [("ghost-N", None)] * 2), 2)
        self.assertEqual(surface.frozen_cores([("H", None)] * 4), 0)

    def test_orientation_moments(self):
        for _, n, m in surface.GRIDS.values():
            angles = list(surface.orientations(n, m))
            self.assertAlmostEqual(sum(w for _, _, _, w in angles), 1.0)
            for k in (2, 4, 6):
                self.assertAlmostEqual(sum(w * (a**k + b**k) / 2 for a, b, _, w in angles), 1 / (k + 1))
            c2 = sum(
                w * (a * b + math.sqrt((1 - a * a) * (1 - b * b)) * math.cos(phi)) ** 2
                for a, b, phi, w in angles
            )
            self.assertAlmostEqual(c2, 1 / 3)

    def test_hard_sphere_integral_and_virial_units(self):
        # Core from 0 to 1. Finite constant repulsion from 1 to 3.
        s = fluid.PairFluid([1, 2, 3], [[50] * 3], [1]).state(100)
        expected = (2 * math.pi / 3) * (1 + 26 * (1 - math.exp(-0.5)))
        self.assertAlmostEqual(s.b2, expected)
        self.assertEqual(s.attraction, 0)
        # One mole in a litre (10^27 cubic angstroms) has concentration one mol/L.
        self.assertAlmostEqual(1000 * fluid.MOLAR * (Avogadro / 1e27), 1.0)
        self.assertAlmostEqual(s.b2 / fluid.MOLAR, expected * Avogadro * 1e-24)
        self.assertIsNone(fluid.critical(fluid.PairFluid([1, 2, 3], [[50] * 3], [1])))

    def test_mayer_average_precedes_angular_average(self):
        a = [300, -30, -10, -1]
        b = [400, -120, -70, -10]

        def coeff(values, weights):
            return fluid.PairFluid([2, 3, 4, 6], values, weights).state(120).b2

        self.assertAlmostEqual(coeff([a, b], [0.2, 0.8]), 0.2 * coeff([a], [1]) + 0.8 * coeff([b], [1]))
        self.assertNotAlmostEqual(
            coeff([a, b], [0.2, 0.8]), coeff([0.2 * np.array(a) + 0.8 * np.array(b)], [1])
        )

    def test_bad_mesh(self):
        for args in (
            ([3, 2, 1], [[3, 2, 1]], [1]),
            ([1, 2, 3], [[4, 3, 2]], [0.2]),
            ([1, 2, 3], [[-10, 2, 1]], [1]),
            ([1, 2, 3], [[3, math.nan, 1]], [1]),
        ):
            with self.assertRaises(DomainError):
                fluid.PairFluid(*args)

    def test_critical_and_near_critical(self):
        alt = minimize_scalar(
            lambda x: fluid.dhs(x) / (2 * x), method="bounded", bounds=(0.01, 0.8), options={"xatol": 1e-13}
        )
        self.assertAlmostEqual(alt.x, fluid.ETA_C, places=7)
        self.assertAlmostEqual(alt.fun, fluid.A_C, places=10)
        with self.assertRaises(DomainError):
            fluid.State(80, 20, fluid.A_C).coexist()
        for factor in (1.00001, 1.0001, 1.01, 1.3, 2.1):
            check_tangent(self, fluid.State(80, 20, factor * fluid.A_C))

    def test_derivative_and_dilute_limit(self):
        s = fluid.State(119, 21, 14.0)
        for e in (0.012, 0.13, 0.415):
            h = 1e-6
            grad = (s.free(e + h) - s.free(e - h)) / (2 * h)
            self.assertAlmostEqual(s.pressure(e), e * (1 + e * grad), places=8)
            self.assertAlmostEqual(s.mu(e), math.log(e) + s.free(e) + e * grad, places=8)
            self.assertAlmostEqual(
                s.stiffness(e), (s.pressure(e + h) - s.pressure(e - h)) / (2 * h), places=8
            )
        e = 1e-8
        self.assertAlmostEqual((s.pressure(e) / e - 1) * s.volume / e, s.b2, places=4)
        self.assertAlmostEqual(s.pascals(e) / (Boltzmann * s.t * 1e30 * e / s.volume), 1, places=6)

    def test_latent_heat(self):
        pair = fluid.PairFluid([2, 3, 4, 5, 6, 8], [[1500, 300, -150, -70, -40, -10]], [1])
        check_clapeyron(self, pair, 0.85 * fluid.critical(pair).t)


class LiveSurface(unittest.TestCase):
    def test_replay(self):
        results = forecast.forecast(FILES)
        self.assertEqual(set(results["input_sha256"]), set(surface.GRIDS))
        self.assertEqual(results["grants"], [])
        self.assertFalse(results["admitted"])
        for path in FILES:
            data = json.loads(path.read_bytes())
            pair = forecast.model(data)
            tc = fluid.critical(pair, low=8 if surface.species(data["molecule"]) == "H" else 30)
            self.assertIsNotNone(tc)
            for fraction in (0.70, 0.80, 0.90, 0.95, 0.99):
                check_tangent(self, pair.state(fraction * tc.t))
                check_clapeyron(self, pair, fraction * tc.t)
            boiling = fluid.boiling(pair, tc.t)
            if boiling is not None:
                self.assertAlmostEqual(boiling["pressure_Pa"], 101325.0, places=4)
            for fault in ("identity", "orbital_count", "repeat", "gap", "nan"):
                bad = copy.deepcopy(data)
                if fault == "identity":
                    bad["molecule"]["graph"]["atoms"][0]["q"] = 1
                if fault == "orbital_count":
                    bad.pop("frozen_core_per_N")
                if fault == "repeat":
                    bad["curves"][1] = bad["curves"][0]
                if fault == "gap":
                    bad["curves"].pop()
                if fault == "nan":
                    bad["curves"][0]["energies_K"][1][1] = math.nan
                with self.assertRaises(DomainError):
                    forecast.model(bad)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("surfaces", nargs="*", type=Path)
    FILES = parser.parse_args().surfaces
    suite = unittest.defaultTestLoader.loadTestsFromTestCase(Physics)
    if FILES:
        suite.addTests(unittest.defaultTestLoader.loadTestsFromTestCase(LiveSurface))
    sys.exit(not unittest.TextTestRunner(verbosity=2).run(suite).wasSuccessful())

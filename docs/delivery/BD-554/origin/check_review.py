"""Independent numerical cross-checks and malformed input regressions for the phase pilot."""

import ast
import copy
import hashlib
import json
import math
import sys
import unittest
from pathlib import Path

import numpy as np
from scipy.constants import R
from scipy.integrate import quad_vec
from scipy.interpolate import PchipInterpolator

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import explore
import fluid
import forecast
import hydrogen
import nuclear
import score
import surface
import triangle
import virial
from study import DomainError, read_json

import probes

FROZEN = HERE / "frozen"
MATCHED = HERE / "diagnostics" / "H2.matched.json"


class Provenance(unittest.TestCase):
    def test_pre_reveal_sources(self):
        manifest = (FROZEN / "source.sha256").read_bytes()
        self.assertEqual(
            hashlib.sha256(manifest).hexdigest(),
            "d290dd29c1885b2b3aed19e2cf21d30fb56ca5536c7bfcb466ce12034dfcb61f",
        )
        for line in manifest.decode().splitlines():
            digest, name = line.split()
            original = FROZEN / "source" / (name + ".txt")
            path = original if not name.startswith("../") and original.exists() else HERE / name
            self.assertEqual(hashlib.sha256(path.read_bytes()).hexdigest(), digest, name)
        # The only change to the pre-reveal tests is formatting.
        self.assertEqual(
            ast.dump(ast.parse((FROZEN / "source/check.py.txt").read_text())),
            ast.dump(ast.parse((HERE / "check.py").read_text())),
        )

    def test_all_fields_on_replay(self):
        def compare(actual, expected):
            if isinstance(expected, dict):
                self.assertEqual(set(actual), set(expected))
                for key in expected:
                    compare(actual[key], expected[key])
            elif isinstance(expected, list):
                self.assertEqual(len(actual), len(expected))
                for a, b in zip(actual, expected, strict=True):
                    compare(a, b)
            elif isinstance(expected, float):
                self.assertTrue(math.isclose(actual, expected, rel_tol=1e-8, abs_tol=1e-10))
            else:
                self.assertIs(type(actual), type(expected))
                self.assertEqual(actual, expected)

        for name, digest in score.FROZEN.items():
            folder = FROZEN / name
            blob = (folder / "forecast.json").read_bytes()
            self.assertEqual(hashlib.sha256(blob).hexdigest(), digest)
            files = [folder / (g + ".cp.json") for g in surface.GRIDS]
            graph = read_json((folder / "graph.json").read_bytes())
            for f in files:
                self.assertEqual(read_json(f.read_bytes())["molecule"], graph)
            compare(forecast.forecast(files), read_json(blob))

    def test_inconsistent_sources(self):
        folder = FROZEN / "N2"
        primary = (folder / "primary.cp.json").read_bytes()
        angular = read_json((folder / "angular.cp.json").read_bytes())
        for fault in ("bond", "engine", "package", "id", "duplicate"):
            bad = copy.deepcopy(angular)
            if fault == "bond":
                bad["bond_A"] += 0.02
            if fault == "engine":
                bad["molecule"]["wasm_sha256"] = "0" * 64
            if fault == "package":
                bad["pyscf"] = "0.0"
            if fault == "id":
                bad["molecule"]["graph"]["molecule_id"] = "fchem:molecule:" + "a" * 64
            with self.subTest(fault=fault), self.assertRaises(DomainError):
                forecast.from_blobs([primary, primary if fault == "duplicate" else json.dumps(bad).encode()])

    def test_reject_ambiguous_or_malformed_data(self):
        for blob in ('{"a":1,"a":2}', '{"T":{"experiment":[1],"experiment":[2]}}', "[1e500]", "[NaN]"):
            self.assertRaises(DomainError, read_json, blob)
        for fault in ("ghost", "orbital", "bond", "atom", "method", "graph", "boolean", "writes", "isotope"):
            record = virial.frozen("H2", "primary")
            g = record["molecule"]["graph"]
            if fault == "ghost":
                g["rings"] = 1
            if fault == "orbital":
                record["frozen_core_per_N"] = True
            if fault == "bond":
                g["bonds"][0]["o"] = True
            if fault == "atom":
                g["atoms"][0]["q"] = False
            if fault == "method":
                record["methods"].reverse()
            if fault == "graph":
                record["molecule"].pop("wasm_sha256")
            if fault == "boolean":
                record["curves"][0]["energies_K"][0][1] = True
            if fault == "writes":
                record["writes_to_chemdb"] = True
            if fault == "isotope":
                g["atoms"][1]["iso"] = 2
            with self.subTest(fault=fault):
                self.assertRaises(DomainError, forecast.model, record)

    def test_inclusive_threshold_and_real_miss(self):
        for value, threshold in [(12.65, 0.15), (9.35, 0.15), (14.85, 0.35), (7.15, 0.35)]:
            direction = math.inf if value > 11 else -math.inf
            self.assertTrue(score.compare(value, {"a": [11]}, threshold)["within"])
            self.assertFalse(
                score.compare(math.nextafter(value, direction), {"a": [11]}, threshold)["within"]
            )
        self.assertRaises(DomainError, score.compare, 2.0, {" ": [1.0]})
        self.assertRaises(DomainError, score.compare, 2.0, {"a": [True]})


class Equilibrium(unittest.TestCase):
    def test_inclusive_critical_interval(self):
        class SimpleFluid:
            @staticmethod
            def state(t):
                return fluid.State(t, 1.0, fluid.A_C + (10.0 - t))

        for lo, hi in [(5, 10), (10, 20), (5, 20)]:
            self.assertEqual(fluid.critical(SimpleFluid, lo, hi).t, 10)
        self.assertIsNone(fluid.critical(SimpleFluid, 11, 13))
        self.assertRaises(DomainError, fluid.critical, SimpleFluid, 5, 9)
        self.assertRaises(DomainError, fluid.critical, SimpleFluid, True, 10)

    def test_diagram_has_both_endpoints(self):
        for name in score.FROZEN:
            frozen = read_json((FROZEN / name / "forecast.json").read_bytes())["predictions"]
            for model, curve in explore.tables(name).items():
                rows = curve["points"]
                self.assertEqual(len(rows), 61)
                self.assertEqual(rows[0], frozen[model]["normal"])
                self.assertAlmostEqual(rows[0]["pressure_Pa"], 101325, places=4)
                self.assertEqual(rows[-1]["T_K"], frozen[model]["critical"]["T_K"])
                self.assertEqual(rows[-1]["liquid_mol_L"], rows[-1]["vapor_mol_L"])
                self.assertEqual(rows[-1]["heat_J_mol"], 0)

    def test_known_pressure_in_last_fraction_of_critical_interval(self):
        for name in score.FROZEN:
            pair = forecast.model(virial.frozen(name, "primary"))
            critical = fluid.critical(pair, low=8)
            for f in (0.7, 0.9999, 0.99995, 0.999999):
                t = critical.t * f
                s = pair.state(t)
                pressure = s.pascals(s.coexist()[0])
                got = fluid.boiling(pair, critical.t, pressure)
                self.assertAlmostEqual(got["T_K"], t, delta=1.0e-8)
                self.assertLess(got["vapor_mol_L"], got["liquid_mol_L"])
            pc = critical.pascals(fluid.ETA_C)
            for p in [pc, pc * 1.01]:
                self.assertIsNone(fluid.boiling(pair, critical.t, p))
            for bad in [-1, True, 0, math.nan, math.inf]:
                self.assertRaises(DomainError, fluid.boiling, pair, critical.t, bad)
            self.assertRaises(DomainError, fluid.boiling, pair, critical.t * 0.7)
            self.assertRaises(DomainError, fluid.sat, pair, critical.t * 0.7, 0.0)

    def test_analytic_heat(self):
        # Differentiate b(T) and D(T) under the quadrature, at fixed number density.
        for name in score.FROZEN:
            raw = virial.frozen(name, "primary")
            for linear in (False, True):
                model = forecast.model(raw, linear=linear)
                tc = fluid.critical(model, low=8).t
                for fraction in (0.7, 0.8, 0.9, 0.95, 0.99):
                    t = tc * fraction
                    state = model.state(t)
                    g, l = state.coexist()
                    z = model.u / t
                    pos = np.maximum(z, 0)
                    neg = np.minimum(z, 0)
                    db = -np.sum(model.volume * pos * np.exp(-pos)) / 4
                    dD = np.sum(model.volume * neg * (1 if linear else np.exp(-neg)))

                    direct = (
                        R
                        * t
                        * (
                            state.pressure(g) / g
                            - state.pressure(l) / l
                            - (fluid.zhs(g) - fluid.zhs(l)) * db / state.volume
                            + (g - l) * dD / state.volume
                        )
                    )
                    self.assertTrue(math.isclose(direct, fluid.sat(model, t)["heat_J_mol"], rel_tol=2.0e-8))

    def test_independent_mayer_integration(self):
        raw = read_json(MATCHED.read_bytes())
        levels, weights = virial.grid(raw, "fine")
        mesh = hydrogen.RADII
        interp = PchipInterpolator(mesh, levels["composite"], axis=1)

        def integrand(r):
            z = -interp(r)[:, None] / np.array(virial.TEMPERATURES)
            return -(r * r) * (weights @ np.expm1(z))

        integral, _ = quad_vec(integrand, mesh[0], mesh[-1], points=mesh[1:-1], epsrel=1.0e-10)
        reference = 2 * math.pi * (integral + mesh[0] ** 3 / 3) / fluid.MOLAR
        np.testing.assert_allclose(
            virial.b2(mesh, levels["composite"], weights), reference, atol=1.0e-8, rtol=0
        )

    def test_invalid_sampler_sizes(self):
        raw = virial.frozen("N2", "angular")
        for values in [(0, 8, 16), (2800, 1, 16), (2800, 2, 32)]:
            self.assertRaises(DomainError, triangle.integrate, raw, 300, *values)


class Electronic(unittest.TestCase):
    def test_reserved_and_fixed_geometry_probes(self):
        blobs = [
            p.read_bytes()
            for p in (MATCHED, MATCHED.with_name("probes.json"), MATCHED.with_name("N2.geometry.json"))
        ]
        expected = read_json(MATCHED.with_name("comparison.json").read_bytes())
        self.assertEqual(expected.pop("input_sha256"), [hashlib.sha256(x).hexdigest() for x in blobs])
        matched, raw, geometry = map(read_json, blobs)
        result = probes.compare(matched, raw, geometry)
        for key, value in expected.items():
            if key.startswith(("H2_", "N2_", "T_K")):
                np.testing.assert_allclose(result[key], value, atol=1e-8, rtol=1e-8)
            else:
                self.assertEqual(result[key], value)
        for fault in ("order", "boolean", "shape", "basis", "bond", "parent"):
            sample, ctrl = copy.deepcopy(raw), copy.deepcopy(geometry)
            if fault == "order":
                sample["H2_RHF_MP2_CCSD_CCSDT_K"].reverse()
            if fault == "boolean":
                sample["N2_RHF_MP2_K"][0][1] = True
            if fault == "shape":
                sample["N2_RHF_MP2_K"].pop()
            if fault == "basis":
                ctrl["basis"] = "aug-cc-pvtz"
            if fault == "bond":
                ctrl["bond_A"] = virial.frozen("N2", "basis")["bond_A"]
            if fault == "parent":
                ctrl["parent_sha256"] = score.FROZEN["H2"]
            with self.subTest(fault=fault), self.assertRaises(DomainError):
                probes.compare(matched, sample, ctrl)

    def test_dilute_diagnostic_coverage(self):
        for name in score.FROZEN:
            diagnostics = score.diagnostics({"species": name, "B2_cm3_mol": [[100, 0], [400, 0]]})
            self.assertTrue(all(r["coverage"] == [6, 6] for r in diagnostics.values()))
            label = "MP2_TZ/original_bond" if name == "H2" else "primary/full"
            original = read_json((FROZEN / name / "forecast.json").read_bytes())
            for t, value in original["predictions"]["primary"]["B2_cm3_mol"].items():
                self.assertAlmostEqual(diagnostics[label]["rows"][t]["error"], value)
            self.assertRaises(DomainError, score.diagnostics, {"species": name})


class Translation(unittest.TestCase):
    def test_free_particle_and_mass_scaling(self):
        np.testing.assert_array_equal(nuclear.paths(np.zeros_like, 1.0, 5.0, 18, samples=100, slices=8), 0.0)
        self.assertAlmostEqual(nuclear.scale(3.0, 300.0) / nuclear.scale(12.0, 300.0), 2.0)
        self.assertRaises(DomainError, nuclear.scale, 0.0, 100.0)

    def test_harmonic_gaussian_trace(self):
        # For action r^2/2 the exact finite-P normalized partition function follows
        # by diagonalizing the ring's cyclic Gaussian quadratic form.
        sigma = 1.4
        for slices in (4, 32):
            p = np.array([slices // 4, slices // 2, slices])
            expected = (
                (2 * math.pi) ** 1.5 / 2 * (1 - (sigma / (2 * np.sinh(p * np.arcsinh(sigma / (2 * p))))) ** 3)
            )
            draws = np.array(
                [
                    nuclear.paths(lambda r: r * r / 2, sigma, 9.0, 70 + i, samples=8192, slices=slices)
                    for i in range(8)
                ]
            )
            np.testing.assert_allclose(draws.mean(axis=0), expected, atol=0.07, rtol=0)
            self.assertTrue(np.all(np.diff(draws.mean(axis=0)) > 0))

    def test_radial_holdouts_excluded(self):
        data = read_json(MATCHED.read_bytes())
        virial.validate(data)
        fine, w = virial.grid(data, "fine")
        before = virial.held_out(data, fine, w)
        data["curves"][0]["reserved_K"][0][2] += 500
        changed, ww = virial.grid(data, "fine")
        np.testing.assert_array_equal(w, ww)
        for key in fine:
            np.testing.assert_array_equal(fine[key], changed[key])
        self.assertNotEqual(before, virial.held_out(data, changed, w))
        data["curves"][1]["energies_K"].pop()
        self.assertRaises(DomainError, virial.validate, data)


if __name__ == "__main__":
    unittest.main(verbosity=2)

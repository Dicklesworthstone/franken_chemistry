"""Check the vibrational model independently of any experimental comparison."""

import copy
import json
import math
import sys
import unittest
from pathlib import Path

import numpy as np
from scipy.constants import (
    Avogadro,
    Boltzmann,
    electron_mass,
    physical_constants,
    proton_mass,
)

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import angular
import explore
import nuclear
import rotor_paths
import score
import stretch
import stretch_bond as bond
import stretch_check as cp
import stretch_lock as plan
import stretch_paths as paths
import stretch_relax as relax
import triangle
from study import DomainError
from test_coupled import field_trace


class Mechanics(unittest.TestCase):
    def test_units_and_isotope(self):
        lock = bond.protocol()
        # Independent atomic-unit conversion for hbar^2 / (2 mu), mu = proton mass / 2.
        a = physical_constants["Bohr radius"][0] * 1e10
        expected = physical_constants["Hartree energy"][0] / Boltzmann * a * a * electron_mass / proton_mass
        self.assertAlmostEqual(lock["kinetic_K_A2"], expected, delta=1e-7)
        self.assertAlmostEqual(lock["molecular_g_mol"] / (2000 * Avogadro) / proton_mass, 1)
        for t in plan.T:
            self.assertAlmostEqual(nuclear.scale(lock["molecular_g_mol"], t) ** 2 * t, expected, delta=1e-7)

    def test_harmonic_limit(self):
        k = 48.0
        width = 0.08
        r = np.linspace(0.2, 1.8, 41)
        potential = k * (r - 1) ** 2 / (4 * width**4)
        state, x, p = bond.solve(r, potential, k, 1600)
        self.assertAlmostEqual(state["mean_A"], 1, places=10)
        self.assertAlmostEqual(state["equilibrium_A"], 1, places=12)
        self.assertAlmostEqual(state["width_A"], width, delta=1e-6)
        self.assertAlmostEqual(state["zero_point_K"], k / (2 * width**2), delta=0.03)
        self.assertAlmostEqual(state["gap_K"], k / width**2, delta=0.11)
        nodes = bond.quadrature(x, p, 2)
        np.testing.assert_allclose(nodes["length_A"], [1 - width, 1 + width], atol=1e-6)
        np.testing.assert_allclose(nodes["weight"], [0.5, 0.5], atol=1e-10)
        self.assertRaises(DomainError, bond.solve, r, potential, -1, 320)
        self.assertRaises(DomainError, bond.solve, r, r, 48.0, 320)

    def test_probability_rules(self):
        x = np.linspace(0.4, 1.2, 40)
        p = x**3 / np.sum(x**3)
        for n in plan.ORDERS:
            rule = bond.quadrature(x, p, n)
            y = np.asarray(rule["length_A"])
            for k in range(2 * n):
                self.assertAlmostEqual(p @ x**k, rule["weight"] @ y**k, places=11)
        self.assertRaises(DomainError, bond.quadrature, x, p * 2, 2)
        self.assertRaises(DomainError, bond.quadrature, x[::-1], p, 2)
        self.assertRaises(DomainError, bond.quadrature, x, np.eye(len(p))[0], 2)

    def test_tensor_product_not_synchronized_displacements(self):
        lock = bond.protocol()
        rules = {"2": {"weight": [0.3, 0.7]}}
        nodes = [0.6, 0.9]
        for i in (0, 4, 8):
            a, b, *_ = lock["coarse"][i]
            data = {
                ("coarse", i, 3.0, 2, j, k): np.full(4, x * y)
                for j, x in enumerate(nodes)
                for k, y in enumerate(nodes)
                if a != b or j <= k
            }
            value = cp.average(data, lock, rules, "coarse", i, 3.0, 2)
            np.testing.assert_allclose(value, (0.3 * 0.6 + 0.7 * 0.9) ** 2)
            self.assertGreater(abs(value[0] - (0.3 * 0.6**2 + 0.7 * 0.9**2)), 0.01)
            if a != b:
                data["coarse", i, 3.0, 2, 1, 0] += 1
                self.assertAlmostEqual(cp.average(data, lock, rules, "coarse", i, 3.0, 2)[0] - value[0], 0.21)

    def test_rigid_limit_and_exchange_geometry(self):
        lock = bond.protocol()
        for i, (a, b, phi, _) in enumerate(lock["coarse"]):
            u, v, w, z = stretch.geometry(lock["coarse"][i], 3.32, 0.67, 0.89)
            left, right = (u - v) / 0.67, (w - z) / 0.89
            self.assertAlmostEqual(np.linalg.norm(u - v), 0.67)
            self.assertAlmostEqual(np.linalg.norm(w - z), 0.89)
            self.assertAlmostEqual(np.linalg.norm(w + z - u - v) / 2, 3.32)
            self.assertAlmostEqual(left @ right, a * b + np.cos(phi) * math.sqrt((1 - a * a) * (1 - b * b)))
            reverse = stretch.geometry([b, a, phi, 0], 3.32, 0.89, 0.67)

            def distances(g):
                return sorted(np.linalg.norm(j - k) for j in g[:2] for k in g[2:])

            np.testing.assert_allclose(distances([u, v, w, z]), distances(reverse))
            data = {("coarse", i, 3.0, 2, j, k): np.full(4, -3.0) for j in range(2) for k in range(2)}
            rigid = cp.average(data, lock, {"2": {"weight": [0.3, 0.7]}}, "coarse", i, 3.0, 2)
            np.testing.assert_allclose(rigid, -3.0)

    def test_schedule_denominators(self):
        lock = bond.protocol()
        self.assertEqual(len(lock["jobs"]), 1674)
        self.assertEqual(len(cp.training_jobs(lock)), 1248)
        self.assertEqual(cp.training_jobs(lock), lock["jobs"][:1248])
        self.assertEqual(len({tuple(job) for job in lock["jobs"]}), 1674)
        self.assertEqual(len({seed for row in lock["seeds"] for seed in row}), 48)
        for name in ("coarse", "fine"):
            self.assertAlmostEqual(sum(r[3] for r in lock[name]), 1.0)


class Projection(unittest.TestCase):
    def test_explicit_matrix_and_separability(self):
        x = np.linspace(0.4, 1.1, 61)
        t = 5200.0
        u = 1e5 * (x - 0.79) ** 2
        h = np.diag(u + 2 * t) + np.diag(np.full(60, -t), 1) + np.diag(np.full(60, -t), -1)
        energy, v = np.linalg.eigh(h)
        p = v[:, 0] ** 2
        for n in plan.ORDERS:
            rule = bond.quadrature(x, p, n)
            projected = relax.basis(x, p, t, rule)
            y, w = map(np.asarray, (rule["length_A"], rule["weight"]))
            f = np.vander(x, n) @ np.linalg.inv(np.vander(y, n))
            trial = v[:, 0, None] * f / np.sqrt(w)
            np.testing.assert_allclose(
                projected, trial.T @ (h - energy[0] * np.eye(len(x))) @ trial, atol=1e-8, rtol=0
            )
            self.assertAlmostEqual(relax.relaxed(projected, np.full((n, n), -10.0)), -10.0, places=8)
            a, b = 50 * y, 140 * y**2
            exact = sum(np.linalg.eigvalsh(projected + np.diag(z))[0] for z in (a, b))
            self.assertAlmostEqual(relax.relaxed(projected, a[:, None] + b), exact, places=8)
            field = a[:, None] * b
            self.assertAlmostEqual(
                relax.relaxed(projected, field), relax.relaxed(projected, field.T), places=8
            )
            self.assertLess(relax.relaxed(projected, field), w @ field @ w)

    def test_joint_angular_lookup(self):
        rng = np.random.default_rng(794)
        values = {name: rng.normal(size=(9, len(plan.R))) for name in paths.NAMES}
        for grid in values.values():
            grid[:, 0] = abs(grid[:, 0]) + 1.0
        pot = paths.Potentials(values)
        r = np.array([0.0, 1.799, 1.8, 2.7, 3.15, 5.8, 18.99, 19.0, 21.0])
        u, v, d = [triangle.unit_vectors(rng.random((len(r), 2))) for _ in range(3)]
        actual = pot.evaluate(r, pot.intervals(r), u, v, d)
        many = r.reshape(3, 3)
        tiled = pot.evaluate(many, pot.intervals(many), *(a.reshape(3, 3, 3) for a in (u, v, d)))
        np.testing.assert_array_equal(tiled.reshape(9, 3), actual)
        self.assertRaises(DomainError, pot.evaluate, many, pot.intervals(many), u, v, d)
        for i, z in enumerate(values.values()):
            expected = angular.Surface(plan.R, z, 2, 3).energy(r, u, v, d)
            np.testing.assert_allclose(actual[:, i], expected, rtol=0, atol=1e-12)

    def test_shared_inertia_and_isotropic_limit(self):
        t = 100
        sigma = nuclear.scale(2.01455, t)
        bridge = rotor_paths.Bridge((sigma / 0.75) ** 2)
        r = np.asarray(plan.R)
        grid = np.linspace(r[0], r[-1], 8193)
        v = 2 * (3 / r) ** 12 - 10 * (3 / r) ** 6
        pot = paths.Potentials({k: np.tile(v, (9, 1)) for k in paths.NAMES})
        central = pot.surfaces["rigid"].spline(grid)[0] / t
        out = paths.batch(np.random.default_rng(7689), t, sigma, [bridge] * 3, pot, grid, central, 0.75)
        self.assertEqual(out.shape, (3, 3, 3))
        np.testing.assert_allclose(out, np.broadcast_to(out[0, 0], out.shape), atol=1e-12, rtol=0)
        args = rotor_paths.Bridge(0.8)
        self.assertRaises(DomainError, args.draw, 4, np.random.default_rng(0), level_seeds=[1])

    def test_nonlinear_switch_orders(self):
        offset = np.arange(24, dtype=float).reshape(8, 3)
        blocks = {
            k: np.stack([offset + 2 * i - 3 * j + i * j for j in range(3)], axis=1)
            for i, k in enumerate(paths.NAMES)
        }
        parts = paths.split(blocks, 0, 2)
        for k, x in {"total": 2.0, "cross": 4.0, "inertia": -4.0, "interaction": 6.0}.items():
            np.testing.assert_array_equal(parts[k], np.full((8, 3), x))
        other = paths.split(blocks, 2, 0)
        np.testing.assert_allclose(parts["inertia"], -other["inertia"])
        np.testing.assert_allclose(parts["interaction"], -other["interaction"])

    def test_level_streams_against_free_rotor_trace(self):
        # Rejection rates differ between levels. Cross-check the new stream assignment
        # against the trace of a rotor in a field, evaluated in angular momentum space.
        rng = np.random.default_rng(777083)
        for time in (0.21, 0.87):
            exact = field_trace(time, 16, 2.0, 32)
            bridge = rotor_paths.Bridge(time, 16)
            values = []
            for _ in range(8):
                seeds = rng.integers(0, 2**63, size=len(bridge.levels) + 1, dtype=np.uint64)
                a, sign = bridge.draw(4096, np.random.default_rng(seeds[0]), level_seeds=seeds[1:])
                offset = np.expm1(1 - 3 * (a[:, :, 2] ** 2).mean(axis=1))
                values.append([1 + bridge.weight(sign, frac) * offset for frac in (0, 1)])
            for x, target in zip(np.concatenate(values, axis=1), exact, strict=True):
                self.assertLess(abs(x.mean() - target), 5 * x.std(ddof=1) / math.sqrt(len(x)))


class ElectronicArchive(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.lock = bond.protocol()
        cls.raw = score.load_diagnostic("H2.stretch.json")
        cls.proof = score.load_diagnostic("H2.stretch-score.json")

    def test_frozen_predictions_and_separation(self):
        training = {"isolated": self.raw["isolated"], "pairs": self.raw["pairs"][:1248]}
        predictions = score.load_diagnostic("H2.stretch-prediction.json")
        self.assertEqual(cp.predict(training, self.lock), predictions)
        self.assertRaises(DomainError, cp.predict, self.raw, self.lock)
        training["pairs"].append(self.raw["pairs"][1248])
        self.assertRaises(ValueError, cp.predict, training, self.lock)
        for name, key, n in (("radial", "extra_K", 27), ("angular", "fine_K", 24)):
            report = self.proof[name]
            actual = np.array(report["actual_K"])
            err = predictions[key] - actual
            passed = np.abs(err) <= np.maximum(0.25, 0.15 * abs(actual))
            np.testing.assert_array_equal(err, report["signed_K"])
            self.assertEqual((report["count"], report["hits"]), (n, passed.sum()))
            self.assertEqual(report["misses"], np.argwhere(~passed).tolist())

    def test_ghosts_order_provenance_and_state(self):
        for key, bad in (
            ("lock", ""),
            ("grants", ["validation"]),
            ("admitted", True),
            ("writes_to_chemdb", True),
            ("peak_worker_MiB", 0),
            ("post_reveal", 1),
            ("elapsed_s", self.lock["time_limit_s"]),
        ):
            self.assertRaises(DomainError, cp.records, self.raw | {key: bad}, self.lock)
        bad = copy.deepcopy(self.raw)
        a, b = bad["pairs"][:2]
        bad["pairs"][:2] = [b, a]
        self.assertRaises(DomainError, cp.records, bad, self.lock)
        bad["pairs"][:2] = [a, b]
        a["hartree"] = a["hartree"][1:]
        self.assertRaises(DomainError, cp.records, bad, self.lock)
        bad["pairs"][0] = self.raw["pairs"][0]
        bad["bond"]["rules"]["2"]["weight"].reverse()
        self.assertRaises(DomainError, cp.records, bad, self.lock)
        energies = [row["hartree"][0] for row in self.raw["isolated"]]
        self.assertRaises(DomainError, bond.analyze, self.lock | {"tail_mass": 0}, energies)

    def test_direct_cp_product_and_displacements(self):
        lookup = {tuple(v["job"]): v["hartree"] for v in self.raw["pairs"]}
        for i in range(9):
            for ir, r in enumerate(plan.R):
                for n, name in enumerate(paths.NAMES):
                    weights = self.raw["bond"]["rules"][str(n)]["weight"]
                    for k, series in ((3, "CCSD_T_K"), (1, "MP2_K")):
                        total = 0.0
                        for j, x in enumerate(weights):
                            for h, y in enumerate(weights):
                                key = ("coarse", i, r, n, j, h)
                                if key not in lookup:
                                    self.assertEqual(*self.lock["coarse"][i][:2])
                                    key = ("coarse", i, r, n, h, j)
                                left, right, both = lookup[key]
                                total += x * y * (both[k] - (left[k] + right[k]))
                        self.assertAlmostEqual(
                            total * self.lock["hartree_K"], self.proof[series][name][i][ir], delta=2e-10
                        )

    def test_control_failures_block_integration(self):
        self.assertEqual(cp.evaluate((HERE / "diagnostics/H2.stretch.json").read_bytes()), self.proof)
        for kind in ("repeat", "coarse"):
            bad = copy.deepcopy(self.raw)
            row = next(
                row
                for row in bad["pairs"]
                if row["job"][0] == kind and (kind == "repeat" or row["job"][3] == 4)
            )
            row["hartree"][2][3] += 0.01
            test = cp.evaluate(json.dumps(bad).encode())
            self.assertFalse(test["integrate"])
            if kind == "repeat":
                self.assertGreater(test["repeat_K"], self.lock["repeat_K"])
            else:
                self.assertFalse(all(row["within"] for row in test["quadrature"]))


class DiluteGas(unittest.TestCase):
    def test_band_and_relaxation(self):
        raw = score.load_diagnostic("H2.stretch.json")
        saved = score.load_diagnostic("H2.stretch-relax.json")
        self.assertEqual(relax.evaluate(), saved)
        self.assertEqual(len(saved["quadrature"]), 18)
        self.assertLessEqual(np.max(saved["relaxation_K"]), 1e-8)
        ok = True
        for row in saved["quadrature"]:
            delta = abs(row["higher_K"] - row["lower_K"])
            ok &= delta <= max(0.02, 0.1 * abs(row["higher_K"]))
        self.assertEqual(ok, saved["integrate"])
        band = saved["band"]
        self.assertEqual(len(band["partitions"]), 12)
        for row in band["partitions"]:
            t = row["T_K"]
            for k, key in (("radial", "ground_band_K"), ("rigid", "rigid_K")):
                z = math.fsum(
                    (2 * j + 1) * math.exp(-e / t) for j, e in enumerate(band[key]) if j % 2 == row["parity"]
                )
                self.assertAlmostEqual(z, row[k], places=11)
            self.assertAlmostEqual(row["rigid"] / row["radial"] - 1, row["relative_error"])
        lock = bond.protocol()
        props, x, p, _, _ = relax.radial_grid(lock, [z["hartree"][0] for z in raw["isolated"]])
        self.assertAlmostEqual(p @ x, props["mean_A"])
        self.assertAlmostEqual(p @ x**-2, props["effective_A"] ** -2)
        # The unperturbed ground wavefunction is an admissible trial at every J.
        self.assertTrue(np.all(np.diff(band["ground_band_K"]) > 0))
        self.assertTrue(np.all(np.subtract(band["ground_band_K"], band["rigid_K"]) <= 1e-8))
        self.assertAlmostEqual(2 * lock["kinetic_K_A2"] * (p @ x**-2), band["rigid_K"][1])

    def test_centrifugal_extension(self):
        lock = bond.protocol()
        raw = score.load_diagnostic("H2.stretch.json")
        saved = score.load_diagnostic("H2.stretch-relax.json")
        rotate = saved["rotation"]
        state, data = cp.records(raw, lock)
        props, x, p, u, t = relax.radial_grid(lock, [row["hartree"][0] for row in raw["isolated"]])
        free, probabilities = relax.band(lock, x, u, t, props)
        np.testing.assert_allclose(probabilities[0], p, atol=1e-12)
        self.assertTrue(np.all(np.diff(probabilities @ x) > 0))
        decisions = []
        for temp, row in zip(plan.T, rotate["rows"], strict=True):
            self.assertEqual(temp, row["T_K"])
            fractions = np.asarray(row["fractions"])
            self.assertAlmostEqual(sum(fractions[::2]), 0.25)
            self.assertAlmostEqual(sum(fractions[1::2]), 0.75)
            for j in range(2, 13):
                gap = free["ground_band_K"][j] - free["ground_band_K"][j - 2]
                self.assertAlmostEqual(
                    fractions[j] / fractions[j - 2], (2 * j + 1) / (2 * j - 3) * math.exp(-gap / temp)
                )
            mean = sum(f * float(q @ x) for q, f in zip(probabilities, fractions, strict=True))
            self.assertAlmostEqual(mean - props["mean_A"], row["mean_shift_A"])
            for n in plan.ORDERS:
                rule = state["rules"][str(n)]
                np.testing.assert_allclose(relax.thermal_weights(x, p, rule), rule["weight"], atol=1e-11)
                w = np.asarray(row["weights"][str(n)])
                self.assertTrue(np.all(w > 0))
                self.assertAlmostEqual(w.sum(), 1)
                self.assertAlmostEqual(w @ rule["length_A"], mean)
            self.assertEqual(len(row["quadrature"]), 18)
            for z in row["quadrature"]:
                for index, key in enumerate(("lower_K", "higher_K")):
                    n = z["lower_order"] + index
                    v = relax.field(data, lock, z["i"], z["r_A"], n)
                    w = row["weights"][str(n)]
                    w0 = state["rules"][str(n)]["weight"]
                    delta = np.outer(w, w) - np.outer(w0, w0)
                    self.assertAlmostEqual(float(np.sum(delta * v.T)), z[key], places=10)
                decisions.append(abs(z["lower_K"] - z["higher_K"]) <= max(0.03, 0.1 * abs(z["higher_K"])))
        self.assertEqual(len(decisions), 108)
        self.assertEqual(all(decisions), rotate["integrate"])

    def test_all_paired_statistics(self):
        _, relaxed, record = score.hydrogen_stretch()
        lock = bond.protocol()
        _, grids, rotation = paths.model_inputs(lock)
        self.assertEqual("relaxed" in grids, relaxed["integrate"])
        self.assertEqual(record["checks"], paths.assess(record["rows"]))

        def verify(x, stat):
            self.assertAlmostEqual(np.mean(x), stat["mean"], places=11)
            self.assertAlmostEqual(np.std(x, ddof=1) / math.sqrt(8), stat["SE"], places=11)

        for row in record["rows"]:
            blocks = {k: np.asarray(b) for k, b in row["blocks"].items()}
            self.assertEqual(set(grids) | ({"rotating"} if rotation else set()), set(blocks))
            for key, block in blocks.items():
                self.assertEqual(block.shape, (8, 3, 3))
                for i in range(3):
                    verify(block[:, i, 2], row["quantum"][key][i])
            for name, ref in row["shifts"].items():
                verify((blocks[name] - blocks["averaged"])[:, 2, 2], ref)
            for name, i, j in (("minimum", 0, 1), ("motion", 1, 2), ("net", 0, 2), ("transfer", 0, 2)):
                prefix = "high_" if name == "transfer" else ""
                a, b = (blocks[prefix + paths.NAMES[q]] for q in (i, j))
                delta = b[:, j] - a[:, i]
                off = b[:, i] - a[:, j]
                ref = row["changes"][name]
                verify(delta[:, 2], ref["total"])
                verify((delta + off)[:, 2] / 2, ref["interaction"])
                verify((delta - off)[:, 2] / 2, ref["inertia"])
                verify(delta[:, 2] - delta[:, 1], ref["slices"])
                self.assertAlmostEqual(sum(ref["bands"]["signed"]), ref["classical"], places=8)
                self.assertTrue(
                    np.all(np.abs(ref["bands"]["signed"]) <= np.asarray(ref["bands"]["absolute"]) + 1e-12)
                )
            new = paths.summarize(lock, row["T_K"], row["seeds"], row["classical"], blocks, grids)
            self.assertEqual(new, row)

    def test_separate_consumers(self):
        _, _, record = score.hydrogen_stretch()
        graph = explore.stretch_series()
        for row, bands in zip(record["rows"], graph["bands"], strict=True):
            paired = np.subtract(row["blocks"]["rotating"], row["blocks"]["averaged"])[:, 2]
            self.assertEqual(np.sum(paired[:, 2] > 0), bands["positive"])
            self.assertAlmostEqual(bands["short"] + bands["long"], bands["classical"], places=8)
            self.assertAlmostEqual(bands["slices"][2], row["shifts"]["rotating"]["mean"])
        # Preserve the counterexample, even at the coarsest resolution.
        self.assertFalse(record["checks"]["rotation_within"])
        self.assertTrue(all(v > 0 for v in graph["bands"][-1]["slices"]))
        self.assertEqual(graph["bands"][-1]["positive"], 8)
        self.assertEqual(graph["bands"][-2]["positive"], 0)
        comparison = score.diagnostics({"species": "H2", "B2_cm3_mol": [[t, 0.0] for t in plan.T]})
        r, p = np.array(graph["density"]).T
        self.assertAlmostEqual(p.sum() * (r[1] - r[0]), 1, delta=1e-4)
        for row, chart in zip(record["rows"], graph["rows"], strict=True):
            t = str(row["T_K"])
            self.assertEqual(row["quantum"], chart["quantum"])
            self.assertEqual(row["changes"], chart["changes"])
            for name, est in row["quantum"].items():
                bare = name.removeprefix("high_")
                j = {"rigid": 0, "equilibrium": 1}.get(bare, 2)
                self.assertEqual(comparison["stretch/" + name]["rows"][t]["error"], est[j]["mean"])


if __name__ == "__main__":
    unittest.main()

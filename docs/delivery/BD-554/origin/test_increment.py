"""Independent geometry, rank, isolation and integration checks for the sparse correction."""

import copy
import hashlib
import math
import sys
import unittest
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import explore
import forecast
import increment
import nitrogen
import surface
import virial
from study import DomainError, read_json


class Geometry(unittest.TestCase):
    def test_rigid_sites_and_symmetries(self):
        # Construct the four sites as Cartesian vectors instead of using axis contractions.
        bond = 1.12
        for a, b, phi, w in surface.orientations(3, 4):
            r = 3.51
            xyz = np.array([0.0, 0.0, r])
            u = np.array([math.sqrt(1 - a * a), 0.0, a])
            v = np.array([math.sqrt(1 - b * b) * math.cos(phi), math.sqrt(1 - b * b) * math.sin(phi), b])
            distances = np.array(
                [np.linalg.norm(xyz + bond / 2 * (i * u - j * v)) for i in (1, -1) for j in (1, -1)]
            )
            variants = [(a, b, phi, w), (b, a, -phi, w), (-a, b, phi + math.pi, w), (-a, -b, phi, w)]
            matrix, scale = increment.features(bond, variants, [r])
            for row in matrix[:, 0]:
                np.testing.assert_allclose(row, matrix[0, 0], rtol=1e-11, atol=1e-11)
                self.assertAlmostEqual(row[4], np.mean((4 / distances) ** 8))
                self.assertAlmostEqual(row[5], np.exp(-3 * (distances - 3.5)).mean())
                self.assertAlmostEqual(row[6], np.exp(-4.5 * (distances - 3.5)).mean())
            self.assertAlmostEqual(scale[0, 0], (4 / r) ** 6 + matrix[0, 0, 5])

    def test_long_range(self):
        for n, m in ((2, 3), (3, 4)):
            poses = np.array(list(surface.orientations(n, m)))
            terms, _ = increment.features(1.12, poses, [8.0, 16.0])
            mean = poses[:, -1] @ terms[:, 0]
            # Isotropic average of a permanent quadrupole vanishes. The average
            # square of the dipole tensor contraction is (1+1+4)/9.
            np.testing.assert_allclose(mean[:4], [0, 1 / 64, 2 / 3 / 64, 2 / 3 / 64], atol=1e-13)
            np.testing.assert_allclose(terms[:, 0, :4], terms[:, 1, :4] * [32, 64, 64, 64], atol=1e-14)

    def test_weighted_recovery_and_degeneracy(self):
        training = [(a, r) for rule, _, r, a in nitrogen.tasks() if rule == "basis"]
        coeff = np.arange(1.0, 9.0)
        exact = [float(increment.features(1.0, [a], [r])[0][0, 0] @ coeff) for a, r in training]
        measured, _ = increment.fit(1.0, training, exact)
        np.testing.assert_allclose(measured, coeff, rtol=1e-11)
        self.assertRaises(DomainError, increment.fit, 1.0, training[:1] * 12, exact[:12])
        self.assertRaises(DomainError, increment.features, 1.0, [training[0][0]], [0.9])

    def test_magnitude_alone_can_hide_a_sign_flip(self):
        result = increment.h2_stress(increment.fixed_inputs()[0])
        self.assertEqual(result["test_points"], 486)
        self.assertTrue(result["comparison"]["within"])
        self.assertEqual(result["comparison"]["opposite_sign_K"], [100])


class Transfer(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.blob = (increment.DATA / "N2.sparse.json").read_bytes()
        cls.raw = read_json(cls.blob)

    def test_reserved_outcomes_cannot_affect_fit(self):
        bond, poses, y = increment.study(self.raw)
        self.assertEqual(len(poses), 21)
        before, _ = increment.fit(bond, poses, y)
        changed = copy.deepcopy(self.raw)
        for entry in changed["rows"][len(nitrogen.TRAIN) :]:
            entry["energies_K"][3] += 50.0
        after, _ = increment.fit(*increment.study(changed))
        np.testing.assert_array_equal(before, after)
        a, b = (
            increment.residuals(bond, before, r["rows"][len(nitrogen.TRAIN) :]) for r in (self.raw, changed)
        )
        self.assertEqual(len(a), 6)
        for x, z in zip(a, b, strict=True):
            self.assertAlmostEqual(x["signed_error_K"] - z["signed_error_K"], 50.0)

    def test_input_provenance(self):
        for fault in ("order", "boolean", "version", "mp2", "missing", "core"):
            data = copy.deepcopy(self.raw)
            if fault == "order":
                data["rows"].reverse()
            elif fault == "boolean":
                data["rows"][-1]["energies_K"][2] = True
            elif fault == "version":
                data["pyscf"] = "unknown"
            elif fault == "mp2":
                data["rows"][0]["energies_K"][1] += 1.0
            elif fault == "missing":
                data["rows"].pop()
            else:
                data["frozen_core_per_N"] = True
            with self.subTest(fault=fault), self.assertRaises(DomainError):
                increment.study(data)

    def test_displayed_corrections_recompute_both_endpoints(self):
        for name in ("H2", "N2"):
            pair, archived = explore.composite(name)
            actual = forecast.solve(pair, floor=8 if name == "H2" else 30)
            for field in ("normal", "critical", "B2_cm3_mol"):
                for key, value in archived[field].items():
                    self.assertAlmostEqual(actual[field][key], value, delta=max(abs(value) * 1e-8, 1e-10))
            points = explore.tables(name, post_reveal=True)["composite"]["points"]
            self.assertEqual(points[0], archived["normal"])
            self.assertEqual(points[-1]["T_K"], archived["critical"]["T_K"])
            self.assertFalse(any("test" in row for row in points))

    def test_aggregate_replays_and_gates(self):
        saved = read_json((increment.DATA / "increment.json").read_bytes())
        self.assertEqual(saved["input_sha256"], hashlib.sha256(self.blob).hexdigest())
        primary = virial.frozen("N2", "primary")
        angles, u = increment.mesh(primary)
        correction = (
            increment.features(primary["bond_A"], angles, surface.RADII)[0]
            @ increment.fit(*increment.study(self.raw))[0]
        )
        np.testing.assert_allclose(correction, saved["delta_K"], atol=1e-7)
        calc = virial.b2(surface.RADII, u + correction, angles[:, -1], 32)
        np.testing.assert_allclose(calc, saved["B2"], atol=1e-7)
        self.assertEqual(len(saved["delete_one"]), 21)
        self.assertEqual(
            saved["screens"]["reserved"],
            all(
                abs(row["signed_error_K"]) <= max(0.2, 0.1 * abs(row["direct_K"]))
                for row in saved["reserved"]
            ),
        )
        self.assertEqual(saved["passes_declared_screens"], all(saved["screens"].values()))


if __name__ == "__main__":
    unittest.main(verbosity=2)

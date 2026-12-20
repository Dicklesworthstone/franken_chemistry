"""Adversarial input, energy-transfer, mixture and archive checks for #1899, #1900 and #1902."""

import copy
import hashlib
import sys
import unittest
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import bond_check
import coupled
import explore
import forecast
import hydrogen
import hydrogen_check
import increment
import score
import virial
from study import DomainError, read_json

DATA = HERE / "diagnostics"


class Hydrogen(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.control = score.load_diagnostic("H2.basis.json")
        cls.study = score.load_diagnostic("rotors.json")
        cls.blob = (DATA / "H2.qz.json").read_bytes()
        cls.raw = read_json(cls.blob)
        cls.parent = hydrogen.parent()

    def test_hydrogen_protocol(self):
        hydrogen_check.validate(self.raw, self.parent)
        for key, value in [
            ("basis", "aug-cc-pvdz"),
            ("post_reveal", False),
            ("frozen_core_per_H", False),
            ("bond_A", 0.73),
            ("admitted", True),
            ("curves", self.raw["curves"][1:]),
        ]:
            with self.subTest(key=key), self.assertRaises(DomainError):
                hydrogen_check.validate({**self.raw, key: value}, self.parent)
        raw = copy.deepcopy(self.raw)
        raw["curves"][0]["energies_K"][1][1] = True
        self.assertRaises(DomainError, hydrogen_check.validate, raw, self.parent)
        raw = copy.deepcopy(self.raw)
        raw["curves"].reverse()
        self.assertRaises(DomainError, hydrogen_check.validate, raw, self.parent)

    def test_paired_inputs(self):
        a, b = self.control, self.study
        self.assertEqual(a["input_sha256"], hashlib.sha256(self.blob).hexdigest())
        self.assertEqual(
            b["input_sha256"], hashlib.sha256((DATA / "H2.matched.json").read_bytes()).hexdigest()
        )
        self.assertEqual(a["rotors_sha256"], score.DIAGNOSTICS["rotors.json"])
        self.assertEqual(a["angular_count"], 9)
        for row, paired in zip(b["rows"], a["paired"], strict=True):
            self.assertEqual(row["T_K"], paired["T_K"])
            self.assertEqual(row["B2"]["coarse"][-1], paired["TZ"])
            classical = a["classical"]["composite"]["QZ"]["B2_cm3_mol"][str(row["T_K"])]
            qz = classical + np.array(paired["QZ_delta_blocks"])[:, -1]
            self.assertAlmostEqual(qz.mean(), paired["QZ"]["mean"], places=10)
            tz = row["classical"]["coarse"] + np.array(row["delta_blocks"]["coarse"])[:, -1]
            np.testing.assert_allclose(tz.mean() - qz.mean(), paired["TZ_minus_QZ"]["mean"], atol=1e-12)
            self.assertAlmostEqual((tz - qz).std(ddof=1) / np.sqrt(8), paired["TZ_minus_QZ"]["SE"], places=11)
        self.assertFalse(a["TZ_minus_QZ"]["within"])
        self.assertEqual(a["classical"]["composite"]["TZ_minus_QZ"]["opposite_sign_K"], [100])
        self.assertEqual(a["TZ_minus_QZ"]["opposite_sign_K"], [])
        self.assertEqual(
            [r["T_K"] for r in b["rows"] if r["normal_minus_central"]["resolved_change"]], [100, 150, 200]
        )

    def test_mixture_projection(self):
        for row, chart in zip(self.study["rows"], explore.spin_series(), strict=True):
            self.assertEqual(chart["T"], row["T_K"])
            even, cross, odd, central = np.asarray(chart["pairs"]).T
            for fraction, field in [(0, "even"), (0.75, "cells"), (1, "odd")]:
                result = (
                    (1 - fraction) ** 2 * even + 2 * fraction * (1 - fraction) * cross + fraction**2 * odd
                )
                obs = coupled.summary(result + chart["base"])
                for key in ("mean", "SE"):
                    self.assertAlmostEqual(obs[key], row["B2"][field][-1][key], places=11)
            self.assertAlmostEqual(chart["base"] + np.mean(central), row["B2"]["translation"][-1]["mean"])
            self.assertTrue(row["numerical_screens_met"])
            self.assertLess(abs(row["smooth_quadrature_change"]), 1e-8)

    def test_integrity(self):
        for record in (self.control, self.study):
            self.assertTrue(record["post_reveal"])
            self.assertFalse(record["admitted"])
            self.assertFalse(record["writes_to_chemdb"])
            self.assertEqual(record["grants"], [])
            self.assertEqual(record["parent_sha256"], score.FROZEN["H2"])
        self.assertFalse(self.study["intermolecular_exchange"])
        self.assertEqual(self.study["odd_fraction"], 0.75)
        self.assertEqual(self.study["slices"], [16, 32, 64])
        self.assertEqual(len({j for row in self.study["rows"] for j in row["seeds"]}), 48)


class Nitrogen(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.blob = (DATA / "N2.fixed.json").read_bytes()
        cls.raw = read_json(cls.blob)
        cls.study = score.load_diagnostic("bond.json")
        cls.reference = increment.fixed_inputs()[2]

    def test_replay_fixed(self):
        self.assertEqual(bond_check.diagnose(self.blob), self.study)
        self.assertEqual(self.study["parent_sha256"], score.FROZEN["N2"])
        self.assertEqual(self.study["matched_bond_A"], virial.frozen("N2", "primary")["bond_A"])
        self.assertNotEqual(self.study["prior_bond_A"], self.study["matched_bond_A"])
        self.assertLess(self.study["max_replay_K"], 0.01)
        self.assertEqual(len(self.study["direct"]), 27)
        self.assertFalse(self.study["admitted"])
        self.assertTrue(self.study["post_reveal"])
        self.assertFalse(self.study["writes_to_chemdb"])

    def test_matched_controls(self):
        r = self.study
        for model, (pair, prediction) in explore.matched_models().items():
            self.assertEqual(forecast.solve(pair), prediction, model)
        for key, model in r["models"].items():
            self.assertEqual(len(model["delete_one"]), 21)
            prior = score.load_diagnostic("basis.json")["composite"]["phase"][key]
            diff = np.subtract(
                list(prior["B2_cm3_mol"].values()), list(model["matched"]["B2_cm3_mol"].values())
            )
            np.testing.assert_allclose(diff, model["prior_minus_matched"]["delta"], atol=1e-10)
        for key in ("matched", "transferred"):
            self.assertEqual(len(r["held_out"][key]), 6)
            for pose, expected in zip(r["held_out"][key], r["direct"][21:], strict=True):
                self.assertEqual(pose["angle_index"], expected["index"])
                self.assertEqual(pose["direct_K"], expected["direct_K"])

    def test_six_withheld(self):
        x = copy.deepcopy(self.raw)
        for row in x["rows"][21:]:
            row["energies_K"][3] += 999
        c, cond, m = bond_check.fit(x)
        d, ref, n = bond_check.fit(self.raw)
        np.testing.assert_array_equal(c, d)
        np.testing.assert_array_equal(m, n)
        self.assertEqual(cond, ref)

    def test_malformed(self):
        for key, value in [
            ("post_reveal", False),
            ("bond_A", self.study["prior_bond_A"]),
            ("admitted", True),
            ("frozen_core_per_N", True),
            ("rows", self.raw["rows"][:-1]),
        ]:
            with self.subTest(key=key), self.assertRaises(DomainError):
                bond_check.validate({**self.raw, key: value}, self.reference)
        for j, value in [(0, False), (1, None), (2, True), (3, float("nan")), (0, 0.0), (1, 0.0)]:
            raw = copy.deepcopy(self.raw)
            raw["rows"][0]["energies_K"][j] = value
            self.assertRaises(DomainError, bond_check.validate, raw, self.reference)
        self.assertRaises(
            DomainError,
            bond_check.validate,
            read_json((DATA / "N2.sparse.json").read_bytes()),
            self.reference,
        )


if __name__ == "__main__":
    unittest.main()

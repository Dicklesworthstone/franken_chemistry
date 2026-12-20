"""Raw to fluid and paired quantum checks of the direct H₂ correlation experiment."""

import copy
import hashlib
import sys
import unittest
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import angular
import correlation_check as cc
import explore
import hydrogen
import increment
import score
import virial
from study import DomainError, read_json

DATA = HERE / "diagnostics"


class Direct(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.blob = (DATA / "H2.cc-tz.json").read_bytes()
        cls.raw = read_json(cls.blob)
        cls.report = score.load_diagnostic("H2.correlation.json")
        cls.w, cls.grids, cls.replayed, cls.held = cc.prepare(cls.raw)

    def test_electronic_grid(self):
        study = self.report
        self.assertEqual(study["input_sha256"], hashlib.sha256(self.blob).hexdigest())
        self.assertEqual(study["basis_sha256"], score.DIAGNOSTICS["H2.basis.json"])
        self.assertEqual(study["rotors_sha256"], score.DIAGNOSTICS["rotors.json"])
        self.assertEqual(study["parent_sha256"], score.FROZEN["H2"])
        self.assertTrue(study["post_reveal"])
        self.assertFalse(study["admitted"] or study["grants"] or study["writes_to_chemdb"])
        self.assertEqual(self.replayed, study["max_MP2_replay_K"])
        self.assertLess(self.replayed, 0.01)
        self.assertEqual(self.held, study["held_out"])
        self.assertEqual(len(self.held), 27)
        self.assertEqual(cc.classical(self.w, self.grids), study["classical"])
        direct = self.grids["TZ_direct"][1]
        self.assertEqual(direct.shape, (9, 26))
        np.testing.assert_array_equal(
            direct, np.array([r["energies_K"] for r in self.raw["curves"]])[:, :, 3]
        )
        self.assertEqual(self.grids["TZ_refined"][1].shape, (9, 29))
        mp2 = np.array([r["energies_K"] for r in self.raw["curves"]])[:, :, 1]
        qz = increment.mesh(read_json((DATA / "H2.qz.json").read_bytes()))[1]
        np.testing.assert_allclose(self.grids["QZ_dTZ"][1] - direct, qz - mp2, rtol=0, atol=1e-10)

    def test_blind_radii(self):
        raw = copy.deepcopy(self.raw)
        for row in raw["curves"]:
            for energies in row["reserved_K"]:
                energies[3] += 1000
        _, grids, _, held = cc.prepare(raw)
        for key in self.grids:
            if key != "TZ_refined":
                np.testing.assert_array_equal(self.grids[key][1], grids[key][1])
        self.assertFalse(np.array_equal(grids["TZ_refined"][1], self.grids["TZ_refined"][1]))
        self.assertEqual([r["interpolated_K"] for r in held], [r["interpolated_K"] for r in self.held])
        self.assertFalse(any(r["within"] for r in held))

    def test_independent_integrals(self):
        for k, (r, u) in self.grids.items():
            s = angular.Surface(r, u, 2, 3)
            for t in cc.TEMPS:
                observed = self.report["classical"][k]["B2_cm3_mol"][str(t)]
                self.assertAlmostEqual(s.classical(t), observed, places=10)
        for check in self.report["tests"].values():
            for t, dist, change in zip(
                cc.TEMPS, check["classical_shells"], check["classical"]["new_minus_old"], strict=True
            ):
                old, new = self.grids[check["old"]], self.grids[check["new"]]
                self.assertEqual(dist, cc.shells(old, new, self.w, t))
                self.assertAlmostEqual(sum(dist["signed"]), change, places=8)
                self.assertEqual(len(dist["edges_A"]), len(dist["signed"]) + 1)
                self.assertTrue(np.all(np.asarray(dist["absolute"]) + 1e-12 >= np.abs(dist["signed"])))
                opposite = cc.shells(new, old, self.w, t)
                np.testing.assert_allclose(opposite["signed"], -np.array(dist["signed"]), atol=1e-12)

    def test_every_paired_difference(self):
        old = score.load_diagnostic("H2.basis.json")
        for row, prior in zip(self.report["paired"], old["paired"], strict=True):
            self.assertEqual(row["T_K"], prior["T_K"])
            for k, a in row["blocks"].items():
                x = np.asarray(a)
                self.assertEqual(x.shape, (8, 3))
                for j, s in enumerate(row["B2"][k]):
                    self.assertAlmostEqual(x[:, j].mean(), s["mean"], places=11)
                    self.assertAlmostEqual(x[:, j].std(ddof=1) / np.sqrt(8), s["SE"], places=11)
                if k in ("TZ_dDZ", "QZ_dDZ"):
                    self.assertAlmostEqual(x[:, -1].mean(), prior[k[:2]]["mean"], places=10)
            for field, (a, b) in cc.TESTS.items():
                change = row["changes"][field]
                paired = np.subtract(row["blocks"][b], row["blocks"][a])[:, -1]
                self.assertAlmostEqual(change["mean"], paired.mean(), places=11)
                self.assertAlmostEqual(change["SE"], paired.std(ddof=1) / np.sqrt(8), places=11)
                self.assertEqual(change["resolved_change"], abs(change["mean"]) > max(0.1, 3 * change["SE"]))
        for item in self.report["tests"].values():
            for mode in ("classical", "coupled"):
                test = item[mode]
                self.assertEqual(
                    test["within"],
                    all(abs(x) <= tol for x, tol in zip(test["new_minus_old"], test["limit"], strict=True)),
                )
        flip = cc.compare([0.1] * 6, [-0.1] * 6)
        self.assertTrue(flip["within"])
        self.assertEqual(flip["opposite_sign_K"], list(cc.TEMPS))

    def test_inputs(self):
        for field, bad in [
            ("post_reveal", False),
            ("admitted", True),
            ("frozen_core_per_H", False),
            ("basis", "aug-cc-pvdz"),
            ("bond_A", 0.71),
            ("curves", self.raw["curves"][::-1]),
            ("reserved_A", []),
        ]:
            self.assertRaises(DomainError, cc.validate, {**self.raw, field: bad}, hydrogen.parent())
        for field, i, value in [
            ("energies_K", 1, 123456.0),
            ("energies_K", 3, True),
            ("reserved_K", 3, float("inf")),
        ]:
            raw = copy.deepcopy(self.raw)
            raw["curves"][0][field][0][i] = value
            self.assertRaises(DomainError, cc.prepare, raw)

    def test_score_and_display(self):
        # An invented zero table exercises bookkeeping only and cannot contribute a pass.
        control = score.diagnostics({"species": "H2", "B2_cm3_mol": [[t, 0.0] for t in cc.TEMPS]})
        for entry, row in zip(explore.spin_series(), self.report["paired"], strict=True):
            for k, x in row["B2"].items():
                label = "direct/rigid/" + k
                self.assertNotIn("passed", control[label])
                self.assertEqual(entry["electronic"][k], x[-1])
                self.assertEqual(control[label]["rows"][str(row["T_K"])]["error"], x[-1]["mean"])
        self.assertEqual(set(cc.TEMPS), set(virial.TEMPERATURES))


if __name__ == "__main__":
    unittest.main()

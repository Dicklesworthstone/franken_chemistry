"""Check geometry custody, sparse approximation and propagation to the study."""

import copy
import sys
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import basis
import basis_check as bc
import explore
import forecast
import score
import virial
from study import DomainError, read_json


class Basis(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        d = HERE / "diagnostics"
        cls.sparse = (d / "N2.qz.json").read_bytes()
        cls.grid = (d / "N2.grid.json").read_bytes()
        cls.raw = read_json(cls.sparse)
        cls.full = read_json(cls.grid)
        cls.ref = virial.frozen("N2", "primary")
        cls.report = score.load_diagnostic("basis.json")

    def test_sparse_blinding(self):
        altered = copy.deepcopy(self.raw)
        for row in altered["rows"][21:]:
            row["RHF_MP2_K"][1] += 1000
        self.assertEqual(bc.fit_inputs(altered, self.ref)[:2], bc.fit_inputs(self.raw, self.ref)[:2])
        x = self.report
        reserved = {(a["index"], a["r_A"]) for a in x["primary_holdouts"]}
        self.assertEqual(len(reserved), 483)
        self.assertFalse(reserved.intersection(basis.TRAIN))
        self.assertEqual(len(x["angular"]), 6)
        self.assertEqual(x["angular_pass_count"], 6)

    def test_method_and_geometry(self):
        for k, v in [
            ("admitted", True),
            ("post_reveal", False),
            ("basis", "aug-cc-pvtz"),
            ("frozen_core_per_N", True),
            ("parent_sha256", "x"),
            ("bond_A", 1.10),
        ]:
            self.assertRaises(DomainError, bc.fit_inputs, {**self.raw, k: v}, self.ref)
            self.assertRaises(DomainError, bc.validate_grid, {**self.full, k: v}, self.ref, self.raw)
        for k, v in [("index", False), ("grid", "angular"), ("r_A", 5.5), ("RHF_MP2_K", [1, True])]:
            x = copy.deepcopy(self.raw)
            x["rows"][1][k] = v
            self.assertRaises(DomainError, bc.fit_inputs, x, self.ref)

    def test_full_coverage_and_ghost_control(self):
        for k, v in [("orientation", []), ("energies_K", [[False, 0]] * 21)]:
            full = copy.deepcopy(self.full)
            full["curves"][-1][k] = v
            self.assertRaises(DomainError, bc.validate_grid, full, self.ref, self.raw)
        full = copy.deepcopy(self.full)
        full["curves"][12]["energies_K"][bc.R.index(4.12)][0] += 0.1
        self.assertRaises(DomainError, bc.validate_grid, full, self.ref, self.raw)
        self.assertRaises(
            ValueError, bc.validate_grid, {**full, "curves": full["curves"][:-1]}, self.ref, self.raw
        )

    def test_integrals(self):
        for method in ("MP2", "composite"):
            study = self.report[method]
            self.assertEqual(len(study["delete_one"]), 21)
            for what in ("TZ_minus_QZ", "sparse_minus_QZ"):
                for d, shell in zip(study[what]["delta"], study[what + "_shells"], strict=True):
                    self.assertAlmostEqual(d, sum(shell["signed_by_interval"]), places=10)
                    self.assertLessEqual(abs(d), shell["integral_abs"] + 1e-10)
        self.assertEqual(self.report["MP2"]["phase"]["TZ"], forecast.solve(forecast.model(self.ref)))
        self.assertEqual(
            self.report["composite"]["phase"]["TZ"], score.load_diagnostic("increment.json")["classical"]
        )

    def test_replay(self):
        self.assertEqual(bc.diagnose(self.sparse, self.grid), self.report)
        self.assertFalse(self.report["admitted"])
        self.assertFalse(self.report["writes_to_chemdb"])
        self.assertLess(self.report["maximum_ghost_discrepancy_K"], 0.01)
        for key, (model, result) in explore.qz_models().items():
            self.assertEqual(forecast.solve(model), result, key)

    def test_no_new_score(self):
        records = {
            "species": "N2",
            "phase": {key: {"control": [1]} for key in score.SCREENS},
            "B2_cm3_mol": [[100, 1], [400, 2]],
        }
        result = score.basis_errors(records)
        self.assertEqual(
            set(result),
            {
                "MP2/TZ",
                "MP2/QZ",
                "MP2/sparse_QZ",
                "composite/TZ",
                "composite/QZ",
                "composite/sparse_QZ",
                "matched/TZ",
                "matched/QZ",
            },
        )
        for row in result.values():
            self.assertEqual(row["B2_cm3_mol"]["coverage"], [6, 6])
            self.assertTrue(all(entry["within"] is None for entry in row["phase"].values()))
        self.assertRaises(DomainError, score.basis_errors, {**records, "species": "H2"})


if __name__ == "__main__":
    unittest.main()

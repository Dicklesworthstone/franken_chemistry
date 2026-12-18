"""Composition, energy normalization and previously unassigned phase challenges."""

import sys
import unittest
from fractions import Fraction as F
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_endpoint as end
import route_phases as p


class TestPhases(unittest.TestCase):
    def test_formula_and_independent_balance(self):
        rows = p.example()["rows"]
        card = rows["3:2"]["card"]
        self.assertEqual(card["CHO"], [50, 88, 5])
        self.assertEqual(rows["1:3"]["card"]["CHO"], [40, 62, 4])
        self.assertEqual(p.normalize(card), (F(-411, 5), F(-409, 5)))
        # 3 mol M and 2 mol T at -100 and -50 J/mol. The formula lowers G by 10 J.
        self.assertEqual(sum(p.normalize(card)) / 2 - (3 * (-100) + 2 * (-50)) / 5, -2)
        self.assertEqual(rows["3:2"]["margin_J_mol_constituent"], ["-16/5", "-4/5"])
        for name in ("M", "T"):
            self.assertGreater(F(rows[name]["margin_J_mol_constituent"][0]), 0)
        card["unit"] = "J/mol_constituent"
        with self.assertRaises(p.DomainError):
            p.normalize(card)
        card["g"] = ["-82.2", "-81.8"]
        self.assertEqual(p.normalize(card), (F(-411, 5), F(-409, 5)))

    def test_reference_domain_and_wet_seed(self):
        v = p.example()["rows"]["1:3"]["card"]
        for k, val in [
            ("reference", dict(p.REFERENCE, menthol="D-menthol")),
            ("reference", dict(p.REFERENCE, zero="crystals")),
            ("vacancies", 1),
            ("MTC", [1, 3, 1]),
            ("trapped_g", "0.001"),
            ("CHO", [40, 63, 4]),
            ("signature", ""),
        ]:
            with self.subTest(k=k), self.assertRaises(p.DomainError):
                p.normalize(dict(v, **{k: val}))
        result = p.register()
        self.assertEqual(set(result["phases"]), set(result["unresolved"]))
        for label in p.SOLUTIONS:
            self.assertIsNone(result["phases"][label]["formula_MTC"])
            self.assertIn("composition domain", result["phases"][label]["missing"])
        self.assertTrue(result["stop"])

    def test_history_veto_without_unjustified_formula(self):
        plan = end.history.schedule("281.15", "private-form-test")
        packet = end.support.illustration()
        data = end.example(packet, plan, "0.01", "3:2")
        for label in (*p.SOLUTIONS, "C", "other_solid"):
            for rec in data["history"]["records"]:
                for sample in rec["samples"]:
                    sample["pxrd"] = label
            result = end.assess(packet, plan, "0.01", data)
            self.assertEqual(result["single_liquid"], "rejected")
            self.assertEqual(result["heat_cancellation"], "unresolved")
            self.assertEqual(len(result["persistent_units"]), 96)
        with self.assertRaises(p.DomainError):
            end.history.example(plan, "unknown")


if __name__ == "__main__":
    unittest.main()

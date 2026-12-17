"""No specimens required. The integer arithmetic oracle is independent of mass_feed."""

import json
import subprocess
import sys
import unittest
from fractions import Fraction
from pathlib import Path
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_inventory as route
from thermal_estimates import DomainError


class TestInventory(unittest.TestCase):
    def test_issued_and_hypothetical_are_distinct(self):
        result = route.inventory((Fraction(1, 3), Fraction(1, 6)))
        a, b = result["issued"]["separate"], result["issued"]["mix"]
        self.assertNotEqual(a["candidate_design_id"], b["candidate_design_id"])
        self.assertNotEqual(a["route_id"], b["route_id"])
        self.assertEqual(a["ingredient_ids"], b["ingredient_ids"])
        self.assertFalse(a["input"]["source_documents_verified"])
        self.assertFalse(b["input"]["source_documents_verified"])
        self.assertEqual(result["issued_split"]["carrier_fraction"],
                         {"menthol_bed": "794/6473", "thymol_bed": "5679/6473", "isolated": "0"})
        self.assertEqual(result["active_fill_g"], "100")
        self.assertEqual(Fraction(result["menthol_g"]) + Fraction(result["thymol_g"])
                         + Fraction(result["total_carrier_g"]), 100)
        for name, arm in result["hypothetical"].items():
            self.assertEqual(set(arm), {"carrier_fraction", "carrier_g"})
            self.assertEqual(sum(map(Fraction, arm["carrier_g"].values())), Fraction(12946, 1000))
            if name == "custom":
                self.assertEqual(arm["carrier_fraction"]["isolated"], "1/2")
            else:
                slot = {"all_M": "menthol_bed", "all_T": "thymol_bed", "isolated": "isolated"}[name]
                self.assertEqual(arm["carrier_fraction"][slot], "1")

    def test_integer_milligram_oracle(self):
        for k in range(12947):
            grams = route.allocation(Fraction("12.946"), Fraction(k, 12946),
                                     Fraction(12946 - k, 12946))["carrier_g"]
            self.assertEqual(Fraction(grams["menthol_bed"]) * 1000, k)
            self.assertEqual(Fraction(grams["thymol_bed"]) * 1000, 12946 - k)
            self.assertEqual(grams["isolated"], "0")

    def test_impossible_or_inexact_input(self):
        for args in [(0, 0, 0), (1, -1, 1), (1, 1, Fraction(1, 10**30)), (1, 0.0, 0), (1, True, 0)]:
            with self.subTest(args=args), self.assertRaises(DomainError):
                route.allocation(*args)

    def test_corrupted_archive_refuses_before_use(self):
        source = (route.trial.HERE / "clearing_recipes.json").read_bytes()
        for fault in ("missing", "order", "duplicate", "basis", "substitution", "mass"):
            records = json.loads(source)
            slots = records[1]["slots"]
            if fault == "missing":
                records = records[:1]
            elif fault == "order":
                records.reverse()
            elif fault == "duplicate":
                slots.append(slots[0])
            elif fault == "basis":
                records[1]["entry_basis"]["kind"] = "mole"
            elif fault == "substitution":
                slots[0]["ingredient"] = slots[1]["ingredient"]
            else:
                slots[0]["commanded_amount"]["value"] = "2"
            with (
                self.subTest(fault=fault),
                patch.object(Path, "read_bytes", return_value=json.dumps(records).encode()),
                self.assertRaisesRegex(DomainError, "issued recipe reports changed"),
            ):
                route.inventory()

    def test_document_substitution(self):
        original = Path.read_bytes

        def altered(path):
            return original(path) + (b" " if path.name == "clearing_mix.toml" else b"")

        with patch.object(Path, "read_bytes", altered), self.assertRaisesRegex(DomainError, "archived command"):
            route.inventory()

    def test_cli(self):
        def run(*args):
            return subprocess.run([sys.executable, "-IB", "-Werror", route.__file__, *args],
                                  capture_output=True, timeout=15, check=False)

        first = run()
        self.assertEqual(first.returncode, 0, first.stderr)
        self.assertEqual(first.stdout, run().stdout)
        self.assertEqual(json.loads(first.stdout), route.inventory())
        self.assertEqual(json.loads(run("1/2", "1/4").stdout)["hypothetical"]["custom"]
                         ["carrier_fraction"]["isolated"], "1/4")
        for args in [("2", "1"), ("1/0", "0"), ("1",)]:
            bad = run(*args)
            self.assertEqual(bad.returncode, 2)
            r = json.loads(bad.stdout)
            self.assertEqual(r["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
            self.assertTrue(r["fix"])
            self.assertFalse(r["admitted"])
            self.assertEqual(r["grants"], [])


if __name__ == "__main__":
    unittest.main()

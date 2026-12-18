"""Cross-calculator phase adversaries."""

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_challenge as c


class TestChallenge(unittest.TestCase):
    def test_cubic(self):
        for reverse in (True, False):
            f = c.path(reverse)
            self.assertEqual(f["g"]["C"], ["6912/25"] * 2)
            self.assertEqual(f["loop"]["interval"], ["0", "0"])
            self.assertIsNone(f["score"])
        d = c.derivatives()
        self.assertLess(d["entropy"]["illustrative_margin_J_mol"], 0)
        self.assertEqual(d["heat"]["illustrative_margin_J_mol"], 140)
        self.assertGreater(d["heat"]["h_J_mol"], 0)

    def test_admission(self):
        for k, v in (("colour", "Verified"), ("grants", ["transfer"]), ("admitted", True)):
            with self.assertRaises(c.DomainError):
                c.validate(dict(c.report(scope="synthetic"), **{k: v}))

    def test_combined_controls(self):
        r = c.replay()
        self.assertEqual([v["attempted"] for v in r["histories"].values()], [96] * 6)
        self.assertEqual(r["histories"]["seed"]["unresolved"], 1)
        self.assertEqual(r["histories"]["crystal"]["persistent"], 96)
        self.assertTrue(r["histories"]["late"]["stop"])
        self.assertTrue(r["histories"]["noise"]["stop"])
        self.assertEqual(r["stability"]["controls"]["unknown"]["missing"], ["M-in-1:3"])
        self.assertTrue(r["physical_use"])


if __name__ == "__main__":
    unittest.main()

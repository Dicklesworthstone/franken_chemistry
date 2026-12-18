"""End-to-end selection, exposure, grouped losses and negative controls."""

import sys
import unittest
from copy import deepcopy
from fractions import Fraction as F
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_holdout as r
from route_holdout import b, c, h, n, scoring


class Holdout(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.result = r.rehearsal()

    def test_public_and_private(self):
        public = self.result["public"]
        private = self.result["private"]
        self.assertEqual(public["best_design"], [["reading", "reference"]])
        self.assertEqual(public["assigned"], 18)
        self.assertIsNone(private["clock_authority"])
        self.assertEqual(
            [r["compatible"] for r in private["selected_releases"]], [["failure"], ["supported"], []]
        )
        choice = private["design"]
        with self.assertRaisesRegex(c.DomainError, "incomplete selected"):
            r.challenge(choice, c.digest(choice), {"reading": "0.1"})
        with self.assertRaisesRegex(c.DomainError, "changed assay"):
            r.challenge(choice, "0" * 64, {})
        self.assertEqual(private["exposure"]["stop"]["cause"], "already locked or exposed")
        self.assertEqual(set(private["exposure"]["fresh"]), {"one_rate", "front"})
        for case, detail in private["cases"].items():
            self.assertEqual(detail["audit"], 48)
            self.assertEqual(len(detail["result"]["private"]), public["assigned"])
            self.assertEqual(public["cases"][case], detail["result"]["public"])
            for eid, meta in detail["result"]["private"].items():
                self.assertNotIn(eid, str(public))
                self.assertNotIn(meta["family"], str(public))
        for label, sign in (("cheap", 1), ("challenger", -1)):
            row = public["cases"][label]["strata"]["full"]["liquidus_K"]["ideal"]
            self.assertGreater(sign * F(row["family_delta"]), 0)

    def test_selector_and_missing_cost(self):
        for budget in (0, 1, 2, 3, 8, 16):
            for batch in (1, 2, 4):
                r.selection(dict(n.example(), budget=budget, batch=batch))
        prices = n.example()
        prices["prices"].pop("reading")
        with self.assertRaisesRegex(c.DomainError, "unpriced"):
            r.selection(prices)

    def test_changed_loss_grid_or_alias(self):
        panel = self.result["private"]["cases"]["as_released"]["inputs"]
        for key, reason in (
            ("loss", "forecast or mask"),
            ("authority", "presented as a new"),
            ("hash", "release commitment"),
            ("partial", "incomplete outcome"),
            ("lot", "mismatch"),
            ("label", "approved unit"),
            ("leak", "changed prediction schema"),
        ):
            p = deepcopy(panel)
            if key == "loss":
                p["forecast"]["protocol"]["loss"] = "squared"
            if key == "authority":
                p["receipt"]["authority"] = "fresh"
            if key == "hash":
                p["receipt"]["outcomes"] = "0" * 64
            if key == "partial":
                p["outcomes"].pop()
            if key == "lot":
                p["outcomes"][0]["identity"]["lot"] = "pilot"
            if key == "label":
                p["request"]["grid"][0]["family"] = "leak"
            if key == "leak":
                p["request"]["branch"] = "B"
            with self.subTest(key=key), self.assertRaisesRegex(c.DomainError, reason):
                scoring.score(**p)
        grid = c.synthetic_grid()
        grid[0]["x_A_mol_pct"] += 1
        with self.assertRaisesRegex(c.DomainError, "grid substitution"):
            h.open_panel(h.fixture(), grid, set())
        with self.assertRaisesRegex(c.DomainError, "altered witness"):
            h.open_panel(dict(h.fixture(), ticks=[1, 2, 4, 3, 5]), c.synthetic_grid(), set())
        a = deepcopy(panel)
        a.pop("outcomes")
        a.pop("receipt")
        self.assertEqual(c.encode(b.freeze(**a["request"])), c.encode(a["forecast"]))
        self.assertEqual(scoring.score(**a, receipt=None, outcomes=None)["refusal"], c.NO_HOLDER)


if __name__ == "__main__":
    unittest.main()

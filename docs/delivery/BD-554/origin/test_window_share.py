"""Independent games, interaction and paired decisions for the hydrogen term swap."""

import sys
import unittest
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import window_share as shares
from study import DomainError

LIMITS = {"slices": 0.001, "SE": 3, "closure": 1e-11}


class Ordering(unittest.TestCase):
    def test_signed_games_and_invariance(self):
        # Add two additive changes, a three-way term and a five-way term.
        # Each interaction splits equally among exactly its participants.
        game = np.array(
            [
                16 + 2 * (i & 1) - 3 * ((i >> 3) & 1) + 6 * ((i & 14) == 14) - 5 * (i == 31)
                for i in range(32)
            ],
            dtype=float,
        )
        expected = [1, 1, 1, -2, -1]
        actual, error = shares.apportion(game, LIMITS["closure"])
        np.testing.assert_allclose(actual, expected, atol=1e-13, rtol=0)
        self.assertLess(error, 1e-12)
        perm = [2, 4, 1, 3, 0]
        mixed = np.array([game[sum(1 << p for j, p in enumerate(perm) if i & (1 << j))] for i in range(32)])
        changed, _ = shares.apportion(np.stack([mixed, 22 - mixed], axis=1), LIMITS["closure"])
        np.testing.assert_allclose(changed[:, 0], np.array(expected)[perm], atol=1e-13, rtol=0)
        np.testing.assert_allclose(changed[:, 1], -changed[:, 0], atol=1e-13, rtol=0)

    def test_reversal_by_context_and_group_interaction(self):
        a = np.zeros((32, 8, 3, 3))
        for mask in range(32):
            # Switching RHF on alone raises Y. Switching it after ground bond lowers Y.
            if mask & 1:
                a[mask, :, :, 1] = -4 if mask & 8 else 2
        result = shares.assess(300, a, LIMITS)
        terms = result["terms"]
        self.assertEqual(terms["RHF"]["marginals"]["0"]["mean"], 2)
        self.assertEqual(terms["RHF"]["marginals"]["8"]["mean"], -4)
        self.assertEqual(terms["RHF"]["contribution"]["outer_minus_inner"]["mean"], -1)
        self.assertEqual(terms["ground_bond"]["contribution"]["outer_minus_inner"]["mean"], -3)
        self.assertEqual(result["group_interaction"]["outer_minus_inner"]["mean"], -6)
        self.assertEqual(len(result["tests"]["sign"]), 8)

    def test_strict_limits_paired_blocks_and_counting(self):
        y = np.zeros((32, 8, 3))
        y[-1] = 4
        x = np.zeros((5, 8, 3))
        x[1] = 3
        x[4] = 0.4
        tests = shares.tests(300, y, x, LIMITS)
        for name in ("electronic", "rotation"):
            self.assertFalse(any(shares.decisions(tests)[name]))
        self.assertEqual([m for m, result in tests["sign"].items() if result["passed"]], ["31"])
        x[4] = -0.4
        self.assertFalse(shares.decisions(shares.tests(100, y, x, LIMITS))["rotation"][0])
        # Common large scatter cancels exactly in the paired difference B-A.
        common = np.arange(8)[:, None] / 2
        x[0] = common
        x[1] = common + 0.125
        x[4] = -0.3999
        p = shares.tests(300, y, x, LIMITS)
        self.assertTrue(shares.decisions(p)["rotation"][0])
        self.assertTrue(p["correlation"]["RHF"]["passed"])
        self.assertEqual(p["correlation"]["RHF"]["contrast"]["SE"], 0)
        x[0, :, 1] += 0.01
        self.assertFalse(shares.tests(300, y, x, LIMITS)["correlation"]["RHF"]["passed"])
        rows = [
            {"a": {"tests": shares.tests(t, y, x, LIMITS)}}
            for t in [100, 150, 200, 250, 300, 400]
            for _ in range(2)
        ]
        counts = shares.totals(rows, ["a"])
        self.assertEqual(sum(v["tested"] for v in counts.values()), 50)
        self.assertEqual(counts["rotation"], {"tested": 12, "passed": 12})
        self.assertRaises(DomainError, shares.totals, rows[1:], ["a"])

    def test_reject_corrupt_games(self):
        for a in (np.zeros((31, 2)), np.full((32, 2), np.nan)):
            self.assertRaises(DomainError, shares.apportion, a, 1e-11)
        self.assertRaises(DomainError, shares.pack, np.zeros(3))
        self.assertRaises(DomainError, shares.assess, 300, np.zeros((32, 7, 3, 3)), LIMITS)


if __name__ == "__main__":
    unittest.main()

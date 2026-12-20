"""Controls for deletion grouping and reversible paired comparisons."""

import math
import sys
import unittest
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import blocking
import score
from study import DomainError


class Sensitivity(unittest.TestCase):
    def test_exact_reversals_and_pairs(self):
        for n in (3, 6):
            pairs = np.array([[[2.0, 1.0], [1.0, 2.0]]] * n)
            row = blocking.contrast(pairs)
            self.assertAlmostEqual(row["log_odds_shift"], math.log(4))
            self.assertAlmostEqual(row["paired_se"], 0)
            self.assertEqual((row["as_extreme"], row["assignments"]), (2, 2**n))
            opposite = blocking.contrast(pairs[:, ::-1])
            self.assertAlmostEqual(opposite["log_odds_shift"], -row["log_odds_shift"])
            self.assertEqual(opposite["as_extreme"], row["as_extreme"])
        pairs[::2] = pairs[::2, ::-1].copy()
        self.assertEqual(blocking.contrast(pairs)["as_extreme"], 64)

    def test_duplicating_sweeps_is_not_independent_sampling(self):
        # Constant within each stream. Repetition reduces the nominal
        # independent-sweep SE but cannot add a single independent stream.
        counts = np.array([[[7 - i, i + 1]] * 32 for i in range(6)], dtype=float)
        weights = np.stack([counts, np.zeros_like(counts), counts], axis=2)
        first = blocking.scan(weights, 0, 8)
        repeat = blocking.scan(9 * weights, 0, 72)
        self.assertAlmostEqual(first["independent_sweep_se"], 3 * repeat["independent_sweep_se"])
        for a, b in zip(first["deletions"], repeat["deletions"], strict=True):
            self.assertAlmostEqual(a["se"], b["se"])
        self.assertGreater(first["deletions"][-1]["se"], first["deletions"][0]["se"])
        self.assertAlmostEqual(first["late_minus_early"]["log_odds_shift"], 0)
        self.assertEqual(first["late_minus_early"]["as_extreme"], 64)

    def test_insufficient_support(self):
        w = np.ones((6, 32, 3, 2))
        self.assertRaises(DomainError, blocking.scan, w, 0, 1)
        self.assertRaises(DomainError, blocking.scan, w[:5], 0, 1)
        w[:, :16, 0, 0] = 0
        self.assertRaises(DomainError, blocking.scan, w, 0, 1)
        w[1, 1, 0, 0] = np.nan
        self.assertRaises(DomainError, blocking.scan, w, 0, 1)

    def test_archive_and_original_contrasts(self):
        record = blocking.diagnose()
        self.assertEqual(record, score.load_diagnostic("blocking.json"))
        self.assertTrue(record["exploratory"] and record["numerical_only"] and record["post_reveal"])
        self.assertFalse(record["admitted"] or record["writes_to_chemdb"] or record["grants"])
        for row, name in zip(record["cases"], ("crossing.json", "bridge-score.json"), strict=True):
            old = score.load_diagnostic(name)
            self.assertEqual(row["length_A"], old["length_A"])
            self.assertEqual([r["groups"] for r in row["deletions"]], [192, 96, 48, 24, 12, 6])
            self.assertAlmostEqual(
                row["late_minus_early"]["log_odds_shift"], old["by_time"][1] - old["by_time"][0]
            )
            self.assertAlmostEqual(
                row["liquid_minus_vapor_start"]["log_odds_shift"], old["by_start"][1] - old["by_start"][0]
            )
            self.assertAlmostEqual(row["locked_se"], max(row["deletions"][i]["se"] for i in (2, 5)))


if __name__ == "__main__":
    unittest.main()

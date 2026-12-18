"""Synthetic exact cases for consistency across solvent pairs."""

import sys
import unittest
from fractions import Fraction as F
from itertools import permutations
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_offsets as m


def counterexample():
    ab = {1: (0, 0), 2: (0, 0)}
    bc = {2: (0, 0), 3: (0, 0)}
    return {1: ab, 2: bc, 3: {1: (6, 6), 3: (0, 0)}, 4: bc, 5: ab}


class Offsets(unittest.TestCase):
    def test_five_constraints_joint_but_no_pairwise_conflict(self):
        grid = counterexample()
        result = m.compare(grid)
        self.assertEqual(result["inequalities"], 10)
        self.assertEqual({v["affine"] for v in result["separate_signed_radius_J_mol"].values()}, {"0"})
        # A-B and B-C at t=3 follow by averaging the two flanking measurements.
        # Adding C-A cancels all three offsets and gives 6 <= 3 * 2 * radius.
        proof = result["joint"]["affine"]
        self.assertEqual(F(proof["signed_radius_J_mol"]), F(1, m.SCALE))
        self.assertEqual(len(proof["cancellation"]), 5)
        for drop in grid:
            smaller = {t: v for t, v in grid.items() if t != drop}
            self.assertEqual(m.compare(smaller)["joint"]["affine"]["status"], "contact")

    def test_gauge_reordering_and_conventions(self):
        grid = counterexample()
        for perm in permutations((1, 2, 3)):
            shifted = {
                t: {perm[k - 1]: (a + 3 * t * k + k, b + 3 * t * k + k) for k, (a, b) in reversed(row.items())}
                for t, row in reversed(grid.items())
            }
            result = m.compare(shifted)
            self.assertEqual(F(result["joint"]["affine"]["signed_radius_J_mol"]), F(1, m.SCALE))
        constant = m.compare({t: {1: (0, 0), 2: (12, 12)} for t in (1, 3)})
        self.assertEqual(constant["joint"]["energy"]["status"], "contact")
        self.assertEqual(constant["joint"]["log_activity"]["status"], "excluded")
        proportional = m.compare({t: {1: (0, 0), 2: (10 * t, 10 * t)} for t in (1, 3)})
        self.assertEqual(proportional["joint"]["log_activity"]["status"], "contact")
        self.assertEqual(proportional["joint"]["energy"]["radius_J_mol"], 5 / m.SCALE)

    def test_degenerate_zero_single_bath_and_disconnected_support(self):
        result = m.compare({1: {3: (4, 4), 4: (3, 3)}, 2: {1: (8, 8), 2: (10, 10)}, 3: {}, 4: {2: (3, 4)}})
        self.assertEqual(result["matched_baths"], 2)
        self.assertEqual(result["inequalities"], 4)
        self.assertTrue(all(v["status"] == "contact" for v in result["joint"].values()))
        repeated = {k: dict.fromkeys(range(4), (-100, 100)) for k in range(20, 30)}
        for v in m.compare(repeated)["joint"].values():
            self.assertEqual(v["status"], "overlap")
            self.assertEqual(v["radius_J_mol"], 0)

    def test_damaged_witness(self):
        rows = m.constraints(counterexample())
        val, offsets, proof, _ = m.optimum(rows, "affine")
        for args in [
            (val + 1, offsets, proof),
            (val, [v + 1 for v in offsets], proof),
            (val, offsets, proof[:-1]),
            (val, offsets, [(i, -w) for i, w in proof]),
        ]:
            with self.assertRaises(m.DomainError):
                m.verify(rows, "affine", *args)

    def test_unrelaxed_inequalities_and_incompatible_hard_constraints(self):
        # min max(0, 7-x) subject to 2x <= 3. The hard multiplier is 1/2.
        zero, gap, cap = [1, 0], [1, -1], [0, 2]
        bound, terms, proof, _ = m.minimax([zero, gap, cap], [0, 7, -3])
        self.assertEqual((bound, terms, proof), (F(11, 2), [F(3, 2)], [(1, 1), (2, F(1, 2))]))
        for columns in ([zero, cap, [0, -1]], [zero, [0, 0]], [cap], [zero, [2, 1]], [zero, [True, 1]]):
            with self.assertRaises(m.DomainError):
                m.minimax(columns, [0] + [1] * (len(columns) - 1))

    def test_missing_dual_start_does_not_hide_an_unbounded_direction(self):
        with self.assertRaisesRegex(m.DomainError, "uncancelled"):
            m.minimax([[1, 1], [1, 1]], [4, 5])

    def test_refuse_unusable_constraints(self):
        for grid in (
            {},
            {1: {1: (1, 2)}},
            {1: {1: (3, 1), 2: (0, 2)}},
            {0: {1: (0, 0), 2: (0, 0)}},
            {1: dict.fromkeys(range(5), (0, 0))},
        ):
            with self.assertRaises(m.DomainError):
                m.compare(grid)
        with self.assertRaises(m.DomainError):
            m.evaluate(m.constraints(counterexample()), "unregistered")


if __name__ == "__main__":
    unittest.main()

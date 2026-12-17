"""Use an independent simplex and exhaustive small integer grids to check maximin."""

import sys
import unittest
from fractions import Fraction as F
from itertools import permutations
from pathlib import Path
from random import Random
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import melt_window as mw
import route_allocation as heat
import route_maximin as opt
from test_route_support import groups


def brute(models, n):
    by_point = {}
    for x in range(n + 1):
        for y in range(n + 1 - x):
            p = F(x, n), F(y, n)
            try:
                by_point[x, y, n - x - y] = min(m.interval(p)[0] for m in models)
            except heat.DomainError:
                continue
    best = max(by_point.values())
    return best, sorted(k for k, v in by_point.items() if v == best)


class TestMaximin(unittest.TestCase):
    def setUp(self):
        study = patch.object(heat.score, "study", return_value=groups())
        study.start()
        self.addCleanup(study.stop)
        self.packet = heat.support.replay()

    def model(self, q, i=0, points=heat.VERTICES, **changes):
        panel = heat.panel_for(self.packet, self.packet["regions"][2 * i], q, points=points)
        return heat.compile_plane(self.packet, dict(panel, **changes))

    def test_integer_scaling_and_extreme_denominator_fallback(self):
        for denominator in (11, 2**541 - 1):
            # Maximize the lesser of a/d and (1-a)/d, with 7 lattice units.
            rows = [(F(-1, denominator), 0, 1, 0), (F(1, denominator), 0, 1, F(1, denominator))]
            result = opt.grid_optimum(rows, 7)
            self.assertEqual(result["maximizers"], 9)
            self.assertEqual(F(result["q_J_g"]), F(3, 7 * denominator))
            self.assertEqual(result["first"], [3, 0, 4])

    def test_opposing_baths(self):
        models = [self.model([4, 0, 0]), self.model([0, 4, 0], 1)]
        result = opt.optimize(models, units=10)
        self.assertEqual(result["optimal_vertices"], [["1/2", "1/2", "0"]])
        self.assertEqual(result["q_lower_J_g"], "2")
        self.assertEqual(result["grid"]["first"], [5, 5, 0])
        self.assertEqual(set(result["comparisons"]), {"all_M", "all_T", "isolated", "robust", "issued"})
        self.assertEqual(result["worst_panels"], [0, 1])

    def test_interior_and_integer_penalty(self):
        models = [self.model(q, i) for i, q in enumerate(((3, 0, 0), (0, 3, 0), (0, 0, 3)))]
        r = opt.optimize(models)
        self.assertEqual(r["optimal_vertices"], [["1/3"] * 3])
        self.assertEqual(r["q_upper_J_g"], "1")
        self.assertEqual(r["grid"]["maximizers"], 3)
        self.assertEqual(r["grid"]["first"], [4315, 4315, 4316])
        self.assertEqual(r["grid"]["gap_J_g"], "1/12946")
        self.assertEqual([row["dual"] for row in r["inequalities"] if row["dual"] != "0"], ["1/3"] * 3)
        for order in permutations(models):
            p = opt.optimize(order, units=3)
            self.assertEqual(p["optimal_vertices"], r["optimal_vertices"])
            self.assertEqual(p["grid"]["gap_J_g"], "0")

    def test_flat_negative_ties_and_reversed_winner(self):
        r = opt.optimize([self.model([-4, -4, -4])], units=8)
        self.assertEqual(r["q_upper_J_g"], "-4")
        self.assertFalse(r["unique"])
        self.assertEqual(r["grid"]["maximizers"], 45)
        self.assertEqual(len(r["optimal_vertices"]), 3)
        for i in range(3):
            m = self.model([int(i == k) for k in range(3)], gain_bound="0.1", work_wall_J_g="0.2")
            result = opt.optimize([m], units=10)
            self.assertEqual(result["q_lower_J_g"], "7/10")
            self.assertEqual(result["optimal_vertices"][0][i], "1")

    def test_restriction_and_no_common_grid_command(self):
        tiny = self.model([9, 4, 8], points=((F(1, 3), 0), (F(2, 5), 0), (F(1, 3), F(1, 3))))
        far = self.model([8, 9, 1], 1, ((F(1, 2), 0), (1, 0), (F(1, 2), F(1, 2))))
        result = opt.optimize([tiny], units=2)
        self.assertEqual(result["q_lower_J_g"], "9")
        self.assertTrue(result["grid"]["refusal"])
        self.assertIn("unavailable", result["comparisons"]["all_M"]["panels"][0])
        with self.assertRaisesRegex(heat.DomainError, "empty common"):
            opt.optimize([tiny, far], units=7)
        with self.assertRaisesRegex(heat.DomainError, "continuous"):
            opt.optimize([tiny], uncertainty="interpolate_unknown_T")

    def test_primal_dual_and_grid_against_independent_solvers(self):
        rng = Random(55425)
        for _ in range(12):
            q = [[rng.randrange(-9, 10) for _ in range(3)] for _ in range(3)]
            models = [self.model(v, i) for i, v in enumerate(q)]
            r = opt.optimize(models, units=11)
            # Independent LP on three nonnegative carrier weights summing to one.
            # Shift t by 10 to keep the simplex variable nonnegative.
            A = [[1, 1, 1, 0], [-1, -1, -1, 0]] + [[-x, -y, -z, 1] for x, y, z in q]
            _, p = mw.region_extrema(A, [1, -1, 10, 10, 10], [0, 0, 0, 1], iter(range(300)))
            self.assertEqual(F(r["q_upper_J_g"]), p[-1] - 10)
            self.assertEqual(r["q_upper_J_g"], r["q_lower_J_g"])
            value, ties = brute(models, 11)
            self.assertEqual(F(r["grid"]["q_J_g"]), value)
            self.assertEqual(r["grid"]["maximizers"], len(ties))
            self.assertEqual(r["grid"]["first"], list(ties[0]))
            self.assertEqual(r["grid"]["last"], list(ties[-1]))
            rows = r["inequalities"]
            summed = [sum(F(x["dual"]) * F(x["left_and_bound"][i]) for x in rows) for i in range(4)]
            self.assertEqual(summed, [0, 0, 1, p[-1] - 10])
            self.assertTrue(all(F(x["dual"]) >= 0 for x in rows))


if __name__ == "__main__":
    unittest.main()

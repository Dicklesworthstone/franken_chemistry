"""Independent closed-face, mass balance and hidden phase checks."""

import sys
import unittest
from fractions import Fraction as F
from math import log
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_stability as s


class TestStability(unittest.TestCase):
    def test_remote_and_mass(self):
        for mode, phase in (("remote", s.LIQ), ("mixed", "3:2"), ("solution", "M-in-T")):
            r = s.search(mode)
            w = r["witness"]
            self.assertEqual(w["phase"], phase)
            mass = F(w["fraction"])
            x, y = (tuple(map(F, w[k])) for k in ("composition", "complement"))
            self.assertTrue(0 < mass < 1)
            self.assertTrue(
                all(mass * u + (1 - mass) * v == target for u, v, target in zip(x, y, s.X, strict=True))
            )
            high = sum(a * F(b) for a, b in zip((mass, 1 - mass), w["upper_J_mol"], strict=True))
            self.assertLess(high, 0)
            self.assertEqual(high, F(w["total_upper_J_mol"]))
            self.assertLessEqual(F(r["finite_hull_upper_J_mol"]), high)
            self.assertFalse(r["admitted"])

    def test_local_positive_pure_stable_remote_negative(self):
        _, p = s.example("remote")
        for v in s.VERTICES:
            self.assertGreater(s.liquid(v, p, False), 0)
            self.assertGreater(s.liquid(s.blend(v, s.X, F(1, 10000)), p, False), 0)
        self.assertLess(F(s.search("remote")["witness"]["total_upper_J_mol"]), 0)

    def test_bound_and_closed_edges(self):
        _, coeff = s.example("remote")
        for cell in s.divide(s.VERTICES):
            lower = s.bound(cell, coeff)
            for i in range(9):
                for j in range(9 - i):
                    weights = (F(i, 8), F(j, 8), F(8 - i - j, 8))
                    x = tuple(
                        sum(w * v for w, v in zip(weights, axis, strict=True)) for axis in zip(*cell, strict=True)
                    )
                    d = float(x[0] - x[1])
                    value = (
                        8.31446261815324
                        * 281.15
                        * sum(float(v) * log(float(v / t)) for v, t in zip(x, s.X, strict=True) if v)
                    )
                    value += 1000 * d**2 - 25000 * d**4 + 24500 * d**6
                    self.assertLessEqual(float(lower), value + 1e-8)
                    self.assertAlmostEqual(float(s.liquid(x, coeff)), value, delta=1e-8)

    def test_tie_cutoff_and_missing(self):
        self.assertEqual(s.search("tie")["ties"], ["1:3"])
        self.assertEqual(s.search("stable")["included_gap_J_mol"], ["0", "0"])
        one = s.search("cutoff", 1)
        self.assertEqual(one["status"], "unresolved")
        self.assertTrue(one["limiting_cell"])
        self.assertLess(F(one["included_gap_J_mol"][0]), 0)
        self.assertTrue(s.search("unknown")["stop"])
        self.assertEqual(s.search("unknown")["missing"], ["M-in-1:3"])
        for v in (True, 0, 1025):
            with self.assertRaises(s.DomainError):
                s.search("stable", v)

    def test_custom_phases_must_cover_the_register(self):
        cards, coeff = s.example("stable")
        self.assertEqual(len(s.assess({}, coeff)["missing"]), 8)
        cards["3:2"] = (s.VERTICES[0], F(-10))
        with self.assertRaises(s.DomainError):
            s.assess(cards, coeff)
        cards, coeff = s.example("stable")
        cards["M-in-T"] = (s.VERTICES[0], s.VERTICES[0], (F(-5),) * 3)
        with self.assertRaises(s.DomainError):
            s.assess(cards, coeff)

    def test_finite_hull_exact_tie(self):
        points = [(x, F(0)) for x in s.VERTICES] + [(s.X, F(0))]
        for method in (s.triangles, s.finite):
            self.assertEqual(method(points), 0)
            self.assertEqual(method(points + [(s.X, F(-7))]), -7)


if __name__ == "__main__":
    unittest.main()

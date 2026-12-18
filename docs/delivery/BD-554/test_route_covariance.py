"""Independent ideal derivatives and polarization checks."""

import sys
import unittest
from fractions import Fraction as F
from itertools import product
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_covariance as c


class TestCovariance(unittest.TestCase):
    def test_ideal_hessian(self):
        r = c.recover(c.example())
        self.assertEqual(r["covariance"], [[x] * 2 for x in ("3/16", "-1/8", "1/4")])
        for h, k in zip(r["hessian_J_mol"], (8, 4, 6), strict=True):
            self.assertEqual(list(map(F, h)), [c.RT * k] * 2)
        self.assertGreater(F(r["condition_inf"]), 1)
        self.assertEqual(F(r["minimum_eigenvalue_lower"]), F(1, 14))

    def test_finite_errors(self):
        d = c.example()
        for row in d["rows"]:
            row.update(radius="0.0003", finite_size="0.0001", extrapolation="0.0004")
        f = c.recover(d)
        self.assertEqual(f["intercept_half_widths"], ["1/1000"] * 3)
        for signs in product((-1, 1), repeat=3):
            a, b, v = [
                F(row["values"][0]) - F(".01") + F(s, 1000) for s, row in zip(signs, d["rows"], strict=True)
            ]
            k = (v - a - b) / 2
            # R [[a,k],[k,b]] R^T
            m = (9 * a + 16 * b - 24 * k) / 25
            t = (16 * a + 9 * b + 24 * k) / 25
            cross = (12 * a - 12 * b - 7 * k) / 25
            for p, band in zip((t, -cross, m), f["hessian_J_mol"], strict=True):
                x = c.RT * p / (m * t - cross**2)
                self.assertTrue(F(band[0]) <= x <= F(band[1]))

    def test_rank_and_ensemble(self):
        d = c.example()
        d["rows"][2] = d["rows"][1]
        with self.assertRaisesRegex(c.DomainError, "rank 2") as ex:
            c.recover(d)
        self.assertIn("independent contrast", ex.exception.detail["fix"])
        for k, v in (
            ("isotope_invariant", False),
            ("density_removed", False),
            ("single_liquid", False),
            ("basis", "M,C"),
            ("x_MTC", ["0", "1/2", "1/2"]),
            ("q_nm_inverse", ["0", "0.2"]),
            ("normalization", "raw"),
        ):
            with self.assertRaises(c.DomainError):
                c.recover(dict(c.example(), **{k: v}))
        d = c.example()
        d["rows"][0]["finite_size"] = "0.3"
        with self.assertRaisesRegex(c.DomainError, "singular"):
            c.recover(d)


if __name__ == "__main__":
    unittest.main()

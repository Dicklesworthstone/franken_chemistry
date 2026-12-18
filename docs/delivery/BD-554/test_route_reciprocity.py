"""Checks from extensive energies, exact liquid cycles and calorimetry limits."""

import sys
import unittest
from fractions import Fraction as F
from itertools import permutations, product
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_reciprocity as r


def cycle():
    return [
        r.Row(300000, i, a, b, 5000, 5000, 2 * r.UNIT) for i, a, b in [(1, 3, 4), (2, 4, 3), (3, 2, 1), (4, 1, 2)]
    ]


def two_baths():
    return {
        r.Row(200000, 1, 3, 4, 5000, 5000, 2 * r.UNIT): F(3, 5),
        r.Row(300000, 1, 4, 3, 5000, 5000, 2 * r.UNIT): F(2, 5),
    }


class Reciprocity(unittest.TestCase):
    def test_two_partial_potentials_from_one_total_energy(self):
        for x in (0.0, 0.1, 0.45, 0.8, 1.0):
            for t in (249, 333):
                a = 1234 - 5 * t

                def total(u, v, a=a):
                    return a * u * v / (u + v)

                step = 1e-5
                mu = (total(x + step, 1 - x) - total(x - step, 1 - x)) / (2 * step)
                other = (total(x, 1 - x + step) - total(x, 1 - x - step)) / (2 * step)
                self.assertAlmostEqual(mu, a * (1 - x) ** 2, places=6)
                self.assertAlmostEqual(other, a * x**2, places=6)
                self.assertAlmostEqual(x * mu + (1 - x) * other, total(x, 1 - x), places=6)
                self.assertAlmostEqual(x * (-2 * a * (1 - x)) + (1 - x) * 2 * a * x, 0.0)

    def test_cycle_needs_all_four_liquids(self):
        rows = cycle()
        for mode in r.MODES:
            for order in permutations(rows):
                self.assertEqual(r.evaluate(order, mode)["radius_J_mol"], "1")
            self.assertEqual(r.evaluate(rows, mode, separate=True)["radius_J_mol"], "0")
            for pair in product((1, 2), (3, 4)):
                self.assertEqual(r.evaluate(r.without(rows, pair), mode)["radius_J_mol"], "0")

    def test_single_branch_sign_and_structural_zeros(self):
        # Self-comparison coefficient is (3/4)^2-(1/4)^2=1/2.
        row = r.Row(200000, 3, 1, 1, 2500, 7500, -r.UNIT)
        terms = {(1, 3): (F(2), F(0))}
        r.verify([row], "enthalpy", False, terms, F(0), {})
        for mode, params in (("entropy", terms), ("both", {(1, 3): (F(3), F(0))})):
            with self.assertRaises(r.DomainError):
                r.verify([row], mode, False, params, F(0), {})
        self.assertEqual(r.evaluate([row], "both")["radius_J_mol"], "0")

    def test_reject_unknown_rows_wrong_weights_and_noncanonical_inputs(self):
        rows = cycle()
        terms = {k: (F(0), F(0)) for k in product((1, 2), (3, 4))}
        proof = dict.fromkeys(rows, F(1, 4))
        r.verify(rows, "enthalpy", False, terms, 2 * r.UNIT, proof)
        for broken in (
            {**proof, rows[0]: F(1, 2)},
            {**proof, rows[1]: -1},
            {**proof, next(iter(two_baths())): F(1, 2)},
        ):
            with self.assertRaises(r.DomainError):
                r.verify(rows, "enthalpy", False, terms, 2 * r.UNIT, broken)
        for bad in ([], rows * 2, [rows[0]._replace(crystal=3)], [rows[0]._replace(low=0)]):
            with self.assertRaises(r.DomainError):
                r.evaluate(bad, "both")
        with self.assertRaises(r.DomainError):
            r.fraction(F(1, 3))

    def test_two_temperature_heat_functional(self):
        weights = two_baths()
        limit, coeff = r.heat_intervals(weights)
        self.assertEqual(limit, 5)
        self.assertEqual(coeff, {((1, 3), 200, 300): F(-1, 2), ((1, 4), 200, 300): F(1, 2)})
        # A(T)=a+bT+cT². The mean of A-T A' over inverse T is a-c*T1*T2.
        curves = {3: (1, 3, 2), 4: (41, 7, -3)}
        integrated = sum(
            w * (a - c * lo * hi) / 4 for ((_, j), lo, hi), w in coeff.items() for a, b, c in [curves[j]]
        )
        direct = F(0)
        for row, w in weights.items():
            t = F(row.tick, 1000)
            for j, sign in ((row.a, 1), (row.b, -1)):
                a, b, c = curves[j]
                direct += sign * w * (a + b * t + c * t * t) / 4
        self.assertEqual(integrated / limit, -direct / 2)
        for broken in ({}, dict.fromkeys(weights, F(1, 2)), dict.fromkeys(cycle(), F(1, 4))):
            with self.assertRaises(r.DomainError):
                r.heat_intervals(broken)
        self.assertIsNone(
            r.heat_test({"tests": {"entropy": {"status": "survives inequalities"}}}, {}, {}, "0.01")
        )

    def test_equimolar_phase_warning_is_strict(self):
        curves = {1: [], 3: [(1, F(".48"), 251, 1, 12)]}
        self.assertIsNone(r.phase_warning(curves, (1, 3), 250, F(".01")))
        self.assertIsNone(r.phase_warning(curves, (1, 3), 249, F(".02")))
        self.assertEqual(r.phase_warning(curves, (1, 3), 249, F(".01")), {"crystal": 3, "group": 12})

    def test_asymmetric_grid_uses_correct_lever_and_pure_limits(self):
        from math import log

        def profile(z):
            x, y = z
            # Impose a negative mixing energy well left of the center.
            self.assertTrue(0 < x < 1)
            g = -x * y * (3 - x)
            return g - r.mixing.R * float(r.BATH) * (x * log(x) + y * log(y)), 0, 0

        caps = []
        for n in (4, 8, 16, 32):
            result = r.split_grid(profile, n)
            a, b, f = map(F, (result["x_left"], result["x_right"], result["left_mole_share"]))
            self.assertEqual(f * a + (1 - f) * b, F(1, 2))
            self.assertEqual(result["splits"], (n // 2) ** 2)
            caps.append(F(result["cap_J_mol"]))
            rev = r.split_grid(lambda z: profile(z[::-1]), n)
            self.assertEqual(F(rev["cap_J_mol"]), caps[-1])
            self.assertEqual(F(rev["left_mole_share"]), 1 - f)
            self.assertEqual(F(rev["x_left"]), 1 - b)
        self.assertTrue(caps[-1] < caps[0] <= r.split_cap(profile))
        self.assertNotEqual(f, F(1, 2))
        for n in (False, 0, 3, 7, 12.0, 512):
            with self.assertRaises(r.DomainError):
                r.split_grid(profile, n)

    def test_proof_verifier_checks_row_domain_before_using_a_zero_radius(self):
        terms = {(1, 3): (F(0), F(0))}
        row = r.Row(300000, 1, 3, 3, 2000, 6000, -1)
        for broken in (
            row._replace(tick=0),
            row._replace(high=10000),
            row._replace(high=2000),
            row._replace(low=-1),
        ):
            with self.assertRaises(r.DomainError):
                r.verify([broken], "both", False, terms, 0, {})
        for bad in ((0, 0, 0), None, F(0)):
            with self.assertRaises(r.DomainError):
                r.verify([row], "both", False, {(1, 3): bad}, 0, {})

    def test_shared_calibration_cancels_only_in_proportion_to_signed_weights(self):
        target = {
            "weights": {"a": "3/4", "b": "-1/4"},
            "original_ratio_J_mol": "2",
            "total_lower_ratio_J_mol": "4",
        }
        data = {
            "origin": "synthetic",
            "support": "simultaneous_box",
            "single_liquid": True,
            "bath_K": "333.15",
            "pressure_kPa": "101",
            "x": "0.5",
            "zero_J_mol": "1",
            "gain": "1/4",
            "readings_J_mol": {"a": ["4", "1"], "b": ["4", "1"]},
        }
        profiles = {("a",): lambda x: (0, 4, 0), ("b",): lambda x: (0, 4, 0)}
        scored = r.calorimetry(target, data, profiles=profiles)
        self.assertEqual(scored["weighted_J_mol"], ["0", "4"])
        self.assertFalse(scored["below_contrast_floor"])
        self.assertTrue(scored["original_in_box"])
        self.assertTrue(r.calorimetry(target, dict(data, gain="0"), profiles=profiles)["below_contrast_floor"])
        for change in (
            {"origin": "measured"},
            {"x": 0.5},
            {"bath_K": "323.15"},
            {"single_liquid": 1},
            {"gain": "1"},
            {"support": "marginal"},
            {"zero_J_mol": "-1"},
            {"readings_J_mol": {"a": ["4", "1"]}},
        ):
            with self.assertRaises(r.DomainError):
                r.calorimetry(target, dict(data, **change), profiles=profiles)


if __name__ == "__main__":
    unittest.main()

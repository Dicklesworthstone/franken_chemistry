"""Mass balance, phase stability, exact liquid certificates and simultaneous heat panels."""

import sys
import unittest
from fractions import Fraction as F
from itertools import permutations
from math import log
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_liquid_split as m

r = m.r


def loop():
    # Each constraint enforces 4 A_b >= 3 + A_a at zero allowance.
    return [
        r.Row(333150, i, a, b, 7500, 5000, 187500) for i, a, b in ((1, 3, 4), (2, 4, 3), (3, 2, 1), (4, 1, 2))
    ]


def limit(cap):
    return {"1/3": r.Limit({((1, 3), "h"): 1, ((1, 3), "s"): -r.BATH}, cap)}


def zero_profile(x):
    return 0, 0, 0


class Stability(unittest.TestCase):
    def test_known_mixing_energy_including_ideal_and_linear_terms(self):
        def profile(z):
            x, y = z
            ideal = r.mixing.R * float(r.BATH) * (x * log(x) + y * log(y))
            return (3 * x - 17 * y + 6 * x * y - ideal, 0, 0)

        self.assertLessEqual(abs(r.split_cap(profile) + 6), F(1, 10**6))
        self.assertGreater(r.split_cap(zero_profile), 0)
        self.assertAlmostEqual(
            float(r.split_cap(zero_profile)),
            16 * r.mixing.R * float(r.BATH) * (0.75 * log(1.5) + 0.25 * log(0.5)),
            5,
        )

    def test_single_active_phase_conflict_exact_with_reordering(self):
        rows = loop()
        self.assertEqual(r.evaluate(rows, "both")["radius_J_mol"], "0")
        self.assertEqual(m.trial(rows, limit(1))["radius_J_mol"], "0")
        for order in permutations(rows):
            result = m.trial(order, limit(F(1, 7)))
            self.assertEqual(F(result["radius_J_mol"]), F(3, 32) * F(6, 7))
            self.assertEqual(F(result["homogeneous_minus_split_lower_J_mol"]), F(6, 7 * 16))
            self.assertEqual(result["hard_multipliers"], {"1/3": "3/16"})
        for row in rows:
            self.assertEqual(m.trial([q for q in rows if q != row], limit(0))["radius_J_mol"], "0")

    def test_clearing_alone_never_certifies_a_split(self):
        rows = [row._replace(low=5000) for row in loop()]
        result = m.trial(rows, limit(0))
        self.assertEqual(F(result["radius_J_mol"]), F(3, 32))
        self.assertFalse(result["hard_multipliers"])
        self.assertNotIn("homogeneous_minus_split_lower_J_mol", result)

    def test_independent_verifier_rejects_altered_inexact_and_inactive_terms(self):
        rows = loop()
        proof = m.trial(rows, limit(0))
        weights = {r.Row(*term["row"]): F(term["weight"]) for term in proof["cancellation"]}
        terms = {p: (F(0), F(0)) for p in r.CORE}
        args = (rows, "both", False, terms, 187500, weights)
        dual = {"1/3": F(3, 16)}
        r.verify(*args, limits=limit(0), multipliers=dual)
        for limits, changed in [
            (limit(-1), dual),
            (limit(0), {"1/3": F(3, 15)}),
            (limit(0), {"other": 1}),
            (limit(0), {"1/3": float(dual["1/3"])}),
            (limit(0), {}),
        ]:
            with self.assertRaises(r.DomainError):
                r.verify(*args, limits=limits, multipliers=changed)
        for bad in (dict(terms, extra=(0, 0)), {**terms, (1, 3): (0.0, 0)}):
            with self.assertRaises(r.DomainError):
                r.verify(rows, "both", False, bad, 187500, weights, limits=limit(0), multipliers=dual)
        with self.assertRaises(r.DomainError):
            r.evaluate(rows, "entropy", limits=limit(0))
        with self.assertRaises(r.DomainError):
            r.evaluate([rows[0]._replace(gap=True)], "both")
        with self.assertRaises(r.DomainError):
            m.panel(rows, {})

    def test_joint_heat_factor_four_and_shared_calibration(self):
        # Pin S=0. A=H must reach one on every branch, so each equimolar
        # excess heat must reach 1/4. Only one shared zero and gain are allowed.
        rows = loop()
        frozen = {r.label(p) + str(s): r.Limit({(p, "s"): s}, F(0)) for p in r.CORE for s in (-1, 1)}
        baseline = {r.label(p): F(0) for p in r.CORE}
        readings = {k: (F(1, 10), F(1, 40)) for k in baseline}

        def calculate(zero):
            return r.evaluate(rows, "both", limits=frozen | r.heat_limits(readings, baseline, zero, F(1, 4)))

        accepted = calculate(F(1, 10))
        self.assertEqual(accepted["radius_J_mol"], "0")
        self.assertEqual(accepted["calibration"], {"zero": "1/10", "gain": "1/4"})
        self.assertEqual(F(calculate(0)["radius_J_mol"]), F(3, 32) * F(2, 5))

    def test_one_calibration_for_all_readings(self):
        panel = {"a": (10, 0), "b": (10, 0)}
        self.assertFalse(r.original_panel(panel, {"a": 9, "b": 11}, 1, 0))
        panel["b"] = (-10, 0)
        self.assertFalse(r.original_panel(panel, {"a": 11, "b": -9}, 0, F(1, 10)))
        self.assertTrue(r.original_panel(panel, {"a": 12, "b": -10}, 1, F(1, 10)))
        self.assertFalse(r.original_panel(panel, {"a": 12, "b": -10}, 1, F(1, 10) - F(1, 10**30)))

    def test_full_calculator_projection_hit_and_joint_miss(self):
        target = {
            "weights": dict.fromkeys(map(r.label, r.CORE), "1/4"),
            "original_ratio_J_mol": "0",
            "total_lower_ratio_J_mol": "0",
        }
        data = {
            "origin": "synthetic",
            "support": "simultaneous_box",
            "single_liquid": True,
            "bath_K": "333.15",
            "pressure_kPa": "101",
            "x": "0.5",
            "zero_J_mol": "0",
            "gain": "0",
            "readings_J_mol": {r.label(p): [str(k), "0"] for p, k in zip(r.CORE, (10, -10, 0, 0), strict=True)},
        }
        profiles = dict.fromkeys(r.CORE, zero_profile)
        result = r.calorimetry(target, data, profiles=profiles, rows=loop())
        self.assertTrue(result["original_contrast_in_interval"])
        self.assertFalse(result["original_in_box"])
        self.assertFalse(result["below_contrast_floor"])
        self.assertFalse(result["constant_H_S_excluded"])
        self.assertFalse(result["admitted"])
        self.assertFalse(result["grants"])
        self.assertTrue(result["physical"]["refusal"])
        with self.assertRaises(r.DomainError):
            r.calorimetry(dict(target, original_ratio_J_mol="1"), data, profiles=profiles, rows=loop())


if __name__ == "__main__":
    unittest.main()

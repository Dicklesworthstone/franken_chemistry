"""Independent small heat examples, calibration, smooth-energy remainders and proof faults."""

import sys
import unittest
from fractions import Fraction as F
from math import log
from pathlib import Path
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_heat_panel as hp

r = hp.r
A, B = (1, 3), (1, 4)
REFERENCE = {A: F(2), B: F(0)}
LABELS = {"1/3": "2", "1/4": "0"}


def example():
    # Eliminate the slope: 3/2 and 1 on the two rows imply
    # (H_B-H_A)/8 >= 5. The original heat contrast is -1.
    return [r.Row(200000, 1, 3, 4, 5000, 5000, 2 * r.UNIT), r.Row(300000, 1, 4, 3, 5000, 5000, 2 * r.UNIT)]


def reading(a, b, err="0"):
    return {
        "readings_J_mol": {"1/3": [a, err], "1/4": [b, err]},
        "endpoint_J_mol": "0",
        "residual_Cp_J_mol_K": "0",
    }


class HeatPanel(unittest.TestCase):
    def test_two_baths_and_reordered_solvers(self):
        for rows in (example(), example()[::-1]):
            for keys in ((A, B), (B, A)):
                tests = hp.design(rows, REFERENCE, keys)
                for mode in ("absolute", "common_zero"):
                    self.assertEqual(tests[mode]["distance_J_mol"], "5")
                self.assertEqual(tests["sign"]["distance_J_mol"], "4")
                self.assertEqual(tests["equal_heat"]["radius_J_mol"], "4/5")
                for entry in tests.values():
                    self.assertEqual(entry["weights"], {"1/3": "-1/2", "1/4": "1/2"})
                    self.assertEqual(entry["original_J_mol"], "-1")
                    self.assertEqual(entry["floor_J_mol"], "4")
                    self.assertEqual(entry["loss_per_endpoint_J_mol"], "5")
                    self.assertTrue(entry["opposite_sign"])

    def test_no_discriminating_singleton_and_identical_target(self):
        for p in (A, B):
            data = hp.design(example(), REFERENCE, (p,))
            self.assertNotIn("equal_heat", data)
            for x in data.values():
                self.assertEqual(x["distance_J_mol"], "0")
                self.assertFalse(x["weights"] or x["clearing_weights"])
            with self.assertRaises(hp.DomainError):
                hp.sign_test(LABELS, data, reading("0", "0"))
        tied = hp.design(example(), {A: 10, B: 0}, (A, B))
        self.assertEqual(tied["sign"]["distance_J_mol"], "0")

    def test_offset_invariance_and_sign_crossing(self):
        tests = hp.design(example(), REFERENCE, (A, B))
        for zero in (F(0), F(10**9), F(-3, 17)):
            for gain in (F(1, 10**9), F(1), F(10000)):
                data = reading(str(zero + gain), str(zero - gain))
                checked = hp.sign_test(LABELS, tests, data)
                self.assertEqual(list(map(F, checked["reading_contrast_J_mol"])), [-gain, -gain])
                self.assertTrue(checked["corrected_sign_excluded"])
                self.assertFalse(checked["original_sign_excluded"])
                self.assertFalse(checked["admitted"] or checked["grants"])
        for a, b, err, decision in (
            ("0", "1", "0", (True, False)),
            ("1", "1", "0", (True, True)),
            ("1", "1", "1", (False, False)),
            ("2", "0", "1", (False, True)),
        ):
            scored = hp.sign_test(LABELS, tests, reading(a, b, err))
            self.assertEqual((scored["original_sign_excluded"], scored["corrected_sign_excluded"]), decision)

    def test_loss_of_strict_sign_at_exact_contact(self):
        tests = hp.design(example(), REFERENCE, (A, B))
        for a, b, flag in (("1", "1", False), ("1", "0", True)):
            data = dict(reading(a, b), endpoint_J_mol="4/5")
            at = hp.sign_test(LABELS, tests, data)
            self.assertFalse(at["opposite_sign_guaranteed"])
            self.assertEqual(at["corrected_lower_J_mol"], "0")
            self.assertEqual(at["corrected_sign_excluded"], flag)
            above = hp.sign_test(LABELS, tests, dict(data, residual_Cp_J_mol_K="1/1000000000"))
            self.assertFalse(above["corrected_sign_excluded"])

    def test_bad_conditions_and_malformed_panels(self):
        tests = hp.design(example(), REFERENCE, (A, B))
        for bad in (
            {},
            {"1/3": ["1", "2"]},
            {"1/3": ["1", "-1"], "1/4": ["2", "0"]},
            {"1/3": [2, "0"], "1/4": ["0", "0"]},
        ):
            with self.assertRaises(hp.DomainError):
                hp.sign_test(LABELS, tests, dict(reading("0", "0"), readings_J_mol=bad))
        for k in ("endpoint_J_mol", "residual_Cp_J_mol_K"):
            with self.assertRaises(hp.DomainError):
                hp.sign_test(LABELS, tests, dict(reading("2", "1"), **{k: "-1/10"}))
        req = dict(
            reading("2", "1"),
            origin="synthetic",
            support="simultaneous_box",
            single_liquid=True,
            bath_K="333.15",
            pressure_kPa="101",
            x="0.5",
            calibration="common_zero_positive_gain",
        )
        for change in (
            {"origin": "measured"},
            {"single_liquid": 1},
            {"pressure_kPa": "102"},
            {"calibration": "independent"},
            {"bath_K": 333.15},
            {"support": "marginal"},
            {"readings_J_mol": {"1/2": ["2", "1"]}},
        ):
            with (
                patch.object(r, "study_rows", side_effect=AssertionError("read private data")),
                self.assertRaises(hp.DomainError),
            ):
                hp.synthetic(dict(req, **change))

    def test_invalid_system_and_tampered_cancellation(self):
        rows = example()
        for bad, keys in (([], (A,)), (rows * 2, (A,)), (rows, (B, B)), (rows, ()), (rows, ((3, 4),))):
            with self.assertRaises(hp.DomainError):
                hp.solve(bad, REFERENCE, keys, "sign")
        terms = {A: (-24, F(-4, 25)), B: (16, 0)}
        dual = {rows[0]: F(3, 2), rows[1]: 1}
        weights = {A: F(-1, 2), B: F(1, 2)}
        args = (rows, REFERENCE, (A, B), "sign", terms, 0)
        hp.verify(*args, 4, weights, dual)
        for changed in (
            (5, weights, dual),
            (4, weights, {rows[0]: F(3, 2)}),
            (4, weights, {rows[0]: 1.5, rows[1]: 1}),
            (4, {A: F(1, 2), B: F(1, 2)}, dual),
            (4, {A: F(1, 2), B: F(-1, 2)}, dual),
        ):
            with self.assertRaises(hp.DomainError):
                hp.verify(*args, *changed)

    def test_kernel_bounds_sign_change_and_analytic_integral(self):
        self.assertEqual(hp.kernel_integral({200: 0, 225: 0}), (0, 0))
        # K=s-200 from 200 to 250, then 300-s. It changes sign at 300.
        lo, hi = hp.kernel_integral({200: 1, 250: -2})
        b = float(r.BATH)
        area = 50 - 200 * log(250 / 200) + 300 * log(300 / 250) - 50 + b - 300 - 300 * log(b / 300)
        self.assertLess(float(lo), area)
        self.assertGreater(float(hi), area)
        for bad in ({}, {0: 1}, {400: 2}, {100: 1.0}):
            with self.assertRaises(hp.DomainError):
                hp.kernel_integral(bad)

    def test_nonlinear_temperature_control(self):
        tests = hp.design(example(), REFERENCE, (A, B))
        lo, hi = map(F, tests["sign"]["Cp_loss_K"])
        true = 3 * (100 - 200 * log(1.5)) + 33.15
        self.assertLess(float(lo), true)
        self.assertGreater(float(hi), true)
        # A(T)=a+bT+cT². Excess Cp at 1/2 is -cT/2.
        for c in (F(1, 100), F(-1, 17)):
            remainder = sum(w * c * (t - r.BATH) ** 2 / 4 for t, w in ((200, F(3, 2)), (300, F(-1))))
            self.assertLessEqual(abs(remainder), hi * abs(c) * r.BATH / 2)


if __name__ == "__main__":
    unittest.main()

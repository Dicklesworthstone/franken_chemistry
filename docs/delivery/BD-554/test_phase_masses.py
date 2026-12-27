"""Independent mass-ratio and phase amount checks. Only synthetic data."""
from copy import deepcopy
from fractions import Fraction
from itertools import product
from math import exp, inf, nan, nextafter
from pathlib import Path
import sys
import unittest

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from test_group_partition import assay, calculate, fixed
from thermal_estimates import R, DomainError
from thermal_groups import _mass_range


WIDE = {"A": [50, 200], "B": [50, 200]}
NARROW = {"A": [99.8, 100.2], "B": [199.7, 200.3]}


def point(masses, w=.5, t=271):
    return calculate("phase_partition", dict(fixed(w, t), molar_mass_g_mol=masses))


def contrast(masses):
    args = assay()
    for key in ("mass_fraction_first", "temperature_K", "decision_mass_fraction", "assay_error"):
        args.pop(key)
    args.update(mass_fractions_first=[.4], minimum_solid_mass_fraction=.02, molar_mass_g_mol=masses)
    return calculate("phase_contrast", args)["feeds"][0]


class StructureMass(unittest.TestCase):
    def test_decimal_endpoints_never_round_inward(self):
        for a, b in [("58.1167", "58.1276"), ("32.0399", "32.0439"), ("100.1", "100.1"), ("1", "2")]:
            lo, hi = _mass_range(dict(mass_basis="standard atomic weights",
                                      molar_mass=dict(unit="g/mol", lo=a, hi=b)))
            self.assertTrue(lo <= Fraction(a) < nextafter(lo, inf))
            self.assertTrue(nextafter(hi, -inf) < Fraction(b) <= hi)

    def test_invalid_native_quantities(self):
        good = dict(lo="20.9", hi="21.3", unit="g/mol")
        for edit in [dict(unit="kg/mol"), dict(lo=20), dict(hi="20.8"), dict(extra=1), dict(lo="0"),
                     dict(lo="NaN"), dict(hi="2e1000"), dict(hi="3" * 100), dict(hi="3.0.2"), dict(lo="1/2")]:
            with self.subTest(edit=edit), self.assertRaises(DomainError):
                _mass_range(dict(mass_basis="standard atomic weights", molar_mass=good | edit))
        with self.assertRaises(DomainError):
            _mass_range(dict(molar_mass=good, mass_basis="labelled"))


class AmountRanges(unittest.TestCase):
    def test_two_different_crystals_can_hide_a_clear_interior(self):
        out = point(WIDE)
        lo, hi = out["mass_cases"]
        self.assertEqual(lo["molar_mass_g_mol"], {"A": 200, "B": 50})
        self.assertEqual(hi["molar_mass_g_mol"], {"A": 50, "B": 200})
        self.assertTrue(out["feed_x_first_interval"][0] <= Fraction(1, 5))
        self.assertTrue(out["feed_x_first_interval"][1] >= Fraction(4, 5))
        for model in ("ideal", "group"):
            for row, k in [(lo, "B"), (hi, "A")]:
                self.assertGreater(row[model]["solid_mass_fractions"][k], .3)
            lower, upper = out[model]["liquid_mass_fraction_interval"]
            self.assertLess(lower, .7)
            self.assertEqual(upper, 1)
            self.assertEqual(point({"A": 100, "B": 100})[model]["liquid_mass_fraction"], upper)

    def test_interval_extrema_follow_the_ideal_saturation_law(self):
        x = exp(-12000/R*(1/271-1/300))
        for w in (.1, .4, .8):
            out = point(NARROW, w)
            samples = []
            for a, b in product((99.8, 99.9, 100.2), (199.7, 200.1, 200.3)):
                ca = max(0, w-(1-w)*a*x/(b*(1-x)))
                cb = max(0, 1-w-w*b*x/(a*(1-x)))
                samples.append((ca, cb, 1-ca-cb))
            target = out["ideal"]
            limits = target["solid_mass_fraction_intervals"]
            for data, bounds in zip(zip(*samples, strict=True),
                                    [limits["A"], limits["B"], target["liquid_mass_fraction_interval"]], strict=True):
                self.assertAlmostEqual(bounds[0], min(data), delta=1e-12)
                self.assertAlmostEqual(bounds[1], max(data), delta=1e-12)

    def test_all_solid_all_liquid_and_input_reuse(self):
        values = deepcopy(WIDE)
        cold = point(values, .3, 210)
        hot = point(values, .3, 360)
        values["A"][0] = 99
        self.assertEqual(cold["molar_mass_g_mol"], WIDE)
        for model in ("ideal", "group"):
            self.assertIsNone(cold[model]["liquid_x_first_interval"])
            self.assertEqual(cold[model]["solid_mass_fraction_intervals"]["A"], [.3, .3])
            self.assertEqual(cold[model]["liquid_mass_fraction_interval"], [0, 0])
            self.assertEqual(hot[model]["liquid_mass_fraction_interval"], [1, 1])
        self.assertEqual(len(point({"A": [100, 100], "B": 200})["mass_cases"]), 1)
        self.assertNotIn("mass_cases", point({"A": 100, "B": 200}))

    def test_bad_manual_bounds_and_both_names_required(self):
        for bad in (None, True, [1], [0, 1], [-1, -1], [5, 4], [nan, 5], [1, inf], [1, "2"], [1, True], [1, 2, 3]):
            with self.subTest(bad=bad), self.assertRaises(DomainError):
                point({"A": bad, "B": 200})
        with self.assertRaises(DomainError):
            point(dict(WIDE, C=1))


class Bath(unittest.TestCase):
    def test_ratio_and_weighing_errors_both_enter_selection(self):
        current = contrast(NARROW)
        self.assertTrue(current["one_liquid"]["resolved"])
        lo, hi = current["feed_x_first_interval"]
        for w, a, b in product((Fraction(.4)-Fraction(.001), Fraction(.4)+Fraction(.001)),
                                map(Fraction, NARROW["A"]), map(Fraction, NARROW["B"])):
            x = (w/a)/(w/a+(1-w)/b)
            self.assertTrue(lo <= x <= hi)
        self.assertFalse((contrast(WIDE)["one_liquid"] or {}).get("resolved"))
        with self.assertRaisesRegex(DomainError, "contrast"):
            calculate("phase_readout", dict(assay(), molar_mass_g_mol=WIDE))

    def test_repeat_screen_and_inversion_recover_the_identified_component(self):
        inputs = dict(assay(), molar_mass_g_mol=NARROW, identified_solid="A", assay_readings=[.061, .063])
        for reverse in (False, True):
            if reverse:
                inputs.update(pair=["B", "A"], mass_fraction_first=.6)
            data = calculate("phase_assay", inputs)
            self.assertEqual(data["status"], "group_only")
            prediction = data["prediction"]
            self.assertEqual(prediction["checks_per_model"], 18)
            self.assertEqual(prediction["molar_mass_g_mol"], NARROW)
            self.assertEqual(data["inversion"]["species"], "A")
            basis = Fraction(inputs["mass_fraction_first"])
            w0 = 1-basis if reverse else basis
            err = Fraction(.001)
            fractions = []
            for w, a, b, f in product((w0-err, w0+err), map(Fraction, NARROW["A"]),
                                       map(Fraction, NARROW["B"]), (Fraction("0.053"), Fraction("0.071"))):
                na, nb = (w-f)/a, (1-w)/b
                fractions.append(na/(na+nb))
            lo, hi = data["inversion"]["liquid_mole_fraction"]
            self.assertTrue(lo <= min(fractions) < nextafter(lo, inf))
            self.assertTrue(nextafter(hi, -inf) < max(fractions) <= hi)
            self.assertFalse(data["inversion"]["required_by_scenario"]["base"]["includes_ideal"])


if __name__ == "__main__":
    unittest.main()

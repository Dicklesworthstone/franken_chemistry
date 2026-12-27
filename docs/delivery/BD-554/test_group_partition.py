"""Amounts and assay from the same T-dependent liquid, with synthetic pure phases."""
from io import StringIO
import json
from math import exp, log
from pathlib import Path
import subprocess
import sys
import unittest

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import thermal
from thermal_estimates import R, DomainError
from test_group_curve import symmetric, curve
from test_thermal_phase_curve import pure


def fixed(w=.4, t=271):
    data = symmetric()
    data.pop("target_x")
    return dict(data, molar_mass_g_mol={"A": 100, "B": 200}, temperature_K=t, mass_fraction_first=w)


def calculate(operation, data):
    return thermal.estimate(dict(operation=operation, inputs=data))


def assay():
    data = fixed()
    phases = data.pop("phases")
    return dict(data, scenarios={"base": phases}, mass_fraction_error=.001,
                temperature_error_K=.15, decision_mass_fraction=.02, assay_error=.01)


def excess(x, t, table):
    # Equal unit volumes and areas. Differentiate the scalar excess
    # potential rather than summing molecular group activities.
    def weight(a, b, c):
        return exp(-a/t-b-c*t)

    ab = weight(*table["1"]["3"])
    ba = weight(*table["3"]["1"])
    l, r = x+(1-x)*ba, x*ab+1-x
    g = -x*log(l)-(1-x)*log(r)
    dg = log(r/l)-x*(1-ba)/l-(1-x)*(ab-1)/r
    return g+(1-x)*dg, g-x*dg


class Amounts(unittest.TestCase):
    def test_all_solid_clear_and_one_of_either_crystal(self):
        for t, w, species in [(215, .4, "AB"), (350, .4, ""), (271, .4, "A"), (271, .25, "B")]:
            data = fixed(w, t)
            out = calculate("phase_partition", data)
            self.assertEqual(out["group_model"], "Dortmund_UNIFAC")
            self.assertEqual(out["partition_solver"], "chemical_potential_bisection")
            row = out["group"]
            f, solids = row["liquid_mass_fraction"], row["solid_mass_fractions"]
            self.assertCountEqual([k for k, v in solids.items() if v], species)
            self.assertAlmostEqual(f+sum(solids.values()), 1, delta=1e-13)
            x = row["liquid_x_first"]
            if x is None:
                self.assertEqual(solids, {"A": w, "B": 1-w})
                continue
            self.assertAlmostEqual(f*x/(2-x)+solids["A"], w, delta=1e-13)
            logs = excess(x, t, data["parameters"]["interaction_K"])
            for name, xi, shift in zip("AB", [x, 1-x], logs, strict=True):
                gap = 12000/R*(1/t-1/300)+log(xi)+shift
                if name in species:
                    self.assertAlmostEqual(gap, 0, delta=1e-11)
                else:
                    self.assertLess(gap, 0)

    def test_different_directed_terms_and_asymmetric_mass_balance(self):
        # Choose the first pure reference so x is exactly the A saturation
        # composition at T. Then the B inventory fixes the liquid mass.
        for t, x in [(270, .56), (277, .60), (286, .69)]:
            data = fixed(.67, t)
            table = data["parameters"]["interaction_K"]
            table["3"]["1"] = [-18, .18, .00008]
            gamma, other = excess(x, t, table)
            self.assertLess(12000/R*(1/t-1/300)+log(1-x)+other, 0)
            data["phases"]["A"] = pure(200*(-R*(log(x)+gamma)-12000*(1/t-1/200)))
            for reverse in (False, True):
                if reverse:
                    data.update(pair=["B", "A"], mass_fraction_first=.33)
                out = calculate("phase_partition", data)["group"]
                self.assertAlmostEqual(out["liquid_x_first"], 1-x if reverse else x, delta=1e-12)
                self.assertEqual(out["solid_mass_fractions"]["B"], 0)
                self.assertAlmostEqual(out["liquid_mass_fraction"], .33*(2-x)/(2*(1-x)), delta=1e-12)

    def test_coexistence_trace_and_unsupported_liquid(self):
        eutectic = curve(symmetric())["eutectic"]["temperature_interval_K"][0]
        boundary = curve(symmetric())["points"][-2]["liquidus_interval_K"][0]
        for case in [fixed(t=eutectic), fixed(2/3, boundary), fixed(1e-10), fixed(1),
                     dict(fixed(), molar_mass_g_mol={"A": True, "B": 3})]:
            with self.subTest(case=case), self.assertRaises(DomainError):
                calculate("phase_partition", case)
        split = fixed(1/3, 300)
        params = split["parameters"]
        params["interaction_K"] = {"1": {"3": [235, 0, 0]}, "3": {"1": [235, 0, 0]}}
        for group in params["subgroups"].values():
            group[1:] = [2, 2]
        with self.assertRaises(DomainError):
            calculate("phase_partition", split)

    def test_all_solid_needs_support_even_far_from_feed(self):
        # At 250 K the lean species has a negative potential at this
        # feed. A tangent near the minimum supports the two pure solids.
        for w in (.001, .999):
            out = calculate("phase_partition", fixed(w, 250))
            self.assertEqual(out["ideal"]["liquid_mass_fraction"], 0)
            self.assertEqual(out["group"]["liquid_mass_fraction"], 0)
        # An ideal liquid at equal composition would lower G for both
        # zero pure drives, no matter how far away the feed is.
        with self.assertRaisesRegex(DomainError, "all-solid"):
            thermal.activity._solid_support(["A", "B"], 100000, 300, [0, 0], None, .01)

    def test_missing_interaction_and_unresolved_pure_energy(self):
        first, second = fixed(), fixed()
        first["parameters"]["interaction_K"]["3"].pop("1")
        second["phases"]["B"]["liquid"]["g_ref_J_mol"] = [3999, 4001]
        for bad in (first, second):
            with self.assertRaises(DomainError):
                calculate("phase_partition", bad)

    def test_no_site_packages_retains_original_liquid(self):
        data = fixed()
        data["parameters"].pop("model")
        data["parameters"]["interaction_K"] = {"1": {"3": 55}, "3": {"1": 55}}
        expected = calculate("phase_partition", data)
        raw = subprocess.check_output([sys.executable, "-IBS", "-Werror", str(HERE/"thermal.py"), "-"],
                                      input=json.dumps(dict(operation="phase_partition", inputs=data)),
                                      text=True, timeout=90)
        actual = thermal.model.mw["document"](StringIO(raw))
        self.assertEqual(actual["group_model"], "original_UNIFAC")
        self.assertEqual(actual["partition_solver"], "chemical_potential_bisection")
        for model in ("ideal", "group"):
            for key in ("liquid_mass_fraction", "liquid_x_first"):
                self.assertAlmostEqual(expected[model][key], actual[model][key], delta=1e-7)


class Assay(unittest.TestCase):
    def test_all_corners_species_swap_and_measured_inversion(self):
        data = assay()
        control = calculate("phase_readout", data)
        self.assertEqual((control["solid_model"], control["solid_species"]), ("group", "A"))
        self.assertTrue(control["resolved"])
        self.assertEqual(control["checks_per_model"], 9)
        values = []
        for w in (.399, .4, .401):
            for t in (270.85, 271, 271.15):
                row = calculate("phase_partition", fixed(w, t))
                self.assertEqual(row["ideal"]["liquid_mass_fraction"], 1)
                values.append(row["group"]["solid_mass_fractions"]["A"])
        for value, ref in zip(control["solid_mass_fraction_by_scenario"]["base"],
                              (min(values), max(values)), strict=True):
            self.assertAlmostEqual(value, ref, delta=1e-13)
        x = calculate("phase_partition", fixed())["group"]["liquid_x_first"]
        gamma = excess(x, 271, data["parameters"]["interaction_K"])[0]
        for reverse in (False, True):
            if reverse:
                data.update(pair=["B", "A"], mass_fraction_first=.6)
            out = calculate("phase_assay", dict(data, identified_solid="A", assay_readings=[.061, .063]))
            self.assertEqual(out["prediction"]["group_model"], "Dortmund_UNIFAC")
            self.assertEqual(out["status"], "group_only")
            required = out["inversion"]["required_by_scenario"]["base"]
            self.assertFalse(required["includes_ideal"])
            for point, limits in [(x, out["inversion"]["liquid_mole_fraction"]),
                                  (gamma, required["ln_gamma_interval"])]:
                self.assertTrue(limits[0] < point < limits[1])

    def test_missing_contrast_conflict_and_other_identity(self):
        for readings, identity, outcome in [([0], None, "ideal_only"), ([.06], "B", "neither"),
                                            ([.035], None, "neither"), ([0, .06], None, "inconsistent_observations")]:
            out = calculate("phase_assay", dict(assay(), identified_solid=identity, assay_readings=readings))
            self.assertEqual(out["status"], outcome)
            self.assertEqual((out["colour"], out["admitted"], out["grants"]), ("Estimated", False, []))
        with self.assertRaisesRegex(DomainError, "contrast"):
            calculate("phase_readout", dict(assay(), temperature_K=330))


if __name__ == "__main__":
    unittest.main()

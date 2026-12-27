"""Independent weighings must refer to the same charge in both baths."""
from copy import deepcopy
from math import exp, log
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
from test_group_partition import calculate, fixed
from test_phase_layers import heat, mixture
from thermal_estimates import DomainError, R


def measured(a, b, t=315, split=False):
    data = (mixture if split else fixed)(t=t)
    data.pop("mass_fraction_first")
    return dict(data, grams={"A": a, "B": b})


class Weighings(unittest.TestCase):
    def bounds(self, band, a, b, tol=1e-8):
        self.assertLessEqual(band[0], band[1])
        for actual, target in zip(band, [a, b], strict=True):
            self.assertAlmostEqual(actual, target, delta=tol)

    def test_charges_not_independent_batch_and_fraction(self):
        data = measured([40, 60], [80, 120])
        original = deepcopy(data)
        result = heat(data, 230)
        self.assertEqual(data, original)
        self.assertEqual((result["colour"], result["admitted"], result["grants"]), ("Estimated", False, []))
        self.assertEqual(result["batch_g"], [120, 180])
        self.bounds(result["final"]["mass_fraction_first_interval"], .25, 3/7)
        self.bounds(result["final"]["ideal"]["liquid_mol"], .8, 1.2)
        # The largest batch cannot also have the largest A fraction.
        self.assertEqual(result["ideal"]["heat_J"], [9600, 14400])
        self.bounds(result["ideal"]["heat_J_g"], 75, 600/7)
        self.assertGreater(result["group"]["heat_J"][0], 9600)
        for name in ("ideal", "group"):
            cold, hot = result["initial"][name], result["final"][name]
            self.assertEqual(cold["solid_g"], data["grams"])
            self.assertEqual(hot["dissolved_g"], data["grams"])
            self.assertEqual(hot["liquid_g"], result["batch_g"])
            self.assertEqual(cold["liquid_g"], [0, 0])
            self.assertEqual(cold["liquid_mol"], [0, 0])

    def test_partner_limits_partial_melting_and_total_enthalpy(self):
        data = measured([70, 115], [15, 35], 271)
        x = exp(-12000/R*(1/271-1/300))
        row = heat(data, 230)
        state = row["final"]["ideal"]
        a, b = (g*x/(2*(1-x)) for g in [15, 35])
        self.bounds(state["dissolved_g"]["A"], a, b)
        self.bounds(state["solid_g"]["A"], 70-b, 115-a)
        self.assertEqual(state["solid_g"]["B"], [0, 0])
        self.bounds(state["liquid_g"], 15+a, 35+b)
        self.bounds(state["liquid_mol"], 15/(200*(1-x)), 35/(200*(1-x)))
        self.bounds(row["ideal"]["heat_J"], 900/(1-x), 2100/(1-x))

    def test_one_ratio_controls_which_species_remains_solid(self):
        data = measured(50, 50, 271)
        data["molar_mass_g_mol"] = {k: [50, 125] for k in "AB"}
        row = calculate("phase_inventory", data)["ideal"]
        x = exp(-12000/R*(1/271-1/300))
        # The low and high ratios leave opposite solids. The interior
        # ratio 1 achieves full dissolution. Neither corner does.
        self.bounds(row["liquid_g"], 50+20*x/(1-x), 100)
        for k in "AB":
            self.bounds(row["solid_g"][k], 0, 50-20*x/(1-x))
        self.bounds(row["liquid_mol"], .8, 2)

    def test_eutectic_keeps_zero_and_all_permitted_amounts(self):
        t = 12000/(40+R*log(2))
        result = heat(measured(50, 50, t), 230)
        row = result["final"]["ideal"]
        self.assertTrue(row["eutectic_possible"])
        self.bounds(row["liquid_g"], 0, 75)
        self.bounds(row["liquid_mol"], 0, .5)
        self.bounds(row["solid_g"]["A"], 25, 50)
        self.bounds(row["solid_mol"]["B"], 0, .25)
        self.bounds(result["ideal"]["heat_J"], 0, 6000)

    def test_split_heat_and_mole_shares_scale_together(self):
        for scale in (.001, 1, 100):
            hot = heat(measured(50*scale, 100*scale, 300, True), 210)["group"]
            for phase in hot["final_liquid"]["layers"]:
                self.bounds(phase["liquid_mol"], scale/2, scale/2)
            self.bounds(hot["heat_J_g"], 84.148728375, 84.148728375)
            self.bounds(hot["pure_phase_change_J"], 12000*scale, 12000*scale)
            self.assertGreater(hot["mixing_change_J"][0], 0)
            for i in (0, 1):
                self.assertAlmostEqual(hot["heat_J"][i], hot["heat_J_g"][i]*150*scale, delta=1e-6)

    def test_shared_offsets_reversal_and_component_order(self):
        data = measured([25, 64], 76, 271)
        data["molar_mass_g_mol"] = {"A": [94, 113], "B": [166, 201]}
        before = heat(data, 220)
        for k, zero in (("A", 10**14), ("B", -10**14)):
            for card in (data["phases"][k]["liquid"], data["phases"][k]["crystals"]["alpha"]):
                card["g_ref_J_mol"] = [h+zero for h in card["g_ref_J_mol"]]
                card["h_J_mol"] = [[h+zero for h in pair] for pair in card["h_J_mol"]]
        self.assertEqual(heat(data, 220), before)
        reverse = heat(dict(data, temperature_K=220), 271)
        swapped = heat(dict(data, pair=["B", "A"]), 220)
        for name in ("ideal", "group"):
            for field in ("heat_J", "mixing_change_J", "pure_phase_change_J"):
                lo, hi = before[name][field]
                self.assertEqual(reverse[name][field], [-hi, -lo])
                self.bounds(swapped[name][field], lo, hi)

    def test_ambiguous_incomplete_and_invalid_weighings(self):
        cases = [dict(grams={"A": a, "B": 1}) for a in (0, -1, False, None, [0, 2], [3, 2], [1], 10**12)]
        for change in cases+[dict(grams=None), dict(grams={"A": 1}), dict(grams={"A": 1, "B": 2, "C": 3}),
                             dict(mass_fraction_first=.5), dict(mass_fraction_error=0), dict(batch_g=2)]:
            with self.subTest(change=change), self.assertRaises(DomainError) as error:
                heat(dict(measured(1, 1), **change), 230)
            self.assertTrue(error.exception.detail["fix"])
            self.assertFalse(error.exception.detail["admitted"])


if __name__ == "__main__":
    unittest.main()

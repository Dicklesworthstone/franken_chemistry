"""Check binary inventory against independent phase identities, using synthetic inputs only."""
from copy import deepcopy
from math import exp, log
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
from test_group_partition import calculate, fixed
from test_thermal_phase_curve import branch, pure
from thermal_estimates import R, DomainError


def cell(pressure=100000):
    return dict(pressure_Pa=pressure, grid_K=[200, 400], molecules_per_cell=1,
                liquid=[dict(energy_eV=.1, volume_A3=110, degeneracy=32)],
                crystals={"alpha": [dict(energy_eV=0, volume_A3=100, degeneracy=1)]})


def inventory(**changes):
    return calculate("phase_inventory", dict(fixed(), **changes))


class Inventory(unittest.TestCase):
    def contains(self, limits, value, tol=0):
        self.assertLessEqual(limits[0]-tol, value)
        self.assertGreaterEqual(limits[1]+tol, value)

    def test_point_solver_at_all_four_states_and_both_orders(self):
        for w, t in ((.4, 230), (.4, 271), (.18, 271), (.4, 315)):
            for reverse in (False, True):
                data = fixed(w, t)
                if reverse:
                    data.update(pair=["B", "A"], mass_fraction_first=1-w)
                point = calculate("phase_partition", data)
                result = calculate("phase_inventory", data)
                self.assertEqual((result["colour"], result["admitted"], result["grants"]), ("Estimated", False, []))
                self.assertEqual(result["group_model"], "Dortmund_UNIFAC")
                for model in ("ideal", "group"):
                    a, b = point[model], result[model]
                    self.contains(b["liquid_mass_fraction_interval"], a["liquid_mass_fraction"], 1e-12)
                    if a["liquid_x_first"] is None:
                        self.assertIsNone(b["liquid_x_first_interval"])
                    else:
                        self.contains(b["liquid_x_first_interval"], a["liquid_x_first"], 1e-12)
                    for k, weight in zip("AB", (w, 1-w), strict=True):
                        mass = a["solid_mass_fractions"][k]
                        self.contains(b["solid_mass_fraction_intervals"][k], mass, 1e-12)
                        self.contains(b["melted_fraction_by_species"][k], 1-mass/weight, 1e-12)
                        lo, hi = b["solid_mass_fraction_intervals"][k]
                        self.assertLess(hi-lo, 1e-10)

    def test_all_eutectic_amounts_up_to_the_lever_maximum(self):
        t = 12000/(40+R*log(2))
        for w, limit in ((1/3, 1), (.5, .75), (.125, .375)):
            row = inventory(temperature_K=t, mass_fraction_first=w)["ideal"]
            self.assertTrue(row["eutectic_possible"] and row["all_solid_possible"])
            self.contains(row["liquid_x_first_interval"], .5)
            self.assertEqual(row["liquid_mass_fraction_interval"][0], 0)
            self.assertAlmostEqual(row["liquid_mass_fraction_interval"][1], limit, delta=1e-11)
            self.contains(row["solid_mass_fraction_intervals"]["A"], w)
            self.contains(row["solid_mass_fraction_intervals"]["B"], 1-w)

    def test_cell_pressure_hybrid_and_molar_reference_shift(self):
        for pressure, wet in ((100000, True), (100000000, False)):
            out = inventory(phases={k: cell(pressure) for k in "AB"}, temperature_K=284)
            row = out["ideal"]
            self.assertEqual(row["all_solid_possible"], not wet)
            s = 32*exp(-(.1*1.602176634e-19+10e-30*pressure)/(1.380649e-23*284))
            self.contains(row["saturation_mole_fraction_intervals"]["A"], s)
            self.assertEqual(out["group"]["liquid_mass_fraction_interval"], [0, 0])
            if wet:
                self.contains(row["liquid_mass_fraction_interval"], .6*(1+s/(2*(1-s))))
            else:
                self.assertIsNone(row["liquid_x_first_interval"])
        phases = {"A": cell(), "B": pure()}
        base = inventory(phases=phases)
        self.assertGreater(base["ideal"]["liquid_mass_fraction_interval"][0], .83)
        z = 10**14
        phases["B"].update(liquid=branch(z+4000, z+12000), crystals={"alpha": branch(z, z)})
        self.assertEqual(inventory(phases=phases), base)

    def test_uncertain_heat_and_gibbs_include_a_change_of_branch(self):
        data = fixed()
        data["phases"]["A"]["liquid"] = dict(g_ref_J_mol=[3750, 4400],
                                              h_J_mol=[[11500, 12000], [12000, 12800]])
        row = inventory(**data)["group"]
        self.assertTrue(row["eutectic_possible"])
        self.assertEqual(row["liquid_mass_fraction_interval"], [0, 1])
        for g in (3750, 4000, 4400):
            point = calculate("phase_partition", dict(data, phases={"A": pure(g), "B": pure()}))["group"]
            self.contains(row["solid_mass_fraction_intervals"]["A"], point["solid_mass_fractions"]["A"])
            if point["liquid_x_first"] is not None:
                self.contains(row["liquid_x_first_interval"], point["liquid_x_first"])

    def test_competing_forms_and_different_grids_need_no_melting_point(self):
        phases = {"A": pure(), "B": pure()}
        phases["B"]["grid_K"][-1] = 275
        phases["A"]["crystals"].update(beta=branch(0, 0), worse=branch(50, 0))
        data = inventory(phases=phases, counts=None, parameters=None)
        self.assertNotIn("group", data)
        self.assertEqual(data["pure"]["A"]["possible_lowest_crystals"], ["alpha", "beta"])
        phases["A"]["crystals"]["beta"] = branch(-300, 0)
        data = inventory(phases=phases)
        self.assertEqual(data["pure"]["A"]["possible_lowest_crystals"], ["beta"])
        self.assertGreater(data["ideal"]["solid_mass_fraction_intervals"]["A"][0], 0)

    def test_opposite_solid_ends_with_a_clear_middle(self):
        data = fixed(.5)
        data["parameters"].pop("model")
        data["parameters"]["interaction_K"] = {"1": {"3": 55}, "3": {"1": -15}}
        data.update(molar_mass_g_mol={"A": [70, 180], "B": [80, 150]}, mass_fraction_error=.05)
        result = inventory(**data)
        self.assertEqual(result["group_model"], "original_UNIFAC")
        for name in ("ideal", "group"):
            row = result[name]
            self.assertFalse(row["all_solid_possible"])
            self.assertEqual(row["liquid_mass_fraction_interval"][1], 1)
            for k in "AB":
                lo, hi = row["solid_mass_fraction_intervals"][k]
                self.assertEqual(lo, 0)
                self.assertGreater(hi, .1)
        original = deepcopy(data)
        for weight, a, b in ((.45, 180, 80), (.5, 110, 110), (.55, 70, 150)):
            point = dict(data, mass_fraction_first=weight, molar_mass_g_mol={"A": a, "B": b})
            point.pop("mass_fraction_error")
            item = inventory(**point)
            for field in ("feed_x_first_interval", "mass_fraction_first_interval"):
                self.contains(result[field], item[field][0], 1e-15)
            for name in ("ideal", "group"):
                for x in item[name]["liquid_mass_fraction_interval"]:
                    self.contains(result[name]["liquid_mass_fraction_interval"], x, 1e-15)
        self.assertEqual(data, original)

    def test_refuses_liquid_splitting_even_if_the_feed_is_dilute(self):
        data = fixed(.01, 300)
        params = data["parameters"]
        params["interaction_K"] = {"1": {"3": [235, 0, 0]}, "3": {"1": [235, 0, 0]}}
        for group in params["subgroups"].values():
            group[1:] = [2, 2]
        with self.assertRaisesRegex(DomainError, "unstable|curvature"):
            inventory(**data)

    def test_refuses_bad_pressure_temperature_and_composition(self):
        for changes in (dict(phases={"A": cell(200000), "B": pure()}), dict(temperature_K=401),
                        dict(temperature_K=True), dict(counts=None), dict(parameters=None),
                        dict(mass_fraction_error=.4), dict(mass_fraction_error=-.1),
                        dict(mass_fraction_first=1), dict(molar_mass_g_mol={"A": [2, 1], "B": 3}),
                        dict(molar_mass_g_mol={"A": 0, "B": 3})):
            with self.subTest(changes=changes), self.assertRaises(DomainError) as error:
                inventory(**changes)
            self.assertFalse(error.exception.detail["admitted"])
            self.assertTrue(error.exception.detail["fix"])


if __name__ == "__main__":
    unittest.main()

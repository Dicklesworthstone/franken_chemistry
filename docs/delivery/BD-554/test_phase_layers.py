"""One liquid gap, separate pure crystals and a weighed charge. Synthetic examples."""
from copy import deepcopy
from math import exp, log
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
from test_group_partition import calculate, fixed
from test_thermal_phase_curve import pure
from thermal_estimates import DomainError, R


def mixture(w=1/3, t=300, *, original=False):
    data = fixed(w, t)
    for group in data["parameters"]["subgroups"].values():
        group[1:] = [2, 2]
    if original:
        data["parameters"].pop("model")
    term = 235 if original else [235, 0, 0]
    data["parameters"]["interaction_K"] = {"1": {"3": term}, "3": {"1": term}}
    return dict(data, allow_liquid_split=True)


def tie(t):
    """The symmetric liquid has a horizontal tie. Minimize the mixing energy on the left."""
    p = exp(-235/t)

    def value(x):
        y = 1-x
        return x*log(x)+y*log(y)-2*(x*log(x+p*y)+y*log(y+p*x))

    def slope(x):
        y = 1-x
        return log(x/y)-2*(log((x+p*y)/(y+p*x))+(1-p)*(x/(x+p*y)-y/(y+p*x)))

    a, b = 1e-8, .49
    for _ in range(54):
        x = (a+b)/2
        if slope(x) > 0:
            b = x
        else:
            a = x
    return x, value(x)


def inventory(data):
    return calculate("phase_inventory", data)["group"]


def heat(data, start):
    settings = dict(data, initial_K=start)
    settings["final_K"] = settings.pop("temperature_K")
    return calculate("phase_heat", settings)


class Layers(unittest.TestCase):
    def includes(self, limits, expected, atol=1e-12):
        self.assertTrue(limits[0]-atol <= expected <= limits[1]+atol, (limits, expected))

    def test_equal_chemical_potentials_both_parameter_families_and_weighted_lever(self):
        left, mu = tie(300)
        for original in (False, True):
            for w in (.19, 1/3, .5):
                data = mixture(w, original=original)
                x = 2*w/(1+w)
                flash = calculate("liquid_flash", dict(pressure_Pa=100000, T_K=300, counts=data["counts"],
                                  parameters=data["parameters"], mole_fractions={"A": x, "B": 1-x}))
                result = inventory(data)
                self.assertEqual(result["liquid_mass_fraction_interval"], [1, 1])
                self.includes(result["liquid_x_first_interval"], x)
                gap = result["miscibility_gap"]
                self.assertTrue(gap["split_required_if_liquid"])
                for k in "AB":
                    self.includes(gap["common_ln_activities"][k], mu)
                share = (1-left-x)/(1-2*left)
                for layer, ref, z, a in zip(gap["layers"], flash["liquids"], (left, 1-left),
                                           (share, 1-share), strict=True):
                    self.includes(layer["x_first_interval"], z)
                    self.includes(layer["x_first_interval"], ref["mole_fractions"]["A"])
                    self.includes(layer["mole_share_interval"], a)
                    self.includes(layer["mole_share_interval"], ref["mole_share"])

    def test_crystal_can_displace_a_liquid_and_coexist_at_the_boundary(self):
        left, mu = tie(300)
        threshold = 4000-200*R*mu
        data = mixture()
        data["phases"]["A"] = pure(threshold)
        tied = inventory(data)
        self.assertFalse(tied["all_solid_possible"])
        self.assertTrue(tied["miscibility_gap"]["split_possible"])
        self.assertFalse(tied["miscibility_gap"]["split_required_if_liquid"])
        a, b = tied["liquid_mass_fraction_interval"]
        self.assertAlmostEqual(a, (2+left/(1-left))/3, delta=1e-10)
        self.assertEqual(b, 1)
        data["phases"]["A"] = pure(threshold+50)
        crystal = inventory(data)
        self.assertGreater(crystal["solid_mass_fraction_intervals"]["A"][0], 0)
        self.assertLess(crystal["liquid_x_first_interval"][1], left)
        self.assertFalse(crystal["miscibility_gap"]["split_possible"])
        layer, = crystal["miscibility_gap"]["layers"]
        self.assertEqual(layer["mole_share_interval"], [1, 1])
        data["phases"]["A"]["liquid"]["g_ref_J_mol"] = [threshold-50, threshold+50]
        band = inventory(data)
        self.assertTrue(band["miscibility_gap"]["split_possible"])
        self.assertEqual(band["liquid_mass_fraction_interval"][1], 1)
        self.assertLess(band["liquid_mass_fraction_interval"][0], a)

    def test_heat_follows_the_two_layers_not_the_homogeneous_feed(self):
        t = 300
        x, _ = tie(t)
        p = exp(-235/t)

        def excess(z):
            return 2*R*235*z*(1-z)*p*(1/(z+(1-z)*p)+1/(z*p+1-z))

        data = heat(mixture(), 210)
        cold = data["initial"]["group"]
        self.assertEqual(cold["liquid_mass_fraction_interval"], [0, 0])
        self.assertEqual(cold["miscibility_gap"]["layers"], [])
        row = data["group"]
        self.includes(row["heat_J_g"], (12000+excess(x))/150)
        self.assertGreater(abs(row["heat_J_g"][0]-(12000+excess(.5))/150), 1)
        for layer in row["final_liquid"]["layers"]:
            self.includes(layer["liquid_mol_g"], 1/300)
            self.includes(layer["excess_H_J_mol"], excess(x), 1e-9)
        self.assertEqual(heat(mixture(t=210), 300)["group"]["heat_J_g"],
                         [-z for z in reversed(row["heat_J_g"])])

    def test_mass_bands_cross_both_contacts_and_single_liquid_arms(self):
        data = mixture(.5)
        data.update(molar_mass_g_mol={"A": [32, 240], "B": [32, 240]})
        before = deepcopy(data)
        out = inventory(data)
        gap = out["miscibility_gap"]
        self.assertTrue(gap["split_possible"])
        self.assertFalse(gap["split_required_if_liquid"])
        for layer in gap["layers"]:
            self.assertEqual(layer["mole_share_interval"], [0, 1])
        self.assertEqual(data, before)
        for w, name in ((.025, "A"), (.955, "B")):
            pure_side = inventory(mixture(w))
            self.assertFalse(pure_side["miscibility_gap"]["split_possible"], name)
            layer, = pure_side["miscibility_gap"]["layers"]
            self.includes(layer["x_first_interval"], 2*w/(1+w))

    def test_asymmetric_tie_changes_with_temperature_and_survives_reversal(self):
        data = mixture(.29, 317)
        data["parameters"]["interaction_K"]["3"]["1"] = [276, -.08, .00013]
        result = heat(data, 300)
        first, last = [result[key]["group"]["miscibility_gap"] for key in ("initial", "final")]
        self.assertLess(first["contact_x_first_intervals"][0][1], last["contact_x_first_intervals"][0][0])
        switched = heat(dict(data, pair=["B", "A"], mass_fraction_first=.71), 300)
        other = switched["final"]["group"]["miscibility_gap"]
        for a, b in zip(last["layers"], reversed(other["layers"]), strict=True):
            self.assertAlmostEqual(a["mole_share_interval"][0], b["mole_share_interval"][0])
            self.assertAlmostEqual(a["x_first_interval"][0], 1-b["x_first_interval"][1])
        for a, b in zip(result["group"]["heat_J_g"], switched["group"]["heat_J_g"], strict=True):
            self.assertAlmostEqual(a, b)

    def test_signed_original_directed_interactions_and_marginal_curvature(self):
        data = mixture(original=True)
        limits = []
        for a, b in ((600, -10), (-10, 600)):
            data["parameters"]["interaction_K"] = {"1": {"3": a}, "3": {"1": b}}
            gap = inventory(data)["miscibility_gap"]
            self.assertTrue(gap["split_required_if_liquid"])
            limits.append(gap["contact_x_first_intervals"])
        self.assertGreater(limits[0][0][0], .35)
        self.assertLess(limits[1][0][1], .03)
        for x, y in zip(limits[0], reversed(limits[1]), strict=True):
            self.assertAlmostEqual(x[0], 1-y[1])
        # For two equal surfaces of area 2 the midpoint curvature
        # is 4 - 2*(4*k-k*k), with k=2*(1-p)/(1+p), p=exp(-a/T).
        k = 2-2**.5
        a = -300*log((2-k)/(2+k))
        data["parameters"]["interaction_K"] = {"1": {"3": a}, "3": {"1": a}}
        with self.assertRaises(DomainError):
            inventory(data)

    def test_opt_in_is_explicit_and_stable_controls_keep_their_report(self):
        plain = fixed()
        self.assertEqual(inventory(plain), inventory(dict(plain, allow_liquid_split=True)))
        for changes in (dict(allow_liquid_split=False), dict(allow_liquid_split=1), dict(counts=None, parameters=None)):
            with self.subTest(changes=changes), self.assertRaises(DomainError):
                inventory(dict(mixture(), **changes))
        extreme = mixture()
        extreme["parameters"]["interaction_K"]["1"]["3"] = [0, -900, 0]
        with self.assertRaisesRegex(DomainError, "numerical range"):
            inventory(extreme)


if __name__ == "__main__":
    unittest.main()

"""Signed two-bath energy balances on synthetic binary phase and interaction data."""
from copy import deepcopy
from math import exp, log
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
from test_group_partition import calculate, fixed
from test_thermal_phase_curve import branch, pure
from thermal_estimates import R, DomainError


def charge(initial_K=230, final_K=315, **changes):
    data = fixed()
    data.pop("temperature_K")
    return dict(data, initial_K=initial_K, final_K=final_K, **changes)


def heat(**changes):
    return calculate("phase_heat", charge(**changes))


def ladder(p, z=0):
    def levels(offset, v, n):
        return [dict(energy_eV=z+offset+j/64, volume_A3=v+j, degeneracy=n*(1+j)) for j in (0, 1)]
    return dict(pressure_Pa=p, grid_K=[200, 400], molecules_per_cell=1,
                liquid=levels(.125, 110, 64), crystals={"a": levels(0, 100, 1)})


class Heat(unittest.TestCase):
    def narrow(self, band, target, tol=1e-8):
        a, b = band
        self.assertLessEqual(a, b)
        self.assertAlmostEqual(a, target, delta=tol)
        self.assertAlmostEqual(b, target, delta=tol)

    def test_complete_melting_and_batch_direction(self):
        data = heat(batch_g=150)
        self.assertEqual((data["colour"], data["admitted"], data["grants"]), ("Estimated", False, []))
        row = data["ideal"]
        self.narrow(row["heat_J_g"], 84)
        self.narrow(row["heat_J"], 12600)
        self.assertIsNone(row["initial_liquid"]["excess_H_J_mol"])
        self.narrow(row["final_liquid"]["liquid_mol_g"], .007)
        self.narrow(row["mixing_change_J_g"], 0)
        reverse = heat(initial_K=315, final_K=230, batch_g=[145, 155])
        self.assertAlmostEqual(reverse["ideal"]["heat_J"][0], -13020)
        self.assertAlmostEqual(reverse["ideal"]["heat_J"][1], -12180)
        for model in ("ideal", "group"):
            self.assertEqual(reverse[model]["enthalpy_order"], "nondecreasing")
            self.assertEqual(reverse[model]["heat_J_g"], [-z for z in reversed(data[model]["heat_J_g"])])

    def test_partial_melting_uses_only_the_liquid_and_its_own_composition(self):
        for t in (271, 315):
            data = charge(final_K=t)
            state = calculate("phase_heat", data)
            x = sum(state["final"]["group"]["liquid_x_first_interval"])/2
            n = min(.4/(100*x), .6/(200*(1-x)))
            a, b, c = data["parameters"]["interaction_K"]["1"]["3"]
            p = exp(-a/t-b-c*t)
            # Equal unit surfaces give two directed denominators.
            excess = R*(a-c*t*t)*x*(1-x)*p*(1/(x+(1-x)*p)+1/(x*p+1-x))
            group = state["group"]
            self.narrow(group["final_liquid"]["excess_H_J_mol"], excess)
            self.narrow(group["mixing_change_J_g"], n*excess)
            self.narrow(group["heat_J_g"], n*(12000+excess))
            self.assertEqual(state["ideal"]["enthalpy_order"], "nondecreasing")
            if t == 271:
                self.assertLess(n, .0065)
                self.assertGreater(abs(group["heat_J_g"][1]-.007*(12000+excess)), 6)

    def test_solid_switch_and_eutectic_ranges(self):
        phases = {"A": pure(), "B": pure()}
        phases["A"]["crystals"]["beta"] = branch(100, 500)
        data = heat(initial_K=240, final_K=255, phases=phases)
        self.narrow(data["ideal"]["heat_J_g"], 2)
        tied = heat(initial_K=240, final_K=250, phases=phases)
        lo, hi = tied["ideal"]["heat_J_g"]
        self.assertAlmostEqual(lo, 0)
        self.assertAlmostEqual(hi, 2)
        coexist = heat(mass_fraction_first=1/3, final_K=12000/(40+R*log(2)))
        lo, hi = coexist["ideal"]["heat_J_g"]
        self.assertEqual(lo, 0)
        self.assertAlmostEqual(hi, 80)

    def test_sensible_heat_and_large_zeros(self):
        phases = {"A": pure(), "B": pure()}
        for p in phases.values():
            p["grid_K"] = [200, 315, 350, 400]
            p["liquid"]["h_J_mol"] = [[v, v] for v in (12000, 12500, 13000, 14000)]
            p["crystals"]["alpha"]["h_J_mol"] = [[0, 0]]*4
        data = heat(phases=phases, initial_K=315, final_K=350)
        self.narrow(data["ideal"]["heat_J_g"], 3.5)
        middle = heat(phases=phases, initial_K=315, final_K=323)["ideal"]
        self.assertEqual(middle["heat_J_g"][0], 0)
        self.assertAlmostEqual(middle["heat_J_g"][1], 3.5)
        for k, zero in (("A", 10**14), ("B", -10**14)):
            for card in (phases[k]["liquid"], phases[k]["crystals"]["alpha"]):
                card["g_ref_J_mol"] = [z+zero for z in card["g_ref_J_mol"]]
                card["h_J_mol"] = [[z+zero for z in pair] for pair in card["h_J_mol"]]
        self.assertEqual(heat(phases=phases, initial_K=315, final_K=350), data)

    def test_pressure_and_finite_cell_excitations(self):
        for p in (100000, 100000000):
            gap = (1.602176634e-19/64+p*1e-30)*6.02214076e23
            offset = (.125*1.602176634e-19+p*10e-30)*6.02214076e23

            def excitation(t):
                return gap*2/(2+exp(gap/(R*t)))

            target = offset+excitation(390)-excitation(210)
            for z in (0, 10**7):
                cells = {k: ladder(p, z) for k in "AB"}
                data = heat(initial_K=210, final_K=390, phases=cells)
                self.narrow(data["ideal"]["heat_J_g"], .007*target)
                if p == 100000:
                    cells["B"] = pure()
                    mixed = heat(initial_K=210, final_K=390, phases=cells)
                    self.narrow(mixed["ideal"]["heat_J_g"], .004*target+.003*12000)

    def test_interior_excess_peak_and_complementary_masses(self):
        data = charge(molar_mass_g_mol={"A": 100, "B": 100}, mass_fraction_first=.5,
                      mass_fraction_error=.3)
        p = data["parameters"]
        p.pop("model")
        p["interaction_K"] = {"1": {"3": 55}, "3": {"1": 55}}
        result = calculate("phase_heat", data)
        self.narrow(result["ideal"]["heat_J_g"], 120)
        bounds = result["group"]["final_liquid"]["excess_H_J_mol"]
        values = []
        for i in range(61):
            x = .2+i/100
            z = exp(-55/315)
            v = R*55*x*(1-x)*z*(1/(x+(1-x)*z)+1/(x*z+1-x))
            self.assertTrue(bounds[0]-1e-10 <= v <= bounds[1]+1e-10)
            values.append(v)
        self.assertGreater(values[30], 1.4*max(values[0], values[-1]))
        self.assertAlmostEqual(bounds[1], values[30], delta=1)

    def test_negative_heat_on_warming_is_reported_as_a_model_conflict(self):
        data = charge(320, 350, mass_fraction_first=1/3)
        data["parameters"]["interaction_K"] = {"1": {"3": [0, 0, .00012]}, "3": {"1": [0, 0, .00012]}}
        result = calculate("phase_heat", data)
        self.assertEqual(result["ideal"]["heat_J_g"], [0, 0])
        self.assertLess(result["group"]["heat_J_g"][1], 0)
        self.assertEqual(result["group"]["enthalpy_order"], "decrease_on_heating")
        self.assertFalse(result["admitted"])

    def test_joint_uncertainty_and_swapped_order(self):
        data = charge(final_K=271, batch_g=12, mass_fraction_error=.03,
                      molar_mass_g_mol={"A": [95, 105], "B": [190, 210]})
        data["phases"]["A"]["liquid"]["g_ref_J_mol"] = [3750, 4400]
        saved = deepcopy(data)
        bounds = calculate("phase_heat", data)
        self.assertEqual(data, saved)
        swapped = calculate("phase_heat", dict(data, pair=["B", "A"], mass_fraction_first=.6))
        for model in ("ideal", "group"):
            for a, b in zip(bounds[model]["heat_J"], swapped[model]["heat_J"], strict=True):
                self.assertAlmostEqual(a, b)
        for g, w, m in ((3750, .37, 95), (4000, .40, 100), (4400, .43, 105)):
            row = heat(final_K=271, mass_fraction_first=w, molar_mass_g_mol={"A": m, "B": 300-m},
                       phases={"A": pure(g), "B": pure()})
            for model in ("ideal", "group"):
                lo, hi = bounds[model]["heat_J_g"]
                for value in row[model]["heat_J_g"]:
                    self.assertTrue(lo-1e-10 <= value <= hi+1e-10)

    def test_ideal_alone_and_refusals(self):
        result = heat(parameters=None, counts=None)
        self.assertNotIn("group", result)
        self.assertNotIn("heat_J", result["ideal"])
        for change in (dict(initial_K=315), dict(final_K=401), dict(batch_g=False), dict(batch_g=-1),
                       dict(batch_g=[3, 2]), dict(batch_g=[1]), dict(phases={"A": ladder(10), "B": pure()})):
            with self.subTest(change=change), self.assertRaises(DomainError) as error:
                heat(**change)
            self.assertTrue(error.exception.detail["fix"])


if __name__ == "__main__":
    unittest.main()

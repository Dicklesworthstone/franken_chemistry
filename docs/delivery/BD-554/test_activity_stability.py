"""Signed and temperature-dependent activity limits on a whole liquid composition interval."""
from copy import deepcopy
from fractions import Fraction
from math import exp, log, log1p
from pathlib import Path
import sys
import unittest

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import thermal
from thermal_estimates import DomainError, R
from test_group_curve import symmetric


def request(t=265, xs=None, abc=(55, .06, .00012), *, nx=None, nt=1):
    args = symmetric(abc)
    args.pop("target_x")
    args.update(pressure_Pa=100000, temperature_interval_K=t if isinstance(t, list) else [t, t])
    if xs is not None:
        args["x_first_interval"] = xs
    if nx is not None:
        args["activity_grid"] = dict(x_slices=nx, temperature_slices=nt)
    return args


def compare(data):
    return thermal.estimate(dict(operation="liquid_stability", inputs=data))


def bound(data):
    return compare(data)["group_stability"]


class Stability(unittest.TestCase):
    def test_known_symmetric_gap_and_reversal(self):
        for t in (265, 269):
            out = compare(request(t, [.5, .5]))
            self.assertEqual((out["colour"], out["admitted"], out["grants"]), ("Estimated", False, []))
            self.assertFalse(out["ideal_excluded"])
            group = out["group_stability"]
            expected = 12000*(1-t/300)-R*t*log1p(exp(-55/t-.06-.00012*t))
            self.assertAlmostEqual(group["gap_J_mol_lower"], max(0, expected), delta=1e-10)
            self.assertEqual(group["excluded"], expected > 0)
            self.assertEqual(group["unresolved_boxes"], int(t == 269))
            self.assertEqual(group["boxes"], 1)

    def test_unknown_composition_refines_without_dropping_central_interval(self):
        coarse = bound(request([264, 266], nx=8))
        self.assertFalse(coarse["excluded"])
        self.assertEqual(coarse["unresolved_boxes"], 2)
        self.assertEqual([box["x_first_interval"] for box in coarse["unresolved_regions"]],
                         [[.375, .5], [.5, .625]])
        fine = bound(request([264, 266]))
        self.assertGreater(fine["gap_J_mol_lower"], 62)
        self.assertTrue(fine["excluded"])
        self.assertEqual((fine["boxes"], fine["unresolved_regions"]), (32, []))
        self.assertGreater(bound(request([264, 266], nx=64))["gap_J_mol_lower"], fine["gap_J_mol_lower"])

    def test_endpoint_temperatures_exclude_but_interior_survives(self):
        # A/T+B+CT = (T-265)^2/T. Both ends are unfavorable but the
        # actual interaction is zero at an interior temperature.
        def test(t):
            return bound(request(t, [.5, .5], (70225, -530, 1), nx=1, nt=7))
        for t in [245, 285]:
            self.assertTrue(test(t)["excluded"])
        self.assertFalse(test(265)["excluded"])
        out = test([245, 285])
        self.assertFalse(out["excluded"])
        intervals = [box["temperature_interval_K"] for box in out["unresolved_regions"]]
        self.assertTrue(any(a < 265 < b for a, b in intervals))
        knots = [Fraction(245)+Fraction(40*i, 7) for i in range(8)]
        self.assertTrue(any(a <= knots[3] < knots[4] <= b for a, b in intervals))

    def test_one_chemical_potential_can_exclude_despite_favorable_mean(self):
        out = bound(request(280, [.8, .8], (0, 0, 0)))
        self.assertFalse(out["bulk_excluded"])
        self.assertTrue(out["excluded"])
        self.assertEqual(out["gap_J_mol_lower"], 0)
        self.assertAlmostEqual(out["largest_component_gap_J_mol_lower"], 800+280*R*log(.8), delta=1e-10)

    def test_pure_endpoints_and_cell_energies(self):
        for x in (0, 1):
            group = bound(request(200, [x, x]))
            self.assertAlmostEqual(group["gap_J_mol_lower"], 4000)
            self.assertFalse(bound(request(330, [x, x]))["excluded"])
        for pressure in (100000, 100000000):
            phase = dict(pressure_Pa=pressure, grid_K=[200, 400], molecules_per_cell=1,
                         liquid=[dict(energy_eV=.1, volume_A3=110, degeneracy=32)],
                         crystals={"one": [dict(energy_eV=0, volume_A3=100, degeneracy=1)]})
            h = (.1*1.602176634e-19+pressure*10e-30)*6.02214076e23
            data = dict(request(240, [.5, .5], (0, 0, 0)), pressure_Pa=pressure,
                        phases={"A": phase, "B": phase})
            self.assertAlmostEqual(bound(data)["gap_J_mol_lower"], h-R*240*log(64), delta=1e-8)

    def test_original_signed_three_group_and_buried_carbon(self):
        data = request([200, 205], [.25, .375])
        data["counts"] = {"A": {"CH3": 1, "OH": 1, "C": 1}, "B": {"ACH": 2}}
        data["parameters"] = dict(subgroups={"CH3": ["1", 1, 1], "C": ["1", .7, 0], "OH": ["5", .7, .5],
                                             "ACH": ["3", .9, .8]},
                                  interaction_K={"1": {"3": -13, "5": 30}, "3": {"1": 55, "5": -18},
                                                 "5": {"1": -26, "3": 9}})
        with self.assertRaisesRegex(DomainError, "sign bound"):
            compare(data)
        data["activity_grid"] = dict(x_slices=4, temperature_slices=2)
        original = bound(data)
        self.assertTrue(original["excluded"])
        self.assertEqual(original["model"], "original_UNIFAC")
        reverse = bound(dict(data, pair=["B", "A"], x_first_interval=[.625, .75]))
        for key in ("gap_J_mol_lower", "largest_component_gap_J_mol_lower"):
            self.assertAlmostEqual(original[key], reverse[key], delta=1e-10)

    def test_lower_competing_solid_wins_on_the_full_bath(self):
        data = request(270, [.5, .5])
        self.assertFalse(bound(data)["excluded"])
        for phase in data["phases"].values():
            phase["crystals"]["second"] = dict(g_ref_J_mol=[-300, -300], h_J_mol=[[-300, -300]]*2)
        self.assertGreater(bound(data)["gap_J_mol_lower"], 200)

    def test_card_and_phase_paths_agree(self):
        data = request([217, 239], [.03, .09], nx=3, nt=2)
        phase = bound(data)
        data.pop("phases")
        card = dict(pressure_Pa=100000, tm_K=[300, 300], fusion_J_mol=[12000, 12000], delta_cp_J_mol_K=[0, 0])
        data.update(cards={"A": card, "B": card})
        self.assertAlmostEqual(phase["gap_J_mol_lower"], bound(data)["gap_J_mol_lower"], delta=1e-9)

    def test_bad_grid_or_inconsistent_inputs_refuse(self):
        for shape in (0, [], {}, {"x_slices": 1}, dict(x_slices=True, temperature_slices=1),
                      dict(x_slices=32, temperature_slices=9), dict(x_slices=1, temperature_slices=0),
                      dict(x_slices=1, temperature_slices=1, extra=1)):
            with self.subTest(shape=shape), self.assertRaises(DomainError):
                compare(dict(request(), activity_grid=shape))
        data = request(nx=1)
        for case in ("parameters", "counts", "pair", "pressure", "range"):
            change = deepcopy(data)
            if case in ("parameters", "counts"):
                change.pop(case)
            elif case == "pressure":
                change["phases"]["B"]["pressure_Pa"] += 1
            elif case == "pair":
                change["parameters"]["interaction_K"]["1"].pop("3")
            else:
                change["parameters"]["interaction_K"]["1"]["3"] = [0, 1000, 0]
            with self.subTest(case=case), self.assertRaises(DomainError):
                compare(change)


if __name__ == "__main__":
    unittest.main()

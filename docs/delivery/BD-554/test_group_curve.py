"""Temperature-dependent liquidus and eutectic calculations. Synthetic functions only."""
from copy import deepcopy
from io import StringIO
import json
from math import exp, log, log1p, nan, sqrt
from pathlib import Path
import subprocess
import sys
import unittest

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import thermal
from thermal_activity import _bisect_curve
from thermal_estimates import DomainError, R
from test_thermal_phase_curve import pure


def symmetric(abc=(55, .06, .00012)):
    parameters = dict(model="dortmund", subgroups={"CH3": ["1", 1, 1], "ACH": ["3", 1, 1]},
                      interaction_K={"1": {"3": list(abc)}, "3": {"1": list(abc)}})
    return dict(pair=["A", "B"], phases={"A": pure(), "B": pure()}, target_x=[0, .2, .5, .8, 1],
                counts={"A": {"CH3": 1}, "B": {"ACH": 1}}, parameters=parameters)


def curve(args):
    return thermal.estimate(dict(operation="group_phase_curve", inputs=args))


def half_drive(t, h, s, abc):
    # Equal surfaces at x=1/2. Both group denominators are (1+exp(-u))/2.
    a, b, c = abc
    return h/t-s-R*log1p(exp(-a/t-b-c*t))


class Liquidus(unittest.TestCase):
    def test_symmetric_temperature_dependent_point(self):
        for abc in ([55, .06, .00012], [0, .16, 0], [12, .01, -.00003]):
            result = curve(symmetric(abc))
            self.assertEqual((result["colour"], result["admitted"], result["grants"]), ("Estimated", False, []))
            self.assertIn("Dortmund", result["basis"])
            self.assertIn(result["root_solver"], ("bisection", "scipy.optimize.brentq"))
            eutectic = result["eutectic"]
            for value in eutectic["x_first_interval"]:
                self.assertAlmostEqual(value, .5, delta=1e-10)
            center = result["points"][2]
            self.assertEqual({s["smiles"] for s in center["possible_last_solids"]}, {"A", "B"})
            for t in eutectic["temperature_interval_K"]+center["liquidus_interval_K"]:
                self.assertTrue(12000/(40+R*log(2)) < t < 300)
                self.assertAlmostEqual(half_drive(t, 12000, 40, abc), 0, delta=1e-8)
            for endpoint in (0, -1):
                self.assertEqual(result["points"][endpoint]["liquidus_interval_K"], [300, 300])

    def test_cell_pressure_and_partition_sum(self):
        for p in (100000, 100000000):
            args = symmetric()
            phase = dict(pressure_Pa=p, grid_K=[200, 400], molecules_per_cell=1,
                         liquid=[dict(energy_eV=.1, volume_A3=110, degeneracy=32)],
                         crystals={"one": [dict(energy_eV=0, volume_A3=100, degeneracy=1)]})
            args["phases"] = {"A": phase, "B": phase}
            h = (.1*1.602176634e-19+p*10e-30)*6.02214076e23
            result = curve(args)
            for t in result["eutectic"]["temperature_interval_K"]:
                self.assertAlmostEqual(half_drive(t, h, R*log(32), [55, .06, .00012]), 0, delta=1e-8)
            self.assertEqual({v["crystal"] for v in result["points"][2]["possible_last_solids"]}, {"one"})

    def test_interval_corners_and_both_asymmetric_branches(self):
        args = symmetric()
        args["parameters"]["interaction_K"]["3"]["1"] = [-48, .023, 0]
        args["parameters"]["subgroups"]["ACH"] = ["3", 1.35, 1.2]
        args["phases"]["A"]["liquid"]["g_ref_J_mol"] = [3950, 4050]
        args["phases"]["B"]["liquid"]["g_ref_J_mol"] = [3830, 3900]
        out = curve(args)
        corners = []
        for a in (3950, 4050):
            for b in (3830, 3900):
                corners.append(curve(dict(args, phases={"A": pure(a), "B": pure(b)})))
        for key, (lo, hi) in out["eutectic"].items():
            values = [c["eutectic"][key][0] for c in corners]
            self.assertAlmostEqual(lo, min(values), delta=1e-8)
            self.assertAlmostEqual(hi, max(values), delta=1e-8)
        reverse = curve(dict(args, pair=["B", "A"]))
        for p, q in zip(out["points"], reversed(reverse["points"]), strict=True):
            for t, u in zip(p["liquidus_interval_K"], q["liquidus_interval_K"], strict=True):
                self.assertAlmostEqual(t, u, delta=1e-8)
            self.assertCountEqual(p["possible_last_solids"], q["possible_last_solids"])

    def test_two_crystal_forms_survive_an_unresolved_tie(self):
        args = symmetric()
        for phase in args["phases"].values():
            phase["crystals"]["beta"] = deepcopy(phase["crystals"]["alpha"])
        result = curve(args)
        last = result["points"][2]["possible_last_solids"]
        self.assertEqual({(x["smiles"], x["crystal"]) for x in last},
                         {(s, c) for s in "AB" for c in ("alpha", "beta")})

    def test_triples_cannot_be_silently_read_as_original_or_filled_with_zero(self):
        for missing in (True, False):
            args = symmetric()
            if missing:
                args["parameters"]["interaction_K"]["3"] = {}
            else:
                args["parameters"].pop("model")
            with self.assertRaises(DomainError):
                curve(args)
        args = symmetric()
        args["phases"]["A"]["pressure_Pa"] += 1
        with self.assertRaisesRegex(DomainError, "pressure"):
            curve(args)

    def test_nonordinary_fusion_and_unstable_liquids_refuse(self):
        # At 250 K the first law has a zero effective interaction,
        # but a large negative partial enthalpy from its derivative.
        with self.assertRaisesRegex(DomainError, "partial fusion heat"):
            curve(symmetric([-3500, 14, 0]))
        # Large repulsion alone need not destabilize this liquid. For
        # unit area the central curvature is (2-d)^2, d=2(1-tau)/(1+tau).
        def curvature(a, q, t):
            tau = exp(-a/t)
            d = 2*(1-tau)/(1+tau)

            def free(x):
                return sum(y*(log(y)-q*log(y+(1-y)*tau)) for y in (x, 1-x))

            step = 1e-4
            value = (free(.5+step)-2*free(.5)+free(.5-step))/step**2
            self.assertAlmostEqual(value, 4-q*(4*d-d*d), delta=2e-6)
            return value

        accepted = curve(symmetric([1300, 0, 0]))
        self.assertGreater(curvature(1300, 1, accepted["eutectic"]["temperature_interval_K"][0]), 0)
        split = symmetric([235, 0, 0])
        for group in split["parameters"]["subgroups"].values():
            group[1:] = [2, 2]
        self.assertLess(curvature(235, 2, 300), 0)
        with self.assertRaises(DomainError):
            curve(split)
        args = symmetric()
        args["phases"]["A"] = pure(9500)
        with self.assertRaises(DomainError):
            curve(args)

    def test_bracket_direction_endpoints_and_unresolved_inputs(self):
        for sign in (-1, 1):
            z = _bisect_curve(lambda x: sign*(x*x-2), 1, 2, xtol=1e-12)
            self.assertAlmostEqual(z, sqrt(2), delta=1e-12)
            for endpoint in (1, 2):
                self.assertEqual(_bisect_curve(lambda x: sign*(x-endpoint), 1, 2, xtol=1e-12), endpoint)
        for f in (lambda x: x, lambda x: nan, lambda x: x-1.5 if x != 1.5 else nan):
            with self.assertRaises(DomainError):
                _bisect_curve(f, 1, 2, xtol=1e-12)

    def test_standalone_python_without_site_packages(self):
        for modified in (False, True):
            args = symmetric()
            if not modified:
                args["parameters"].pop("model")
                args["parameters"]["interaction_K"] = {"1": {"3": 55}, "3": {"1": 55}}
            expected = curve(args)
            cmd = dict(operation="group_phase_curve", inputs=args)
            raw = subprocess.check_output([sys.executable, "-IBS", "-Werror", str(HERE/"thermal.py"), "-"],
                                          input=json.dumps(cmd), text=True, timeout=90)
            actual = thermal.model.mw["document"](StringIO(raw))
            self.assertEqual(actual["root_solver"], "bisection")
            for p, q in zip(expected["points"], actual["points"], strict=True):
                self.assertEqual(p["possible_last_solids"], q["possible_last_solids"])
                for t, u in zip(p["liquidus_interval_K"], q["liquidus_interval_K"], strict=True):
                    self.assertAlmostEqual(t, u, delta=1e-8)


if __name__ == "__main__":
    unittest.main()

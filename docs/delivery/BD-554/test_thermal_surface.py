"""Surface contacts, excess heats, feasible liquid alternatives and reporting limits."""
from decimal import Decimal
from itertools import product
from math import exp, log, pi
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import solvent_contact as study
from solvent_surfaces import profile, sites
from test_solvent_blend import COUNTS, DORTMUND, MIX, ORIGINAL
from test_thermal_activity import run_cli
from thermal_activity import feasible
from thermal_estimates import DomainError, R
from thermal_surface import (Surface, _entropy_slack, surface_cloud, surface_entropy,
                             surface_equilibrium, surface_liquid, surface_split)

A = dict(volume_A3=80, bins=[["other", 0., 100.]])
B = dict(volume_A3=80, bins=[["other", -.008, 50.], ["other", .008, 50.]])
C = dict(volume_A3=45, bins=[["OH-O", .015, 25.], ["OH-H", -.015, 25.]])
PAIR = dict(pair=["A", "B"], profiles=dict(A=A, B=B), pressure_Pa=100000)


class SurfaceEnergy(unittest.TestCase):
    def test_identical_surfaces_reduce_to_ideal(self):
        for x in (.0001, .35, .999):
            out = surface_liquid(dict(A=x, B=1-x), 101325, 330, dict(A=B, B=B))
            self.assertAlmostEqual(out["excess_H_J_mol"], 0., delta=1e-9)
            self.assertAlmostEqual(out["excess_G_J_mol"], 0., delta=1e-9)
            self.assertFalse(out["admitted"])
            self.assertEqual(out["grants"], [])

    def test_equal_area_one_bin_exact_pair_probabilities(self):
        # Equal and opposite sites. The probability of a like contact
        # in a 1:1 mixture is u/(1+u), with u its Boltzmann factor.
        t, sigma = 309., .005
        p = {k: dict(volume_A3=60., bins=[["other", s, 84.]]) for k, s in (("A", sigma), ("B", -sigma))}
        w = 4184*.90878894303596*.3*(pi*1.1**2)**1.5*(2*sigma)**2/(2*2.395e-4)
        u = exp(-w/(R*t))
        n = 84/(pi*1.15666741903236**2)
        out = surface_liquid(dict(A=.5, B=.5), 100000, t, p)
        self.assertAlmostEqual(out["excess_H_J_mol"], -n*w/(2*(1+u)), delta=1e-7)
        for v in out["ln_gamma"].values():
            self.assertAlmostEqual(v, n/2*log(2*u/(1+u)), delta=1e-10)

    def test_hydrogen_bond_pairing_and_pure_reference(self):
        m = Surface(["A", "C"], dict(A=A, C=C))
        self.assertAlmostEqual(m.energy[0, 1], -4184*14171.015505398*(.015-.007700441517255)**2)
        self.assertEqual(m.energy[0, 1], m.energy[1, 0])
        ln, h = m.states(m.np.eye(2), 310)
        for i in range(2):
            self.assertAlmostEqual(ln[i, i], 0., delta=1e-12)
            self.assertAlmostEqual(h[i], 0., delta=1e-9)

    def test_ternary_partial_moles_and_gibbs_helmholtz(self):
        t = 305.
        z = dict(A=.45, B=.35, C=.20)
        args = dict(mole_fractions=z, profiles=dict(C=C, B=B, A=A), pressure_Pa=101325, T_K=t)
        result = run_cli(dict(operation="surface_liquid", inputs=args))
        self.assertEqual((result["colour"], result["admitted"], result["grants"]), ("Estimated", False, []))

        def energy(n, temperature):
            total = sum(n.values())
            options = dict(args, mole_fractions={k: v/total for k, v in n.items()}, T_K=temperature)
            return total*surface_liquid(**options)["excess_G_J_mol"]

        for k in z:
            plus, minus = z | {k: z[k]+1e-5}, z | {k: z[k]-1e-5}
            slope = (energy(plus, t)-energy(minus, t))/2e-5
            self.assertAlmostEqual(R*t*result["ln_gamma"][k], slope, delta=1e-4)
        dh = energy(z, t)-t*(energy(z, t+.002)-energy(z, t-.002))/.004
        self.assertAlmostEqual(result["excess_H_J_mol"], dh, delta=1e-4)

    def test_malformed_profiles_and_bad_fractions(self):
        for change in (dict(volume_A3=0), dict(bins=[["ion", .01, 100]]), dict(bins=A["bins"]*2),
                       dict(bins=[["other", 0, False]]), dict(bins=[["OH-O", .031, 80]])):
            with self.assertRaises(DomainError):
                surface_liquid(dict(A=.5, B=.5), 1e5, 298, dict(A=A | change, B=B))
        for z in (dict(A=.1, B=.8), dict(A=.5, C=.5), dict(A=True, B=0.), dict(A=1)):
            with self.assertRaises(DomainError):
                surface_liquid(z, 1e5, 298, PAIR["profiles"])


class Separation(unittest.TestCase):
    def test_equilibrium_ideal_vapor_and_missing_pure_reference(self):
        args = dict(PAIR, profiles=dict(A=A, B=A), T_K=300, x_first=.25)
        out = surface_equilibrium(**args, pure_pressure_Pa={"A": 2000, "B": 1000})
        self.assertEqual(out["liquids"], [dict(x_first=.25, mole_share=1.)])
        self.assertAlmostEqual(out["condensable_pressure_Pa"], 1250.)
        self.assertAlmostEqual(out["y_first"], .4)
        self.assertAlmostEqual(out["excess_H_J_mol"], 0.)
        self.assertNotIn("y_first", surface_equilibrium(**args))
        for bad in (dict(A=100), dict(A=True, B=100), dict(B=200, C=300), dict(A=1, B=-1)):
            with self.assertRaises(DomainError):
                surface_equilibrium(**args, pure_pressure_Pa=bad)

    def test_equilibrium_vapor_plateau_and_inventory(self):
        args = dict(PAIR, T_K=298, pure_pressure_Pa=dict(A=3000, B=2000))
        result = run_cli(dict(operation="surface_equilibrium", inputs=dict(args, x_first=.4)))
        self.assertFalse(result["admitted"] or result["grants"])
        self.assertEqual(len(result["liquids"]), 2)
        self.assertAlmostEqual(sum(r["x_first"]*r["mole_share"] for r in result["liquids"]), .4)
        self.assertAlmostEqual(sum(r["mole_share"] for r in result["liquids"]), 1.)
        for phase in result["liquids"]:
            x = phase["x_first"]
            z = dict(A=x, B=1-x)
            state = surface_liquid(z, 100000, 298, PAIR["profiles"])
            for k in z:
                p = args["pure_pressure_Pa"][k]*z[k]*exp(state["ln_gamma"][k])
                self.assertAlmostEqual(result["partial_pressure_Pa"][k], p, delta=1e-5)
        other = surface_equilibrium(**args, x_first=.7)
        self.assertAlmostEqual(result["y_first"], other["y_first"])
        self.assertAlmostEqual(result["condensable_pressure_Pa"], other["condensable_pressure_Pa"])
        reverse = surface_equilibrium(**dict(args, pair=["B", "A"]), x_first=.6)
        self.assertAlmostEqual(result["y_first"]+reverse["y_first"], 1.)
        self.assertAlmostEqual(result["condensable_pressure_Pa"], reverse["condensable_pressure_Pa"])
        self.assertEqual(len(surface_equilibrium(**args, x_first=.001)["liquids"]), 1)

    def test_equilibrium_heat_is_temperature_derivative_at_fixed_feed(self):
        x = .4
        # Break the symmetry so that swapping the lever weights changes H.
        opts = dict(PAIR, profiles=dict(A=dict(A, volume_A3=100), B=B), x_first=x)

        def gibbs(t):
            out = surface_equilibrium(**opts, T_K=t)
            self.assertEqual(len(out["liquids"]), 2)
            a = out["ln_activity"]
            return R*t*(x*a["A"]+(1-x)*a["B"])

        approx = gibbs(298)-298*(gibbs(298.01)-gibbs(297.99))/.02
        self.assertAlmostEqual(surface_equilibrium(**opts, T_K=298)["excess_H_J_mol"], approx, delta=1e-4)

    def test_cloud_order_and_independent_chord(self):
        cmd = dict(PAIR, x_first=.4, bracket_K=[160, 600])
        result = run_cli(dict(operation="surface_cloud", inputs=cmd))
        t = result["cloud_K"]
        other = surface_cloud(**dict(cmd, x_first=.6, pair=["B", "A"]))
        self.assertAlmostEqual(other["cloud_K"], t, delta=.001)
        self.assertLess(result["grid_change_K"], .05)
        self.assertIsNotNone(surface_split(**PAIR, x_first=.4, T_K=t-1)["witness"])
        self.assertIsNone(surface_split(**PAIR, x_first=.4, T_K=t+1)["witness"])

    def test_lever_rule_reconstructs_all_three_changes(self):
        x, t = .4, 298.
        result = run_cli(dict(operation="surface_split", inputs=dict(PAIR, x_first=x, T_K=t)))
        w = result["witness"]
        a, b = w["x_first"]
        l, r = w["mole_shares"]
        self.assertLess(a, x)
        self.assertLess(x, b)
        self.assertAlmostEqual(l+r, 1.)
        self.assertAlmostEqual(l*a+r*b, x)

        def gh(y):
            out = surface_liquid(dict(A=y, B=1-y), 1e5, t, PAIR["profiles"])
            ideal = R*t*(y*log(y)+(1-y)*log(1-y))
            return ideal+out["excess_G_J_mol"], out["excess_H_J_mol"]

        g, h = [l*first+r*last-feed for first, last, feed in zip(gh(a), gh(b), gh(x), strict=True)]
        self.assertLess(g, 0.)
        self.assertAlmostEqual(w["delta_G_J_mol"], g)
        self.assertAlmostEqual(w["delta_H_J_mol"], h)
        self.assertAlmostEqual(w["delta_S_J_mol_K"], (h-g)/t)
        self.assertEqual(result["status"], "lower_energy_split")
        reverse = surface_split(["B", "A"], 1-x, 1e5, t, PAIR["profiles"])
        self.assertAlmostEqual(reverse["witness"]["delta_G_J_mol"], g)

    def test_no_transition_is_not_a_stability_claim(self):
        args = dict(PAIR, profiles=dict(A=A, B=A), x_first=.4)
        out = surface_split(**args, T_K=300)
        self.assertIsNone(out["witness"])
        self.assertEqual(out["status"], "unresolved")
        for changes in ({}, dict(x_first=0.), dict(pair=["A", "A"]), dict(pressure_Pa=-1),
                        dict(bracket_K=[450, 160]), dict(bracket_K=[80, 300])):
            with self.assertRaises(DomainError):
                surface_cloud(**(dict(args, bracket_K=[160, 450]) | changes))

    def test_entropy_pressure_and_pure_anchors(self):
        # Fixed pure references cannot absorb any entropy correction.
        opts = dict(PAIR, profiles=dict(A=A, B=A), T_K=300,
                    calorimetry=[dict(x_first=.5, excess_H_J_mol=[3000, 3100])])
        result = run_cli(dict(operation="surface_entropy", inputs=opts))
        self.assertEqual(result["status"], "incompatible")
        self.assertAlmostEqual(result["minimum_entropy_radius_J_mol_K"], 10-R*log(2))
        self.assertEqual(result["witness"]["x_first"], [0., .5, 1.])
        ideal = {k: v for k, v in opts.items() if k != "profiles"}
        control = run_cli(dict(operation="liquid_entropy", inputs=ideal))
        self.assertEqual(control["witness"], result["witness"])
        with self.assertRaises(DomainError):
            study.liquid_entropy(**ideal, counts=COUNTS)
        for rows in ([], opts["calorimetry"]*2, [dict(x_first=.8, excess_H_J_mol=[2, 1])]):
            with self.assertRaises(DomainError):
                surface_entropy(**dict(opts, calorimetry=rows))

    def test_group_entropy_against_temperature_derivative(self):
        z = [.3, .7]
        for counts, params in ((COUNTS, ORIGINAL), (dict(A=MIX["A"], B=MIX["B"]), DORTMUND)):
            at, _ = study._solute_models(["A", "B"], counts, params)

            def mixing(t, groups_at=at):
                ln = groups_at(t).log_gamma(z, t)
                return R*t*sum(v*(log(v)+l) for v, l in zip(z, ln, strict=True))

            entropy = (mixing(299.999)-mixing(300.001))/.002
            result = study.liquid_entropy(["A", "B"], 1e5, 300,
                                          [dict(x_first=z[0], excess_H_J_mol=[5000, 5500])],
                                          counts=counts, parameters=params)
            self.assertAlmostEqual(result["minimum_entropy_radius_J_mol_K"], 5000/300-entropy, delta=1e-7)

    def test_entropy_radius_against_independent_convex_hull(self):
        for vector in product((-1400., -500., 200.), repeat=4):
            points = [(0., 0., 0.), *[(i/5, h-20, h+20) for i, h in enumerate(vector, 1)], (1., 0., 0.)]
            result = _entropy_slack(points, 300.)
            e = result["minimum_entropy_radius_J_mol_K"]

            def possible(width, samples=points):
                return feasible({x: (a-300*width, b+300*width) if x not in (0, 1) else (0., 0.)
                                 for x, a, b in samples})

            self.assertTrue(possible(e+1e-7))
            self.assertEqual(result["witness"] is None, e == 0.)
            if e:
                self.assertFalse(possible(e-1e-7))
            else:
                self.assertTrue(possible(0.))


class Study(unittest.TestCase):
    def test_oxygen_assignment_is_geometric(self):
        atoms = [("H", (0., 0., 0.)), ("O", (0., 0., .96)), ("H", (2., 0., 0.))]
        self.assertEqual(sites(atoms, True), ["OH-H", "OH-O", "other"])
        for invalid in (atoms+[atoms[0]], atoms[1:], [("Cl", (0., 0., 0.))]):
            with self.assertRaises(DomainError):
                sites(invalid, True)

    def test_bohr_distance_area_interpolation_and_units(self):
        text = """COORDINATES OF ALL ATOMS ARE (ANGS)
ATOM
--
C 6 0 0 0

Dielectric Constant = INFTY
Total surface area of cavity (A**2) = 2
Total volume of cavity (A**3) = 18
NPS= 2
(a.u.) SIGMA(e/A**2)
1 1 0 0 0 .01 1 .01
2 1 1 0 0 -.01 1 -.01
GAMESS TERMINATED NORMALLY"""
        p = profile(text, False)
        self.assertEqual(p["volume_A3"], 18)
        self.assertAlmostEqual(sum(a for _, _, a in p["bins"]), 2)
        c = exp(-3.57*.529177210903**2/(1/pi+1.1**2))
        self.assertAlmostEqual(sum(a*abs(s) for _, s, a in p["bins"]), .02*(1-c)/(1+c), delta=1e-10)
        for wrong in (text.replace("(a.u.)", "(nm)"), text.replace(".01 1 .01", ".03 1 .01")):
            with self.assertRaises(DomainError):
                profile(wrong, False)

    def test_no_missing_forecast_can_win_and_ties_lose(self):
        obs = [(Decimal("300"), Decimal("2.0"))]*5
        arm = [dict(estimate=t) for t in (300, 298, 305, 295, 306)]
        control = [dict(estimate=310)]*5
        for surface, other, win in [(arm, control, True), (arm, arm, False),
                                    (arm[:4]+[dict(refusal="out")], control, False)]:
            out = study.compare(obs, dict(surface=surface, other=other), 5)
            self.assertEqual(out["passed"], win)
            self.assertEqual(out["models"]["surface"]["hits"], 4)
            self.assertEqual(out["models"]["surface"]["in_band"], 2)
        with self.assertRaises(ValueError):
            study.compare(obs, dict(surface=arm, other=control[:-1]), 5)


if __name__ == "__main__":
    unittest.main()

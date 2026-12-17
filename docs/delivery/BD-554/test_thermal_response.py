"""Independent liquid response identities and calorimeter checks without outcome files."""
from decimal import Decimal
from math import exp, log, pi
from pathlib import Path
from random import Random
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import solvent_capacity as study
from solvent_surfaces import profile, profiles
from test_thermal_activity import run_cli
from test_thermal_surface import A, B, C, PAIR
from thermal_entropy import capacity_shape
from thermal_estimates import DomainError, R
from thermal_response import surface_response
from thermal_surface import surface_equilibrium, surface_liquid

SPLIT = dict(PAIR, profiles=dict(A=dict(A, volume_A3=100), B=B), x_first=.4, T_K=298)
CP = "excess_Cp_J_mol_K"
WIDTH = "extra_half_width_J_mol_K"


class ThermalResponse(unittest.TestCase):
    def test_identical_profiles_cancel_even_with_bonding(self):
        out = surface_response(**dict(SPLIT, profiles=dict(A=C, B=C)))
        self.assertEqual(len(out["liquids"]), 1)
        self.assertAlmostEqual(out[CP], 0, delta=1e-9)
        self.assertEqual(out["relaxation_J_mol_K"], 0)
        self.assertAlmostEqual(out["homogeneous"]["d2G_dx2_J_mol"], R*298/.24)

    def test_closed_form_two_site_fluctuation(self):
        # Opposite charges are favored. Like contacts have probability p,
        # cost W, and Bernoulli variance W² p(1-p). Pure states have none.
        t, s = 310., .005
        profiles = {k: dict(volume_A3=50, bins=[["other", sigma, 84.]])
                    for k, sigma in (("A", s), ("B", -s))}
        w = 4184*.90878894303596*.3*(pi*1.1**2)**1.5*(2*s)**2/(2*2.395e-4)
        p = 1/(1+exp(w/(R*t)))
        n = 84/(pi*1.15666741903236**2)
        expected = n/2*w*w*p*(1-p)/(R*t*t)
        out = surface_response(**dict(PAIR, profiles=profiles, T_K=t, x_first=.5))
        self.assertAlmostEqual(out[CP], expected, delta=1e-9)
        terms = out["homogeneous"]["mixing_terms_J_mol"]
        self.assertAlmostEqual(terms["misfit"], -n*w*(1-p)/2)
        self.assertEqual(terms["hydrogen_bond"], 0)
        self.assertAlmostEqual(terms["contact_ordering"], n*R*t/2*(p*log(2*p)+(1-p)*log(2*(1-p))))

    def test_unequal_areas_activities_and_heat_slopes(self):
        x, t = .38, 315.
        bonded = dict(C, bins=[["OH-O", .010, 25.], ["OH-H", -.010, 25.]])
        opts = dict(PAIR, profiles=dict(A=A, B=bonded))
        out = surface_response(**opts, x_first=x, T_K=t)["homogeneous"]

        def state(z, temp):
            row = surface_liquid(dict(A=z, B=1-z), 100000, temp, opts["profiles"])
            mu = row["ln_gamma"]
            return R*temp*(log(z/(1-z))+mu["A"]-mu["B"]), row["excess_H_J_mol"], row["excess_G_J_mol"]

        plus, minus = state(x+.00001, t), state(x-.00001, t)
        for i, name in enumerate(("d2G_dx2_J_mol", "dH_dx_J_mol")):
            self.assertAlmostEqual(out[name], (plus[i]-minus[i])/.00002, delta=.0001)
        self.assertAlmostEqual(out[CP], (state(x, t+.005)[1]-state(x, t-.005)[1])/.01, delta=1e-6)
        terms = out["mixing_terms_J_mol"]
        self.assertGreater(terms["hydrogen_bond"], 0)
        self.assertAlmostEqual(sum(terms.values()), state(x, t)[2]+R*t*(x*log(x)+(1-x)*log(1-x)))

    def test_cli_moving_endpoints_and_weighted_enthalpy(self):
        out = run_cli(dict(operation="surface_response", inputs=SPLIT))
        self.assertEqual((out["colour"], out["admitted"], out["grants"]), ("Estimated", False, []))
        self.assertEqual(len(out["liquids"]), 2)
        self.assertGreater(out[CP], 0)
        self.assertLess(out["homogeneous"][CP], 0)
        self.assertGreater(out["relaxation_J_mol_K"], 0)
        self.assertLess(sum(out["split_minus_uniform_J_mol"].values()), 0)
        plus, minus = [surface_equilibrium(**dict(SPLIT, T_K=t)) for t in (298.005, 297.995)]
        self.assertAlmostEqual(out[CP], (plus["excess_H_J_mol"]-minus["excess_H_J_mol"])/.01, delta=1e-6)
        for row, p, m in zip(out["liquids"], plus["liquids"], minus["liquids"], strict=True):
            self.assertAlmostEqual(row["dx_first_dT_per_K"], (p["x_first"]-m["x_first"])/.01, delta=1e-9)

    def test_split_affinity_and_pair_reversal(self):
        low, mid, high = (surface_response(**dict(SPLIT, x_first=x)) for x in (.2, .4, .8))
        self.assertAlmostEqual(mid[CP], (2*low[CP]+high[CP])/3)
        reverse = surface_response(**dict(SPLIT, pair=["B", "A"], x_first=.6))
        self.assertAlmostEqual(mid[CP], reverse[CP])
        for k, value in mid["split_minus_uniform_J_mol"].items():
            self.assertAlmostEqual(value, reverse["split_minus_uniform_J_mol"][k])
        for a, b in zip(mid["liquids"], reversed(reverse["liquids"]), strict=True):
            self.assertAlmostEqual(a["dx_first_dT_per_K"], -b["dx_first_dT_per_K"])

    def test_phase_boundary_and_invalid_baths_refuse(self):
        # In this highly segregated system the hull reaches a pure edge.
        # Do not silently substitute a uniform liquid or a pure endpoint.
        with self.assertRaisesRegex(DomainError, "unresolved liquid surface contacts"):
            surface_response(**dict(SPLIT, profiles=dict(A=A, B=C), x_first=.38, T_K=315.))
        for liquid in surface_equilibrium(**SPLIT)["liquids"]:
            with self.assertRaises(DomainError):
                surface_response(**dict(SPLIT, x_first=liquid["x_first"]))
        for change in (dict(T_K=150), dict(T_K=600), dict(T_K=True), dict(x_first=0),
                       dict(pair=["B", "B"]), dict(pressure_Pa=-1), dict(profiles={"A": A})):
            with self.assertRaises(DomainError):
                surface_response(**(SPLIT | change))


def reading(x, cp, excess=0, width=0):
    return dict(x_first=x, Cp_J_mol_K=[cp-width, cp+width], excess_Cp_J_mol_K=excess)


BATH = dict(pair=["A", "B"], pressure_Pa=100000, T_K=300, pure_Cp_J_mol_K=dict(A=[120, 120], B=[80, 80]))


class CapacityShape(unittest.TestCase):
    def test_absolute_values_and_excess_have_different_chords(self):
        data = [reading(.25, 90), reading(.5, 106, 6), reading(.75, 110)]
        args = dict(BATH, calorimetry=data, tie_x_first=[.1, .9])
        out = run_cli(dict(operation="capacity_shape", inputs=args))
        self.assertEqual((out["colour"], out["admitted"], out["grants"]), ("Estimated", False, []))
        self.assertEqual(out["shared_references"][WIDTH], 0)
        self.assertEqual(out["tie"][WIDTH], 3)
        self.assertEqual(out["tie"]["conflict_x_first"], [.25, .5, .75])
        self.assertEqual(out["tie"]["included_indices"], [0, 1, 2])
        edge = capacity_shape(**dict(args, tie_x_first=[.25, .75]))["tie"]
        self.assertEqual(edge["included_indices"], [1])
        self.assertEqual(edge["status"], "insufficient")

    def test_one_shared_reference_pair_even_when_each_reading_alone_fits(self):
        bath = dict(BATH, pure_Cp_J_mol_K=dict(A=[90, 110], B=[90, 110]))
        rows = [reading(.25, 90), reading(.75, 110)]
        for row in rows:
            out = capacity_shape(**bath, calorimetry=[row])
            self.assertEqual(out["shared_references"][WIDTH], 0)
        together = capacity_shape(**bath, calorimetry=rows)
        self.assertEqual(together["unrestricted_references"][WIDTH], 0)
        self.assertAlmostEqual(together["shared_references"][WIDTH], 10/3)

    def test_replicates_and_decimal_boundary(self):
        rows = [reading(.5, 99.7, -.3), reading(.5, 100.1, .1)]
        self.assertEqual(capacity_shape(**BATH, calorimetry=rows)["shared_references"][WIDTH], 0)
        rows.append(reading(.5, 104, 0, 1))
        same = capacity_shape(**BATH, calorimetry=rows)["unrestricted_references"]
        self.assertEqual(same["conflict_x_first"], [.5])
        self.assertEqual(same[WIDTH], 1.5)

    def test_width_and_witness_vs_independent_linear_program(self):
        from scipy.optimize import linprog

        def oracle(rows):
            matrix, limits = [], []
            for x, lo, hi in rows:
                matrix.extend([[x, 1-x, -1], [-x, x-1, -1]])
                limits.extend([hi, -lo])
            fit = linprog([0, 0, 1], A_ub=matrix, b_ub=limits, bounds=[(None, None)]*2+[(0, None)])
            self.assertTrue(fit.success)
            return fit.fun

        rng = Random(81012)
        for _ in range(32):
            data = [reading(rng.randint(1, 9)/10, rng.randint(80, 120), rng.randint(-5, 5), rng.randint(1, 8))
                    for _ in range(7)]
            out = capacity_shape(**BATH, calorimetry=data)
            rows = [(r["x_first"], *(y-r[CP] for y in r["Cp_J_mol_K"])) for r in data]
            for name in ("unrestricted_references", "shared_references"):
                if name == "shared_references":
                    rows.extend([(0, 80, 80), (1, 120, 120)])
                radius = out[name][WIDTH]
                self.assertAlmostEqual(radius, oracle(rows))
                if radius:
                    xs = out[name]["conflict_x_first"]
                    self.assertAlmostEqual(radius, oracle([row for row in rows if row[0] in xs]))

    def test_reject_ambiguous_units_and_identities(self):
        opts = dict(BATH, calorimetry=[reading(.4, 100)])
        for change in (dict(tie_x_first=[.8, .3]), dict(pure_Cp_J_mol_K={"A": [100, 120]}),
                       dict(calorimetry=[]), dict(calorimetry=[reading(True, 100)]),
                       dict(calorimetry=[reading(.4, 100, width=-5)]),
                       dict(calorimetry=[dict(reading(.4, 100), excess_H_J_mol=4)])):
            with self.assertRaises(DomainError):
                capacity_shape(**(opts | change))


class CapacityStudy(unittest.TestCase):
    def test_invalid_grid_and_unbound_chemical_refuse_before_reading_archive(self):
        for spacing in (0, True, float("inf"), .000000001, -.001):
            with self.assertRaises(DomainError):
                profile("", False, spacing)
        with self.assertRaises(DomainError):
            profiles(names=["2-hexene"])

    def test_all_three_score_requirements_and_strict_baseline(self):
        target = dict(returned=26, hits=21, mae=2, equal_pair_mae=3)
        control = dict(returned=26, mae=4, equal_pair_mae=5)
        self.assertTrue(study.passes(dict(equilibrium=target, zero=control)))
        for change in (dict(returned=25), dict(hits=20), dict(mae=4), dict(equal_pair_mae=5)):
            self.assertFalse(study.passes(dict(equilibrium=target | change, zero=control)))

    def test_pure_orientation_and_conservative_half_width(self):
        def row(value, width):
            interval = dict(nCombUncertAssessNum=1, nCombExpandUncertValue=width)
            return dict(PropertyValue=[dict(nPropNumber=1, nPropValue=value, CombinedUncertainty=interval)])

        rows = {1: row(120, 5), Decimal(".25"): row(92, 1), 0: row(80, 1)}
        prop = dict(CombinedUncertainty=dict(nCombUncertAssessNum=1, nCombUncertLevOfConfid=95))
        pred = dict(x=.25, equilibrium=5, homogeneous=-2)
        (residuals, width), = study.errors(rows, prop, [pred])
        self.assertEqual(residuals, dict(zero=-2, equilibrium=3, homogeneous=-4))
        self.assertEqual(width, 3)
        with self.assertRaises(DomainError):
            study.errors(rows, prop, [dict(pred, x=.75)])

    def test_exact_tolerance_unequal_panel_sizes_and_refusals(self):
        first = (dict(equilibrium=Decimal("3"), zero=Decimal("1")), 2)
        second = (dict(equilibrium=Decimal("-6"), zero=Decimal("-9")), 8)
        out = study.summarize({"a": [first]*2, "b": [second, (dict(zero=Decimal(1)), 2)]})
        self.assertEqual(out["equilibrium"], dict(returned=3, hits=2, in_band=1, mae=4, bias=0, equal_pair_mae=4.5))
        self.assertEqual(out["zero"]["returned"], 4)
        self.assertIsNone(out["homogeneous"]["mae"])


if __name__ == "__main__":
    unittest.main()

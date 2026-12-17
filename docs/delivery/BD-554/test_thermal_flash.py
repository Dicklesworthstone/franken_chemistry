"""Liquid coexistence, independent energy and material checks, and masked scoring."""
from decimal import Decimal
from math import fsum, log
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import solvent_ties as study
import thermal_activity as activity
from thermal_crystal import _ternary_curvature_floor, check_group_curvature
from thermal_estimates import DomainError, R
from thermal_flash import _amount_hessian, excludes_equilibrium, liquid_flash, potential_bands
from test_solvent_bath import solve
from test_solvent_blend import COUNTS, DORTMUND, MIX, ORIGINAL, THREE, VAPOR, blend
from test_thermal_activity import run_cli

SYMMETRIC = dict(A=THREE["C"], B=THREE["A"], C=THREE["B"])
OPTIONS = dict(pressure_Pa=101325, T_K=300, counts=SYMMETRIC, parameters=ORIGINAL)
FEED = dict(A=.02, B=.3, C=.68)


class Flash(unittest.TestCase):
    def test_asymmetric_flash_recovers_saturated_layers_and_solution_shares(self):
        # Solve the three-phase problem first. Withhold crystal properties
        # and solvent ratio from the flash and use only its total liquid feed.
        counts = dict(SYMMETRIC, A={"CH2": 2, "OH": 1})
        sat = solve(tm_K=360, fusion_J_mol=58500, counts=counts, parameters=ORIGINAL,
                    cosolvent=blend(.3), allow_liquid_split=True)
        feed = sat["liquid_mole_fractions"]
        out = run_cli(dict(operation="liquid_flash", inputs=dict(OPTIONS, counts=counts, mole_fractions=feed)))
        self.assertEqual((out["colour"], out["admitted"], out["grants"]), ("Estimated", False, []))
        self.assertEqual(len(out["liquids"]), 2)
        for panel in (out, sat):
            panel["liquids"].sort(key=lambda p: p["mole_fractions"]["B"])
        for p, q in zip(out["liquids"], sat["liquids"], strict=True):
            self.assertAlmostEqual(p["mole_share"], q["mole_share"], delta=1e-9)
            for k in feed:
                self.assertAlmostEqual(p["mole_fractions"][k], q["mole_fractions"][k], delta=1e-9)

    def test_off_ray_split_has_support_energy_gain_and_material_balance(self):
        groups, surface = activity.group_models(list(SYMMETRIC), SYMMETRIC, ORIGINAL)
        profile = surface.at(300)
        feed = dict(A=.03, B=.97*.8, C=.97*.2)
        check_group_curvature(list(feed.values()), groups, 300)
        state = liquid_flash(feed, **OPTIONS)
        phases = state["liquids"]
        self.assertEqual(len(phases), 2)
        self.assertAlmostEqual(sum(p["mole_share"] for p in phases), 1.)
        for k, z in feed.items():
            self.assertAlmostEqual(sum(p["mole_share"]*p["mole_fractions"][k] for p in phases), z, delta=1e-12)

        def mixing(x):
            return profile(x)[0]+R*300*fsum(z*log(z) for z in x if z)

        mu, total = [], 0.
        for p in phases:
            x = [p["mole_fractions"][k] for k in feed]
            self.assertAlmostEqual(sum(x), 1.)
            total += p["mole_share"]*mixing(x)
            mu.append([R*300*(log(z)+g) for z, g in zip(x, groups.log_gamma(x, 300), strict=True)])
        for a, b in zip(*mu, strict=True):
            self.assertAlmostEqual(a, b, delta=1e-7)
        self.assertGreater(state["mixing_G_drop_J_mol"], 0.)
        self.assertAlmostEqual(mixing(list(feed.values()))-total, state["mixing_G_drop_J_mol"], delta=1e-8)
        for i in range(21):
            for j in range(21-i):
                x = [i/20, j/20, (20-i-j)/20]
                self.assertGreaterEqual(mixing(x)-fsum(z*m for z, m in zip(x, mu[0], strict=True)), -1e-8)

    def test_extensive_curvature_matches_differentiated_potentials_and_radial_nullspace(self):
        x, share = [.23, .47, .30], .37
        for counts, params in ((MIX, DORTMUND), (SYMMETRIC, ORIGINAL)):
            at, _ = activity._solute_models(list(counts), counts, params)
            groups = at(300)
            hessian = _amount_hessian(x, share, groups, 300)
            for j in range(3):
                def mu(d, j=j, groups=groups):
                    y = [(z*share+(d if i == j else 0))/(share+d) for i, z in enumerate(x)]
                    return [log(z)+g for z, g in zip(y, groups.log_gamma(y, 300), strict=True)]
                h = 1e-6
                for i, (a, b) in enumerate(zip(mu(h), mu(-h), strict=True)):
                    self.assertAlmostEqual(hessian[i][j], (a-b)/(2*h), delta=1e-7)
                self.assertAlmostEqual(sum(x[i]*hessian[i][j] for i in range(3)), 0., delta=1e-12)

    def test_small_triangle_resolves_positive_curvature_and_bounds_interior(self):
        groups, bulk = activity.group_models(list(SYMMETRIC), SYMMETRIC, ORIGINAL)
        corners = [[.17, .332, .498], [.18, .322, .498], [.17, .342, .488]]
        floor = _ternary_curvature_floor(groups, 300)(corners)
        self.assertGreater(floor, 0.)
        profile = bulk.at(300)
        for x in [*corners, [.175, .332, .493]]:
            for i, j in ((1, 0), (0, 1), (1, -1), (1, 1)):
                def mixing(h, x=x, i=i, j=j):
                    y = [x[0]+i*h, x[1]+j*h, x[2]-(i+j)*h]
                    return profile(y)[0]/(R*300)+fsum(z*log(z) for z in y)
                h = 1e-4
                actual = (mixing(h)+mixing(-h)-2*mixing(0))/(h*h*(i*i+j*j))
                self.assertLessEqual(floor, actual+1e-6)

    def test_activity_bands_include_both_ends_and_interior_for_each_formulation(self):
        for counts, params in ((MIX, DORTMUND), (SYMMETRIC, ORIGINAL)):
            at, _ = activity._solute_models(list(counts), counts, params)
            groups = at(300)
            bounds = potential_bands(groups, 300)
            for lo, hi, fixed in ((0., .2, .7), (.45, .48, .06), (.34, .34, .32)):
                intervals = bounds(lo, hi, fixed)
                if lo == 0:
                    self.assertEqual(intervals[0][0], float("-inf"))
                for j in range(21):
                    z = lo+(hi-lo)*j/20
                    x = [z, fixed, 1-z-fixed]
                    for v, g, (a, b) in zip(x, groups.log_gamma(x, 300), intervals, strict=True):
                        mu = log(v)+g if v else float("-inf")
                        self.assertLessEqual(a-1e-12, mu)
                        self.assertLessEqual(mu, b+1e-12)
            with self.assertRaises(DomainError):
                bounds(.01, .55, .5)

    def test_joint_check_keeps_known_contacts_and_excludes_incompatible_pair(self):
        groups, _ = activity.group_models(list(SYMMETRIC), SYMMETRIC, ORIGINAL)
        bounds = potential_bands(groups, 300)
        p, q = sorted((p["mole_fractions"]["B"] for p in liquid_flash(FEED, **OPTIONS)["liquids"]))
        self.assertFalse(excludes_equilibrium(bounds, (.019, .022, p), (.018, .021, q)))
        self.assertTrue(excludes_equilibrium(bounds, (.019, .022, p), (.018, .021, .70)))
        # The first potential can match by continuity. Overlapping
        # marginal ranges still need a simultaneous test on smaller boxes.
        def first(z, fixed):
            return log(z)+groups.log_gamma([z, fixed, 1-z-fixed], 300)[0]
        self.assertLess(first(.01, .80), first(.01, p))
        self.assertLess(first(.01, p), first(.03, .80))
        self.assertTrue(excludes_equilibrium(bounds, (.01, .03, p), (.01, .03, .80)))

    def test_both_fixed_branches_recover_flash_under_permutation(self):
        phases = sorted(liquid_flash(FEED, **OPTIONS)["liquids"], key=lambda p: p["mole_fractions"]["C"])
        for branch, phase in zip(("lower", "upper"), phases, strict=True):
            z = phase["mole_fractions"]["C"]
            req = dict(OPTIONS, components=["C", "B", "A"], fixed_species="C", mole_fraction=z, branch=branch)
            out = run_cli(dict(operation="liquid_tie_line", inputs=req))
            self.assertEqual((out["colour"], out["admitted"], out["grants"]), ("Estimated", False, []))
            self.assertEqual(out[branch]["C"], z)
            self.assertLess(out["lower"]["C"], out["upper"]["C"])
            for name, expected in zip(("lower", "upper"), phases, strict=True):
                for k in FEED:
                    self.assertAlmostEqual(out[name][k], expected["mole_fractions"][k], delta=1e-9)
            self.assertEqual(activity.liquid_tie_line(**dict(req, components=list("ABC"))), out)

    def test_equal_fraction_never_defines_a_lower_branch(self):
        with self.assertRaisesRegex(DomainError, "no supported tie line"):
            activity.liquid_tie_line(list("ABC"), fixed_species="A", mole_fraction=.02, branch="lower", **OPTIONS)

    def test_ideal_and_supported_single_phase_and_binary_vapor_consistency(self):
        feed = dict(A=.5, B=.2, C=.3)
        for state in (liquid_flash(FEED, 101325, 300), liquid_flash(feed, **OPTIONS),
                      liquid_flash(feed, 101325, 300, counts=MIX, parameters=DORTMUND)):
            self.assertEqual(state["liquids"], [dict(mole_fractions=state["mole_fractions"], mole_share=1.)])
            self.assertEqual(state["mixing_G_drop_J_mol"], 0.)
        opts = dict(counts=COUNTS, parameters=ORIGINAL)
        phases = activity.binary_vapor(**VAPOR, **opts)["liquids"]
        out = liquid_flash({"B": .75, "A": .25}, 101325, 300, **opts)
        self.assertEqual(len(out["liquids"]), 2)
        for p, q in zip(phases, out["liquids"], strict=True):
            self.assertAlmostEqual(p["x_first"], q["mole_fractions"]["A"])
            self.assertAlmostEqual(p["mole_share"], q["mole_share"])

    def test_invalid_trace_feed_bath_group_and_branch_are_refused(self):
        for change in (dict(pressure_Pa=False), dict(T_K=0), dict(counts=COUNTS), dict(parameters=None),
                       *(dict(mole_fractions=m) for m in ([], {"": .2, "B": .8}, {"A": 1.},
                         dict(A=1e-10, B=.3, C=.7-1e-10), dict(FEED, C=.7), dict(FEED, A=float("nan"))))):
            with self.subTest(change=change), self.assertRaises(DomainError):
                liquid_flash(**(dict(OPTIONS, mole_fractions=FEED) | change))
        request = dict(OPTIONS, components=list("ABC"), mole_fraction=.2, branch="lower", fixed_species="C")
        for change in (dict(components=list("ABB")), dict(branch="light"), dict(fixed_species="D"),
                       dict(mole_fraction=True), dict(mole_fraction=0.), dict(counts=None)):
            with self.assertRaises(DomainError):
                activity.liquid_tie_line(**(request | change))


class Masked(unittest.TestCase):
    def test_phase_table_cannot_borrow_original_methanol_group(self):
        for contrast in (True, False):
            self.assertEqual(study.counts("lle", contrast=contrast)["methanol"], {"CH3": 1, "OH": 1})
            self.assertEqual(study.counts("original", contrast=contrast)["methanol"], {"CH3OH": 1})
        self.assertEqual(study.counts("dortmund", contrast=True)["cyclohexane"], {"CY-CH2": 6})
        with self.assertRaisesRegex(DomainError, "methanol"):
            study.challenge.panel({}, "ethanol", "lle", True, 1.)

    def test_property_identity_and_missing_uncertainty(self):
        a = dict(nPropNumber=1, nPropValue=".12")
        b = dict(nPropNumber=2, nPropValue=".60", CombinedUncertainty=dict(
            nCombUncertAssessNum=1, nCombExpandUncertValue=".02"))
        values, widths = study.reading(dict(PropertyValue=[b, a]), 2)
        self.assertEqual(values, [Decimal(".12"), Decimal(".60")])
        self.assertEqual(widths, [None, Decimal(".02")])
        for items in ([a], [a, a], [a, dict(b, nPropValue="1.1")],
                      [a, dict(b, CombinedUncertainty=dict(b["CombinedUncertainty"], nCombExpandUncertValue="0"))]):
            with self.assertRaises(DomainError):
                study.reading(dict(PropertyValue=items), 2)

    def test_all_three_at_closed_boundary_with_refusal_and_no_common_rows(self):
        values = list(map(Decimal, (".12", ".23", ".60")))
        row = (Decimal(".2"), values, [Decimal(".05"), Decimal(".04"), None])
        exact = dict(x=[.17, .18, .55])
        miss = dict(x=[.12, .23, .6500000001])
        refusal = dict(refusal="no supporting plane")
        out = study.metrics([(row, p) for p in (exact, miss, refusal)])
        self.assertEqual((out["n"], out["covered"], out["refused"], out["all_three_within_0_05"]), (3, 2, 1, 1))
        self.assertEqual((out["reported_bands"], out["covered_bands"], out["in_band"]), (6, 4, 3))
        preds = {m: [dict(T_K=300, ties=[refusal if m == "original" else exact]*7)] for m in study.ARMS}
        result = study.summarize({1: (300, 7)}, {1: [row]*7}, preds)["lle"]
        self.assertIsNone(result["shared"]["covered_mae"])
        self.assertFalse(result["passed"])

    def test_aromatic_bracket_varies_one_layer_only_and_handles_zero_limit(self):
        # Artificial equal molecular sizes and zero interactions give
        # mu/RT = log(x). No actual phase split follows from this equality.
        sizes = {k: ["1", .125, .125] for k in ("C", "CH", "CH2", "CH3")}
        sizes.update({"OH": ["5", .875, .875], "ACH": ["3", 1/6, 1/6], "ACCH3": ["4", 1/6, 1/6]})
        params = dict(subgroups=sizes, interaction_K={i: {j: 0 for j in "1345" if j != i} for i in "1345"})
        values = list(map(Decimal, (".10", ".12", ".65")))
        row = (Decimal(".15"), values, [Decimal(".10"), Decimal(".001"), None])
        out = study.partition([row], 300, "lle", params)
        self.assertAlmostEqual(out["mean_abs_gap_J_mol"]["o-xylene"], R*300*log(1.2))
        self.assertEqual(out["aromatic_equality_bracketed_vary_lower"], 1)
        self.assertEqual(out["aromatic_equality_bracketed_vary_upper"], 0)
        with self.assertRaisesRegex(DomainError, "concentration band"):
            study.partition([(*row[:2], [None]*3)], 300, "lle", params)

    def test_synthetic_midpoint_feed_keeps_both_layers_and_binary_limit(self):
        row = (Decimal(".10"), list(map(Decimal, (".22", ".14", ".70"))), [])
        self.assertEqual(study.midpoint_feed(row, "ABC"), dict(A=.18, B=.4, C=.42))
        binary = (row[0], [Decimal(0), Decimal(0), row[1][-1]], [])
        self.assertEqual(study.midpoint_feed(binary, "ABC"), dict(B=.4, C=.6))


if __name__ == "__main__":
    unittest.main()

"""Binary vapor and ternary saturation. All examples here are synthetic."""
from decimal import Decimal
from fractions import Fraction
from math import exp, fsum, log
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import solvent_blend as study
import solvent_challenge as challenge
import thermal_activity as activity
from thermal_crystal import _ternary_curvature_floor, check_group_curvature
from thermal_estimates import R, DomainError
from test_solvent_bath import CARD, COUNTS, ORIGINAL, solve
from test_thermal_activity import run_cli

VAPOR = dict(pair=["A", "B"], T_K=300, x_first=.25, pure_pressure_Pa={"B": 1000, "A": 2000})
THREE = dict(COUNTS, C={"CH2": 1, "OH": 1})
DORTMUND = dict(model="dortmund", subgroups={"CH2": ["1", .9, .75], "OH (P)": ["5", 1.3, 1.2]},
                interaction_K={"1": {"5": [87, -.12, .00011]}, "5": {"1": [-19, .15, .00007]}})
MIX = {"A": {"CH2": 5}, "B": {"OH (P)": 1, "CH2": 2}, "C": {"CH2": 3}}


def blend(x=.3, name="C"):
    return dict(solvent=name, x_in_solvents=x)


class Vapor(unittest.TestCase):
    def test_cli_partial_pressures_are_keyed_by_identity_and_exclude_carrier_gas(self):
        out = run_cli(dict(operation="binary_vapor", inputs=VAPOR))
        self.assertEqual((out["colour"], out["admitted"], out["grants"]), ("Estimated", False, []))
        self.assertAlmostEqual(out["condensable_pressure_Pa"], 1250)
        self.assertAlmostEqual(out["partial_pressure_Pa"]["A"], 500)
        self.assertAlmostEqual(out["y_first"], .4)
        self.assertEqual(out["liquids"], [dict(x_first=.25, mole_share=1.)])

    def test_tie_line_has_constant_chemical_potentials_and_conserves_both_components(self):
        groups, bulk = activity.group_models(["A", "B"], COUNTS, ORIGINAL)
        profile = bulk.at(300)
        # .137 is inside the true tie line but outside the sampled chord.
        for z in (.137, .33, .5, .69, .863):
            out = activity.binary_vapor(**dict(VAPOR, x_first=z), counts=COUNTS, parameters=ORIGINAL)
            phases = out["liquids"]
            self.assertEqual(len(phases), 2)
            self.assertAlmostEqual(sum(p["mole_share"] for p in phases), 1)
            self.assertAlmostEqual(sum(p["mole_share"]*p["x_first"] for p in phases), z)
            self.assertAlmostEqual(sum(p["x_first"] for p in phases), 1)
            self.assertAlmostEqual(out["y_first"], 2/3)
            mu = [log(p/VAPOR["pure_pressure_Pa"][k]) for k, p in out["partial_pressure_Pa"].items()]
            for phase in phases:
                x = [phase["x_first"], 1-phase["x_first"]]
                for v, g, m in zip(x, groups.log_gamma(x, 300), mu, strict=True):
                    self.assertAlmostEqual(log(v)+g, m, delta=1e-11)
            for j in range(1, 100):
                x = [j/100, 1-j/100]
                self.assertGreaterEqual(profile(x)[0]/(R*300)+sum(v*(log(v)-m)
                                        for v, m in zip(x, mu, strict=True)), -1e-10)

    def test_dortmund_vapor_matches_one_liquid_and_permuting_species(self):
        counts = {k: MIX[k] for k in "AB"}
        opts = dict(counts=counts, parameters=DORTMUND)
        result = activity.binary_vapor(**VAPOR, **opts)
        known = activity.liquid_properties(["A", "B"], 101325, .25, 300, **opts)
        reverse = activity.binary_vapor(**dict(VAPOR, pair=["B", "A"], x_first=.75), **opts)
        self.assertEqual(len(result["liquids"]), 1)
        self.assertAlmostEqual(result["y_first"]+reverse["y_first"], 1)
        for k, mu in zip("AB", known["ln_activity"], strict=True):
            p = VAPOR["pure_pressure_Pa"][k]*exp(mu)
            self.assertAlmostEqual(result["partial_pressure_Pa"][k], p)
            self.assertAlmostEqual(reverse["partial_pressure_Pa"][k], p)

    def test_asymmetric_tie_line_refinement_can_cross_the_feed_before_converging(self):
        # The Newton iterates are not equilibrium compositions. Imposing
        # the lever rule on them can reject a valid almost-single phase.
        params = dict(ORIGINAL, interaction_K={"1": {"5": 178}, "5": {"1": 200}})
        opts = dict(VAPOR, counts=COUNTS, parameters=params)
        middle = activity.binary_vapor(**dict(opts, x_first=.5))
        lo, hi = (p["x_first"] for p in middle["liquids"])
        self.assertLess(lo, .5)
        self.assertGreater(hi, .5)
        for endpoint, sign in ((lo, 1), (hi, -1)):
            contact = activity.binary_vapor(**dict(opts, x_first=endpoint))
            self.assertEqual(contact["liquids"], [dict(x_first=endpoint, mole_share=1.)])
            self.assertAlmostEqual(contact["y_first"], middle["y_first"])
            inside = activity.binary_vapor(**dict(opts, x_first=endpoint+sign*1e-5))
            self.assertEqual(len(inside["liquids"]), 2)
            self.assertAlmostEqual(inside["y_first"], middle["y_first"])
            outside = activity.binary_vapor(**dict(opts, x_first=endpoint-sign*1e-5))
            self.assertEqual(len(outside["liquids"]), 1)

    def test_bad_pressure_cards_and_mixed_identity_fail_closed(self):
        for changes in (dict(counts=COUNTS), dict(parameters=ORIGINAL), dict(T_K=True), dict(x_first=1),
                        dict(pair=["A", "A"]), dict(pure_pressure_Pa={"A": 1, "C": 3}),
                        dict(pure_pressure_Pa={"A": 1, "B": False}), dict(pure_pressure_Pa={"A": 1, "B": 0})):
            with self.subTest(changes=changes), self.assertRaises(DomainError):
                activity.binary_vapor(**(VAPOR | changes))


class Blends(unittest.TestCase):
    def test_two_liquids_balance_all_components_and_match_the_crystal(self):
        # Asymmetric distribution of A distinguishes solvent and solution lever rules.
        counts = dict(A={"CH2": 2, "OH": 1}, B=THREE["A"], C=THREE["B"])
        opts = dict(tm_K=360, fusion_J_mol=58500, counts=counts, parameters=ORIGINAL)
        with self.assertRaisesRegex(DomainError, "no supported solubility"):
            solve(**opts, cosolvent=blend(.3))
        groups, _ = activity.group_models(list(counts), counts, ORIGINAL)
        for u in (.3, .7):
            request = dict(pair=["A", "B"], pressure_Pa=101325, T_K=300,
                           **opts, cosolvent=blend(u), allow_liquid_split=True)
            out = run_cli(dict(operation="solute_solubility", inputs=request))
            self.assertIsNone(out["activity_log_slope"])
            self.assertFalse(out["admitted"])
            phases = out["liquids"]
            self.assertEqual(len(phases), 2)
            self.assertTrue(all(0 < p["mole_share"] < 1 for p in phases))
            self.assertAlmostEqual(sum(p["mole_share"] for p in phases), 1)
            target = -58500/R*(1/300-1/360)
            potentials = []
            for p in phases:
                x = [p["mole_fractions"][k] for k in "ABC"]
                self.assertAlmostEqual(sum(x), 1)
                potentials.append([log(z)+g for z, g in zip(x, groups.log_gamma(x, 300), strict=True)])
                self.assertAlmostEqual(potentials[-1][0], target, delta=1e-10)
            for a, b in zip(*potentials, strict=True):
                self.assertAlmostEqual(a, b, delta=1e-10)
            self.assertGreater(phases[0]["mole_fractions"]["B"]-phases[1]["mole_fractions"]["B"], .5)
            z = out["x_first"]
            for k, value in zip("ABC", (z, (1-u)*(1-z), u*(1-z)), strict=True):
                self.assertAlmostEqual(out["liquid_mole_fractions"][k], value, delta=1e-10)
                self.assertAlmostEqual(sum(p["mole_share"]*p["mole_fractions"][k] for p in phases),
                                       value, delta=1e-10)
            reverse = solve(**opts, pair=["A", "C"], cosolvent=blend(1-u, "B"), allow_liquid_split=True)
            self.assertAlmostEqual(z, reverse["x_first"], delta=1e-10)

    def test_split_is_opt_in_and_cannot_invent_phases_for_an_ideal_liquid(self):
        for kwargs in (dict(allow_liquid_split=True), dict(cosolvent=blend(), allow_liquid_split=1)):
            with self.assertRaises(DomainError):
                solve(**CARD, **kwargs)
        self.assertNotIn("liquids", solve(**CARD, cosolvent=blend(), allow_liquid_split=True))

    def test_split_cannot_bypass_trace_limit_or_invent_inventory_at_a_contact(self):
        opts = dict(tm_K=360, counts=dict(A=THREE["C"], B=THREE["A"], C=THREE["B"]),
                    parameters=ORIGINAL, allow_liquid_split=True)
        with self.assertRaises(DomainError):
            solve(**opts, fusion_J_mol=300000, cosolvent=blend(.5))
        state = solve(**opts, fusion_J_mol=58500, cosolvent=blend(.5))
        for phase in state["liquids"]:
            x = phase["mole_fractions"]
            u = x["C"]/(x["B"]+x["C"])
            boundary = solve(**opts, fusion_J_mol=58500, cosolvent=blend(u))
            self.assertAlmostEqual(boundary["x_first"], x["A"])
            self.assertEqual(len(boundary["liquids"]), 1)
            self.assertEqual(boundary["liquids"][0]["mole_share"], 1)
            self.assertIsNone(boundary["activity_log_slope"])

    def test_a_buried_carbon_can_have_zero_area_but_the_molecule_cannot(self):
        params = dict(ORIGINAL, subgroups=dict(ORIGINAL["subgroups"], C=["1", .2, 0]))
        counts = dict(A={"CH2": 1, "C": 1}, B=COUNTS["B"])
        groups, _ = activity.group_models(list(counts), counts, params)
        self.assertEqual(groups.q[0], 1)
        with self.assertRaisesRegex(DomainError, "missing molecular surface"):
            activity.group_models(list(counts), dict(counts, A={"C": 1}), params)
        # A nonzero total cannot excuse a zero surface on a named CH2.
        bad = dict(params, subgroups=dict(params["subgroups"], CH2=["1", 1, 0]))
        with self.assertRaisesRegex(DomainError, "mismatched subgroup"):
            activity.group_models(list(counts), dict(counts, A=THREE["C"]), bad)

    def test_ideal_blend_and_reference_use_solute_free_ratio_through_cli(self):
        for name in ("B", "C", "D"):
            req = dict(pair=["A", "B"], T_K=300, pressure_Pa=101325, cosolvent=blend(),
                       reference=dict(solvent=name, x_first=.2))
            out = run_cli(dict(operation="solute_solubility", inputs=req))
            self.assertFalse(out["admitted"])
            for k, v in {"A": .2, "B": .56, "C": .24}.items():
                self.assertAlmostEqual(out["liquid_mole_fractions"][k], v)
        self.assertAlmostEqual(solve(**CARD, cosolvent=blend())["x_first"], solve(**CARD)["x_first"])

    def test_dortmund_blend_has_correct_bulk_derivative_slope_and_endpoints(self):
        options = dict(**CARD, counts=MIX, parameters=DORTMUND)
        out = solve(cosolvent=blend(), **options)
        other = solve(pair=["A", "C"], cosolvent=blend(.7, "B"), **options)
        self.assertAlmostEqual(out["x_first"], other["x_first"], places=11)
        self.assertAlmostEqual(out["activity_log_slope"], other["activity_log_slope"], places=10)
        bulk = activity.Mixture(counts=list(MIX.values()), **DORTMUND).at(300)

        def gibbs(z):
            x = [z, .7*(1-z), .3*(1-z)]
            return bulk(x)[0]/(R*300)+fsum(y*log(y) for y in x)

        h, z = .0001, out["x_first"]
        mu = gibbs(z)+(1-z)*(gibbs(z+h)-gibbs(z-h))/(2*h)
        slope = z*(1-z)*(gibbs(z+h)+gibbs(z-h)-2*gibbs(z))/h**2
        self.assertAlmostEqual(mu, out["ln_saturation_activity"], delta=2e-7)
        self.assertAlmostEqual(slope, out["activity_log_slope"], delta=2e-6)
        for u, solvent in ((1e-8, "B"), (1-1e-8, "C")):
            pure = solve(pair=["A", solvent], parameters=DORTMUND, counts={k: MIX[k] for k in ("A", solvent)}, **CARD)
            self.assertAlmostEqual(solve(cosolvent=blend(u), **options)["x_first"], pure["x_first"], delta=1e-7)

    def test_reject_off_ray_split_despite_local_stability_and_positive_slope(self):
        counts = dict(A=THREE["C"], B=THREE["A"], C=THREE["B"])
        groups, bulk = activity.group_models(list(counts), counts, ORIGINAL)
        x = [.03, .97*.8, .97*.2]
        check_group_curvature(x, groups, 300)
        self.assertGreater(activity._activity_slope(x, groups, 300), .9)
        mu = [log(z)+g for z, g in zip(x, groups.log_gamma(x, 300), strict=True)]
        y = [.03, .97*.2, .97*.8]
        self.assertLess(bulk.at(300)(y)[0]/(R*300)+sum(z*(log(z)-m) for z, m in zip(y, mu, strict=True)), 0)
        tm = 1/(1/300+R*mu[0]/24000)
        with self.assertRaisesRegex(DomainError, "no supported solubility"):
            solve(tm_K=tm, fusion_J_mol=24000, counts=counts, parameters=ORIGINAL, cosolvent=blend(.2))

    def test_ternary_floor_bounds_independent_directional_second_differences(self):
        for counts, params in ((MIX, DORTMUND), (THREE, ORIGINAL)):
            at, bulk = activity._solute_models(list(counts), counts, params)
            lower = _ternary_curvature_floor(at(300), 300)
            profile = bulk.at(300)
            for x in ([.6, .25, .15], [.08, .6, .32], [.34, .33, .33]):
                for i, j in ((1, 0), (0, 1), (1, 1), (1, -1)):
                    def g(h, i=i, j=j, x=x, profile=profile):
                        y = [x[0]+h*i, x[1]+h*j, x[2]-h*(i+j)]
                        return profile(y)[0]/(R*300)+fsum(z*log(z) for z in y)
                    h = .0001
                    actual = (g(h)+g(-h)-2*g(0))/(h*h*(i*i+j*j))
                    self.assertLessEqual(lower([x]), actual+1e-5)

    def test_invalid_solvent_identity_ratio_and_incomplete_group_sets(self):
        for bad in (blend(name="A"), blend(name="B"), blend(True), blend(1), blend(-.1),
                    blend(0), {}, dict(blend(), x_first=.2)):
            with self.assertRaises(DomainError):
                solve(**CARD, cosolvent=bad)
        with self.assertRaises(DomainError):
            solve(**CARD, cosolvent=blend(), counts=COUNTS, parameters=ORIGINAL)
        with self.assertRaises(DomainError):
            solve(reference=dict(solvent="A", x_first=.1), cosolvent=blend())

    def test_solvent_exchange_ceiling_encloses_curvature_between_endpoints(self):
        counts = dict(A=THREE["C"], B=THREE["A"], C=THREE["B"])
        for rows, params in ((counts, ORIGINAL), (MIX, DORTMUND)):
            at, bulk = activity._solute_models(list(rows), rows, params)
            bound = _ternary_curvature_floor(at(300), 300)
            profile = bulk.at(300)
            segment = [[z, (1-z)/2, (1-z)/2] for z in (.019, .021)]
            upper = bound(segment, exchange_upper=True)
            if rows == counts:
                self.assertLess(upper, 0)
            for z in (.019, .0195, .0205, .021):
                def g(h, z=z, profile=profile):
                    x = [z, (1-z)/2+h, (1-z)/2-h]
                    return profile(x)[0]/(R*300)+fsum(v*log(v) for v in x)
                h = 1e-4
                actual = (g(h)+g(-h)-2*g(0))/h**2
                self.assertLessEqual(actual, upper+1e-6)
                self.assertAlmostEqual(bound([[z, (1-z)/2, (1-z)/2]], exchange_upper=True), actual, delta=1e-6)


class Readings(unittest.TestCase):
    def test_cloud_point_pages_swap_mole_fraction_component_and_phase_order(self):
        # Asymmetric data distinguish the component swap from a phase swap.
        def pct(x):
            return 100*x*114.232/(x*114.232+(1-x)*32.042)
        first = f"200 Francis Methanol; Trimethylpentane;\n25 {100-pct(.7)} {100-pct(.2)} .3 .8"
        second = f"202 Kiser Methanol; Trimethylpentane;\n25 30 {pct(.2)} .2"
        pair, single = challenge.cloud_points(first, second)
        self.assertEqual(pair, (Decimal(".2"), Decimal(".7")))
        self.assertEqual(single, pair[0])
        for a, b in ((second, first), (first.replace(".3 .8", ".8 .3"), second),
                     (first, second.replace(" .2", " .8"))):
            with self.assertRaises(DomainError):
                challenge.cloud_points(a, b)

    def test_molarity_conversion_accounts_for_the_solute_volume(self):
        mass = challenge.SPECIES[1][2]
        self.assertAlmostEqual(challenge.apparent_volume(2, .8, (1000+2*mass)/1490), 120)
        c = challenge.to_molarity(.25, 60, 120)
        self.assertAlmostEqual(c, 1/.3)
        self.assertAlmostEqual(challenge.to_fraction(c, 60, 120), .25)
        with self.assertRaises(DomainError):
            challenge.to_fraction(10, 60, 120)
        with self.assertRaises(DomainError):
            challenge.apparent_volume(1, .8, 1.2)

    def test_same_tie_line_cannot_turn_around_or_give_three_distinct_phase_readings(self):
        bands = [(Decimal(x), Decimal(1)) for x in (10, 13, 16, 14)]
        self.assertTrue(challenge.shape_test(bands)["monotone_possible"])
        self.assertEqual(challenge.shape_test(bands)["minimum_distinct_readings"], 3)
        touching = [(Decimal(x), Decimal(1)) for x in (10, 12)]
        self.assertEqual(challenge.shape_test(touching)["minimum_distinct_readings"], 1)
        result = challenge.shape_test(bands+[(Decimal(12), Decimal(1))])
        self.assertFalse(result["monotone_possible"])
        self.assertEqual((result["rising_gap"], result["falling_gap"]), (2, 4))
        self.assertTrue(challenge.shape_test(bands[::-1])["monotone_possible"])

    def test_mixed_scores_count_refusals_and_use_identical_rows_for_competitors(self):
        obs = {"alcohol": [(Decimal(10), Decimal(2))]*45}
        keys = ["one_"+m for m in study.MODELS]+["pure_"+m for m in study.MODELS]
        arms = {k: [dict(c=14)]*45 for k in keys+["volume_0", "volume_1", "two_endpoints"]}
        arms["one_dortmund"] = [dict(c=12, phase_count=2)]*44+[dict(refusal="unsupported")]
        arms["one_ideal"][0] = dict(refusal="unsupported")
        result = challenge.summarize(obs, {"alcohol": arms})
        arm = result["one_dortmund"]
        self.assertFalse(arm["passed"])
        self.assertEqual((arm["factor_1_20"], arm["in_band"], arm["splits"]), (44, 44, 44))
        self.assertEqual(arm["volume_stress"]["98"]["factor_1_20"], 0)
        self.assertEqual(result["one_original"]["shared"]["covered"], 43)
        self.assertEqual(result["pure_original"]["shared"]["covered"], 45)

    def test_audit_both_pressure_columns_and_vapor_identity(self):
        row = "hexane\t0.250\t0.50\t1.50\t0.250\t1.00\t1.00"
        pure = {"ethanol": 2000, "hexane": 2000}
        self.assertEqual(study.pressures([row], pure)["hexane", 250], (500, 1500, .25))
        for rows in ([row, row], [row.replace("0.50", "0.70")], [row.replace("1.00", "0.80")],
                     [row.replace("0.250", "0.260")], [row.replace("hexane", "octanol")]):
            with self.assertRaises(DomainError):
                study.pressures(rows, pure)

    def test_both_pressures_must_pass_and_refusals_stay_in_denominator(self):
        obs = {("hexane", i): (Decimal(100), Decimal(100), Decimal(".5")) for i in (1, 2, 3, 4)}
        forecasts = {m: {k: dict(Pa=[100, p], phases=1) for k, p in zip(obs, [110, 111, 102, 101], strict=True)}
                     for m in study.MODELS}
        forecasts["ideal"]["hexane", 4] = dict(refusal="example")
        result = study.scores(obs, forecasts)
        self.assertEqual(result["ideal"]["covered"], 3)
        self.assertEqual(result["dortmund"]["both_factor_1_10"], 3)
        self.assertEqual(result["dortmund"]["both_within_2_pct"], 2)
        self.assertEqual(result["dortmund"]["shared"], 3)
        self.assertFalse(result["dortmund"]["passed"])

    def test_split_pressure_plateau_rejects_nonoverlap_in_either_component(self):
        params = dict(ORIGINAL, subgroups=dict(ORIGINAL["subgroups"], CH3=["1", 1, 1], OH=["5", 4, 4]))
        data = dict(T_K=300, pure_pressure_Pa={"ethanol": 2000, "hexane": 1000},
                    parameters={"original": params})
        obs = {("hexane", i): tuple(map(Decimal, (p, q, 0)))
               for i, p, q in ((300, 1500, 700), (500, 1505, 800))}
        pred = {"original": {k: dict(phases=2) for k in obs}}
        args = study.model_options(data, ["ethanol", "hexane"], "original")
        for _, i in obs:
            self.assertEqual(len(activity.binary_vapor(["ethanol", "hexane"], 300, i/1000,
                                                       data["pure_pressure_Pa"], **args)["liquids"]), 2)
        report = study.plateau(data, obs, pred)["original"]["hexane"]
        self.assertEqual(report, dict(rows=2, incompatible=True, gap_Pa=[0., 60.]))
        obs["hexane", 500] = obs["hexane", 300]
        self.assertFalse(study.plateau(data, obs, pred)["original"]["hexane"]["incompatible"])

    def test_molality_uses_mean_solvent_mass_and_preserves_endpoint_identity(self):
        rows = ["0\t1.00000", ".25\t2", ".5\t3", ".75\t4", "1.0000\t5.00000"]
        observed, refs = study.blend_compositions(rows)
        self.assertEqual(observed[.25], Fraction(2*59603, 1000000+2*59603))
        self.assertEqual(refs["ethanol"], Fraction(46069, 1046069))
        self.assertEqual(refs["heptane"], Fraction(501025, 1501025))
        with self.assertRaises(DomainError):
            study.blend_compositions(rows[:2]+[rows[1]]+rows[3:])


if __name__ == "__main__":
    unittest.main()

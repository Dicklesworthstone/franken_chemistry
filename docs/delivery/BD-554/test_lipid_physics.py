"""Analytic limits, counterexamples and source isolation. No archive access."""
from decimal import Decimal
from fractions import Fraction
from math import comb, exp, log
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import lipid_physics as physics
import lipid_trial as trial
import liquidus
import solvent_heat as heat
import solvent_score as solvent
import solvent_transfer as transfer
import solvent_trial as plan
import thermal
import wax_ternary as ternary
import wax_transfer as wax
from thermal_estimates import DomainError, R


def step(t, h):
    return dict(transition_K=t, transition_J_mol=h)


STEPS = [step(315, 12000), step(305, 8000)]


class TemperatureDependentLiquid(unittest.TestCase):
    pair = ["Ar", "Sol"]
    counts = {"Ar": {"ACH": 4, "AC": 1}, "Sol": {"CY-CH2": 2}}
    params = dict(model="dortmund", subgroups={"CY-CH2": ["42", 1, .88], "AC": ["3", .6, .32],
                                                "ACH": ["3", .77, .62]},
                  interaction_K={"42": {"3": [180, -.4, .0001]}, "3": {"42": [-35, .16, .00035]}})

    def state(self, x=.35, t=308, **options):
        args = dict(pair=self.pair, pressure_Pa=100000, x_first=x, T_K=t, counts=self.counts, parameters=self.params)
        return thermal.estimate(dict(operation="liquid_properties", inputs=args | options))

    def test_both_partial_energies_and_gibbs_duhem_match_the_independent_bulk_function(self):
        t, x, dx = 308, .35, 1e-5
        out, low, high = self.state(), self.state(x-dx), self.state(x+dx)
        self.assertEqual(out["model"], "Dortmund_UNIFAC")
        self.assertFalse(out["admitted"])
        profile = thermal.activity.Mixture([self.counts[k] for k in self.pair], **self.params).at(t)
        a, b, c = [profile([v, 1-v]) for v in (x-dx, x, x+dx)]
        for i, multiplier in enumerate((1-x, -x)):
            g = b[0]+multiplier*(c[0]-a[0])/(2*dx)
            h = b[1]+multiplier*(c[1]-a[1])/(2*dx)
            self.assertAlmostEqual(R*t*out["ln_gamma"][i], g, delta=1e-5)
            self.assertAlmostEqual(out["partial_excess_H_J_mol"][i], h, delta=1e-5)
        self.assertAlmostEqual(out["integral_excess_H_per_mol_first"], b[1]/x)
        slopes = [(v-u)/(2*dx) for u, v in zip(low["ln_activity"], high["ln_activity"], strict=True)]
        self.assertAlmostEqual(x*slopes[0]+(1-x)*slopes[1], 0)
        swapped = self.state(1-x, pair=self.pair[::-1])
        for key in ("partial_excess_H_J_mol", "ln_gamma", "ln_activity"):
            for v, u in zip(out[key], reversed(swapped[key]), strict=True):
                self.assertAlmostEqual(v, u)

    def test_caloric_derivative_uses_a_minus_c_t_squared_and_not_the_gibbs_polynomial(self):
        t, dt = 308, .001
        base, a, b = [self.state(t=u) for u in (t, t-dt, t+dt)]
        for i in (0, 1):
            h = -R*t*t*(b["ln_gamma"][i]-a["ln_gamma"][i])/(2*dt)
            self.assertAlmostEqual(h, base["partial_excess_H_J_mol"][i], delta=1e-5)
        self.assertAlmostEqual((b["excess_H_J_mol"]-a["excess_H_J_mol"])/(2*dt), base["excess_Cp_J_mol_K"])
        constant = dict(self.params, interaction_K={"42": {"3": [0, .25, 0]}, "3": {"42": [0, -.1, 0]}})
        out = self.state(parameters=constant)
        self.assertNotEqual(out["ln_gamma"][0], 0)
        self.assertEqual(out["partial_excess_H_J_mol"], [0, 0])

    def test_temperature_and_composition_derivatives_of_saturation(self):
        def root(x):
            return thermal.estimate(dict(operation="solute_saturation", inputs=dict(
                pair=self.pair, pressure_Pa=100000, x_first=x, tm_K=355, fusion_J_mol=22000,
                bracket_K=[250, 355], counts=self.counts, parameters=self.params)))

        x, dx = .35, 1e-5
        row, a, b = [root(v) for v in (x, x-dx, x+dx)]
        self.assertEqual(row["model"], "Dortmund_UNIFAC")
        t = row["saturation_K"]
        self.assertAlmostEqual(self.state(x, t)["ln_activity"][0], -22000/R*(1/t-1/355))
        self.assertAlmostEqual(row["dT_dln_x_K"], (b["saturation_K"]-a["saturation_K"])/(log(x+dx)-log(x-dx)),
                               delta=1e-6)
        groups = thermal.activity._solute_models(self.pair, self.counts, self.params)[0](t)
        floor = thermal.crystal._binary_curvature_floor(groups, t)
        self.assertAlmostEqual(floor(x, x)*x*(1-x), row["activity_log_slope"])
        self.assertLess(floor(.25, .45)*x*(1-x), row["activity_log_slope"])
        with self.assertRaises(DomainError):
            groups.log_gamma([x, 1-x], t+1)

    def test_no_silent_scalar_fallback_or_mixed_subgroup_family(self):
        for bad in ({"42": {"3": 100}, "3": {"42": [15, 0, 0]}},
                    {"42": {"3": [1, 2, 3]}}, {"42": {"3": [0, 0]}, "3": {"42": [1, 2, 3]}},
                    {"42": {"3": [1, 0, True]}, "3": {"42": [1, 2, 3]}}):
            with self.assertRaises(DomainError):
                self.state(parameters=dict(self.params, interaction_K=bad))
        for bad in (dict(self.params, model="other"), {k: v for k, v in self.params.items() if k != "model"},
                    dict(self.params, subgroups=self.params["subgroups"] | {"CY-CH2": ["1", 1, .88]})):
            with self.assertRaises(DomainError):
                self.state(parameters=bad)
        with self.assertRaises(DomainError):
            self.state(1)
        with self.assertRaises(DomainError):
            self.state(t=False)

    def test_rational_volume_and_inner_temperature_extremum(self):
        a = thermal.activity
        for ratio in (Fraction(1, 16), Fraction(1), Fraction(2, 7), Fraction(3)):
            lo, hi = a._volume_ratio_bounds(ratio, Fraction(1))
            self.assertLessEqual(lo**4, ratio**3)
            self.assertLessEqual(ratio**3, hi**4)
            self.assertLess(hi-lo, Fraction(1, 2**95))
        # 900/T - 5 + T/100 has its minimum at 300 K. Endpoints miss it.
        for sign in (1, -1):
            terms = [sign*Fraction(x) for x in (900, -5, ".01")]
            lo, hi = a._dortmund_loss(terms, (Fraction(250), Fraction(360)))
            self.assertLessEqual(lo, sign)
            self.assertGreaterEqual(hi, sign)
        row = dict(solvent="Sol", temperature_K=[260, 355], x_solute=[.2, .6])
        out = a.solute_order("Ar", 1e5, [row, row], self.counts, self.params, temperature_slices=4)
        lo, hi = out["ln_activity_intervals"][0]
        for x in (.2, .35, .6):
            for t in (260, 288, 308, 329, 355):
                point = self.state(x, t)["ln_activity"][0]
                self.assertLessEqual(lo, point)
                self.assertLessEqual(point, hi)

    def test_heat_constraints_distinguish_constant_heat_and_any_positive_heat(self):
        def sample(t, x):
            return dict(temperature_K=[t, t], x_solute=[x, x], solvent="B")

        rows = [sample(200, .1), sample(300, .2), sample(400, .6)]
        for panel in (rows, rows[::-1]):
            out = thermal.activity.solute_order("A", 1e5, panel, required_hits=3)
            self.assertEqual(out["maximum_possible_hits_upper_bound"], 3)
            bounds = out["heat_limits"]
            self.assertEqual(bounds["constant_heat_hit_ceiling"], 2)
            self.assertAlmostEqual(bounds["minimum_fusion_heat_upper_J_mol"], R*log(2)/(1/200-1/300))
        # Three exact temperature windows share one boundary-only solution.
        times = [(Fraction(v), Fraction(v)) for v in (2, 3, 6)]
        bands = [(Fraction(v), Fraction(v)) for v in (-4, -3, -2)]
        self.assertEqual(thermal.activity._constant_heat_ceiling(times, bands), 3)
        for bad in (dict(required_hits=4), dict(required_hits=True), dict(temperature_slices=0)):
            with self.assertRaises(DomainError):
                thermal.activity.solute_order("A", 1e5, rows, **bad)

    def test_pure_melting_anchor_uses_reciprocal_path_and_the_same_endpoint_for_every_row(self):
        def sample(t, x):
            return dict(temperature_K=[t, t], x_solute=[x, x], solvent="B")

        rows = [sample(200, .25), sample(300, .5)]
        ref = dict(tm_K=[600, 600], fusion_J_mol=[3400, 3500])
        args = dict(solute="A", pressure_Pa=1e5, observations=rows, required_hits=2, fusion_reference=ref)
        out = thermal.estimate(dict(operation="solute_order", inputs=args))
        self.assertFalse(out["admitted"])
        anchor = out["anchored_heat_limits"]
        self.assertEqual(anchor["constant_heat_hit_ceiling"], 2)
        for lo, hi in anchor["mean_heat_J_mol"]:
            self.assertAlmostEqual(lo, 600*R*log(2))
            self.assertAlmostEqual(hi, lo)
        self.assertAlmostEqual(anchor["maximum_fusion_heat_lower_J_mol"], 600*R*log(2))
        for bad in (None, [300, 600], [601, 600], [True, 600]):
            with self.assertRaises(DomainError):
                thermal.activity.solute_order(**dict(args, fusion_reference=dict(ref, tm_K=bad)))

        # Each row alone admits the pure band. One common Tm cannot
        # give different activities at the very same temperature.
        wide = dict(tm_K=[400, 900], fusion_J_mol=[3000, 5000])
        panel = [sample(300, .5), sample(300, .4)]
        result = thermal.activity.solute_order(**dict(args, observations=panel, fusion_reference=wide))
        self.assertEqual(result["anchored_heat_limits"]["constant_heat_hit_ceiling"], 1)

    def test_anchored_heat_witnesses_preserve_indices_and_direction(self):
        a = thermal.activity
        ts = [(Fraction(t), Fraction(t)) for t in (2, 3, 4)]
        ref = dict(tm_K=[6, 6], fusion_J_mol=[1, 100])
        # First row impossible below melting. Remaining path means
        # rise from 6 R to 9 R, excluding a nonincreasing heat.
        acts = [(Fraction(x), Fraction(x)) for x in (0, -1, "-0.75")]
        out = a._anchored_heat_limits(ts, acts, ref, 3)
        self.assertEqual(out["nonnegative_log_activity_excluded"], [0])
        self.assertNotIn("maximum_fusion_heat_lower_J_mol", out)
        self.assertEqual(out["nondecreasing_heat"]["hit_ceiling"], 2)
        self.assertEqual(out["nonincreasing_heat"]["conflicting_chains"], [[1, 2]])
        for heats, key in (([1, 2], "nondecreasing_heat"), ([90, 100], "nonincreasing_heat")):
            limits = a._anchored_heat_limits(ts, acts, dict(ref, fusion_J_mol=heats), 2)
            self.assertEqual(limits[key]["excluded"], [0, 1, 2])
            self.assertEqual(limits[key]["hit_ceiling"], 0)
            self.assertEqual(limits["constant_heat_hit_ceiling"], 0)
        # Only the mandatory lower edge crosses both interiors. Also
        # require a hit exactly on the upper slope and heat boundaries.
        h = Fraction(R)*6
        pure = (Fraction(6), Fraction(6), h, h)
        bands = [(Fraction(-3), Fraction(0)), (Fraction(-2), Fraction(0))]
        self.assertEqual(a._constant_heat_ceiling(ts[:2], bands, pure=pure), 2)
        self.assertEqual(a._constant_heat_ceiling(ts[:2], [(-2, -2), (-1, -1)], pure=pure), 2)


class TransferPanel(unittest.TestCase):
    def test_score_keeps_all_repeated_molalities_and_isomer_comparisons(self):
        # Both contributions from repeated concentrations must affect the
        # mean. Use two equal molalities with different measured heats.
        def reading(b, v):
            field = dict(nPropNumber=1, CombinedUncertainty=dict(nCombUncertLevOfConfid=95))
            observation = dict(nPropNumber=1, nPropValue=v, CombinedUncertainty=dict(nCombExpandUncertValue=.5))
            return b, (dict(Property=[field]), dict(PropertyValue=[observation]))

        measurements = {n: [reading(.1, k), reading(.1, k+3), reading(.11, k)]
                        for n, (_, j) in transfer.PANEL.items() for k in [4 if j == 1 else 7]}
        measured = transfer.measure(measurements)
        self.assertEqual(measured[4, 8], (24, Decimal("1.5")))
        preds = [dict(group=n, kJ_mol=dict(ideal=0., original=1., dortmund=4.), refusals={})
                 for n in sorted(transfer.TARGETS)]
        out = transfer.summarize(transfer.contrasts(measured, preds))
        self.assertEqual(out["isomer_differences"]["original"]["n"], 7)
        self.assertEqual(out["scores"]["dortmund"]["in_difference_band"], 11)
        self.assertTrue(out["scores"]["dortmund"]["passed"])
        del preds[0]["kJ_mol"]["dortmund"]
        preds[0]["refusals"]["dortmund"] = dict(cause="unstable")
        out = transfer.summarize(transfer.contrasts(measured, preds))["scores"]["dortmund"]
        self.assertFalse(out["passed"])
        self.assertEqual((out["predicted"], out["n"]), (10, 11))

    def test_ring_and_ether_decomposition_is_family_specific(self):
        self.assertEqual(transfer.CYCLIC[10], {"CY-CH2": 2, "CY-CH2O": 2})
        self.assertEqual(transfer.SOLVENTS[10][3], {"CH2": 2, "CH2O": 2})
        self.assertEqual(transfer.primary_alcohol({"OH": 1, "CH2": 2}), {"OH (P)": 1, "CH2": 2})
        with self.assertRaises(DomainError):
            transfer.predict(dict(conditions=[]))


class SoluteSaturation(unittest.TestCase):
    pair = ["A", "B"]
    counts = {"A": {"ACH": 3, "ACCH3": 1}, "B": {"CH3CO": 1, "CH2": 2}}
    parameters = dict(subgroups={"ACH": ["3", .8, .6], "ACCH3": ["4", 1.2, .98],
                                 "CH3CO": ["9", 1.6, 1.45], "CH2": ["1", .67, .54]},
                      interaction_K={"1": {"3": 52, "4": -65, "9": 199}, "3": {"1": 86, "4": -20, "9": 14},
                                     "4": {"1": 120, "3": 45, "9": 12}, "9": {"1": -30, "3": 47, "4": -92}})

    def solve(self, x, **options):
        args = dict(pair=self.pair, pressure_Pa=101000, x_first=x, tm_K=360, fusion_J_mol=24000,
                    bracket_K=[240, 360])
        return thermal.estimate(dict(operation="solute_saturation", inputs=args | options))

    def test_ideal_closed_form_heat_capacity_and_switch(self):
        t = 1/(1/360-R*log(.4)/24000)
        out = self.solve(.4)
        self.assertAlmostEqual(out["saturation_K"], t)
        self.assertAlmostEqual(out["dT_dln_x_K"], R*t*t/24000)
        self.assertFalse(out["admitted"])
        target = 310
        h, s = 24000+40*(target-360), 24000/360+40*log(target/360)
        x = exp(-(h/target-s)/R)
        out = self.solve(x, delta_cp_J_mol_K=40)
        self.assertAlmostEqual(out["saturation_K"], target)
        self.assertAlmostEqual(out["partial_fusion_H_J_mol"], h)
        options = dict(delta_cp_J_mol_K=40, solid_transitions=step(target, 4000))
        for field in ("dT_dln_x_K", "partial_fusion_H_J_mol"):
            self.assertIsNone(self.solve(x, **options)[field])
        colder = self.solve(.95*x, **options)
        self.assertAlmostEqual(colder["partial_fusion_H_J_mol"], 28000+40*(colder["saturation_K"]-360))
        self.assertLess(colder["saturation_K"], target)

    def test_slope_and_partial_heat_agree_with_independent_bulk_differences(self):
        args = dict(counts=self.counts, parameters=self.parameters, liquid_scope="at_saturation",
                    delta_cp_J_mol_K=34, solid_transitions=step(349, 2500))
        _, bulk = thermal.activity.group_models(self.pair, self.counts, self.parameters)
        x, dx = .33, .00001
        row = self.solve(x, **args)
        t = row["saturation_K"]
        self.assertLess(t, 349)
        profile = bulk.at(t)
        for index, expected in [(0, R*t*row["ln_gamma"]), (1, row["partial_excess_H_J_mol"])]:
            a, b, c = [profile([y, 1-y])[index] for y in (x-dx, x, x+dx)]
            self.assertAlmostEqual(b+(1-x)*(c-a)/(2*dx), expected, delta=1e-5)
        a, b = [self.solve(y, **args)["saturation_K"] for y in (x-dx, x+dx)]
        self.assertAlmostEqual((b-a)/(log(x+dx)-log(x-dx)), row["dT_dln_x_K"], delta=1e-6)
        self.assertAlmostEqual(self.solve(x, **dict(args, liquid_scope="whole_binary"))["saturation_K"], t)

    def test_distant_demixing_metastability_and_local_instability_are_distinct(self):
        params = dict(subgroups={"CH2": ["1", 1, 1], "OH": ["5", 1, 1]},
                      interaction_K={"1": {"5": 235}, "5": {"1": 235}})
        counts = {"A": {"CH2": 2}, "B": {"OH": 2}}
        groups, bulk = thermal.activity.group_models(self.pair, counts, params)

        def fixed(x, scope="at_saturation"):
            a = log(x)+groups.log_gamma([x, 1-x], 300)[0]
            tm = 1/(1/300+R*a/24000)
            return self.solve(x, counts=counts, parameters=params, liquid_scope=scope, tm_K=tm, bracket_K=[250, tm])

        with self.assertRaisesRegex(DomainError, "convex"):
            fixed(.01, "whole_binary")
        self.assertAlmostEqual(fixed(.01)["saturation_K"], 300)
        # Positive local curvature and both endpoint activities below one.
        z = [.15, .85]
        thermal.crystal.check_group_curvature(z, groups, 300)
        mu = [log(v)+g for v, g in zip(z, groups.log_gamma(z, 300), strict=True)]
        self.assertLess(max(mu), 0)
        other = z[::-1]
        self.assertLess(bulk.at(300)(other)[0]/(R*300)+sum(y*(log(y)-m) for y, m in zip(other, mu, strict=True)), 0)
        with self.assertRaisesRegex(DomainError, "against another composition"):
            fixed(.15)
        with self.assertRaisesRegex(DomainError, "at group liquidus"):
            fixed(.5)

    def test_curvature_floor_underestimates_independent_activity_derivatives(self):
        groups, _ = thermal.activity.group_models(self.pair, self.counts, self.parameters)
        for t in (220, 350):
            floor = thermal.crystal._binary_curvature_floor(groups, t)
            for x in (.01, .2, .61, .97):
                dx = 1e-6
                mu = [log(y)+groups.log_gamma([y, 1-y], t)[0] for y in (x-dx, x+dx)]
                exact = (mu[1]-mu[0])/(2*dx*(1-x))
                self.assertAlmostEqual(floor(x, x), exact, delta=2e-6)
                self.assertLessEqual(floor(x-.01, x+.01), exact)

    def test_two_crystal_solver_catches_a_split_between_the_old_probe_points(self):
        data = dict(counts=[{"CH2": 2}, {"OH": 2}],
                    subgroups={"CH2": ["1", 1, 1], "OH": ["5", 1, 1]},
                    interaction_K={"1": {"5": 235}, "5": {"1": 235}})
        x = [.1362, .8638]
        g = liquidus.Groups(**data).log_gamma(x, 300)
        mu = [log(v)+a for v, a in zip(x, g, strict=True)]
        tm = [1/(1/300+R*m/24000) for m in mu]
        self.assertLess((x[1]-x[0])*(mu[1]-mu[0]), -1e-4)  # symmetric bulk energies
        with self.assertRaisesRegex(DomainError, "unstable liquid tangent"):
            thermal.crystal.path_forecast(x, tm, [24000]*2, [260, 360], activity=data)

    def test_invalid_axes_and_wrong_group_identity_refuse(self):
        bad = dict(self.parameters, subgroups=dict(self.parameters["subgroups"], CH3CO=["1", 1, 1]))
        for options in [dict(pressure_Pa=True), dict(bracket_K=[350, 360]), dict(delta_cp_J_mol_K=500),
                        dict(counts=self.counts), dict(counts=self.counts, parameters=bad),
                        dict(liquid_scope="local"), dict(pair=["B", "B"])]:
            with self.assertRaises(DomainError):
                self.solve(.4, **options)
        for x in (0, 1, float("nan")):
            with self.assertRaises(DomainError):
                self.solve(x)

    def test_signed_group_boxes_enclose_activity_at_corners_and_interior(self):
        groups, _ = thermal.activity.group_models(self.pair, self.counts, self.parameters)
        observations = [dict(solvent="B", temperature_K=ts, x_solute=xs) for ts, xs in
                        [([290, 315], [.07, .31]), ([211, 370], [.32, .99]), ([310, 310], [.25, .25])]]
        inputs = dict(solute="A", pressure_Pa=101000, observations=observations,
                      counts=self.counts, parameters=self.parameters)
        result = thermal.estimate(dict(operation="solute_order", inputs=inputs))
        for obs, (lower, upper) in zip(observations, result["ln_activity_intervals"], strict=True):
            a, b = obs["temperature_K"]
            c, d = obs["x_solute"]
            for t in (a, (a+b)/2, b):
                for x in (c, (c+d)/2, d):
                    v = log(x)+groups.log_gamma([x, 1-x], t)[0]
                    self.assertLessEqual(lower-1e-13, v)
                    self.assertLessEqual(v, upper+1e-13)
        self.assertLess(upper-lower, 1e-13)
        for bad in [dict(solvent="A"), dict(temperature_K=[311, 310]), dict(x_solute=[0, 1]), dict(pressure_Pa=1)]:
            with self.assertRaises(DomainError):
                thermal.activity.solute_order(**dict(inputs, observations=[observations[0], observations[1] | bad]))

    def test_conflicting_chains_count_each_measurement_only_once(self):
        def sample(t, x):
            return dict(temperature_K=[t-1, t+1], x_solute=[x, x], solvent="B")

        for points, misses in [([(300, .9), (310, .7), (320, .5), (330, .1)], 3),
                               ([(300, .9), (310, .4), (310, .3), (310, .1)], 1),
                               ([(300, .5), (301, .4), (310, .6)], 0),
                               ([(300, .9), (301, .4), (310, .3), (310, .8)], 2)]:
            for rows in (points, points[::-1]):
                out = thermal.activity.solute_order("A", 1e5, [sample(*p) for p in rows])
                self.assertEqual(out["minimum_misses_lower_bound"], misses)
                used = [i for chain in out["conflicting_chains"] for i in chain]
                self.assertEqual(len(used), len(set(used)))
                self.assertEqual(len(used)-len(out["conflicting_chains"]), misses)
                for chain in out["conflicting_chains"]:
                    for i, j in zip(chain, chain[1:]):
                        self.assertLess(rows[i][0]+2, rows[j][0])
                        self.assertGreater(rows[i][1], rows[j][1])


class Crystals(unittest.TestCase):
    def test_group_root_requires_a_supporting_tangent_and_real_parameters(self):
        def model(k):
            return dict(counts=[{"CH2": 2}, {"OH": 2}],
                        subgroups={"CH2": ["1", 1, 1], "OH": ["5", 1, 1]},
                        interaction_K={"1": {"5": k}, "5": {"1": k}})

        def run(data, n=2):
            return thermal.estimate(dict(operation="transition_liquidus", inputs=dict(
                x=[1/n]*n, tm_K=[330]*n, fusion_J_mol=[15000]*n, bracket_K=[150, 500], activity=data)))

        result = run(model(50))
        self.assertGreater(result["unifac_K"], result["ideal_K"])
        tri = model(0)
        tri["counts"].append({"CH2": 1, "OH": 1})
        result = run(tri, 3)
        self.assertAlmostEqual(result["unifac_K"], result["ideal_K"])
        for k in (235, 350):
            # At 235 K interaction strength G_mix is negative, yet two
            # symmetric liquids have lower G. Pure endpoint checks miss it.
            with self.assertRaisesRegex(DomainError, "unstable liquid tangent"):
                run(model(k))
        bad = model(0)
        bad["subgroups"]["OH"][1] = True
        for params in [bad, model(True), model(float("nan")), dict(model(0), counts=[{}]),
                       dict(model(0), interaction_K={"1": {"5": 1}})]:
            with self.assertRaises(DomainError):
                run(params)

    def test_exchange_between_two_species_can_destabilize_a_ternary_root(self):
        # A and B repel one another. Adding any one pure species to this
        # liquid passes the old vertex screen. Exchange A for B at fixed C.
        x = [.25, .25, .5]
        data = dict(counts=[{i: 2} for i in "ABC"], subgroups={i: [i, 1, 1] for i in "ABC"},
                    interaction_K={"A": {"B": 720, "C": 0}, "B": {"A": 720, "C": 0}, "C": {"A": 0, "B": 0}})
        args = [330]*3, [15000]*3, [150, 500]
        t = liquidus.liquidus(x, *args, groups=liquidus.Groups(**data))
        bulk = thermal.crystal.Mixture(**data).at(t)

        def gibbs(y):
            return bulk(y)[0]/(R*t) + sum(v*log(v) for v in y)

        self.assertLess((gibbs([.24, .26, .5])+gibbs([.26, .24, .5]))/2, gibbs(x)-1e-6)
        for order in ((0, 1, 2), (1, 2, 0), (2, 1, 0)):
            model = dict(data, counts=[data["counts"][i] for i in order])
            with self.assertRaisesRegex(DomainError, "unstable liquid tangent"):
                thermal.crystal.path_forecast([x[i] for i in order], *args, activity=model)
        data["interaction_K"]["A"]["B"] = data["interaction_K"]["B"]["A"] = 50
        self.assertGreater(thermal.crystal.path_forecast(x, *args, activity=data)["unifac_K"], 0)

    def test_group_curvature_matches_independent_bulk_free_energy(self):
        data = dict(counts=[{"A": 3}, {"A": 1, "B": 2}, {"C": 2, "B": 1}],
                    subgroups={"A": ["1", 1, 1], "B": ["2", 1.3, .9], "C": ["3", .8, 1.1]},
                    interaction_K={"1": {"2": 111, "3": -70}, "2": {"1": -42, "3": 23},
                                   "3": {"1": 300, "2": 98}})
        x = [.2, .35, .45]
        t = 310
        bulk = thermal.crystal.Mixture(**data).at(t)
        hessian = thermal.crystal._group_curvature(x, liquidus.Groups(**data), t)
        for d in ([1, -1, 0], [0, 1, -1], [.75, .25, -1]):
            def gibbs(step, direction=d):
                y = [z+step*v for z, v in zip(x, direction, strict=True)]
                return bulk(y)[0]/(R*t) + sum(v*log(v) for v in y)

            v = [dx/z**.5 for dx, z in zip(d, x, strict=True)]
            actual = sum(a*liquidus.dot(row, v) for a, row in zip(v, hessian, strict=True))
            h = .0002
            numeric = (-gibbs(2*h)+16*gibbs(h)-30*gibbs(0)+16*gibbs(-h)-gibbs(-2*h))/(12*h*h)
            self.assertAlmostEqual(actual, numeric, delta=2e-6)

    def test_partition_includes_heat_of_transformed_solid_and_fusion_once(self):
        points = [290, 305, 310, 315, 325, 330, 350]
        args = dict(grams=[10], molar_mass_g_mol=[100], tm_K=[330], fusion_J_mol=[15000],
                    temperatures_K=points, solid_transitions=[STEPS])
        result = thermal.estimate(dict(operation="transition_partition", inputs=args))
        self.assertEqual([r["latent_J_g"] for r in result["states"]],
                         [[0, 0], [0, 80], [80, 80], [80, 200], [200, 200], [200, 350], [350, 350]])
        self.assertEqual(result["states"][-2]["liquid_mass_fraction"], [0, 1])
        for extra in [dict(grams=[True]), dict(temperatures_K=[0]), dict(molar_mass_g_mol=[]),
                      dict(solid_transitions=[STEPS[::-1]])]:
            with self.assertRaises(DomainError):
                thermal.crystal.transition_partition(**(args | extra))

    def test_lever_rule_and_residual_crystal_heat_at_switch(self):
        # Three moles A per mole B. B is completely liquid. At the switch
        # only the remaining solid A contributes to the enthalpy ambiguity.
        args = dict(grams=[300, 50], molar_mass_g_mol=[100, 50], tm_K=[330, 210],
                    fusion_J_mol=[15000, 10000], temperatures_K=[305, 345], solid_transitions=[STEPS, None])
        state, hot = thermal.crystal.transition_partition(**args)["states"]
        x = exp(-(15000*(1-305/330)+12000*(1-305/315))/(R*305))
        dissolved = x/(1-x)
        self.assertLess(dissolved, 3)
        self.assertAlmostEqual(state["liquid_mass_fraction"][0], (100*dissolved+50)/350)
        lo, hi = state["latent_J_g"]
        self.assertAlmostEqual(lo, (35000*dissolved+10000)/350)
        self.assertAlmostEqual(hi-lo, 8000*(3-dissolved)/350)
        self.assertAlmostEqual(hot["latent_J_g"][0], (3*35000+10000)/350)
        reversed_feed = {k: v[::-1] if k != "temperatures_K" else v for k, v in args.items()}
        self.assertEqual(thermal.crystal.transition_partition(**reversed_feed)["states"], [state, hot])

    def test_ternary_candidate_partition_and_wax_branch_obey_the_same_steps(self):
        stock = dict(tm=240, h=10000, sites=10)
        wax_card = dict(tm=330, h=15000, sites=10, transitions=[step(325, 160000)])
        row = trial.design([stock]*2+[wax_card]*3)["ideal"]["cells"][0]["estimates"][1]
        self.assertTrue(313.15 < row["K"] < 323.15)
        self.assertTrue(0 < row["liquid_mass_fraction"][0] < 1)
        self.assertEqual(row["liquid_mass_fraction"][1:], [1, 1, 1])
        for changes in [dict(h=-1), dict(tm=True), dict(transitions=STEPS[::-1]), dict(transitions=[])]:
            with self.assertRaises(DomainError):
                trial.saturation(wax_card | changes, log(.2))

    def test_three_branch_inverse_at_both_switches_and_between(self):
        # Choose x from a prescribed temperature. The second component
        # melts below this range and never limits the liquidus.
        for t in [290, 305, 305.001, 311, 314.999, 315, 325]:
            g = 15000*(1-t/330) + max(12000*(1-t/315), 0) + max(8000*(1-t/305), 0)
            x = exp(-g/(R*t))
            for order in ([0, 1], [1, 0]):
                a, b, c, d = ([field[i] for i in order] for field in
                              ([x, 1-x], [330, 220], [15000, 20000], [STEPS, None]))
                out = thermal.estimate(dict(operation="transition_liquidus", inputs=dict(
                    x=a, tm_K=b, fusion_J_mol=c, bracket_K=[150, 400], solid_transitions=d)))
                self.assertAlmostEqual(out["ideal_K"], t, places=9)
                self.assertFalse(out["admitted"])
                self.assertEqual(out["grants"], [])

    def test_disconnected_malformed_and_unordered_paths(self):
        for bad in [[], [None], [STEPS, []], [STEPS[::-1], None], [STEPS*2, None],
                    [[step(330, 1)], None], [[step(300, 0)], None], [step(True, 2), None],
                    [step(300, float("inf")), None], [dict(STEPS[0], extra=3), None]]:
            with self.subTest(bad=bad), self.assertRaises(ValueError):
                thermal.crystal.path_forecast([.5, .5], [330, 220], [15000, 20000], [150, 400], solid_transitions=bad)

    def test_one_step_matches_old_equivalent_intercept(self):
        temps, heats = [330, 220], [15000, 20000]
        path = [STEPS[0], None]
        alt = thermal.crystal.second_crystals(temps, heats, path)
        for x in [.1, .6, .99]:
            root = thermal.crystal.path_liquidus([x, 1-x], temps, heats, [100, 400], solid_transitions=path)
            self.assertEqual(round(root, 9), round(max(liquidus.liquidus([x, 1-x], *params, [100, 400])
                                                      for params in (alt, (temps, heats))), 9))

    def test_multistep_curve_checks_endpoint_only_requests_and_inactive_forms(self):
        args = dict(pair=["C"*16, "C"*18], temperatures=[dict(tm_K=330), dict(tm_K=220)],
                    fusion_J_mol=[15000, 20000], target_x=[0, .5, .99, 1], exploratory=True,
                    parameters=dict(subgroups={"CH3": ["1", 1, 1], "CH2": ["1", 1, 1]}, interaction_K={}))
        corrected = thermal.crystal_curve(**args, solid_transitions=[STEPS, None])
        base = thermal.crystal_curve(**args)
        for key in ("ideal_K", "unifac_K"):
            self.assertEqual(corrected[key][0], 220)
            self.assertGreater(corrected[key][1], base[key][1])
            self.assertEqual(corrected[key][2:], base[key][2:])
        with self.assertRaises(DomainError):
            thermal.crystal_curve(**dict(args, target_x=[1]), solid_transitions=[STEPS[::-1], None])

    def test_microscopic_cross_interaction_changes_root_with_identical_pure_phases(self):
        # Exactly counted finite lattice. E = u*N_A*N_B/N. Changing u
        # leaves both pure partition sums and transition paths unchanged.
        n = 96
        card = dict(tm_K=330, fusion_J_mol=15000, pressure_Pa=100000, solid_transitions=STEPS)
        args = dict(pair=["A", "B"], x_first=.5, pressure_Pa=100000, calorimetry=dict(A=card, B=card),
                    temperatures_K=list(range(290, 312)))
        brackets = []
        for u in (0, -.01):
            cells = [dict(counts=[a, n-a], states=[dict(degeneracy=comb(n, a), volume_A3=100*n,
                          energy_eV=u*a*(n-a)/n)]) for a in (0, 47, 48, 49, 96)]
            result = thermal.estimate(dict(operation="liquidus_from_gibbs", inputs=dict(args, cells=cells)))
            lower, upper = result["liquidus_interval_K"]
            entropy = 15000/330+12000/315+8000/305 + R*log(comb(n, n//2))/n
            root = (35000 + u*96485.33212331/4)/entropy
            self.assertTrue(lower < root < upper < 305)
            self.assertIn("calorimetry", result["basis"])
            brackets.append((lower, upper))
        self.assertLess(brackets[1][1], brackets[0][0])
        for extra in [dict(phases={}), dict(pressure_Pa=90000), dict(calorimetry=dict(A=card)),
                      dict(calorimetry=dict(A=card, B=dict(card, solid_transitions=STEPS[::-1])))]:
            with self.assertRaises(DomainError):
                thermal.activity.liquidus_from_gibbs(**(args | extra), cells=cells)


class Necessity(unittest.TestCase):
    def test_positive_heat_bound_contains_extreme_and_interior_cp_values(self):
        # Include high melting intervals spanning the stationary maximum.
        for m0, m1 in [(331, 335), (365, 1800), (1800, 2100)]:
            card = dict(pressure_Pa=100000, tm_K=[m0, m1], fusion_J_mol=[16000, 24000], positive_fusion_to_K=290)
            req = dict(pair=["A", "B"], pressure_Pa=100000, cards=dict(A=card, B=card),
                       temperature_interval_K=[305, 310], x_first_interval=[.4, .7])
            out = thermal.activity.liquid_stability(**req)
            limits = out["component_limits"]
            for i in range(31):
                m = m0+(m1-m0)*i/30
                for t in (305, 309, 310):
                    for h in (16000, 24000):
                        for ratio in (-2, 0, .9999999999):
                            cp = ratio*h/(m-290)
                            g = h*(1-t/m) + cp*((t-m)-t*log(t/m))
                            for key, x in [("A", .4), ("B", .3)]:
                                mu = -g-R*t*log(x)
                                self.assertLessEqual(mu, limits[key]["excess_mu_J_mol_upper"]+1e-8)
                                self.assertLessEqual(mu/(R*t), limits[key]["ln_gamma_upper"]+1e-12)
            for invalid in [dict(positive_fusion_to_K=311), dict(delta_cp_J_mol_K=[0, 1]),
                            dict(pressure_Pa=99999)]:
                with self.assertRaises(DomainError):
                    thermal.activity.liquid_stability(**dict(req, cards=dict(A=card, B=card | invalid)))

    def test_error_floor_needs_both_alternatives_unless_assigned(self):
        def row(a, b, low, high, t):
            return dict(pair=[a, b], pressure_Pa=100000, x_first=[low, high], temperature_K=[t-1, t+1])
        warm = row("A", "B", .35, .45, 330)
        a = row("A", "C", .5, .6, 300)
        b = row("D", "B", .1, .3, 320)

        def error(*observations):
            return thermal.activity.liquidus_transfer(100000, list(observations),
                       error_floor=True)["ideal"]["additional_half_width_K_lower"]
        self.assertEqual(error(warm, a), 0)
        self.assertEqual(error(warm, b, a), 4)
        self.assertEqual(error(b, a, warm), 4)
        self.assertEqual(error(dict(warm, last_solid="A"), a), 14)
        self.assertEqual(error(warm, a, dict(b, x_first=[.1, .36])), 0)


class SolventContrast(unittest.TestCase):
    @staticmethod
    def state():
        return dict(pressure_Pa=100000, T_K=310,
                    cold=dict(pair=["A", "C"], temperature_K=[300, 302], x_first=[.5, .6], pressure_Pa=100000),
                    warm=dict(pair=["A", "W"], temperature_K=[315, 320], x_first=[.1, .125],
                              last_solid="A", pressure_Pa=100000))

    def test_common_temperature_floor_and_exact_separation_conditions(self):
        args = self.state()
        out = thermal.estimate(dict(operation="solvent_contrast", inputs=args))
        self.assertEqual(out["gamma_warm_over_cold_strict_lower"], 4)
        self.assertAlmostEqual(out["excess_mu_warm_minus_cold_J_mol_strict_lower"], R*310*log(4))
        self.assertNotIn("ordering", out)
        self.assertEqual(out["grants"], [])
        for changes in [dict(T_K=302), dict(T_K=315), dict(pressure_Pa=99999), dict(probes={}),
                        *(dict(warm=dict(args["warm"], **v)) for v in [
                            dict(last_solid="W"), dict(pair=["A", "C"]), dict(x_first=[.1, .55]),
                            dict(pressure_Pa=1), dict(x_first=0), dict(temperature_K=[310, 309])])]:
            with self.assertRaises(DomainError):
                thermal.activity.solvent_contrast(**(args | changes))

    def test_secants_contain_analytic_partial_potentials_without_a_crystal_model(self):
        args = self.state()
        for sizes in [(1, 1), (36, 3)]:
            probes = dict(C=wax._lattice_probe(310, .5, sizes), W=wax._lattice_probe(310, .125, (1, 1)))
            result = thermal.activity.solvent_contrast(**args, probes=probes)
            ratio = sizes[0]/(.5*sum(sizes))
            exact = R*310*(log(.125/.5)-log(ratio)-1+ratio)
            lo, hi = result["delta_mu_J_mol"]
            self.assertLess(lo, exact)
            self.assertGreater(hi, exact)
            self.assertEqual(result["ordering"], "excluded")
        for bad in [dict(C=probes["W"], W=probes["C"]), dict(probes, C=wax._lattice_probe(310, .6, sizes)),
                    dict(probes, C=dict(probes["C"], cells=[]))]:
            with self.assertRaises(DomainError):
                thermal.activity.solvent_contrast(**args, probes=bad)

    def test_same_composition_from_counted_cells_can_decide_either_way_or_neither(self):
        def probe(u):
            n = 64
            cells = [dict(counts=[a, n-a], states=[dict(volume_A3=100*n, energy_eV=u*a*(n-a)/n,
                          degeneracy=comb(n, a))]) for a in (0, 15, 16, 17, n)]
            return dict(x_first=.25, cells=cells)

        for u, answer in [(-.01, "consistent"), (.01, "excluded"), (0, "unresolved")]:
            out = thermal.activity.solvent_contrast(**self.state(),
                                                    probes=dict(C=probe(min(u, 0)), W=probe(min(-u, 0))))
            self.assertEqual(out["ordering"], answer)
            self.assertEqual(out["excess_mu_warm_minus_cold_J_mol_strict_lower"], 0)
            lo, hi = out["delta_mu_J_mol"]
            self.assertLess(lo, -.75**2*u*96485.33212331)
            self.assertGreater(hi, -.75**2*u*96485.33212331)


class InsertionOrder(unittest.TestCase):
    def experiment(self):
        return dict(solute="X", pressure_Pa=101300,
                    anchors={"a": dict(solvent="A", x_solute=[.125]*2, temperature_K=[290, 291]),
                             "b": dict(solvent="B", x_solute=[.125]*2, temperature_K=[320, 321])},
                    mixtures={"m": dict(x_solute=[.03125]*2, temperature_K=[300, 301],
                                        binary=["a", "b"], first_share=[.5]*2)})

    def test_one_anchor_alone_can_exclude_any_positive_fusion_path(self):
        args = self.experiment()
        out = thermal.estimate(dict(operation="insertion_order", inputs=args))
        self.assertEqual((out["colour"], out["admitted"], out["grants"]), ("Estimated", False, []))
        self.assertEqual(out["ordered_pairs"], 2)
        self.assertTrue(out["excluded"])
        witness, = out["conflicts"]
        self.assertEqual(witness, dict(cold="a", warm="m", gap_K_lower=9, cold_over_warm_upper=.5,
                                       relative_change_required_above=.5))
        row = args["mixtures"]["m"]
        row.update(binary=["b", "a"], first_share=[.25, .5])
        self.assertEqual(thermal.activity.insertion_order(**args), out)
        row["first_share"] = [.5, .75]
        tied = thermal.activity.insertion_order(**args)
        self.assertTrue(tied["excluded"])
        self.assertEqual(tied["conflicts"][0]["cold_over_warm_upper"], 1)
        row["x_solute"] = [.03125, .04]
        self.assertFalse(thermal.activity.insertion_order(**args)["excluded"])
        row["x_solute"] = [.03125]*2
        row["temperature_K"] = [291, 301]
        self.assertFalse(thermal.activity.insertion_order(**args)["excluded"])

    def test_joint_comparison_keeps_shared_anchors_and_bounds_both_corrections(self):
        args = self.experiment()
        for row in args["anchors"].values():
            row["temperature_K"] = [280, 325]
        mix = args["mixtures"]
        mix["n"] = dict(mix["m"], temperature_K=[310, 311], x_solute=[.015625]*2)
        out = thermal.activity.insertion_order(**args)
        self.assertEqual(out["ordered_pairs"], 1)
        witness, = out["conflicts"]
        self.assertEqual((witness["cold"], witness["warm"]), ("m", "n"))
        self.assertEqual(witness["cold_over_warm_upper"], .5)
        self.assertLessEqual(Fraction(witness["relative_change_required_above"]), Fraction(1, 3))
        self.assertAlmostEqual(witness["relative_change_required_above"], 1/3)
        mix["n"]["first_share"] = [.125, .875]
        self.assertFalse(thermal.activity.insertion_order(**args)["excluded"])

    def test_tied_anchor_temperatures_and_unbounded_prefixes(self):
        ratio = thermal.activity._insertion_ratio
        single = {"a": Fraction(1)}
        other = {"b": Fraction(2)}
        self.assertEqual(ratio(single, other, {"a": [2, 2], "b": [2, 2]}), Fraction(1, 2))
        self.assertIsNone(ratio(single, other, {"a": [1, 2], "b": [2, 3]}))
        self.assertEqual(ratio(single, other, {"a": [2, 4], "b": [1, 2]}), Fraction(1, 2))

    def test_feasible_controls_and_identity_refusals(self):
        args = self.experiment()
        row = args["mixtures"]["m"]
        # Y(290)=4, Y(300)=2.5, Y(320)=1 with equal x and solvent weights.
        row["x_solute"] = [.125]*2
        self.assertFalse(thermal.activity.insertion_order(**args)["excluded"])
        for extra in [dict(binary=["a", "a"]), dict(binary=["a", "c"]), dict(first_share=[0, .8]),
                      dict(temperature_K=[310, 300]), dict(x_solute=[True, 1]), dict(extra=0)]:
            with self.subTest(extra=extra), self.assertRaises(DomainError):
                thermal.activity.insertion_order(**(args | dict(mixtures={"m": row | extra})))
        for field in [dict(pressure_Pa=False), dict(solute="A"), dict(mixtures={"a": row})]:
            with self.assertRaises(DomainError):
                thermal.activity.insertion_order(**(args | field))
        args["anchors"]["b"]["solvent"] = "A"
        with self.assertRaises(DomainError):
            thermal.activity.insertion_order(**args)


class Ternary(unittest.TestCase):
    def test_uncertainty_extremes_and_weight_reversal(self):
        for a, b in [((3, 4), (1, 2)), ((2, 3), (2, 3)), ((2, 5), (3, 4)), ((2, 5), (3, 5))]:
            for target in [(1, 1), (2, 2), (2, 3), (4, 5), (6, 6)]:
                for first, second in ((a, b), (b, a)):
                    interval = ternary._weight_range(*[tuple(map(Fraction, v)) for v in (first, second, target)])
                    for i in range(33):
                        z = Fraction(i, 32)
                        low, high = [z*x+(1-z)*y for x, y in zip(first, second, strict=True)]
                        self.assertEqual(interval is not None and interval[0] <= z <= interval[1],
                                         low <= target[1] and high >= target[0])
        card = dict(tm=330, h=15000, transitions=STEPS)
        for t in (300, 305, 310, 315, 330):
            lo, hi = ternary._inverse_gamma(card, .125, [t, t])
            self.assertLessEqual(lo, hi)
            self.assertAlmostEqual(float(lo), exp(-ternary.binary_shift(card, .125, t)))
            self.assertAlmostEqual(float(lo), float(hi))

    def test_invalid_site_inventory_and_mass_normalization(self):
        for n in [True, 0, -1, 1.2]:
            with self.assertRaises(DomainError):
                trial.Sites([dict(sites=n)])
        with self.assertRaises(DomainError):
            trial.Sites([dict(sites=1)]).log_gamma([0], None)
        with self.assertRaises(DomainError):
            ternary.fractions(.2, .5, [1, 0, 2])
        with self.assertRaises(DomainError):
            ternary.transfer(1.01, 0, 0)

    def test_solvent_ratio_is_on_wax_free_basis_and_swap_invariant(self):
        xs = ternary.fractions(.25, .5, (200, 100, 50))
        self.assertEqual([round(10*x) for x in xs], [1, 3, 6])
        for z in (.1, .3, .5, 1.):
            a, b = ternary.transfer(z, log(.25), log(4))
            self.assertAlmostEqual(exp(-a), 4*z+.25*(1-z))
            self.assertAlmostEqual(exp(b), .25**z*4**(1-z))
            self.assertLessEqual(a, b+1e-12)
            for u, v in zip((a, b), ternary.transfer(1-z, log(4), log(.25)), strict=True):
                self.assertAlmostEqual(u, v)
        for bad in [(.1, True), (.5, 1), (0, .5), (.2, -.1)]:
            with self.assertRaises(DomainError):
                ternary.fractions(*bad, (200, 100, 50))

    def test_binary_shift_round_trip_and_ternary_response_mask(self):
        card = dict(tm=330, h=15000, transitions=STEPS)
        for t in (270, 305, 308, 315, 319):
            shift = ternary.binary_shift(card, .04, t)
            self.assertAlmostEqual(trial.saturation(card, log(.04)+shift), t)
        def group(n):
            return dict(Component=[{}]*n, PhaseID=["label"], NumValues=[dict(PropertyValue=[1])])
        doc = dict(Citation=dict(sDOI=wax.DOI), PureOrMixtureData=[group(2), group(3)])
        triple, pair = ternary.mask(doc)["PureOrMixtureData"]
        self.assertNotIn("PropertyValue", triple["NumValues"][0])
        self.assertNotIn("PhaseID", triple)
        self.assertEqual(pair, group(2))
        self.assertEqual(doc["PureOrMixtureData"][1], group(3))


class TransferHeat(unittest.TestCase):
    def test_integral_and_partial_solution_heats_are_distinct(self):
        # A substituted ring carbon has a different area from a protonated one.
        params = dict(subgroups={"ACH": ["3", 1, 1], "AC": ["3", .85, .72],
                                 "CH3": ["1", 1, 1], "CH2": ["1", 1, 1]},
                      interaction_K={"1": {"3": 200}, "3": {"1": 90}})
        mass = heat.SOLVENTS[9][2]
        b = .07
        with self.assertRaisesRegex(DomainError, "unstable liquid tangent"):
            heat.heats(4, 9, b, params)
        params["interaction_K"] = {"1": {"3": 22}, "3": {"1": 10}}
        x = b/(b+1000/mass)
        data = dict(counts=[{"ACH": 10, "AC": 2}, {"CH3": 2, "CH2": 5}], **params)
        bulk = thermal.activity.Mixture(**data)

        def integral(t, moles):
            fraction = moles/(1+moles)
            return (1+moles)*bulk.at(t)([fraction, 1-fraction])[0]/t

        def derivative(f, v, h):
            return (f(v-2*h)-8*f(v-h)+8*f(v+h)-f(v+2*h))/(12*h)

        def enthalpy(moles):
            return -heat.T**2*derivative(lambda t: integral(t, moles), heat.T, .1)/1000

        moles = x/(1-x)
        out = heat.heats(4, 9, b, params)
        self.assertAlmostEqual(out["integral"], enthalpy(moles)/moles, delta=1e-7)
        self.assertAlmostEqual(out["partial"], derivative(enthalpy, moles, .0001), delta=1e-6)
        self.assertGreater(abs(out["integral"]-out["partial"]), .001)
        self.assertAlmostEqual(heat.heats(4, 1, b, params)["integral"], 0)
        self.assertEqual(heat.heats(5, 9, b, params), heat.heats(6, 9, b, params))

    def test_solute_specific_crystal_offsets_cancel_and_no_repair_by_partial_control(self):
        def reading(v):
            g = dict(Property=[dict(nPropNumber=1, CombinedUncertainty=dict(nCombUncertLevOfConfid=95))])
            value = dict(nPropNumber=1, nPropValue=v, CombinedUncertainty=dict(nCombExpandUncertValue=Decimal(".125")))
            return .1, (g, dict(PropertyValue=[value]))

        def scores(shift):
            data = {(i, j, r): reading(i*shift+(2 if j == 9 else 0)) for i in heat.SOLUTES
                    for j in heat.SOLVENTS for r in range(1, 4)}
            return heat.metrics(predictions, data)

        predictions = [dict(key=[i, r], kJ_mol=dict(ideal=0, integral=2.25, partial=2))
                       for i in heat.SOLUTES for r in range(1, 4)]
        self.assertEqual(scores(10), scores(-5))
        self.assertEqual(scores(10)["integral"]["in_difference_band"], 9)
        self.assertTrue(scores(10)["integral"]["passed"])
        for p in predictions[:2]:
            p["kJ_mol"]["integral"] = 3.01
        self.assertFalse(scores(10)["integral"]["passed"])
        self.assertEqual(scores(10)["partial"]["within_1_kJ_mol"], 9)


class SolubilityTrial(unittest.TestCase):
    def test_mask_omits_all_outcomes_and_rejects_relabelled_solvents(self):
        def group(n, size):
            var = dict(VariableType=dict(eComponentComposition="Mole fraction"), RegNum=dict(nOrgNum=1))
            method = dict(PropertyGroup=dict(Transition=dict(ePropName=trial.SLE)))
            return dict(Component=[dict(RegNum=dict(nOrgNum=i)) for i in (n-1, 1)],
                        nPureOrMixtureDataNumber=n, PhaseID="hidden",
                        Constraint=[dict(nConstraintValue=101, ConstraintID=dict(
                            ConstraintType=dict(ePressure="Pressure, kPa")))],
                        Variable=[dict(nVarNumber=1, VariableID=var, VarPhaseID=dict(eVarPhase="Liquid"))],
                        Property=[{"Property-MethodID": method, "PropPhaseID": "hidden"}],
                        NumValues=[dict(VariableValue=[dict(nVarNumber=1, nVarValue=i/100)], PropertyValue="hidden")
                                   for i in range(1, size+1)])

        doc = dict(Citation="hidden", Compound=[dict(RegNum=dict(nOrgNum=i), sStandardInChIKey=k+"-UHFFFAOYSA-N")
                                                for i, (_, k, _, _) in plan.SPECIES.items()],
                   PureOrMixtureData=[dict(Component=[1], NumValues="hidden"),
                                      *(group(i, n) for i, n in plan.SIZES.items())])
        masked = plan.mask(doc)
        self.assertNotIn(b"hidden", trial.encode(masked))
        self.assertEqual(list(plan.rows(doc)), list(plan.rows(masked)))
        self.assertEqual(len(plan.rows(masked)), 87)
        masked["Compound"][1]["sStandardInChIKey"] = masked["Compound"][2]["sStandardInChIKey"]
        with self.assertRaises(DomainError):
            plan.rows(masked)
        with self.assertRaises(DomainError):
            solvent.locked(masked, solvent.INPUTS)

    def test_refusals_are_misses_and_pooled_mae_cannot_override_solvent_weighting(self):
        rows = [dict(group=n, target=300, band=[299, 301], refusals={},
                     K=dict(ideal=303.5, sites=302, unifac=303, frozen_gamma=301, secondary=303))
                for n, count in plan.SIZES.items() for _ in range(count)]
        self.assertTrue(solvent.summarize(rows)["unifac"]["passed"])
        del rows[0]["K"]["unifac"]
        rows[0]["refusals"]["unifac"] = dict(cause="unresolved")
        for row in rows:
            row["K"]["secondary"] = 318 if row["group"] == 5 else 300
        results = solvent.summarize(rows)
        self.assertEqual(results["unifac"]["within_3_K"], 86)
        self.assertIsNone(results["unifac"]["equal_solvent_MAE_K"])
        self.assertFalse(results["unifac"]["passed"])
        self.assertLess(results["secondary"]["covered_MAE_K"], 3)
        self.assertEqual(results["secondary"]["within_3_K"], 75)
        self.assertFalse(results["secondary"]["passed"])

    def test_fixed_bath_strict_bands_and_reversal(self):
        params = dict(subgroups={"ACH": ["3", 1, 1], "AC": ["3", 1, 1], "ACCH3": ["4", 1, 1]},
                      interaction_K={"3": {"4": 0}, "4": {"3": 0}})
        rows = [dict(group=5, x=x, band=b) for x, b in [(.2, [301, 302]), (.45, [298, 300]), (.6, [295, 298])]]
        result = solvent.common_bath(rows, 300, params)["bounds"]["ideal"]
        self.assertEqual((result["warm"], result["cold"]), (1, 1))
        self.assertFalse(result["compatible"])
        self.assertAlmostEqual(result["conflict_J_mol"], R*300*log(3))
        self.assertIsNone(solvent.common_bath(rows, 310, params)["bounds"]["ideal"]["compatible"])


class Sources(unittest.TestCase):
    @staticmethod
    def event(cold, warm, name, center):
        field = {"nPropNumber": 1, "PropPhaseID": dict(ePropPhase=cold),
                 "Property-MethodID": dict(PropertyGroup=dict(PhaseTransition=dict(ePropName=name))),
                 "CombinedUncertainty": dict(nCombUncertLevOfConfid=95)}
        value = dict(nPropNumber=1, nPropValue=Decimal(center),
                     CombinedUncertainty=dict(nCombExpandUncertValue=Decimal(".05")))
        return dict(PhaseID=[dict(ePhase=p) for p in (warm, "Air at 1 atmosphere", cold)],
                    Property=[field], NumValues=[dict(PropertyValue=[value])])

    def test_edge_join_ignores_source_order_and_refuses_missing_or_ambiguous_links(self):
        groups = []
        for cold, warm, t, h in [("A", "Liquid", "330", "15"), ("B", "Crystal A", "315", "12"),
                                 ("C", "Crystal B", "305", "8")]:
            groups.append(self.event("Crystal "+cold, warm, "Triple point temperature, K", t))
            groups.append(self.event("Crystal "+cold, warm, trial.HEAT, h))
        _, steps, bands = physics.pure_path(groups[::-1])
        self.assertEqual(steps, STEPS)
        self.assertEqual(bands["fusion_J_mol"], [14950, 15050])
        for bad in [groups[1:], groups[:2]+groups[4:], groups+groups[2:4], groups[:-1]]:
            with self.assertRaises(DomainError):
                physics.pure_path(bad)

    def test_mass_to_moles_and_masked_pressure(self):
        var = dict(VariableType=dict(eComponentComposition="Mass fraction"), RegNum=dict(nOrgNum=14))
        group = dict(Variable=[dict(nVarNumber=1, VariableID=var, VarPhaseID=dict(eVarPhase="Liquid"))],
                     Constraint=[dict(nConstraintValue=Decimal("101.3"),
                                      ConstraintID=dict(ConstraintType=dict(ePressure="Pressure, kPa")))])
        point = dict(VariableValue=[dict(nVarNumber=1, nVarValue=Decimal(".1"))])
        self.assertEqual(wax.coordinates(group, point, 14), .1)
        args = dict(cards={"14": dict(tm=330, h=15000, sites=36, transitions=STEPS)},
                    conditions=[dict(formula="C7H16", w=.1, wax=14, solvent=8)])
        p, = wax.predict(args)["forecasts"]
        self.assertAlmostEqual(p["x"], 100.205/(100.205+9*506.988))
        self.assertGreater(p["ideal"], p["single_ideal"])
        self.assertNotIn("linear", p)
        for value in ("Mole fraction", "Volume fraction"):
            var["VariableType"]["eComponentComposition"] = value
            with self.assertRaises(DomainError):
                wax.coordinates(group, point, 14)

    def test_wax_pass_criteria_cannot_select_the_better_model_or_drop_misses(self):
        good = dict(ideal=300, single_ideal=304, sites=300, single_sites=304, high=330, linear=250)
        records = [(good, 300)]*13
        for n, passed in [(2, True), (3, False)]:
            trial_records = [(dict(good, ideal=304), 300)]*n + records[n:]
            self.assertEqual(wax.metrics(trial_records, True)["passes"], passed)
        self.assertFalse(wax.metrics([(dict(good, single_ideal=300), 300)], True)["passes"])


if __name__ == "__main__":
    unittest.main()

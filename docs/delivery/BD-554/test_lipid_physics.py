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
import thermal
import wax_ternary as ternary
import wax_transfer as wax
from thermal_estimates import DomainError, R


def step(t, h):
    return dict(transition_K=t, transition_J_mol=h)


STEPS = [step(315, 12000), step(305, 8000)]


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
        self.assertEqual(thermal.activity.insertion_order(**args)["conflicts"][0]["cold_over_warm_upper"], 1)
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

"""Independent chemical potential identities and end-to-end activity tests."""
from copy import deepcopy
from io import StringIO
import json
from math import comb, exp, log, log1p
from pathlib import Path
import random
import re
import subprocess
import sys
import unittest

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import thermal
from thermal_activity import group_models, group_support
from thermal_estimates import DomainError, R
from test_thermal_phase_curve import branch, pure, request


def run_cli(cmd):
    raw = subprocess.check_output([sys.executable, "-IB", "-Werror", str(HERE/"thermal.py"), "-"],
                                  input=json.dumps(cmd, allow_nan=False), text=True, timeout=10)
    # Require the public reader's finite JSON and unique keys in the response too.
    return thermal.model.mw["document"](StringIO(raw))


def sample(x, lo, hi=None):
    return dict(x_first=x, mixing_G_J_mol=[lo, lo if hi is None else hi])


def liquid(x, **kwargs):
    return dict(operation="liquid_support", inputs=dict(pair=["A", "B"], pressure_Pa=100000,
                                                       T_K=250, x_first=x, **kwargs))


def ideal(x):
    return R*250*(x*log(x)+(1-x)*log(1-x))


def cells(n, *, shift=0):
    # Exact lattice counting, including one state per placement.
    return [dict(counts=[a, n-a], states=[dict(energy_eV=shift*(2*a-n), volume_A3=100*n,
                                              degeneracy=comb(n, a))]) for a in range(n+1)]


def grouped(xs, a=None, b=None):
    req = request(a or pure(), b or pure(2000), xs)
    req.update(operation="group_phase_curve")
    req["inputs"].update(counts={"A": {"CH2": 1}, "B": {"CH3": 1}},
                         parameters=dict(subgroups={k: ["1", 1, 1] for k in ("CH2", "CH3")},
                                         interaction_K={"1": {}}))
    return req


class AlcoholHoldback(unittest.TestCase):
    def test_pair_weighting_missing_rows_and_baseline_tie(self):
        import alcohol_score
        rows, predictions, control = {}, {}, {}
        for group, _, _, n in alcohol_score.trial.SYSTEMS:
            k = str(group)
            rows[k] = [(300, 1)]*(n-1) + [(305, 1)]
            arms = dict(crystal=304 if group == 2 else 300, nearest=310, card=300, one=300, group=300)
            predictions[k] = dict(temperatures_K=arms)
            control[k] = 300
        scored = alcohol_score.score(predictions, control, rows)
        self.assertTrue(scored["passed"])
        primary = scored["scores"]["crystal"]
        self.assertEqual(primary["pairs"]["mae_K"], 4/5)
        self.assertEqual(primary["pairs"]["within_3K"], 4)
        self.assertEqual(primary["rows"]["n"], 62)
        self.assertEqual(primary["rows"]["mae_K"], (8*4+1+4*5)/62)
        self.assertEqual(primary["octanol"]["mae_K"], 2)
        for job in predictions.values():
            job["temperatures_K"]["nearest"] = job["temperatures_K"]["crystal"]
        self.assertFalse(alcohol_score.score(predictions, control, rows)["passed"])
        rows["2"].pop()
        with self.assertRaises(AssertionError):
            alcohol_score.score(predictions, control, rows)


    def test_curve_scoring_keeps_all_compositions_and_both_baselines(self):
        import alcohol_events as events
        jobs, readings = {}, {}
        for group,n in events.score.TRIPLE_COUNTS.items():
            k = str(group)
            xs = [i/(n-1) for i in range(n)]
            readings[k] = [(x,300,1) for x in xs]
            jobs[k] = dict(x_first=xs, ideal=[300]+[304 if k=="1" else 301]*(n-2)+[300],
                           group=[302]*n, chord=[310]*n, invariant=[290]*n)
        result = events.compare(jobs, readings)
        self.assertTrue(result["passed"])
        self.assertEqual(result["all_rows"]["ideal"]["pairs_within_3K"], 4)
        self.assertEqual(result["all_rows"]["ideal"]["pooled"]["n"], 85)
        self.assertEqual(result["interior"]["ideal"]["pooled"]["n"], 75)
        self.assertEqual(result["interior"]["ideal"]["pair_mae_K"], 1.6)
        self.assertEqual(result["all_rows"]["hindsight"]["pair_mae_K"], 0)
        three = deepcopy(jobs)
        three["3"]["ideal"] = [304]*len(readings["3"])
        under = events.compare(three, readings)
        self.assertLess(under["all_rows"]["ideal"]["pair_mae_K"], 3)
        self.assertEqual(under["all_rows"]["ideal"]["pairs_within_3K"], 3)
        self.assertFalse(under["passed"])
        boundary = deepcopy(jobs)
        for row in boundary.values():
            row["ideal"] = [303]*len(row["ideal"])
        self.assertTrue(events.compare(boundary, readings)["passed"])
        boundary["3"]["ideal"][4] = 304
        over = events.compare(boundary, readings)
        self.assertEqual(over["all_rows"]["ideal"]["pairs_within_3K"], 4)
        self.assertFalse(over["passed"])
        for name in ("invariant","chord"):
            tied = deepcopy(jobs)
            for row in tied.values():
                row[name] = row["ideal"]
            self.assertFalse(events.compare(tied, readings)["passed"])
        for error in ("missing","duplicate","permuted"):
            wrong = deepcopy(readings)
            if error == "missing":
                wrong["3"].pop()
            elif error == "duplicate":
                wrong["3"][1] = wrong["3"][0]
            else:
                wrong["3"].reverse()
            with self.assertRaises(AssertionError):
                events.compare(jobs, wrong)


class LiquidusShape(unittest.TestCase):
    @staticmethod
    def request(rows):
        return dict(operation="liquidus_shape", inputs=dict(pair=["A","B"], pressure_Pa=1e5,
            observations=[dict(x_first=x, pressure_Pa=1e5, temperature_K=[lo,hi]) for x,lo,hi in rows]))

    def test_turn_and_three_point_conflict_with_unsorted_input(self):
        curve = run_cli(self.request([(.7,280,281), (0,300,303), (1,285,290), (.2,299,300)]))
        self.assertFalse(curve["curve_excluded"])
        self.assertEqual(curve["turn_after_x_first"], .2)
        self.assertEqual(curve["turn_before_x_first"], 1)
        self.assertEqual(curve["invariant"]["minimum_misses"], 2)
        self.assertFalse(curve["admitted"] or curve["grants"])
        hump = run_cli(self.request([(.5,300,301), (1,274,280), (0,270,272)]))
        self.assertTrue(hump["curve_excluded"])
        self.assertEqual(hump["conflicting_row_indices"], [2,0,1])
        self.assertEqual(hump["minimum_additional_half_width_K"], [10,10])
        self.assertIsNone(hump["turn_after_x_first"])

    def test_equal_fractions_require_one_value_and_touching_is_possible(self):
        rows = [(.4,280,290), (.4,290,298), (1,290,299)]
        self.assertFalse(thermal.estimate(self.request(rows))["curve_excluded"])
        rows[1] = (.4,294,298)
        out = thermal.estimate(self.request(rows))
        self.assertEqual(out["conflicting_row_indices"], [0,1])
        self.assertEqual(out["minimum_additional_half_width_K"], [2,2])

    def test_minimum_extra_width_against_all_turns_and_order_constraints(self):
        rng = random.Random(12288)
        for _ in range(150):
            rows = []
            for j in range(rng.randint(1,14)):
                t = rng.randint(240,340)
                rows.append((rng.randrange(9)/8, t, t+rng.randint(0,10)))
            # For each sample index as the valley, check every ordered pair
            # on either side, including all ties at identical compositions.
            best = 1e6
            for pivot,_,_ in rows:
                gap = max(lo-hi for x,lo,_ in rows for y,_,hi in rows
                          if y <= x <= pivot or pivot <= x <= y)
                best = min(best, gap/2)
            out = thermal.estimate(self.request(rows))
            self.assertEqual(out["minimum_additional_half_width_K"], [max(0,best)]*2)
            self.assertEqual(out["curve_excluded"], best > 0)
            self.assertLessEqual(max(0,best), out["invariant"]["minimum_additional_half_width_K"][0])

    def test_pressure_or_fraction_ambiguity_refuses(self):
        for change in ({"pressure_Pa":1e4},{"x_first":True},{"x_first":1.1},
                       {"temperature_K":[280,270]}, {"feed":.5}):
            cmd = self.request([(.2,250,255)])
            cmd["inputs"]["observations"][0].update(change)
            with self.assertRaises(DomainError):
                thermal.estimate(cmd)


class LiquidStability(unittest.TestCase):
    @staticmethod
    def request(t=200, xs=None):
        def card():
            return dict(pressure_Pa=100000, tm_K=[300,300], fusion_J_mol=[12000,12000],
                        delta_cp_J_mol_K=[0,0])
        return dict(operation="liquid_stability", inputs=dict(pair=["A","B"], pressure_Pa=100000,
                    temperature_interval_K=[t,t], x_first_interval=xs, cards={"A":card(), "B":card()}))

    def test_symmetric_mixture_and_same_phase_functions_through_cli(self):
        cmd = self.request()
        a = run_cli(cmd)
        cmd["inputs"].pop("cards")
        cmd["inputs"]["phases"] = {"A":pure(), "B":pure()}
        b = run_cli(cmd)
        for out in a, b:
            self.assertEqual(out["colour"], "Estimated")
            self.assertFalse(out["admitted"] or out["grants"] or out["pure_endpoint_excluded"])
            self.assertTrue(out["ideal_excluded"])
            self.assertEqual(out["x_first_interval"], [0,1])
            self.assertAlmostEqual(out["excess_G_J_mol_upper"], 200*R*log(2)-4000, places=9)
            self.assertAlmostEqual(out["min_ln_gamma_upper"], log(2)-4000/(200*R))
        # A lower Gibbs energy for a competing crystal strengthens the limit.
        cmd["inputs"]["phases"]["A"]["crystals"]["beta"] = branch(-2000, 0)
        c = thermal.estimate(cmd)
        self.assertLess(c["excess_G_J_mol_upper"], b["excess_G_J_mol_upper"])

    def test_component_constraint_can_exclude_ideality_before_total_energy_does(self):
        # At 270 K, saturation is about 0.586 for both. A 60% liquid
        # already exceeds one saturation activity, even though the
        # ideal liquid lies below the straight pure-solid tie line.
        free = thermal.estimate(self.request(270))
        self.assertFalse(free["ideal_excluded"])
        for xs in ([.6,.7], [.3,.4]):
            out = thermal.estimate(self.request(270, xs))
            self.assertTrue(out["ideal_excluded"])
            self.assertGreater(out["excess_G_J_mol_upper"], 0)
            self.assertAlmostEqual(out["min_ln_gamma_upper"], -1200/(270*R)-log(.6))
            entropy = -.6*log(.6)-.4*log(.4)
            self.assertAlmostEqual(out["excess_G_J_mol_upper"], 270*R*entropy-1200)
            self.assertEqual(out["single_pure_drop_J_mol_lower"], {"A":0, "B":0})

    def test_alternative_pure_drops_restore_unit_saturation_only_one_at_a_time(self):
        cmd = self.request()
        cmd["inputs"]["cards"]["B"]["fusion_J_mol"] = [27000,27000]
        out = thermal.estimate(cmd)
        drops = out["single_pure_drop_J_mol_lower"]
        self.assertGreater(drops["B"], drops["A"])
        # At 200 K the pure G differences are exactly 4000 and 9000 J/mol.
        for i, name in enumerate(("A","B")):
            gaps = [4000,9000]
            gaps[i] -= drops[name]
            self.assertAlmostEqual(sum(exp(-g/(200*R)) for g in gaps), 1, places=13)
        cmd["inputs"]["pair"].reverse()
        self.assertEqual(thermal.estimate(cmd)["single_pure_drop_J_mol_lower"], drops)

    def test_post_reveal_row_counts_and_unknown_liquid_composition(self):
        from alcohol_stability import evaluate, trial
        cmd = self.request()
        for card in cmd["inputs"]["cards"].values():
            card["pressure_Pa"] = trial.P
        # The common ideal eutectic lies strictly between 261 and 263 K.
        t = 12000/(40+R*log(2))
        rows = [(t-5,1), (t-2,1), (t-.5,1), (t+6,1)]
        out = evaluate(["A","B"], cmd["inputs"]["cards"], rows)
        self.assertEqual(out["n"], 4)
        self.assertEqual(out["reported"]["excluded"], 2)
        self.assertEqual(out["stress"]["excluded"], 1)
        self.assertEqual(out["reported"]["weakest_minimum_J_mol"], 0)
        self.assertAlmostEqual(out["median_minimum_stabilization_J_mol"], 1.25*(40+R*log(2)))
        self.assertEqual(evaluate(["A","B"], cmd["inputs"]["cards"], rows[::-1]), out)

    def test_thermal_curvature_sign_and_reference_do_not_create_a_false_exclusion(self):
        cmd = self.request(250)
        for cp in (80, -40):
            for card in cmd["inputs"]["cards"].values():
                card.update(delta_cp_J_mol_K=[cp,cp])
            out = thermal.estimate(cmd)
            diff = 12000-50*cp-250*(40+cp*log(250/300))
            self.assertAlmostEqual(out["excess_G_J_mol_upper"], 250*R*log(2)-diff)
        # A grid that barely straddles the ideal crossing must be allowed.
        t = 12000/(40+R*log(2))
        cmd = self.request()
        cmd["inputs"]["temperature_interval_K"] = [t-1.e-9,t+1.e-9]
        self.assertFalse(thermal.estimate(cmd)["ideal_excluded"])

    def test_endpoint_and_extreme_dilution(self):
        for x in [0, 1, 5e-324, 1-2**-53]:
            out = thermal.estimate(self.request(200, [x,x]))
            self.assertEqual(out["pure_endpoint_excluded"], x in (0,1))
            self.assertAlmostEqual(out["excess_G_J_mol_upper"], -4000)
        cmd = self.request(200)
        cmd["inputs"]["cards"]["A"]["fusion_J_mol"] = [1e9]*2
        self.assertAlmostEqual(thermal.estimate(cmd)["excess_G_J_mol_upper"], -4000)
        # Both pure liquids are stable. No gamma > 1 can be required.
        self.assertEqual(thermal.estimate(self.request(350, [1,1]))["min_ln_gamma_upper"], 0)

    def test_widening_pure_and_temperature_inputs_uses_the_permissive_extreme(self):
        cmd = self.request(249)
        before = thermal.estimate(cmd)
        cmd["inputs"]["temperature_interval_K"] = [235,250]
        for card in cmd["inputs"]["cards"].values():
            card.update(tm_K=[299,301], fusion_J_mol=[11900,12200], delta_cp_J_mol_K=[-20,40])
        out = thermal.estimate(cmd)
        self.assertGreater(out["excess_G_J_mol_upper"], before["excess_G_J_mol_upper"])
        # Independent evaluation via H(T) - T*S(T).
        gap = (11900-40*49) - 250*(11900/299 + 40*log(250/299))
        self.assertAlmostEqual(out["excess_G_J_mol_upper"], (250*R*log(2)-gap)*235/250)
        self.assertAlmostEqual(out["min_ln_gamma_upper"], log(2)-gap/(250*R))

    def test_upper_melting_endpoint_can_restore_ideal_liquid(self):
        cmd = self.request(200)
        for card in cmd["inputs"]["cards"].values():
            card.update(tm_K=[300,350], fusion_J_mol=[6000,6000], delta_cp_J_mol_K=[39,39])
        # Fusion heat at 200 K stays positive even for the high anchor.
        # H(T) - T S(T) is smallest at 350 K, not at the lower anchor.
        expected = 200*R*log(2) - (150-200*(6000/350+39*log(200/350)))
        self.assertGreater(expected, 0)
        out = run_cli(cmd)
        self.assertFalse(out["ideal_excluded"])
        self.assertAlmostEqual(out["excess_G_J_mol_upper"], expected)
        self.assertEqual(out["single_pure_drop_J_mol_lower"], {"A":0,"B":0})
        for card in cmd["inputs"]["cards"].values():
            card["tm_K"] = [300,300]
        self.assertTrue(thermal.estimate(cmd)["ideal_excluded"])

    def test_card_intervals_cover_both_anchors_and_interior_extrema(self):
        rng = random.Random(784)
        for _ in range(80):
            low = rng.uniform(220,280)
            high = rng.uniform(310,370)
            h = rng.uniform(4500,14000)
            cap = rng.uniform(-.8,.999)*(h/(high-200))
            cmd = self.request(200)
            for card in cmd["inputs"]["cards"].values():
                card.update(tm_K=[low,high], fusion_J_mol=[h,h+500], delta_cp_J_mol_K=[cap-10,cap])
            bound = thermal.estimate(cmd)["excess_G_J_mol_upper"]
            possible = []
            for j in range(31):
                m = low+(high-low)*j/30
                heat = h+cap*(200-m)
                entropy = h/m+cap*log(200/m)
                possible.append(200*(R*log(2)+entropy)-heat)
            self.assertAlmostEqual(bound, max(possible), places=8)

    def test_bounds_against_direct_energy_and_activity_over_assay_grids(self):
        rng = random.Random(173)
        for _ in range(100):
            t = rng.uniform(231,270)
            lo, hi = sorted(rng.uniform(.01,.99) for _ in range(2))
            cmd = self.request(t, [lo,hi])
            drives = []
            for card in cmd["inputs"]["cards"].values():
                m, h, cp = rng.uniform(275,345), rng.uniform(14000,40000), rng.uniform(-65,85)
                card.update(tm_K=[m,m], fusion_J_mol=[h,h], delta_cp_J_mol_K=[cp,cp])
                drives.append(h+cp*(t-m)-t*(h/m+cp*log(t/m)))
            out = thermal.estimate(cmd)
            energies, partials = [], []
            for j in range(401):
                x = lo+(hi-lo)*j/400
                a, b = drives[0]+R*t*log(x), drives[1]+R*t*log1p(-x)
                energies.append(-x*a-(1-x)*b)
                partials.append(-max(a,b)/(R*t))
            # The analytic upper limits dominate the sampled maxima.
            # Bound discretization using f'' <= RT/min(x(1-x)).
            step = (hi-lo)/400
            excess = out["excess_G_J_mol_upper"]-max(energies)
            activity = out["min_ln_gamma_upper"]-max(partials)
            self.assertGreaterEqual(min(excess,activity), -1e-9)
            self.assertLessEqual(excess, R*t*step**2/(8*min(lo*(1-lo),hi*(1-hi)))+1e-9)
            self.assertLessEqual(activity, step/min(lo,1-hi)+1e-9)

    def test_ambiguous_models_units_and_inconsistent_pressure_refuse(self):
        for wrong in (dict(x_first_interval=[-.1,1]), dict(x_first_interval=[.4,.3]),
                      dict(temperature_interval_K=[True, 200]), dict(pressure_Pa=100),
                      dict(pair=["B","B"]), dict(phases={"A":pure(), "B":pure()})):
            cmd = self.request()
            cmd["inputs"].update(wrong)
            with self.assertRaises(DomainError):
                thermal.estimate(cmd)
        for field, value in (("delta_cp_J_mol_K", [120,120]), ("fusion_J_mol", [10,9]),
                             ("tm_K", [0,300]), ("pressure_Pa", 101325)):
            cmd = self.request()
            cmd["inputs"]["cards"]["B"][field] = value
            with self.assertRaises(DomainError):
                thermal.estimate(cmd)


class GroupStability(unittest.TestCase):
    @staticmethod
    def request(xs=None):
        cmd = LiquidStability.request(xs=xs)
        options = grouped([.5])["inputs"]
        cmd["inputs"].update(counts=options["counts"], parameters=options["parameters"])
        return cmd

    def test_equal_volume_and_asymmetric_entropy_through_cli(self):
        cmd = self.request()
        out = run_cli(cmd)
        self.assertTrue(out["group_stability"]["excluded"])
        self.assertAlmostEqual(out["group_stability"]["gap_J_mol_lower"], -out["excess_G_J_mol_upper"])
        self.assertFalse(out["admitted"] or out["grants"])
        args = cmd["inputs"]
        args["counts"]["B"] = {"CH2":4}
        for card in args["cards"].values():
            card["fusion_J_mol"] = [3600,3600]
        out = run_cli(cmd)
        self.assertTrue(out["ideal_excluded"])
        self.assertFalse(out["group_stability"]["excluded"])
        # One main group, Q proportional to R. Size is the entire excess term.
        for left, right, minimum in [(0,.1,.1), (.9,1,.9), (0,0,0), (1,1,1)]:
            args["x_first_interval"] = [left,right]
            x = minimum
            v = x+4*(1-x)
            g = 1200 + R*200*sum(y*log(z*y/v) for y,z in ((x,1),(1-x,4)) if y)
            bound = thermal.estimate(cmd)["group_stability"]
            self.assertTrue(bound["excluded"])
            self.assertAlmostEqual(bound["gap_J_mol_lower"], g)

    def test_unequal_volume_interior_minimum_against_stationary_solution(self):
        # Construct chemical potential differences that put the exact
        # minimum at x. The nonnegative surface and interaction terms vanish.
        for x in (.01, .25, .5, .87, .999):
            cmd = self.request()
            args = cmd["inputs"]
            args["counts"]["B"] = {"CH2":4}
            v = x+4*(1-x)
            delta = log(4*(1-x)/x) - 3/v
            args["cards"]["A"]["fusion_J_mol"] = [600*R*(12+delta)]*2
            args["cards"]["B"]["fusion_J_mol"] = [600*R*12]*2
            out = thermal.estimate(cmd)
            expected = R*200*(12+x*delta+x*log(x/v)+(1-x)*log(4*(1-x)/v))
            self.assertAlmostEqual(out["group_stability"]["gap_J_mol_lower"], expected, places=8)

    def test_floor_against_full_energies_for_different_surface_and_volume_fractions(self):
        rng = random.Random(47200)
        for _ in range(45):
            left, right = rng.uniform(.01,.45), rng.uniform(.55,.99)
            cmd = self.request([left,right])
            args = cmd["inputs"]
            args["counts"] = {"A":{"CH2":rng.randint(1,10),"OH":1}, "B":{"CH2":rng.randint(1,10)}}
            args["parameters"] = dict(subgroups={"CH2":["1",.7,1.1], "OH":["5",1.1,.5]},
                interaction_K={"1":{"5":rng.uniform(0,1200)}, "5":{"1":rng.uniform(0,1200)}})
            args["temperature_interval_K"] = [200,220]
            bound = thermal.estimate(cmd)["group_stability"]
            self.assertTrue(bound["excluded"])
            models = group_models(args["pair"], args["counts"], args["parameters"])
            for t in (200,211,220):
                mixture = models[1].at(t)
                for j in range(51):
                    x = left + (right-left)*j/50
                    g = (12000*(1-t/300) + R*t*(x*log(x)+(1-x)*log1p(-x)) + mixture([x,1-x])[0])
                    self.assertLessEqual(bound["gap_J_mol_lower"], g+1e-9)
            args.update(pair=["B","A"], x_first_interval=[1-right,1-left])
            swapped = thermal.estimate(cmd)["group_stability"]
            self.assertAlmostEqual(bound["gap_J_mol_lower"], swapped["gap_J_mol_lower"])

    def test_uncovered_interactions_and_missing_data_refuse(self):
        for change in ("negative","third","counts","parameters"):
            cmd = self.request()
            args = cmd["inputs"]
            args["counts"]["A"].update(OH=1)
            p = args["parameters"]
            p["subgroups"].update(OH=["5",1,1])
            p["interaction_K"] = {"1":{"5":0}, "5":{"1":0}}
            if change == "negative":
                p["interaction_K"]["1"]["5"] = -1
            elif change == "third":
                args["counts"]["B"].update(ACH=1)
                p["subgroups"].update(ACH=["3",1,1])
                p["interaction_K"] = {i:{j:10 for j in "135" if j != i} for i in "135"}
            else:
                del args[change]
            with self.assertRaises(DomainError):
                thermal.estimate(cmd)


class Polymorphs(unittest.TestCase):
    @staticmethod
    def card(t, h, cp=0):
        return dict(pressure_Pa=100000, tm_K=[t,t], fusion_J_mol=[h,h], delta_cp_J_mol_K=[cp,cp])

    @classmethod
    def cycle(cls):
        # Common liquid reference. The two fusion Gibbs energies are
        # 18000 - 60 T and 12800 - 40 T. They cross at 260 K.
        return dict(operation="transition_cycle", inputs=dict(smiles="O", pressure_Pa=100000,
                    forms={"a":cls.card(300,18000), "b":cls.card(320,12800)},
                    transition=dict(initial="a", final="b", pressure_Pa=100000,
                                    temperature_K=[260,260], enthalpy_J_mol=[5200,5200])))

    def test_stable_and_metastable_crossings_both_close_the_cycle(self):
        cmd = self.cycle()
        stable = run_cli(cmd)
        cmd["inputs"]["forms"]["b"] = self.card(290,11600)
        cmd["inputs"]["transition"].update(temperature_K=[320,320], enthalpy_J_mol=[6400,6400])
        metastable = run_cli(cmd)
        for out in stable, metastable:
            self.assertEqual(out["colour"], "Estimated")
            self.assertFalse(out["admitted"] or out["grants"])
            self.assertEqual(out["enthalpy_residual_J_mol"], [0,0])
            self.assertEqual(out["final_minus_initial_G_J_mol"], [0,0])
            self.assertFalse(out["gibbs_equality_excluded"] or out["heat_closure_excluded"])
        self.assertEqual(stable["liquid_below"], [])
        self.assertEqual(metastable["liquid_below"], ["a","b"])
        self.assertEqual(metastable["ordering_extra_half_width_K"], [15,15])
        self.assertEqual(metastable["fusion_G_J_mol"]["a"], [-1200,-1200])

    def test_separate_gibbs_and_heat_failures_and_direction(self):
        cmd = self.cycle()
        tr = cmd["inputs"]["transition"]
        tr["temperature_K"] = [265,270]
        out = thermal.estimate(cmd)
        self.assertTrue(out["gibbs_equality_excluded"])
        self.assertFalse(out["heat_closure_excluded"])
        self.assertTrue(out["final_minus_initial_G_J_mol"][1] < 0)
        tr.update(temperature_K=[260,260], enthalpy_J_mol=[5250,5300])
        out = thermal.estimate(cmd)
        self.assertFalse(out["gibbs_equality_excluded"])
        self.assertTrue(out["heat_closure_excluded"])
        self.assertEqual(out["enthalpy_residual_J_mol"], [-100,-50])
        self.assertEqual(out["required_abs_delta_cp_J_mol_K_lower"], .5)
        tr.update(initial="b", final="a")
        self.assertEqual(thermal.estimate(cmd)["enthalpy_residual_J_mol"], [-10500,-10450])

    def test_same_temperature_no_capacity_change_can_rescue_heat(self):
        cmd = self.cycle()
        cmd["inputs"]["forms"]["b"]["tm_K"] = [300,300]
        cmd["inputs"]["transition"].update(temperature_K=[300,300], enthalpy_J_mol=[5000,5000])
        out = thermal.estimate(cmd)
        self.assertIsNone(out["required_abs_delta_cp_J_mol_K_lower"])
        self.assertTrue(out["zero_span_heat_conflict"])
        self.assertEqual(out["liquid_below"], [])
        self.assertFalse(out["gibbs_equality_excluded"])

    def test_heat_transport_uses_different_reference_temperatures(self):
        cmd = self.cycle()
        cmd["inputs"]["forms"]["a"]["delta_cp_J_mol_K"] = [50,50]
        cmd["inputs"]["forms"]["b"]["delta_cp_J_mol_K"] = [-20,-20]
        out = thermal.estimate(cmd)
        self.assertEqual(out["enthalpy_residual_J_mol"], [-3200,-3200])
        expected = (16000-260*(60+50*log(260/300))) - (14000-260*(40-20*log(260/320)))
        for bound in out["final_minus_initial_G_J_mol"]:
            self.assertAlmostEqual(bound, expected, places=9)

    def test_mixture_uses_every_competing_crystal_including_ties(self):
        forms = self.cycle()["inputs"]["forms"]
        for t, names in [(250,["a"]), (260,["a","b"]), (275,["b"]), (320,["b"]), (330,[])]:
            cmd = LiquidStability.request(t)
            cards = cmd["inputs"]["cards"]
            cards["A"] = dict(forms=forms)
            out = run_cli(cmd)
            comp = out["form_competition"]["A"]
            self.assertEqual(comp["possible_crystals"], names)
            self.assertEqual(comp["pure_liquid_possible"], t >= 320)
            limits = []
            for card in forms.values():
                cards["A"] = card
                limits.append(thermal.estimate(cmd)["excess_G_J_mol_upper"])
            self.assertEqual(out["excess_G_J_mol_upper"], min(limits))
        cmd["inputs"]["temperature_interval_K"] = [250,275]
        cards["A"] = dict(forms=forms)
        self.assertEqual(thermal.estimate(cmd)["form_competition"]["A"]["possible_crystals"], ["a","b"])
        cmd["inputs"]["temperature_interval_K"] = [265,270]
        self.assertEqual(thermal.estimate(cmd)["form_competition"]["A"]["possible_crystals"], ["b"])

    def test_heat_and_energy_bands_contain_sampled_paths_even_across_fusion(self):
        rng = random.Random(35479)
        for _ in range(60):
            cmd = self.cycle()
            forms = cmd["inputs"]["forms"]
            for p in forms.values():
                m = rng.randint(270,320)
                cp = rng.randint(-50,80)
                p.update(tm_K=[m,m+10], delta_cp_J_mol_K=[cp,cp+10], fusion_J_mol=[14000,16000])
            t = rng.randint(240,330)
            cmd["inputs"]["transition"]["temperature_K"] = [t,t+15]
            out = thermal.estimate(cmd)
            for _ in range(50):
                u = rng.uniform(t,t+15)
                gs, hs = [], []
                for key, p in forms.items():
                    m,h,c = [rng.uniform(*p[k]) for k in ("tm_K","fusion_J_mol","delta_cp_J_mol_K")]
                    hs.append(h+c*(u-m))
                    gs.append(hs[-1]-u*(h/m+c*log(u/m)))
                    low, high = out["fusion_G_J_mol"][key]
                    self.assertTrue(low <= gs[-1] <= high)
                for field, value in (("enthalpy_residual_J_mol",hs[0]-hs[1]-5200),
                                     ("final_minus_initial_G_J_mol",gs[0]-gs[1])):
                    lo, hi = out[field]
                    self.assertTrue(lo <= value <= hi)

    def test_invalid_transitions_and_mixed_pressures_refuse(self):
        for changes in [dict(pressure_Pa=101325), dict(initial="b"), dict(final="unknown"),
                        dict(temperature_K=[251,250]), dict(enthalpy_J_mol=[0,1])]:
            cmd = self.cycle()
            cmd["inputs"]["transition"].update(changes)
            with self.assertRaises(DomainError):
                thermal.estimate(cmd)
        for forms in ({"liquid":self.card(305,15000)}, {}, {"a":self.card(300,1000,20)},
                      {"a":dict(self.card(300,15000), pressure_Pa=102000)}):
            cmd = LiquidStability.request()
            cmd["inputs"]["cards"]["A"] = dict(forms=forms)
            with self.assertRaises(DomainError):
                thermal.estimate(cmd)


class InvariantCheck(unittest.TestCase):
    @staticmethod
    def request(bands):
        rows = [dict(pressure_Pa=1e5, temperature_K=b) for b in bands]
        return dict(operation="invariant_check", inputs=dict(pair=["A","B"], pressure_Pa=1e5, observations=rows))

    def test_tight_gap_and_identified_conflict_through_cli(self):
        bands = [[280, 282], [284, 288], [281, 284], [285, 285], [287, 300]]
        out = run_cli(self.request(bands))
        self.assertEqual(out["conflicting_row_indices"], [4, 0])
        self.assertIsNone(out["common_temperature_K"])
        self.assertEqual(out["minimum_additional_half_width_K"], [2.5, 2.5])
        self.assertEqual(out["minimum_misses"], 3)
        self.assertEqual(out["readings"], 5)
        self.assertFalse(out["admitted"] or out["grants"])
        shifted = [[a+11,b+11] for a,b in reversed(bands)]
        other = thermal.estimate(self.request(shifted))
        self.assertEqual(other["minimum_additional_half_width_K"], [2.5, 2.5])
        self.assertEqual(other["minimum_misses"], 3)

    def test_endpoint_contact_and_tied_readings(self):
        out = thermal.estimate(self.request([[281, 286], [286, 287], [286, 286], [286, 286]]))
        self.assertEqual(out["common_temperature_K"], [286, 286])
        self.assertEqual(out["minimum_misses"], 0)
        self.assertEqual(out["conflicting_row_indices"], [])
        self.assertEqual(out["minimum_additional_half_width_K"], [0, 0])

    def test_compare_with_all_possible_endpoints(self):
        rng = random.Random(124)
        for _ in range(150):
            bands = [sorted(rng.choices(range(251, 263), k=2)) for _ in range(rng.randint(1, 16))]
            out = thermal.estimate(self.request(bands))
            misses = min(sum(not a <= t <= b for a,b in bands) for t in range(251, 263))
            self.assertEqual(out["minimum_misses"], misses)
            gap = max(a-d for a,_ in bands for _,d in bands)
            self.assertEqual(out["minimum_additional_half_width_K"], [max(0,gap/2)]*2)

    def test_bad_intervals_and_mixed_pressure_refuse(self):
        for invalid in [[], [[280, 270]], [[True, 280]], [[1, float("inf")]]]:
            with self.assertRaises(DomainError):
                thermal.estimate(self.request(invalid))
        cmd = self.request([[280, 290]])
        cmd["inputs"]["observations"][0]["pressure_Pa"] += 1
        with self.assertRaises(DomainError):
            thermal.estimate(cmd)


class InvariantBounds(unittest.TestCase):
    def test_published_examples_reproduce_the_stated_limits(self):
        guide = (HERE / "ALCOHOLS.md").read_text(encoding="utf-8")
        # Only the JSON is input. Do not execute the shell in the guide.
        examples = re.findall(r"<<'JSON'\n(.*?)\nJSON", guide, re.S)
        requests = [json.loads(text) for text in examples]
        # Replay the structure example separately. Indexing both stability
        # requests by operation would silently discard the first result.
        graph, = [cmd for cmd in requests if "structures" in cmd["inputs"]]
        self.assertEqual(graph["operation"], "liquid_stability")
        self.assertEqual(graph["inputs"].pop("structures"), {"B": "CCCC", "C": "CO"})
        # Use the guide's standalone substitution. The native test also
        # checks that the graphs yield exactly these group counts.
        graph["inputs"]["counts"] = {"B": {"CH3": 2, "CH2": 2}, "C": {"CH3OH": 1}}
        fine = run_cli(graph)
        self.assertFalse(fine["ideal_excluded"])
        self.assertTrue(fine["group_stability"]["excluded"])
        self.assertGreater(fine["group_stability"]["gap_J_mol_lower"], 62)
        graph["inputs"]["activity_grid"]["x_slices"] = 8
        coarse = run_cli(graph)["group_stability"]
        self.assertFalse(coarse["excluded"])
        self.assertEqual([r["x_first_interval"] for r in coarse["unresolved_regions"]], [[.375, .5], [.5, .625]])
        requests = [cmd for cmd in requests if cmd is not graph]
        self.assertCountEqual([cmd["operation"] for cmd in requests], [
            "invariant_check", "eutectic_bounds", "liquid_stability", "transition_cycle",
            "liquidus_heat_contrast", "liquidus_transfer",
        ])
        answers = {cmd["operation"]: run_cli(cmd) for cmd in requests}
        spread, bounds = answers["invariant_check"], answers["eutectic_bounds"]
        stability, cycle = answers["liquid_stability"], answers["transition_cycle"]
        contrast = answers["liquidus_heat_contrast"]
        transfer = answers["liquidus_transfer"]
        self.assertEqual((transfer["colour"], transfer["admitted"], transfer["grants"]), ("Estimated", False, []))
        self.assertTrue(transfer["ideal"]["excluded"])
        conflict, = transfer["ideal"]["conflicts"]
        self.assertEqual(set(conflict["blockers"]), {"A", "B"})
        self.assertAlmostEqual(conflict["mixed_solid"]["stabilization_J_mol_lower"], R * 260 * log(.75 / .55))
        # The guide promises that all three observations are necessary.
        cmd = next(cmd for cmd in requests if cmd["operation"] == "liquidus_transfer")
        rows = cmd["inputs"]["observations"]
        for i in range(len(rows)):
            with self.subTest(omitted=i):
                pair = cmd["inputs"] | {"observations": rows[:i] + rows[i+1:]}
                self.assertFalse(run_cli(cmd | {"inputs": pair})["ideal"]["excluded"])
        self.assertAlmostEqual(contrast["witnesses"]["A"]["required_delta_cp_J_mol_K_lower"],1737.6165,places=4)
        self.assertIsNone(contrast["witnesses"]["B"])
        self.assertEqual(cycle["fusion_G_J_mol"], {"a":[2400,2400], "b":[2400,2400]})
        self.assertEqual(cycle["enthalpy_residual_J_mol"], [0,0])
        self.assertEqual(cycle["final_minus_initial_G_J_mol"], [0,0])
        self.assertEqual(cycle["liquid_below"], [])
        self.assertAlmostEqual(stability["excess_G_J_mol_upper"], -2847.37, places=2)
        self.assertEqual(spread["minimum_misses"], 1)
        self.assertEqual(spread["minimum_additional_half_width_K"], [1, 1])
        claim, = re.findall(r"target at (\d+) K and (\d+) kJ/mol", guide)
        for value, key in [(int(claim[0]), "tm_K"), (1000*int(claim[1]), "fusion_J_mol")]:
            lo, hi = bounds[key]
            self.assertLessEqual(lo, value)
            self.assertGreaterEqual(hi, value)

    @staticmethod
    def request(width=.000001):
        # Construct two different partners independently from chosen
        # invariants and a known target. No forward solver in this oracle.
        partners, observations = {}, []
        for name, t, tm in [("B", 285, 315), ("C", 265, 310)]:
            x = exp(20000/R*(1/300 - 1/t))
            heat = R*log1p(-x)/(1/tm - 1/t)
            partners[name] = dict(tm_K=[tm, tm], fusion_J_mol=[heat, heat])
            observations.append(dict(partner=name, pressure_Pa=100000, temperature_K=[t-width, t+width]))
        return dict(operation="eutectic_bounds", inputs=dict(target="A", pressure_Pa=100000,
                    tm_K=[150, 500], fusion_J_mol=[1000, 500000], partners=partners, observations=observations))

    def test_two_partners_identify_one_pure_card_via_cli(self):
        cmd = self.request()
        out = run_cli(cmd)
        self.assertFalse(out["excluded"] or out["admitted"] or out["grants"])
        self.assertEqual(out["colour"], "Estimated")
        for key, expected, width in [("tm_K", 300, 1e-4), ("fusion_J_mol", 20000, .05)]:
            lo, hi = out[key]
            self.assertLess(lo, expected)
            self.assertGreater(hi, expected)
            self.assertLess(hi-lo, width)
        cmd["inputs"]["observations"].reverse()
        self.assertEqual(thermal.estimate(cmd), out)

    def test_individually_plausible_readings_require_incompatible_pure_cards(self):
        cmd = self.request()
        args = cmd["inputs"]
        args["fusion_J_mol"] = [26000, 40000]
        for row in args["observations"]:
            k = row["partner"]
            single = dict(args, observations=[row], partners={k:args["partners"][k]})
            self.assertFalse(thermal.estimate(dict(cmd, inputs=single))["excluded"])
        out = run_cli(cmd)
        self.assertTrue(out["excluded"])
        self.assertEqual(out["implicated"], ["A", "B", "C"])
        self.assertNotIn("tm_K", out)

    def test_repeats_intersect_before_inversion_and_touching_is_allowed(self):
        cmd = self.request(1)
        args = cmd["inputs"]
        duplicate = dict(args["observations"][0], temperature_K=[286, 287])
        args["observations"].append(duplicate)
        out = thermal.estimate(cmd)
        self.assertEqual(out["common_temperature_K"]["B"], [286, 286])
        self.assertFalse(out["excluded"])
        duplicate["temperature_K"][0] += 1e-8
        out = thermal.estimate(cmd)
        self.assertTrue(out["excluded"])
        self.assertEqual(out["implicated"], ["B"])
        self.assertIsNone(out["common_temperature_K"]["B"])

    def test_partner_uncertainty_and_endpoint_saturation(self):
        cmd = self.request()
        args = cmd["inputs"]
        args["fusion_J_mol"] = [20000]*2
        args["partners"]["B"]["tm_K"] = [280, 315]
        args["partners"]["C"]["fusion_J_mol"][1] *= 1.5
        out = thermal.estimate(cmd)
        self.assertFalse(out["excluded"])
        self.assertTrue(out["tm_K"][0] < 300 < out["tm_K"][1])
        args["observations"][0]["temperature_K"] = [315, 316]
        out = thermal.estimate(cmd)
        self.assertTrue(out["excluded"])
        self.assertIn("below partner", out["conflict"])

    def test_forward_truth_retained_inside_every_uncertain_box(self):
        rng = random.Random(193)
        for _ in range(120):
            cmd = self.request()
            args = cmd["inputs"]
            t_m, h = rng.uniform(270, 330), rng.uniform(9000, 53000)
            for row in args["observations"]:
                tm = rng.uniform(260, 350)
                heat = rng.uniform(15000, 50000)
                card = args["partners"][row["partner"]]
                card["tm_K"] = [tm-rng.random(), tm+rng.random()]
                card["fusion_J_mol"] = [heat-100*rng.random(), heat+100*rng.random()]
                lo, hi = 50, min(tm, t_m)
                for _ in range(60):
                    t = (lo+hi)/2
                    if exp(h/R*(1/t_m-1/t)) + exp(heat/R*(1/tm-1/t)) < 1:
                        lo = t
                    else:
                        hi = t
                row["temperature_K"] = [lo-.01, hi+.01]
            out = thermal.estimate(cmd)
            self.assertFalse(out["excluded"])
            self.assertTrue(out["tm_K"][0] <= t_m <= out["tm_K"][1])
            self.assertTrue(out["fusion_J_mol"][0] <= h <= out["fusion_J_mol"][1])

    def test_incompatible_domains_refuse_before_comparison(self):
        for bad in [dict(pressure_Pa=99999), dict(target="C"), dict(fusion_J_mol=[12, 15]),
                    dict(tm_K=[300, 250]), dict(observations=[]), dict(pressure_Pa=True)]:
            cmd = self.request()
            cmd["inputs"].update(bad)
            with self.assertRaises(DomainError):
                thermal.estimate(cmd)


class EutecticContrast(unittest.TestCase):
    @staticmethod
    def request(**changes):
        args = dict(pair=["A", "B"], pressure_Pa=100000, molar_mass_g_mol={"A": 100, "B": 200},
                    low_x_first=[.2, .4], high_x_first=[.6, .75], target_x_first=.5,
                    mass_fraction_error=.01)
        return dict(operation="eutectic_contrast", inputs=args | changes)

    def test_cli_conserves_both_components_at_every_corner(self):
        out = run_cli(self.request())
        self.assertEqual((out["colour"], out["admitted"], out["grants"]), ("Estimated", False, []))
        self.assertAlmostEqual(out["target"]["mass_fraction_first"], 1/3)
        for case in ("target", "maximin"):
            result = out[case]
            w = result["mass_fraction_first"]
            self.assertAlmostEqual(result["x_first"], 2*w/(1+w))
            for key, switches, pure in (("low_switch", [.2, .4], 1), ("high_switch", [.6, .75], 0)):
                branch = result[key]
                self.assertEqual(branch["last_solid"], "A" if pure else "B")
                fractions = []
                for x in switches:
                    liquid = x/(2-x)
                    for feed in (w-.01, w+.01):
                        # One unit of feed = primary crystal + eutectic liquid.
                        quantity = (feed-liquid)/(pure-liquid)
                        self.assertAlmostEqual(quantity*(1-pure)+(1-quantity)*(1-liquid), 1-feed)
                        fractions.append(quantity)
                lo, hi = branch["primary_mass_fraction"]
                self.assertAlmostEqual(lo, min(fractions))
                self.assertAlmostEqual(hi, max(fractions))
        opt = out["maximin"]
        self.assertAlmostEqual(opt["low_switch"]["primary_mass_fraction"][0],
                               opt["high_switch"]["primary_mass_fraction"][0])
        self.assertGreater(opt["minimum_primary_mass_fraction"], out["target"]["minimum_primary_mass_fraction"])

    def test_species_swap_and_worst_case_optimum(self):
        base = thermal.estimate(self.request())["maximin"]
        reverse = thermal.estimate(self.request(pair=["B", "A"], low_x_first=[.25, .4],
                                                high_x_first=[.6, .8]))["maximin"]
        self.assertAlmostEqual(base["x_first"] + reverse["x_first"], 1)
        self.assertAlmostEqual(base["mass_fraction_first"] + reverse["mass_fraction_first"], 1)
        self.assertAlmostEqual(base["minimum_primary_mass_fraction"], reverse["minimum_primary_mass_fraction"])
        for i in range(1001):
            w = i/1000
            # Closest proposed liquid mass fractions are 1/4 and 3/7.
            floor = min((w-.01-1/4)/(3/4), (3/7-w-.01)/(3/7))
            self.assertLessEqual(floor, base["minimum_primary_mass_fraction"] + 1e-14)

    def test_uncertain_comparison_cannot_mask_a_resolvable_design(self):
        # At +/- 0.125 mass fraction, 0.375 touches 0.25 but 0.5
        # stays strictly between 0.25 and 0.75 throughout the interval.
        result = run_cli(self.request(molar_mass_g_mol={"A": 1, "B": 1},
                                      low_x_first=[.25, .25], high_x_first=[.75, .75],
                                      target_x_first=.375, mass_fraction_error=.125))
        self.assertEqual(result["maximin"]["mass_fraction_first"], .5)
        self.assertAlmostEqual(result["maximin"]["minimum_primary_mass_fraction"], 1/6)
        self.assertEqual(result["target"]["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
        self.assertNotIn("low_switch", result["target"])
        self.assertNotIn("high_switch", result["target"])

    def test_touching_hypotheses_and_weighing_limits_do_not_resolve_identity(self):
        for change in (dict(low_x_first=[.3, .6]), dict(high_x_first=[.3, .9]),
                       dict(low_x_first=[.4, .3]), dict(target_x_first=.4),
                       dict(mass_fraction_error=.1), dict(mass_fraction_error=True),
                       dict(molar_mass_g_mol={"A": 100, "C": 200}), dict(pressure_Pa=0)):
            with self.subTest(change=change), self.assertRaises(DomainError) as caught:
                thermal.estimate(self.request(**change))
            self.assertIs(caught.exception.detail["admitted"], False)
            self.assertEqual(caught.exception.detail["grants"], [])
        # Exactly touching intervals after weighing uncertainty leave zero signal.
        args = dict(molar_mass_g_mol={"A": 1, "B": 1}, low_x_first=[.25, .25], high_x_first=[.75, .75])
        with self.assertRaisesRegex(DomainError, "weighing precision"):
            thermal.estimate(self.request(**args, mass_fraction_error=.25))
        self.assertAlmostEqual(thermal.estimate(self.request(**args, mass_fraction_error=0))
                               ["maximin"]["minimum_primary_mass_fraction"], 1/3)


class EutecticRequirements(unittest.TestCase):
    @staticmethod
    def probe(qa, qb):
        # At 250 K the Gibbs cost of pure fusion is 1.25*g_ref - 3000.
        # Prescribe independent partial excess costs, allowing a tiny T
        # interval for the rounded logarithms used to construct this input.
        def phase(x, q):
            log_a = log(x)+q*(1-x)**2
            return pure((3000-250*R*log_a)/1.25)
        return dict(operation="eutectic_requirements", inputs=dict(
            pair=["A", "B"], phases=dict(A=phase(.25, qa), B=phase(.75, qb)), pressure_Pa=100000,
            temperature_interval_K=[249.999999, 250.000001], x_first_interval=[.25, .25]))

    def test_recover_interaction_and_swap(self):
        for q in (-.7, 0, .8):
            cmd = self.probe(q, q)
            result = thermal.estimate(cmd)
            self.assertFalse(result["regular_intervals_disjoint"])
            self.assertEqual(result["ideal_excluded"], q != 0)
            for row in result["components"]:
                lo, hi = row["omega_over_RT_interval"]
                self.assertTrue(lo <= q <= hi and hi-lo < 1e-5)
            cmd["inputs"].update(pair=["B", "A"], x_first_interval=[.75, .75])
            self.assertEqual(result["components"], thermal.estimate(cmd)["components"][::-1])

    def test_opposite_and_unequal_same_sign_cli(self):
        for a, b in ((-.6, .2), (-.6, -.2)):
            cmd = self.probe(a, b)
            narrow = run_cli(cmd)
            self.assertFalse(narrow["admitted"] or narrow["grants"] or narrow["pure_reference_conflict"])
            self.assertTrue(narrow["regular_intervals_disjoint"])
            cmd["inputs"].update(x_first_interval=[.15, .5], temperature_interval_K=[230, 270])
            wide = thermal.estimate(cmd)
            self.assertFalse(wide["regular_intervals_disjoint"])
            for before, after in zip(narrow["components"], wide["components"], strict=True):
                a, b = before["omega_over_RT_interval"]
                lo, hi = after["omega_over_RT_interval"]
                self.assertTrue(lo < a < b < hi)

    def test_pure_conflict_and_invalid_observations(self):
        self.assertTrue(thermal.estimate(self.probe(3, 3))["pure_reference_conflict"])
        for change in [dict(pressure_Pa=1), dict(x_first_interval=[0, .5]), dict(x_first_interval=[.3, .2]),
                       dict(temperature_interval_K=[250, 201]), dict(temperature_interval_K=[150, 250])]:
            cmd = self.probe(0, 0)
            cmd["inputs"].update(change)
            with self.assertRaises(DomainError):
                thermal.estimate(cmd)


class LiquidSupport(unittest.TestCase):
    def test_flat_cell_table_has_zero_slope_for_every_common_count(self):
        # These inventories have no entropy of mixing. The two pure
        # references must cancel exactly, including at a non-dyadic x.
        batch = cells(6, shift=100000)
        for cell in batch:
            cell["states"][0]["degeneracy"] = 10**230
        result = run_cli(liquid(1/6, cells=batch))
        self.assertEqual(result["minimum_mixing_G_J_mol"], 0)
        self.assertEqual(result["slope_interval_J_mol"], [0, 0])
        for row in result["components"]:
            self.assertEqual(row["ln_activity_interval"], [0, 0])
        batch[1]["states"][0]["volume_A3"] += 1
        with self.assertRaisesRegex(DomainError, "convex"):
            thermal.estimate(liquid(1/6, cells=batch))

    def test_cell_entropy_resolves_one_extra_placement(self):
        # log(n+1)-log(n) is lost if the logs are rounded before subtraction.
        batch = cells(2)
        n = 10**20
        for a, cell in enumerate(batch):
            cell["states"][0]["degeneracy"] = n + (a == 1)
        result = thermal.estimate(liquid(.5, cells=batch))
        lo, hi = result["slope_interval_J_mol"]
        self.assertAlmostEqual(hi/(R*250*log1p(1/n)), 1, places=12)
        self.assertEqual(lo, -hi)
        for cell in batch:
            state, = cell["states"]
            cell["states"] = [dict(state, degeneracy=state["degeneracy"]*10**120)]*2
        self.assertEqual(thermal.estimate(liquid(.5, cells=batch)), result)

    def test_ideal_slope_convergence_and_exchange(self):
        x = .25
        width = 1e6
        for n in [8, 64, 1024]:
            table = [sample(z, ideal(z)) for z in (x+1/n, x, x-1/n)]
            result = thermal.estimate(liquid(x, samples=table))
            a, b = result["components"]
            for point, z in zip((a, b), (x, 1-x), strict=True):
                lo, hi = point["ln_activity_interval"]
                self.assertTrue(lo < log(z) < hi)
                low, high = point["ln_gamma_interval"]
                self.assertTrue(low < 0 < high)
            self.assertLess(hi-lo, width)
            width = hi-lo
            for row in table:
                row["x_first"] = 1-row["x_first"]
            swapped = thermal.estimate(liquid(1-x, samples=table))
            self.assertEqual(swapped["components"][0]["ln_activity_interval"], b["ln_activity_interval"])

    def test_all_relative_bounds_against_linear_programs(self):
        # Solve directly for all sampled ordinates and a supporting slope,
        # without using the production convex-chain or extrapolation logic.
        from scipy.optimize import linprog
        rng = random.Random(451)
        for _ in range(12):
            xs = [i/8 for i in range(1, 8)]
            table = [sample(x, ideal(x)-rng.uniform(0, 500), ideal(x)+rng.uniform(0, 500)) for x in xs]
            j = rng.randrange(1, 8)
            x = j/8
            result = thermal.estimate(liquid(x, samples=table))
            bounds = [(0, 0), *(r["mixing_G_J_mol"] for r in table), (0, 0), (None, None)]
            constraints = []
            for i in range(1, 8):
                row = [0.0]*10
                row[i-1:i+2] = [-1, 2, -1]
                constraints.append(row)
            for i in range(9):
                row = [0.0]*10
                row[j] += 1
                row[i] -= 1
                row[-1] = i/8-x
                constraints.append(row)
            for k, arm in enumerate([1-x, -x]):
                for direction, edge in [(1, 0), (-1, 1)]:
                    cost = [0.0]*10
                    cost[j], cost[-1] = direction, direction*arm
                    opt = linprog(cost, A_ub=constraints, b_ub=[0]*len(constraints), bounds=bounds)
                    self.assertTrue(opt.success)
                    self.assertAlmostEqual(opt.fun*direction/(R*250),
                                           result["components"][k]["ln_activity_interval"][edge], places=10)

    def test_neighboring_lower_limits_tighten_weak_center(self):
        rows = [sample(.25, -400), sample(.5, -2000, 0), sample(.75, -400)]
        result = thermal.estimate(liquid(.5, samples=rows))
        self.assertEqual(result["minimum_mixing_G_J_mol"], -800)
        self.assertEqual(result["slope_interval_J_mol"], [-1600, 1600])

    def test_joint_crystal_exclusion(self):
        # At 250 K each pure form lies 2000 J/mol below pure liquid.
        # A single sample at -1500 permits either pure stability inequality
        # separately but no slope can satisfy both at once.
        phases = dict(A=pure(), B=pure())
        for value, status in [(-1500, "liquid_excluded"), (-2000, "unresolved")]:
            row = thermal.estimate(liquid(.5, samples=[sample(.5, value)], phases=phases))
            self.assertEqual(row["pure_crystals"], status)
            for c in row["components"]:
                self.assertLess(c["ln_activity_interval"][0], c["ln_saturation_interval"][0])
        samples = [sample(x, -2500) for x in (.25, .5, .75)]
        self.assertEqual(thermal.estimate(liquid(.5, samples=samples, phases=phases))["pure_crystals"],
                         "undersaturated")
        phases["A"]["pressure_Pa"] = 1
        with self.assertRaises(DomainError):
            thermal.estimate(liquid(.5, samples=samples, phases=phases))

    def test_cells_asymptotic_ideal_and_energy_zeros(self):
        for n in (8, 32, 128, 512):
            out = thermal.estimate(liquid(.5, cells=cells(n)))
            lo, hi = out["components"][0]["ln_activity_interval"]
            # Exact insertion/removal costs from the factorial ratios.
            self.assertAlmostEqual(lo, -log(comb(n, n//2))/n-.5*log(1+2/n), places=11)
            self.assertAlmostEqual(hi-lo, log(1+2/n), places=11)
            if n <= 32:
                self.assertEqual(out, thermal.estimate(liquid(.5, cells=cells(n, shift=1000000))))
        self.assertLess(abs(hi-log(.5)), .01)
        self.assertLess(abs(lo-log(.5)), .01)

    def test_cell_pressure_work_and_cli(self):
        batch = cells(2)
        batch[1]["states"][0]["volume_A3"] += 25
        cmd = liquid(.5, cells=batch)
        result = run_cli(cmd)
        self.assertFalse(result["admitted"])
        self.assertEqual(result["grants"], [])
        self.assertEqual(result["colour"], "Estimated")
        self.assertAlmostEqual(result["minimum_mixing_G_J_mol"],
                               (25e-30*100000*6.02214076e23-R*250*log(2))/2)

    def test_malformed_and_thermodynamically_inconsistent_inputs(self):
        s = sample(.5, -1)
        for table in [[], [s, s], [sample(.5, 1)], [sample(.5, -2, -3)], [sample(True, 1)],
                      [sample(.25, -2)], [sample(.25, -10), s, sample(.75, -10)]]:
            with self.subTest(table=table), self.assertRaises(DomainError):
                thermal.estimate(liquid(.5, samples=table))
        for batch in [[], cells(3), cells(4)[1:], cells(2)+cells(4), cells(2)+cells(2)]:
            with self.assertRaises(DomainError):
                thermal.estimate(liquid(.5, cells=batch))
        with self.assertRaises(DomainError):
            thermal.estimate(liquid(.5, samples=[s], cells=cells(2)))


class TemperatureSeries(unittest.TestCase):
    @staticmethod
    def series(temps, **options):
        return thermal.estimate(dict(operation="liquidus_from_gibbs",
                                     inputs=dict(pair=["A", "B"], pressure_Pa=100000, x_first=.5,
                                                 phases=dict(A=pure(), B=pure()), temperatures_K=temps, **options)))

    def test_bracket_convergence_from_samples_and_cells(self):
        temps = [230, 260, 262, 262.5, 262.8, 263, 265, 280]
        expected = 12000/(40+R*log(2))
        tables = [[sample(x, ideal(x)*t/250) for x in (.4999, .5, .5001)] for t in temps]
        bounds = self.series(temps, tables=tables)["liquidus_interval_K"]
        self.assertTrue(bounds[0] < expected < bounds[1])
        self.assertEqual(bounds, [262, 262.5])
        result = self.series(temps, cells=cells(256))
        # The finite-cell entropy of mixing is below the bulk limit.
        entropy = log(comb(256, 128))/256
        first_possible = 12000/(40+R*entropy)
        all_slopes = 12000/(40+R*(entropy-.5*log(1+2/256)))
        self.assertTrue(262.5 < first_possible < 262.8 < all_slopes < 263)
        self.assertEqual(result["liquidus_interval_K"], [262.5, 263])
        self.assertEqual(result["pure_crystals"][4], "unresolved")
        self.assertEqual(result["pure_crystals"][-1], "undersaturated")

    def test_refuse_reentrant_missing_and_unbracketed_states(self):
        with self.assertRaisesRegex(DomainError, "driving force"):
            self.series([250, 251], tables=[[sample(x, value) for x in (.4, .5, .6)]
                                           for value in (-3000, -100)])
        for temps, inputs in [([250, 250], dict(cells=cells(8))), ([270, 280], dict(tables=[[]])),
                              ([250, 270], dict(tables=[[], []], cells=cells(4))),
                              ([201, 204], dict(cells=cells(16)))]:
            with self.assertRaises(DomainError):
                self.series(temps, **inputs)


class CommonBath(unittest.TestCase):
    @staticmethod
    def mixture(*, ideal=False):
        args = grouped([.5], b=pure())["inputs"]
        args.pop("target_x")
        if not ideal:
            # Synthetic skewed excess Gibbs surface. The two activities
            # depart from ideality in opposite directions around x = 1/2.
            args["counts"]["B"] = {"COOH": 1}
            args["parameters"]["subgroups"]["COOH"] = ["20", 2, 1]
            args["parameters"]["interaction_K"] = {"1": {"20": -250}, "20": {"1": 75}}
        return dict(args, molar_mass_g_mol={"A": 100, "B": 200})

    def challenge(self, *, ideal=False, **changes):
        data = self.mixture(ideal=ideal)
        phases = data.pop("phases")
        args = dict(data, scenarios={"base": phases}, mass_fraction_error=.001,
                    temperature_error_K=.25, minimum_solid_mass_fraction=.02,
                    mass_fractions_first=[.27, .31, .36])
        return dict(operation="phase_contrast", inputs=args | changes)

    def test_ideal_amounts_match_an_independent_mole_balance_across_all_four_regimes(self):
        inputs = self.mixture(ideal=True)
        cards = [thermal.model.Solid(m, 300, 12000) for m in (100, 200)]
        for t in [240, 270, 330]:
            for w in [.1, .5, .9]:
                args = dict(inputs, temperature_K=t, mass_fraction_first=w)
                out = thermal.estimate(dict(operation="phase_partition", inputs=args))
                _, amount = thermal.model.mw["equilibrium"](cards, [w, 1-w], t)
                for name in ("ideal", "group"):
                    actual = out[name]
                    self.assertAlmostEqual(actual["liquid_mass_fraction"], amount, delta=2e-7)
                    solids = actual["solid_mass_fractions"]
                    self.assertAlmostEqual(amount+sum(solids.values()), 1, delta=2e-7)
                    if amount:
                        x = actual["liquid_x_first"]
                        self.assertAlmostEqual(solids["A"]+amount*x/(2-x), w, delta=2e-7)
                    else:
                        self.assertIsNone(actual["liquid_x_first"])
                        self.assertEqual(solids, {"A": w, "B": 1-w})
        with self.assertRaisesRegex(DomainError, "eutectic"):
            # At coexistence a whole segment of amounts minimizes G.
            t = 1/(1/300 + R*log(2)/12000)
            thermal.activity.phase_partition(**inputs, temperature_K=t, mass_fraction_first=.4)

    def test_common_bath_cli_and_energy_minimum_agree_at_both_errors_and_inside(self):
        out = run_cli(self.challenge())
        self.assertEqual((out["colour"], out["admitted"], out["grants"]), ("Estimated", False, []))
        opposite = out["screens"]["opposite"]
        self.assertEqual(opposite["best"]["ideal_solid"], "B")
        self.assertEqual(opposite["best"]["group_solid"], "A")
        self.assertEqual([c["first_solid_model"] for c in opposite["cuts"]], ["ideal"])
        for screen in out["screens"].values():
            design = screen["best"]
            self.assertGreater(design["margin_K"], 0)
            for dw in (-.001, 0, .001):
                for dt in (-.25, 0, .25):
                    args = dict(self.mixture(), mass_fraction_first=design["mass_fraction_first"]+dw,
                                temperature_K=design["setpoint_K"]+dt)
                    check = thermal.activity.phase_partition(**args)
                    for name in ("ideal", "group"):
                        target = design[name+"_solid"]
                        solid = check[name]["solid_mass_fractions"]
                        if target is None:
                            self.assertEqual(check[name]["liquid_mass_fraction"], 1)
                        else:
                            self.assertGreater(solid[target], .02)
                            self.assertEqual(solid[target], sum(solid.values()))

    def test_symmetry_and_unresolved_scenarios_never_get_a_setpoint(self):
        forward = thermal.estimate(self.challenge())
        flip = self.challenge(mass_fractions_first=[.73, .69, .64])
        flip["inputs"]["pair"].reverse()
        reverse = thermal.estimate(flip)
        for name, entry in forward["screens"].items():
            a, b = entry["best"], reverse["screens"][name]["best"]
            self.assertAlmostEqual(a["mass_fraction_first"] + b["mass_fraction_first"], 1)
            for tag in ("setpoint_K", "margin_K"):
                self.assertAlmostEqual(a[tag], b[tag], places=8)
            for tag in ("ideal_solid", "group_solid"):
                self.assertEqual(a[tag], b[tag])
        for cmd in (self.challenge(ideal=True), self.challenge(temperature_error_K=10),
                    self.challenge(minimum_solid_mass_fraction=.9),
                    self.challenge(scenarios={"a": {"A": pure(), "B": pure()},
                                              "b": {"A": pure(4600), "B": pure(4600)}})):
            with self.subTest(inputs=cmd):
                result = thermal.estimate(cmd)
                for key in ("opposite", "one_liquid"):
                    self.assertIsNone(result["screens"][key]["best"])
                    for feed in result["feeds"]:
                        if feed[key]:
                            self.assertFalse(feed[key]["resolved"])
                            self.assertIsNone(feed[key]["setpoint_K"])

    def readout(self, **changes):
        args = self.challenge()["inputs"]
        args.pop("mass_fractions_first")
        args.pop("minimum_solid_mass_fraction")
        args.update(mass_fraction_first=.36, temperature_K=267, decision_mass_fraction=.02, assay_error=.01)
        return dict(operation="phase_readout", inputs=args | changes)

    def test_entered_bath_cli_against_saturation_and_lever_rule(self):
        cmd = self.readout(scenarios={"base": {"A": pure(), "B": pure()},
                                       "second": {"A": pure(4010), "B": pure()}})
        out = run_cli(cmd)
        self.assertEqual((out["colour"], out["admitted"], out["grants"]), ("Estimated", False, []))
        self.assertEqual((out["solid_model"], out["solid_species"], out["checks_per_model"]), ("group", "A", 18))
        self.assertTrue(out["resolved"])
        self.assertEqual(out["temperature_K"], 267)
        self.assertEqual(out["reading_intervals"]["ideal"], [0, .01])
        # Solve mu_A(liquid) = mu_A(solid) by bisection independently of the
        # total-energy optimizer. 100 and 200 g/mol give w_A = x_A/(2-x_A).
        data = cmd["inputs"]
        models = group_models(data["pair"], data["counts"], data["parameters"])
        solids = []
        for label, g in (("base", 4000), ("second", 4010)):
            expected = []
            for w,t in ((.359, 267.25), (.361, 266.75)):
                drive = (g/200 + 12000*(1/t-1/200))/R
                lo, hi = .3, .6
                for _ in range(36):
                    x = (lo+hi)/2
                    shift = group_support(data["pair"], 100000, t, x, models)[0]
                    if drive + log(x) + shift > 0:
                        hi = x
                    else:
                        lo = x
                dissolved = x/(2-x)
                expected.append((w-dissolved)/(1-dissolved))
            for a,b in zip(expected, out["solid_mass_fraction_by_scenario"][label], strict=True):
                self.assertAlmostEqual(a, b, delta=2e-7)
            solids.extend(expected)
        low, high = out["reading_intervals"]["group"]
        self.assertAlmostEqual(low, min(solids)-.01, delta=2e-7)
        self.assertAlmostEqual(high, max(solids)+.01, delta=2e-7)
        # Move close enough to the hot boundary to make it limiting. Removing
        # 2% solid would leave an indicated reading of only 1% at worst.
        # The reported margin must instead exhaust the driving force after
        # removing 3% from the lean end of the feed.
        hot = thermal.estimate(self.readout(temperature_K=269))
        self.assertTrue(hot["resolved"])
        limit = 269 + .25 + hot["margin_K"]
        x = (.359-.03)/(.359-.03+.641/2)
        shift = group_support(data["pair"], 100000, limit, x, models)[0]
        self.assertAlmostEqual(12000*(1/limit-1/300)/R + log(x) + shift, 0, delta=1e-8)

    def test_assay_cutoff_is_fixed_and_touching_is_unresolved(self):
        for cutoff, error, expected in ((.02, .019, True), (.02, .02, False), (.02, .03, False),
                                        (.05, .005, True), (.05, .01, False), (.07, 0, False), (.9, .9, False)):
            with self.subTest(cutoff=cutoff, error=error):
                result = thermal.estimate(self.readout(decision_mass_fraction=cutoff, assay_error=error))
                self.assertIs(result["resolved"], expected)
                self.assertIs(result["margin_K"] is not None, expected)
                least = result["solid_mass_fraction_by_scenario"]["base"][0]
                self.assertEqual(result["estimated_bands_disjoint"], 2*error < least)
                self.assertEqual(result["estimated_band_contact_error"], least/2)
                self.assertAlmostEqual(result["estimated_assay_error_limit_exclusive"],
                                       max(0, min(cutoff, least-cutoff)))
        # Even when the blank and solid bands are disjoint, the solid could
        # read exactly at the fixed cutoff.
        result = thermal.estimate(self.readout(decision_mass_fraction=least, assay_error=0))
        self.assertFalse(result["resolved"])
        contact = thermal.estimate(self.readout(assay_error=least/2))
        self.assertFalse(contact["estimated_bands_disjoint"])
        self.assertFalse(contact["resolved"])

    def test_assay_swap_and_unusable_settings(self):
        forward = thermal.estimate(self.readout())
        cmd = self.readout(mass_fraction_first=.64)
        cmd["inputs"]["pair"].reverse()
        reverse = thermal.estimate(cmd)
        self.assertTrue(reverse["resolved"])
        self.assertEqual(reverse["solid_species"], "A")
        self.assertAlmostEqual(reverse["margin_K"], forward["margin_K"], places=7)
        for a,b in zip(forward["reading_intervals"]["group"], reverse["reading_intervals"]["group"], strict=True):
            self.assertAlmostEqual(a, b, delta=2e-7)
        # No substitution of a better midpoint, smaller error or different scenario.
        for changes in (dict(temperature_K=265), dict(temperature_K=280), dict(temperature_error_K=4)):
            with self.subTest(changes=changes), self.assertRaisesRegex(DomainError, "no common liquid versus solid"):
                thermal.estimate(self.readout(**changes))
        for changes in (dict(temperature_K=True), dict(assay_error=-.1), dict(assay_error=float("nan")),
                        dict(decision_mass_fraction=0), dict(mass_fraction_first=.001),
                        dict(scenarios={"a": {"A": pure(), "B": pure()},
                                        "b": {"A": pure(4600), "B": pure(4600)}})):
            with self.subTest(changes=changes), self.assertRaises(DomainError):
                thermal.estimate(self.readout(**changes))

    def assay(self, readings, solid=None, **changes):
        data = self.readout()["inputs"]
        data.update(assay_readings=readings, identified_solid=solid)
        return dict(operation="phase_assay", inputs=data | changes)

    def test_assay_inverts_actual_readings_and_tracks_the_solid_on_swap(self):
        cmd = self.assay([.05, .07], "A")
        out = run_cli(cmd)
        self.assertEqual((out["colour"], out["admitted"], out["grants"]), ("Estimated", False, []))
        self.assertEqual(out["status"], "group_only")
        self.assertEqual(out["compatible_scenarios"], {"ideal": [], "group": ["base"]})
        # Two closed intervals touch at 0.06. Calculate x_A by independently
        # subtracting six grams of A from a 100 g sample, then apply mu_l=mu_s.
        low = (35.9-6)/(35.9-6+64.1/2)
        high = (36.1-6)/(36.1-6+63.9/2)
        expected = [(low, high), (-12000*(1/266.75-1/300)/R - log(high),
                                  -12000*(1/267.25-1/300)/R - log(low))]
        swapped = self.assay([.07, .05], "A", mass_fraction_first=.64)
        swapped["inputs"]["pair"].reverse()
        for result in (out, thermal.estimate(swapped)):
            self.assertLessEqual(result["assay_interval"][0], .06)
            self.assertGreaterEqual(result["assay_interval"][1], .06)
            inv = result["inversion"]
            bounds = inv["required_by_scenario"]["base"]
            self.assertFalse(bounds["includes_ideal"])
            actual = (inv["liquid_mole_fraction"], bounds["ln_gamma_interval"])
            for interval, values in zip(actual, expected, strict=True):
                for a,b in zip(interval, values, strict=True):
                    self.assertAlmostEqual(a, b, places=12)

    def test_assay_encloses_exact_log_after_removing_solid(self):
        from decimal import Decimal, localcontext

        # At the lower grid point the liquid-minus-solid gap is 2112 R.
        # Constant fusion heat 4096 R gives ln(a_sat) = 15.5 - 4096/T.
        def phase(liquid, solid):
            return dict(pressure_Pa=100000, grid_K=[128, 512],
                        liquid=dict(g_ref_J_mol=[liquid*R]*2, h_J_mol=[[4096*R]*2]*2),
                        crystals=dict(alpha=dict(g_ref_J_mol=[solid*R]*2, h_J_mol=[[0, 0]]*2)))

        phases = {"A": phase(2048, -64), "B": phase(1024, 0)}
        # Removing 1/16 A from a feed with 3/8 A leaves equal mole counts.
        # On swap also test both extreme compositions and bath temperatures.
        for reverse in (False, True):
            dw, ds, dt = (1/1024, 1/2048, .125) if reverse else (0, 0, 0)
            cmd = self.assay([.0625], "A", pair=["B", "A"] if reverse else ["A", "B"],
                             scenarios={"base": phases}, mass_fraction_first=.625 if reverse else .375,
                             mass_fraction_error=dw, assay_error=ds, temperature_K=256, temperature_error_K=dt)
            out = thermal.estimate(cmd)
            self.assertFalse(out["admitted"])
            inv = out["inversion"]["required_by_scenario"]["base"]
            self.assertFalse(inv["includes_ideal"])
            lo, hi = map(Decimal, inv["ln_gamma_interval"])
            with localcontext() as ctx:
                ctx.prec = 90
                for sign in (-1, 1):
                    w = Decimal(.375 + sign*dw)
                    removed = Decimal(.0625 - sign*ds)
                    x = (w-removed)/(w-removed + (1-w)/2)
                    value = Decimal("15.5") - 4096/Decimal(256 - sign*dt) - x.ln()
                    self.assertLessEqual(lo, value)
                    self.assertGreaterEqual(hi, value)

    def test_assay_does_not_pool_disconnected_cards_or_force_a_winner(self):
        options = dict(mass_fraction_error=.0001, temperature_error_K=.03, assay_error=.0005,
                       scenarios={"a": {"A": pure(), "B": pure()}, "b": {"A": pure(3950), "B": pure()}})
        gap = thermal.estimate(self.assay([.05], "A", **options))
        # 5% falls inside the combined span but outside both individual cards.
        hull = gap["prediction"]["reading_intervals"]["group"]
        self.assertLess(hull[0], .05)
        self.assertGreater(hull[1], .05)
        self.assertEqual(gap["status"], "neither")
        self.assertEqual(gap["compatible_scenarios"], {"ideal": [], "group": []})
        self.assertIsNotNone(gap["inversion"])
        self.assertEqual(thermal.estimate(self.assay([.06], **options))["compatible_scenarios"]["group"], ["a"])
        self.assertEqual(thermal.estimate(self.assay([.042], **options))["compatible_scenarios"]["group"], ["b"])
        conflict = thermal.estimate(self.assay([.042, .06], **options))
        self.assertEqual(conflict["status"], "inconsistent_observations")
        self.assertIsNone(conflict["assay_interval"])
        for values, label, error, expected in [
                ([0], None, .01, "ideal_only"), ([.03], None, .03, "both"),
                ([.03], "A", .03, "group_only"), ([.06], None, .01, "group_only"),
                ([0], "A", 0, "inconsistent_observations")]:
            result = thermal.estimate(self.assay(values, label, assay_error=error))
            self.assertEqual(result["status"], expected)
            self.assertIsNone(result["inversion"])

    def test_assay_rejects_unknown_crystals_and_does_not_clamp_exhaustion(self):
        wrong = thermal.estimate(self.assay([.06], "B"))
        self.assertEqual(wrong["status"], "neither")
        self.assertEqual(wrong["inversion"]["species"], "B")
        none_left = thermal.estimate(self.assay([.36], "A"))
        self.assertEqual(none_left["status"], "neither")
        self.assertIn("exhaustion", none_left["inversion"]["unresolved"])
        for values in [[], [True], [.2]*65, [float("nan")], [-.01], [1.01], ".03"]:
            with self.subTest(values=values), self.assertRaises(DomainError):
                thermal.estimate(self.assay(values))
        with self.assertRaises(DomainError):
            thermal.estimate(self.assay([.06], "unknown"))

    def test_whole_weighing_band_and_detection_mass_enter_the_correct_branch(self):
        args = self.challenge(ideal=True, mass_fractions_first=[.1, .5, .9], minimum_solid_mass_fraction=.05,
                              mass_fraction_error=.01)
        result = thermal.estimate(args)
        for state in result["feeds"]:
            w = state["mass_fraction_first"]
            limits = state["limits"]["ideal"]
            # Two identical melting points. Take the worst end of the
            # balance error and remove the requested grams before conversion.
            first = w > 1/3
            x = ((w-.01-.05)/(w-.01-.05+(1-w+.01)/2) if first else
                 ((1-w-.01-.05)/2)/((1-w-.01-.05)/2+w+.01))
            expected = 1/(1/300 - R*log(x)/12000)
            self.assertAlmostEqual(limits["first_below_K" if first else "second_below_K"], expected)
            self.assertIsNone(limits["second_below_K" if first else "first_below_K"])
            self.assertLess(expected, limits["liquid_above_K"])
        # The sparse screen above contains no common exclusion point.
        self.assertEqual(result["screens"]["opposite"]["cuts"], [])
        args["inputs"]["mass_fractions_first"].append(1/3)
        self.assertEqual(len(thermal.estimate(args)["screens"]["opposite"]["cuts"]), 2)

    def test_invalid_pressure_basis_identity_and_ambiguous_phase_amounts(self):
        for changes in (dict(scenarios={}), dict(mass_fraction_error=True), dict(temperature_error_K=-1),
                        dict(minimum_solid_mass_fraction=1), dict(mass_fractions_first=[.001]),
                        dict(mass_fractions_first=[.4,.4]), dict(mass_fractions_first=[40]),
                        dict(molar_mass_g_mol={"A":100,"C":100}),
                        dict(scenarios={"a":{"A":pure(),"B":pure()},
                                        "b":{k:dict(pure(), pressure_Pa=100) for k in "AB"}})):
            with self.subTest(change=changes), self.assertRaises(DomainError):
                thermal.estimate(self.challenge(**changes))
        args = self.mixture()
        args["phases"]["A"]["liquid"]["g_ref_J_mol"] = [3999, 4001]
        with self.assertRaisesRegex(DomainError, "point Gibbs"):
            thermal.activity.phase_partition(**args, mass_fraction_first=.45, temperature_K=280)


class GroupCurve(unittest.TestCase):
    def test_uncertain_references_cover_corner_roots(self):
        a = pure()
        a["liquid"]["g_ref_J_mol"] = [3700, 4200]
        xs = [.2, .4, .9]
        bounds = thermal.estimate(grouped(xs, a=a))
        for g in (3700, 3900, 4200):
            check = thermal.estimate(grouped(xs, a=pure(g)))
            for name, (lo, hi) in bounds["eutectic"].items():
                self.assertTrue(lo <= check["eutectic"][name][0] <= hi)
            for pt, actual in zip(bounds["points"], check["points"], strict=True):
                lo, hi = pt["liquidus_interval_K"]
                self.assertTrue(lo <= actual["liquidus_interval_K"][0] <= hi)

    def test_identical_groups_reproduce_ideal_with_polymorphs(self):
        a = pure()
        a["crystals"]["beta"] = branch(1400, 5400)
        xs = [0, .1, .45, .8, 1]
        expected = thermal.estimate(request(a, pure(2000), xs))
        actual = thermal.estimate(grouped(xs, a))
        for p, q in zip(actual["points"], expected["points"], strict=True):
            self.assertEqual(p["possible_last_solids"], q["possible_last_solids"])
            self.assertAlmostEqual(p["liquidus_interval_K"][0], q["liquidus_interval_K"][0], places=9)
        for key, bounds in actual["eutectic"].items():
            for v, w in zip(bounds, expected["eutectic"][key], strict=True):
                self.assertAlmostEqual(v, w, places=9)

    def test_asymmetric_group_surface_and_swapped_names(self):
        cmd = grouped([.25, .75])
        args = cmd["inputs"]
        args["counts"]["B"] = {"COOH": 1}
        args["parameters"]["subgroups"]["COOH"] = ["20", 1.2, 1.3]
        args["parameters"]["interaction_K"] = {"1": {"20": 20}, "20": {"1": -90}}
        models = group_models(args["pair"], args["counts"], args["parameters"])
        gamma = group_support(args["pair"], 100000, 250, .25, models)
        ge = models[1].at(250)
        h = 1e-5
        slope = (ge([.25+h, .75-h])[0]-ge([.25-h, .75+h])[0])/(2*h)
        self.assertAlmostEqual((gamma[0]-gamma[1])*250*R, slope, places=6)
        forward = thermal.estimate(cmd)
        args["pair"].reverse()
        reverse = thermal.estimate(cmd)
        for p, q in zip(forward["points"], reversed(reverse["points"]), strict=True):
            self.assertAlmostEqual(p["liquidus_interval_K"][0], q["liquidus_interval_K"][1], places=8)
        self.assertAlmostEqual(forward["eutectic"]["x_first_interval"][0] +
                               reverse["eutectic"]["x_first_interval"][1], 1, places=10)

    def test_invalid_counts_and_interactions(self):
        cmd = grouped([.5])
        for counts in [{"A": {}}, {"A": {"CH2": True}, "B": {"CH3": 1}},
                       {"A": {"XYZ": 2}, "B": {"CH3": 1}}, {"A": {"OH": 1}, "B": {"CH3": 1}}]:
            copy = deepcopy(cmd)
            copy["inputs"]["counts"] = counts
            with self.assertRaises(DomainError):
                thermal.estimate(copy)


if __name__ == "__main__":
    unittest.main()

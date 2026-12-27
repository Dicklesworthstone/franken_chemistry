"""Cross-check search against enumeration and the issued-recipe thermal path."""
from copy import deepcopy
from io import StringIO
from itertools import product
from pathlib import Path
from random import Random
import runpy
import subprocess
import sys
import unittest

HERE = Path(__file__).resolve().parent
C = HERE / "counted"
search = runpy.run_path(str(HERE / "screen.py"))
screen, m = search["screen"], search["m"]
cycles = runpy.run_path(str(HERE / "cycles.py"))
samples = runpy.run_path(str(HERE / "test_coexist.py"))
read, Solid = m["read"], m["Solid"]


class GridTests(unittest.TestCase):
    def test_targets_take_the_intersection_before_selecting_on_margin(self):
        def candidate(x, margin, transition, release):
            return dict(command_parts=[50-x, x], minimum_paired_margin_J_m2=margin,
                        minimum_transition_J_m2=transition, minimum_recharge_fraction=release)

        rows = [candidate(1, 4, 2, .7), candidate(2, -1, 5, .5), candidate(3, -1, 5, .5),
                candidate(4, 0, 6, 0), candidate(5, 3, 7, -.01)]

        def select(heat, release):
            return search["phase_selection"](rows, cycles["phase_targets"](heat, release))

        joint = select(5, .5)
        self.assertEqual(joint["matching_parts"], [[48, 2], [47, 3]])
        self.assertEqual(joint["best_matching_parts"], [48, 2])
        self.assertEqual(joint["best_matching_margin_J_m2"], -1)
        self.assertEqual(joint["positive_margin_parts"], [])
        self.assertIsNone(select(6, .5)["best_matching_parts"])
        self.assertIsNone(select(6, .5)["best_matching_margin_J_m2"])
        self.assertEqual(select(6, None)["positive_margin_parts"], [[45, 5]])
        self.assertEqual(select(None, .5)["positive_margin_parts"], [[49, 1]])
        self.assertEqual(select(6, 0)["matching_parts"], [[46, 4]])
        self.assertEqual(select(6, 0)["positive_margin_parts"], [])

    def test_frontier_keeps_ties_and_only_compares_complete_triples(self):
        scores = dict(a=(3, 2, .6), b=(3, 2, .6), c=(3, 2, .59), d=(1, 4, -.5),
                      e=(2, 3, .8), f=(10, 10, None), g=(1, 4, -.6), h=(1, 0, .1))
        self.assertEqual(search["nondominated"](scores), ["a", "b", "d", "e"])
        self.assertEqual(search["nondominated"]({"f": scores["f"]}), [])

    def test_sliding_witnesses_equal_all_neighborhoods_including_ties(self):
        rng = Random(55404)
        for d in range(6):
            for intervals in (((8, 8),), ((14, 20),), ((22, 26), (17, 25))):
                axes = [range(lo-d, hi+d+1) for lo, hi in intervals]
                scores = {p: (rng.randrange(3), rng.randrange(2), p) for p in product(*axes)}
                expected = {}
                for center in product(*(range(lo, hi+1) for lo, hi in intervals)):
                    points = product(*(range(x-d, x+d+1) for x in center))
                    expected[center] = min(scores[p] for p in points)
                self.assertEqual(search["minima"](scores, axes, d), expected)

    def test_interior_offset_changes_actual_worst_heat(self):
        pure = [Solid(220, 290, 14000, 100), Solid(120, 330, 22000, 150)]
        result = screen(["a", "b"], [dict(a=vars(pure[0]), b=vars(pure[1]))],
                        [280, 284], 50, [[11, 11]], 10)
        def heat(x):
            low, high = (m["equilibrium"](pure, [50-x, x], t)[0] for t in (280, 284))
            return (high-low)/50
        self.assertEqual(result["offsets_per_candidate"], 21)
        self.assertEqual(result["limiting_parts"], [44, 6])
        self.assertEqual(result["minimum_sampled_J_g"], min(map(heat, range(1, 22))))
        self.assertAlmostEqual(result["minimum_sampled_J_g"], 2.2)
        self.assertGreater(min(map(heat, [1, 11, 21])), 4.28)

    def test_regular_and_ideal_cross_every_card_mass_and_temperature(self):
        a, b, c = samples["a"], samples["b"], samples["c"]
        rows = [dict(a=vars(a), b=vars(b)), dict(a=vars(a), b=dict(vars(b), tm_K=350))]
        shifts = [-1, 0, 2]
        regular = samples["regular_spec"](8000)
        result = screen(["a", "b"], rows, [300, 342], 20, [[3, 10]], 2, shifts, [regular, "ideal"])
        def cases():
            for i, row in enumerate(rows):
                solids = [Solid(**row[k]) for k in "ab"]
                for delta, x in product(shifts, range(1, 13)):
                    masses = [20-x, x]
                    low, high = [t+delta for t in (300, 342)]
                    h = [c["partition"](solids, masses, t, c["Regular"](8000, 0))["excess_J_g"]
                         for t in (low, high)]
                    yield h[1]-h[0], i, delta, x, 0
                    h = [m["equilibrium"](solids, masses, t)[0] for t in (low, high)]
                    yield (h[1]-h[0])/20, i, delta, x, 1
        trials = list(cases())
        def best(models):
            scores = {x: min(r for r in trials if abs(r[3]-x) <= 2 and r[4] in models) for x in range(3, 11)}
            winner = max(scores, key=lambda x: scores[x][0])
            return winner, scores[winner]
        x, witness = best([0, 1])
        self.assertEqual(result["command_parts"], [20-x, x])
        self.assertEqual(witness, (result["minimum_sampled_J_g"], result["limiting_scenario_index"],
                                   result["limiting_shift_K"], result["limiting_parts"][1],
                                   result["limiting_model_index"]))
        ideal, trial = best([1])
        self.assertEqual(result["ideal_choice"]["command_parts"][1], ideal)
        self.assertEqual(result["ideal_choice"]["ideal_minimum_sampled_J_g"], trial[0])

    def test_one_ambiguous_model_stops_search(self):
        a, b, c = samples["a"], samples["b"], samples["c"]
        feed = c["Regular"](8000, 0).bind([a, b], [100, 140])
        temperature = feed.transitions(280, 370)["solidus_K"]
        with self.assertRaisesRegex(ValueError, "ambiguous"):
            screen(["a", "b"], [dict(a=vars(a), b=vars(b))], [temperature, 370],
                   240, [[140, 140]], models=["ideal", samples["regular_spec"](8000)])

    def test_missing_pairs_unsupported_models_and_invalid_cards(self):
        spec = read(C / "screen.json")
        regular = read(C / "regular.json")
        for models in ([], [None], ["ideal", "ideal"], [regular, regular], [samples["regular_spec"](0)],
                       [{"model": "unknown"}], [dict(regular, source=" ")]):
            with self.assertRaises(ValueError):
                screen(**spec, models=models)
        cards = read(C / "synthetic-cards.json")
        with self.assertRaises(ValueError):
            screen(list(cards), [cards], [295, 307], 50, [[3, 4], [3, 4]], models=[regular])
        with self.assertRaises(ValueError):
            screen(**dict(spec, window_K=[True, 307]))


class ContactScreenTests(unittest.TestCase):
    def setUp(self):
        self.spec = dict(read(C / "screen.json"), bounds=[[2, 2]], tolerance_parts=0)
        self.article = read(C / "article.json")
        self.protocol = read(C / "protocol.json")
        self.rates = read(HERE.parents[1] / "lab-notebook/cooling-rate/rates.json")
        self.contact = dict(article=self.article, protocol=self.protocol, freeze_shifts_K=[4.],
                            relaxation=self.rates)

    def test_only_the_same_sensible_control_can_be_reused(self):
        from unittest.mock import patch

        # Two repeated uses, with a short grid to make the history count easy to audit.
        article = dict(self.article, cells=3, times_s=[0, 3], step_s=1)
        article.pop("active_mass_fraction")
        article.pop("grid_K")
        protocol = dict(self.protocol, rest_s=5, rest_step_s=2)
        scan = cycles["contact_run"]
        shared = cycles["SensibleControls"]()

        def trial(params=article, duty=protocol, latent=20., freeze=0., cache=shared):
            curve = [[296., 0.], [300., latent]]
            inputs = dict(params, stack=[("article", 1., curve)])
            return scan(inputs, duty, freeze, self.rates, retain_controls=True, sensible_controls=cache)

        reference = trial(cache=None)
        alternative = trial(latent=30., freeze=4., cache=None)
        # All three histories first. A changed chart still needs both active
        # histories. None of the caller's edits may contaminate a later trial.
        original = cycles["history"]
        calls = []

        def counted(*args, **kwargs):
            calls.append(args[0][0].get("melt") is None)
            return original(*args, **kwargs)

        with patch.dict(scan.__globals__, history=counted):
            first = trial()
            self.assertEqual(first, reference)
            first["control_sessions"]["sensible"][0]["contact"][-1]["front_J_m2"] = -1.
            self.assertEqual(trial(latent=30., freeze=4.), alternative)
            self.assertEqual(calls, [False, True, False, False, False])
            for params, duty in [
                (dict(article, cells=4), protocol),
                (dict(article, k_W_mK=.05), protocol),
                (dict(article, step_s=.5), protocol),
                (dict(article, times_s=[0, 1, 3]), protocol),
                (article, dict(protocol, rest_s=8)),
                (article, dict(protocol, loaded_k_W_mK={"article": .08})),
                (article, dict(protocol, probe=dict(protocol["probe"], cells=5))),
            ]:
                with self.subTest(params=params, duty=duty):
                    self.assertEqual(trial(params, duty), trial(params, duty, cache=None))
                    self.assertEqual(calls[-6:], [False, True, False]*2)
            self.assertEqual(trial(), reference)
            self.assertEqual(calls[-2:], [False, False])
            self.assertEqual(trial(cache=cycles["SensibleControls"]()), reference)
            self.assertEqual(calls[-3:], [False, True, False])

    def test_issued_pooled_ternary_matches_including_control_and_carry(self):
        record = read(C / "pooled-recipe.json")
        cards = read(C / "synthetic-cards.json")
        original = deepcopy(self.contact)
        result = screen(list(cards), [cards], self.spec["window_K"], 100000,
                        [[18474, 18474], [8061, 8061]], contact=self.contact)
        self.assertEqual(original, self.contact)
        self.assertEqual(result["command_parts"], [73465, 18474, 8061])
        heat = m["simulate"](record, cards, *self.spec["window_K"])["command"]["window_J_g"]
        self.assertAlmostEqual(result["minimum_sampled_J_g"], heat)
        direct = cycles["blend"](record, cards, self.article, self.protocol, 4, relaxation=self.rates)
        for row, session in zip(result["limiting_contact"]["sessions"], direct["sessions"], strict=True):
            for key in ("front_J_m2", "incremental_front_J_m2", "sensible_control_front_J_m2"):
                self.assertAlmostEqual(row[key], session["contact"][-1][key], places=6)
        self.assertFalse(result["admitted"] or result["grants"])
        self.assertNotIn("formulation_id", result)

    def test_whole_limiting_history_against_individual_weighings(self):
        record, sample = samples["fixture"]()
        cards = {k: vars(samples[k]) for k in "ab"}
        regular = samples["regular_spec"](8000)
        article = dict(self.article, initial_K=300, hot_K=355, times_s=[0, 10, 30], grid_K=.5)
        protocol = dict(self.protocol, ambient_K=300, rest_s=90)
        contact = dict(self.contact, article=article, protocol=protocol, freeze_shifts_K=[0, 4])
        # B's negative heat-capacity difference makes its pure control decline above melting.
        # Refuse the comparison even though the mixture itself can be simulated.
        with self.assertRaisesRegex(ValueError, "decreasing excess heat"):
            screen(["a", "b"], [cards], [300, 355], 20, [[10, 10]], 1, [0, 1], [regular], contact)
        cards["b"] = dict(cards["b"], delta_cp_J_mol_K=0)
        result = screen(["a", "b"], [cards], [300, 355], 20, [[10, 10]], 2, [0, 1], [regular], contact)
        trials = []
        for minor in range(8, 13):
            weighing = deepcopy(sample["reports"][0])
            for slot, mass in zip(weighing["balance_point"]["slots"], [20-minor, minor], strict=True):
                slot.update(indicated_g=str(mass), corrected_g=str(mass), fraction=f"{mass}/20")
            for shift, freeze in product([0, 1], [0, 4]):
                direct = cycles["blend"](record, cards, dict(article, initial_K=300+shift, hot_K=355+shift),
                                         dict(protocol, ambient_K=300+shift), freeze, weighing, regular, self.rates)
                ends = [s["contact"][-1] for s in direct["sessions"]]
                for use, row in enumerate(ends, 1):
                    trials.append((row["incremental_front_J_m2"], shift, minor, freeze, use, ends))
        value, shift, x, freeze, use, ends = min(trials)
        self.assertEqual(result["minimum_incremental_front_J_m2"], value)
        case = result["limiting_contact"]
        self.assertEqual((shift, x, freeze, use), (case["shift_K"], case["parts"][1], case["freeze_shift_K"],
                                                  case["use"]))
        for row, end in zip(case["sessions"], ends, strict=True):
            self.assertEqual(row, {k: end[k] for k in row})

        # Prepare each neat ingredient through the recipe reader too. The two
        # slots now hold the same species, so the material has one pure chart.
        controls = {}
        for k, shift, freeze in product("ab", [0, 1], [0, 4]):
            pure = deepcopy(record)
            for slot in pure["slots"]:
                slot["ingredient"]["id"] = k
            direct = cycles["blend"](pure, cards, dict(article, initial_K=300+shift, hot_K=355+shift),
                                     dict(protocol, ambient_K=300+shift), freeze, relaxation=self.rates)
            controls[k, shift, freeze] = [s["contact"][-1]["front_J_m2"] for s in direct["sessions"]]
        differences = []
        for gain, shift, minor, freeze, use, rows in trials:
            differences.append((gain, shift, minor, freeze, use, ""))
            for k in "ab":
                delta = rows[use-1]["front_J_m2"] - controls[k, shift, freeze][use-1]
                differences.append((delta, shift, minor, freeze, use, k))
        value, shift, minor, freeze, use, k = min(differences)
        pair = result["limiting_pair"]
        self.assertEqual(result["minimum_paired_margin_J_m2"], value)
        self.assertEqual((pair["shift_K"], pair["parts"][1], pair["freeze_shift_K"], pair["use"],
                          pair["component"]), (shift, minor, freeze, use, k or None))
        self.assertEqual(pair["sessions"][use-1]["margin_J_m2"], value)

    def test_matching_the_use_reverses_the_apparent_advantage(self):
        run = subprocess.run([sys.executable, "-IB", "-Werror", HERE / "screen.py", C / "screen.json",
                              "--contact", C / "article.json", C / "protocol.json",
                              "--shift-K", "0", "--shift-K", "-5", "--freeze-shift-K", "0",
                              "--freeze-shift-K", "4", "--relaxation",
                              HERE.parents[1] / "lab-notebook/cooling-rate/rates.json", "--include-instant"],
                             timeout=60, capture_output=True, text=True, check=True)
        report = m["document"](StringIO(run.stdout))
        self.assertEqual(report["command_parts"], [45, 5])
        self.assertGreater(report["margin_over_controls_J_m2"], 3600)
        self.assertLess(report["minimum_paired_margin_J_m2"], -2600)
        self.assertEqual(report["paired_choice"]["command_parts"], [48, 2])
        self.assertGreater(report["paired_choice"]["minimum_paired_margin_J_m2"], 320)
        for choice in (report, report["paired_choice"]):
            pair = choice["limiting_pair"]
            self.assertEqual(pair["component"], report["components"][0])
            self.assertEqual((pair["shift_K"], pair["freeze_shift_K"], pair["rate"], pair["use"]),
                             (0, 4, "relaxation", 2))
            self.assertEqual(pair["parts"][1], choice["command_parts"][1] + 1)
            first, last = pair["sessions"]
            self.assertGreater(first["margin_J_m2"], 0)
            self.assertEqual(last["front_J_m2"] - last["reference_front_J_m2"],
                             choice["minimum_paired_margin_J_m2"])
        self.assertFalse(report["admitted"] or report["grants"])

    def test_comparison_rejects_mismatched_reference_and_keeps_the_binding_use(self):
        def trace(*values):
            return [dict(front_J_m2=5+v, sensible_control_front_J_m2=5, incremental_front_J_m2=v)
                    for v in values]
        margin = search["paired_margin"]
        self.assertEqual(margin(trace(3, 2), [trace(1, 1), trace(6, 0)]), (-3, 1, 1))
        self.assertEqual(margin(trace(3, 2), [trace(-1, -2)]), (2, 2, -1))
        self.assertEqual(margin(trace(2, 2), [trace(0, 0)]), (2, 1, -1))
        with self.assertRaises(ValueError):
            margin(trace(1, 2), [trace(2)])
        with self.assertRaisesRegex(ValueError, "sensible baseline"):
            margin(trace(1), [[dict(trace(2)[0], sensible_control_front_J_m2=4)]])

    def test_refinement_uses_the_full_command_grid_including_compromises(self):
        choose = search["joint_choice"]
        # The winners on the individual grids are 2 and 5. Both lose on
        # the other grid. Break the tie between compromises by mass order.
        base = {(5,): (-2,), (4,): (3,), (3,): (4,), (2,): (8,)}
        fine = {(2,): (-1,), (3,): (3,), (4,): (4,), (5,): (7,)}
        self.assertEqual(choose(base, fine), (3,))
        self.assertEqual(choose(fine, base), (3,))
        with self.assertRaisesRegex(ValueError, "align"):
            choose(base, {(2,): (1,)})

    def test_paired_margin_changes_sign_with_dosing_tolerance_and_both_grids_replay(self):
        contact = dict(self.contact, article=dict(self.article, cells=2),
                       protocol=dict(self.protocol, rest_s=1200))
        before = deepcopy(contact)
        exact = screen(**self.spec, contact=contact, refine_by=2)
        self.assertEqual(exact["refinement"]["paired_sign_changes"], [])
        spec = dict(self.spec, tolerance_parts=1)
        base = screen(**spec, contact=contact, refine_by=2)
        details = base.pop("refinement")
        self.assertEqual(contact, before)
        self.assertEqual(base, screen(**spec, contact=contact))
        article = dict(self.article, cells=4, step_s=1.5, grid_K=.05)
        protocol = dict(self.protocol, rest_s=1200, rest_step_s=7.5, probe=dict(self.protocol["probe"], cells=12))
        fine = screen(**spec, contact=dict(contact, article=article, protocol=protocol))
        self.assertEqual(details["fine"], fine)
        change, = details["paired_sign_changes"]
        self.assertEqual(change["command_parts"], [48, 2])
        self.assertGreater(change["base_J_m2"], 150)
        self.assertLess(change["fine_J_m2"], -35)
        choice = details["paired_choice"]
        self.assertEqual(choice["limiting_factor"], 2)
        self.assertEqual(choice["minimum_on_both_J_m2"], change["fine_J_m2"])
        for label, result in (("base", base), ("fine", fine)):
            self.assertEqual(choice[label], result["paired_choice"])
            self.assertEqual(change[label + "_J_m2"], result["minimum_paired_margin_J_m2"])

    def test_explained_pair_matches_separate_recipes_for_each_rate_and_carry(self):
        def replay(parts, shift, rate, component=None):
            record, _ = samples["fixture"]()
            keys = self.spec["components"] if component is None else [component, component]
            for slot, key, amount in zip(record["slots"], keys, parts, strict=True):
                slot["ingredient"]["id"] = key
                slot["commanded_amount"]["value"] = str(amount)
            record["bases"]["feed"].update(total="50", fractions=dict(a=f"{parts[0]}/50", b=f"{parts[1]}/50"))
            article = dict(self.article, initial_K=295.15+shift, hot_K=307.15+shift)
            protocol = dict(self.protocol, ambient_K=295.15+shift)
            direct = cycles["blend"](record, self.spec["scenarios"][0], article, protocol, 4,
                                     relaxation=self.rates if rate == "relaxation" else None)
            self.assertNotIn("control_sessions", direct)
            return direct["sessions"]

        def compare(witness, side, component=None):
            sessions = replay(witness["parts"], witness["shift_K"], witness["rate"], component)
            for row, session, energy in zip(witness["sessions"], sessions, cycles["phase_history"](sessions),
                                            strict=True):
                details = row[side]
                heat, recharge = details["sustained_absorption"], details["recharge"]
                self.assertEqual(heat["time_s"], 300)
                self.assertEqual(recharge["rest_s"], 1800)
                self.assertEqual(heat["front_J_m2"], row["front_J_m2" if side == "article" else "reference_front_J_m2"])
                self.assertEqual({k: (heat if k in heat else recharge)[k] for k in energy}, energy)
                early, resolved = details["initial_touch"]
                self.assertEqual(early, dict(time_s=1, cell_scale_unresolved=True))
                self.assertFalse(resolved["cell_scale_unresolved"])
                self.assertEqual(resolved["time_s"], 10)
                for key in ("article_face_K", "probe_face_K", "front_W_m2"):
                    self.assertEqual(resolved[key], session["contact"][2][key])
            first, second = (r[side]["recharge"] for r in witness["sessions"])
            self.assertAlmostEqual(second["start_inventory_J_m2"], first["after_rest_inventory_J_m2"])

        for x, rate in [(2, "relaxation"), (11, "instant")]:
            spec = dict(self.spec, bounds=[[x, x]], shifts_K=[0, -5])
            contact = dict(self.contact, include_instant=True, explain_pair=True)
            result = screen(**spec, contact=contact)
            pair = result["limiting_pair"]
            self.assertEqual((pair["rate"], pair["control"]), (rate, "pure"))
            compare(pair, "article")
            compare(pair, "reference", pair["component"])
            if x == 2:
                self.assertEqual(result["limiting_contact"]["shift_K"], -5)
                compare(result["limiting_contact"], "article")

    def test_more_front_heat_can_mean_less_transition_heat_on_the_second_use(self):
        contact = dict(self.contact, explain_pair=True)
        spec = dict(self.spec, tolerance_parts=1)
        result = screen(**spec, contact=contact, refine_by=2)
        choice = result["refinement"]["paired_choice"]
        pair = choice["fine"]["limiting_pair"]
        self.assertEqual((pair["parts"], pair["use"]), ([47, 3], 2))
        first, second = pair["sessions"]
        self.assertLess(first["article"]["recharge"]["recharge_fraction"], .61)
        self.assertGreater(first["reference"]["recharge"]["recharge_fraction"], .94)
        article, reference = (second[k]["sustained_absorption"] for k in ("article", "reference"))
        self.assertGreater(second["margin_J_m2"], 320)
        self.assertEqual(second["margin_J_m2"], choice["minimum_on_both_J_m2"])
        self.assertLess(article["transition_J_m2"] - reference["transition_J_m2"], -21)
        self.assertGreater(article["sensible_J_m2"] - reference["sensible_J_m2"], 342)
        self.assertEqual(article["rear_J_m2"], reference["rear_J_m2"])

    def test_tradeoffs_minimize_each_observable_before_selecting_any_blend(self):
        spec = dict(self.spec, bounds=[[2, 5]], tolerance_parts=1, shifts_K=[0, -5])
        contact = dict(self.contact, phase_frontier=True, include_instant=True)
        report = screen(**spec, contact=contact, refine_by=2)
        base = report["phase_frontier"]
        fine = report["refinement"]["fine"]["phase_frontier"]
        both = report["refinement"]["phase_frontier"]
        self.assertEqual(both["nondominated_parts"], [[48, 2], [47, 3], [46, 4]])
        self.assertEqual(both["unresolved_recharge_parts"], [])
        self.assertEqual(len(both["commands"]), 4)
        for x, y, row in zip(base["commands"], fine["commands"], both["commands"], strict=True):
            self.assertEqual(x["command_parts"], row["command_parts"])
            self.assertEqual(y["command_parts"], row["command_parts"])
            for key, limit in [("minimum_transition_J_m2", "transition_limit"),
                               ("minimum_recharge_fraction", "recharge_limit"),
                               ("minimum_paired_margin_J_m2", "margin_limit")]:
                self.assertEqual(row[key], min(x[key], y[key]))
                expected = dict(x[limit], factor=1) if x[key] <= y[key] else dict(y[limit], factor=2)
                self.assertEqual(row[limit], expected)
            pair = row["margin_limit"]
            self.assertEqual(row["minimum_paired_margin_J_m2"], pair["front_J_m2"]-pair["reference_front_J_m2"])
            release = row["recharge_limit"]
            self.assertEqual(release["after_use"], 1)
            self.assertEqual(row["minimum_recharge_fraction"], release["recharged_J_m2"]/release["end_inventory_J_m2"])
        best = both["commands"][0]
        self.assertEqual(best["minimum_paired_margin_J_m2"], report["refinement"]["paired_choice"]["minimum_on_both_J_m2"])
        self.assertEqual(best["margin_limit"]["parts"], [47, 3])
        self.assertEqual(best["transition_limit"]["parts"], [49, 1])
        self.assertEqual(best["transition_limit"]["shift_K"], -5)
        self.assertEqual(best["margin_limit"]["shift_K"], 0)
        self.assertEqual(best["margin_limit"]["factor"], 2)
        self.assertEqual(best["transition_limit"]["factor"], 1)
        self.assertEqual(max(both["commands"], key=lambda row: row["minimum_transition_J_m2"])["command_parts"], [46, 4])

    def test_tradeoffs_against_individual_contacts_both_rates_and_all_offsets(self):
        contact = dict(self.contact, phase_frontier=True, include_instant=True, explain_pair=True,
                       protocol=dict(self.protocol, cycles=3))
        spec = dict(self.spec, bounds=[[10, 11]], tolerance_parts=1)
        result = screen(**spec, contact=contact)
        trials = {}
        for minor, rate in product(range(9, 13), ["instant", "relaxation"]):
            record, _ = samples["fixture"]()
            for slot, key, mass in zip(record["slots"], spec["components"], [50-minor, minor], strict=True):
                slot["ingredient"]["id"] = key
                slot["commanded_amount"]["value"] = str(mass)
            record["bases"]["feed"].update(total="50", fractions=dict(a=f"{50-minor}/50", b=f"{minor}/50"))
            direct = cycles["blend"](record, spec["scenarios"][0], self.article, contact["protocol"], 4,
                                     relaxation=self.rates if rate == "relaxation" else None)
            for use, s in enumerate(direct["sessions"], 1):
                end = s["contact"][-1]
                stored = end["inventory_J_m2"]
                released = stored-s["after_rest"]["inventory_J_m2"]
                trials[minor, rate, use] = end["transition_J_m2"], released/stored
        for command in result["phase_frontier"]["commands"]:
            x = command["command_parts"][1]
            for i, field in enumerate(["minimum_transition_J_m2", "minimum_recharge_fraction"]):
                values = [(v[i], m, use, rate) for (m, rate, use), v in trials.items()
                          if abs(m-x) <= 1 and (i == 0 or use < 3)]
                value, minor, use, rate = min(values)
                self.assertEqual(command[field], value)
                w = command["recharge_limit" if i else "transition_limit"]
                self.assertEqual((w["parts"][1], w["after_use" if i else "use"], w["rate"]), (minor, use, rate))
            self.assertLess(command["minimum_recharge_fraction"], 0)

    def test_unresolved_recharge_survives_a_mixture_of_card_scenarios(self):
        spec = deepcopy(self.spec)
        inactive = {k: dict(card, tm_K=450) for k, card in spec["scenarios"][0].items()}
        spec["scenarios"].append(inactive)
        result = screen(**spec, contact=dict(self.contact, phase_frontier=True), refine_by=2)
        for report in (result, result["refinement"]["fine"], result["refinement"]):
            table = report["phase_frontier"]
            self.assertEqual(table["unresolved_recharge_parts"], [[48, 2]])
            self.assertEqual(table["nondominated_parts"], [])
            row, = table["commands"]
            self.assertIsNone(row["minimum_recharge_fraction"])
            self.assertEqual(row["recharge_limit"]["scenario_index"], 1)
            self.assertEqual(row["minimum_transition_J_m2"], 0)
        for bad in (dict(phase_frontier=1), dict(phase_frontier=True, protocol=dict(self.protocol, cycles=1))):
            with self.assertRaisesRegex(ValueError, "phase_frontier"):
                screen(**spec, contact=dict(self.contact, **bad))
        result = screen(**spec, contact=dict(self.contact, minimum_transition_J_m2=0))
        self.assertEqual(result["phase_frontier"]["selection"]["matching_parts"], [[48, 2]])
        with self.assertRaisesRegex(ValueError, "without resolved transition inventory"):
            screen(**spec, contact=dict(self.contact, recharge_fraction=0))

    def test_refined_only_phase_match_does_not_satisfy_both_grids(self):
        spec = dict(self.spec, bounds=[[3, 3]], tolerance_parts=1, shifts_K=[0, -5])
        contact = dict(self.contact, minimum_transition_J_m2=3000, recharge_fraction=.51, include_instant=True)
        before = deepcopy(contact)
        report = screen(**spec, contact=contact, refine_by=2)
        self.assertEqual(before, contact)
        both = report["refinement"]
        self.assertEqual(both["fine"]["phase_frontier"]["selection"]["matching_parts"], [[47, 3]])
        self.assertEqual(report["phase_frontier"]["selection"]["matching_parts"], [])
        self.assertIsNone(both["phase_frontier"]["selection"]["best_matching_parts"])
        self.assertFalse(report["admitted"] or report["grants"])
        row, = both["phase_frontier"]["commands"]
        self.assertEqual(row["recharge_limit"]["factor"], 1)
        self.assertLess(row["minimum_recharge_fraction"], .51)
        self.assertGreater(row["minimum_recharge_fraction"], .50)

    def test_ternary_phase_selection_checks_the_full_dosing_square(self):
        cards = read(C / "synthetic-cards.json")
        contact = dict(article=dict(self.article, times_s=[0, 10, 30]), protocol=dict(self.protocol, rest_s=60),
                       minimum_transition_J_m2=100)
        args = list(cards), [cards], self.spec["window_K"], 100
        report = screen(*args, [[17, 18], [8, 9]], 1, contact=contact)
        table = report["phase_frontier"]
        self.assertEqual(table["selection"]["matching_parts"], [[75, 17, 8]])
        exact = {}
        for x, y in product(range(16, 20), range(7, 11)):
            one = screen(*args, [[x, x], [y, y]], contact=contact)
            exact[x, y], = one["phase_frontier"]["commands"]
        for row in table["commands"]:
            _, x, y = row["command_parts"]
            offsets = [exact[x+i, y+j] for i, j in product([-1, 0, 1], repeat=2)]
            for metric in ("minimum_paired_margin_J_m2", "minimum_transition_J_m2", "minimum_recharge_fraction"):
                self.assertEqual(row[metric], min(o[metric] for o in offsets))

    def test_phase_target_cli_and_domain(self):
        for key, value in [("minimum_transition_J_m2", -1), ("minimum_transition_J_m2", False),
                           ("minimum_transition_J_m2", float("inf")), ("recharge_fraction", -1),
                           ("recharge_fraction", float("nan")), ("recharge_fraction", 1.01),
                           ("recharge_fraction", True)]:
            with self.subTest(key=key, value=value), self.assertRaises(ValueError):
                screen(**self.spec, contact=dict(self.contact, **{key: value}))
        with self.assertRaisesRegex(ValueError, "require the phase frontier"):
            screen(**self.spec, contact=dict(self.contact, phase_frontier=False, recharge_fraction=0))
        run = subprocess.run([sys.executable, "-IB", "-Werror", HERE / "screen.py", C / "screen.json",
                              "--contact", C / "article.json", C / "protocol.json", "--shift-K", "0",
                              "--shift-K", "-5", "--freeze-shift-K", "4", "--relaxation",
                              HERE.parents[1] / "lab-notebook/cooling-rate/rates.json",
                              "--minimum-transition-J-m2", "3000", "--recharge-fraction", ".5"],
                             timeout=60, capture_output=True, text=True, check=True)
        report = m["document"](StringIO(run.stdout))
        selected = report["phase_frontier"]["selection"]
        self.assertEqual(selected["matching_parts"], [[47, 3]])
        self.assertEqual(selected["positive_margin_parts"], [])
        self.assertEqual(selected["best_matching_parts"], [47, 3])
        self.assertLess(selected["best_matching_margin_J_m2"], 0)
        self.assertEqual(report["paired_choice"]["command_parts"], [48, 2])

    def test_sensible_explanation_has_no_invented_recharge_or_early_observation(self):
        spec = deepcopy(self.spec)
        for card in spec["scenarios"][0].values():
            card["tm_K"] = 450
        contact = dict(self.contact, include_instant=True, explain_pair=True, article=dict(self.article, times_s=[0, 30]))
        result = screen(**spec, contact=contact)
        pair = result["limiting_pair"]
        self.assertEqual(pair["control"], "sensible")
        for row in pair["sessions"]:
            self.assertEqual(row["article"], row["reference"])
            self.assertEqual(row["article"]["initial_touch"], [])
            self.assertIsNone(row["article"]["recharge"]["recharge_fraction"])
            self.assertEqual(row["article"]["sustained_absorption"]["transition_J_m2"], 0)

    def test_both_grid_costs_and_pure_controls_charged_before_solving(self):
        # Each resolution fits alone. The two combined exceed 300000
        # steps only if both pure controls are included. A zero active
        # fraction would fail chart construction if a solve were attempted.
        article = dict(self.article, step_s=1, times_s=[0, 6000], active_mass_fraction=0)
        contact = dict(self.contact, article=article)
        with self.assertRaisesRegex(ValueError, "reduce the contact search"):
            screen(**self.spec, contact=contact, refine_by=2)
        with self.assertRaisesRegex(ValueError, "active mass"):
            screen(**self.spec, contact=contact)
        for factor in (False, 1, 2., 5):
            with self.assertRaisesRegex(ValueError, "refine"):
                screen(**self.spec, contact=self.contact, refine_by=factor)
        with self.assertRaisesRegex(ValueError, "contact test"):
            screen(**self.spec, refine_by=2)

    def test_no_transition_still_counts_and_validates_rates(self):
        spec = deepcopy(self.spec)
        for row in spec["scenarios"][0].values():
            row["tm_K"] = 450
        result = screen(**spec, contact=self.contact)
        self.assertEqual(result["minimum_incremental_front_J_m2"], 0)
        self.assertEqual(result["margin_over_controls_J_m2"], 0)
        self.assertEqual(result["minimum_paired_margin_J_m2"], 0)
        self.assertEqual(result["limiting_pair"]["control"], "sensible")
        self.assertIsNone(result["limiting_pair"]["component"])
        self.assertEqual(result["limiting_contact"]["use"], 1)
        with self.assertRaises(ValueError):
            screen(**spec, contact=dict(self.contact, relaxation={"article": {}}))

    def test_search_beats_equilibrium_selection_but_loses_to_pure(self):
        spec = dict(self.spec, bounds=[[2, 6]], tolerance_parts=1)
        result = screen(**spec, models=["ideal", read(C / "regular.json")], contact=self.contact)
        self.assertEqual(result["command_parts"], [48, 2])
        self.assertEqual(result["ideal_choice"]["command_parts"], [44, 6])
        self.assertGreater(result["minimum_incremental_front_J_m2"],
                           result["equilibrium_choice"]["minimum_incremental_front_J_m2"])
        pure, inactive = result["pure_controls"]
        self.assertEqual(inactive["minimum_incremental_front_J_m2"], 0)
        self.assertLess(result["margin_over_controls_J_m2"], 0)
        self.assertEqual(result["margin_over_controls_J_m2"],
                         result["minimum_incremental_front_J_m2"]-pure["minimum_incremental_front_J_m2"])

    def test_rate_alternatives_are_full_independent_histories(self):
        for x, expected in [(2, "relaxation"), (11, "instant")]:
            spec = dict(self.spec, bounds=[[x, x]])
            slow = screen(**spec, contact=self.contact)
            fast = screen(**spec, contact=dict(self.contact, relaxation=None))
            joint = screen(**spec, contact=dict(self.contact, include_instant=True))
            self.assertEqual(joint["limiting_contact"]["rate"], expected)
            for report, one, two in zip([joint, *joint["pure_controls"]], [slow, *slow["pure_controls"]],
                                        [fast, *fast["pure_controls"]], strict=True):
                key = "minimum_incremental_front_J_m2"
                self.assertEqual(report[key], min(one[key], two[key]))
                witness = report["limiting_contact"]
                reference = one if witness["rate"] == "relaxation" else two
                self.assertEqual(witness, reference["limiting_contact"])

    def test_refuse_unresolved_or_mismatched_thermal_inputs(self):
        for change in (dict(article=dict(self.article, times_s=[0, 1])),
                       dict(article=dict(self.article, hot_K=320)),
                       dict(protocol=dict(self.protocol, ambient_K=300)),
                       dict(article=dict(self.article, front_to_back=["a"])),
                       dict(relaxation=None, include_instant=True), dict(include_instant=1), dict(explain_pair=1),
                       dict(freeze_shifts_K=[-1]), dict(freeze_shifts_K=[]), dict(freeze_shifts_K=[1, 1]),
                       dict(protocol=dict(self.protocol, rest_step_s=.001))):
            with self.assertRaises(ValueError):
                screen(**self.spec, contact=dict(self.contact, **change))

    def test_cli_refuses_unused_options(self):
        for tail in (["--freeze-shift-K", "4"], ["--relaxation", "missing"], ["--include-instant"], ["--explain-pair"],
                     ["--phase-frontier"], ["--minimum-transition-J-m2", "0"], ["--recharge-fraction", "0"],
                     ["--refine-by", "2"], ["--shift-K", "-5"],
                     ["--shift-K", "0", "--shift-K", "0"]):
            run = subprocess.run([sys.executable, "-IB", HERE / "screen.py", C / "screen.json", *tail],
                                 capture_output=True, text=True, check=False, timeout=10)
            self.assertEqual(run.returncode, 2)
            self.assertEqual(m["document"](StringIO(run.stdout))["refusal"], "FCHEM-DATA-COMPOSITION-ENCLOSURE")


if __name__ == "__main__":
    unittest.main(verbosity=2)

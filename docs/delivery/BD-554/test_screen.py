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
                       dict(relaxation=None, include_instant=True), dict(include_instant=1),
                       dict(freeze_shifts_K=[-1]), dict(freeze_shifts_K=[]), dict(freeze_shifts_K=[1, 1]),
                       dict(protocol=dict(self.protocol, rest_step_s=.001))):
            with self.assertRaises(ValueError):
                screen(**self.spec, contact=dict(self.contact, **change))

    def test_cli_refuses_unused_options(self):
        for tail in (["--freeze-shift-K", "4"], ["--relaxation", "missing"], ["--include-instant"],
                     ["--refine-by", "2"], ["--shift-K", "-5"], ["--shift-K", "0", "--shift-K", "0"]):
            run = subprocess.run([sys.executable, "-IB", HERE / "screen.py", C / "screen.json", *tail],
                                 capture_output=True, text=True, check=False, timeout=10)
            self.assertEqual(run.returncode, 2)
            self.assertEqual(m["document"](StringIO(run.stdout))["refusal"], "FCHEM-DATA-COMPOSITION-ENCLOSURE")


if __name__ == "__main__":
    unittest.main(verbosity=2)

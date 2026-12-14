"""Cross-check search against enumeration and the issued-recipe thermal path."""
from copy import deepcopy
from itertools import product
import json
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

    def test_no_transition_still_counts_and_validates_rates(self):
        spec = deepcopy(self.spec)
        for row in spec["scenarios"][0].values():
            row["tm_K"] = 450
        result = screen(**spec, contact=self.contact)
        self.assertEqual(result["minimum_incremental_front_J_m2"], 0)
        self.assertEqual(result["margin_over_controls_J_m2"], 0)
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
        for tail in (["--freeze-shift-K", "4"], ["--relaxation", "missing"], ["--include-instant"]):
            run = subprocess.run([sys.executable, "-IB", HERE / "screen.py", C / "screen.json", *tail],
                                 capture_output=True, text=True, check=False, timeout=10)
            self.assertEqual(run.returncode, 2)
            self.assertEqual(json.loads(run.stdout)["refusal"], "FCHEM-DATA-COMPOSITION-ENCLOSURE")


if __name__ == "__main__":
    unittest.main(verbosity=2)

"""Finite sensor physics, matched histories and pre-final discrimination."""
import json
import runpy
import unittest
from copy import deepcopy
from itertools import product
from pathlib import Path

HERE = Path(__file__).parent
study = runpy.run_path(str(HERE/"probe_study.py"))
foam, cycles = study["foam"], study["cycles"]
sensor = runpy.run_path(str(HERE/"sensor.py"))


def reading(channel, use, time, a, b):
    return {"channel": channel, "use": use, "time_s": time, "candidate_K": a, "uniform_K": b}


def dense_study():
    archive = HERE.parents[1]/"lab-notebook/cooling-rate/probe.jsonl"
    try:
        runs = [json.loads(line) for line in archive.read_text().splitlines()[3:5]]
    except json.JSONDecodeError as exc:
        raise AssertionError(f"Invalid dense study in {archive}, expected JSON on lines 4 and 5") from exc
    grids = [([c["gain_J_m2"][-1] for c in run["cases"]], study["signals"](run["cases"], run["uniform"]))
             for run in runs]
    return grids, runs[0]["study"]["error_K"]


class FiniteProbe(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.pack = foam["inventory"]()

    def setUp(self):
        read = cycles["read"]
        self.test = read(HERE/"foam_pu.json")
        self.test.update(cells=8, times_s=[0, 1, 10, 40], step_s=2)
        self.test["protocol"].update(pressure_Pa=50000, rest_s=20)
        self.layout = read(HERE/"foam_layout.json")
        self.options = read(HERE/"foam_probe.json")
        self.options.update(freeze_grid_s=[600, 60], face_grid_m2K_W=[.04, .005])
        self.compression = read(HERE/"foam_compression.json")
        self.compression["transport"] = "fixed_diffusivity"

    def run_forecast(self, readings=None):
        return study["forecast"](self.pack, "PUF-PCM5.0", self.test, self.layout, self.options,
                                 self.compression, readings)

    def test_grouped_surface_runs_preserve_case_order_and_all_sensor_fields(self):
        values = [.007, .013, .019, .023, .026]
        self.options.update(face_grid_m2K_W=values, freeze_grid_s=[60])
        combined = self.run_forecast()
        rows = []
        self.assertEqual(sorted({c["uniform_index"] for c in combined["cases"]}), [0, 1])
        for face in sorted(values):
            self.options["face_grid_m2K_W"] = [face]
            request = self.run_forecast()
            self.assertEqual(request["uniform"], combined["uniform"])
            rows.extend(request["cases"])
        self.assertEqual(combined["cases"], rows)
        self.assertEqual(json.dumps(combined["cases"], allow_nan=False), json.dumps(rows, allow_nan=False))

    def test_midpoint_temperature_against_analytic_contact(self):
        # Both alpha = 1e-6. At 4 s the nearest reflected image to the sensor
        # is 18 mm away, or 4.5 times 2 sqrt(alpha*t). Probe beta = 3 sqrt(s).
        probe = {"cells": 240, "thickness_m": .012, "rho_kg_m3": 1000, "cp_J_kgK": 1000, "k_W_mK": 1}
        target = dict(probe, name="pad", cells=320, thickness_m=.016, initial_K=300, rho_kg_m3=400, k_W_mK=.4)
        protocol = dict(self.test["protocol"], cycles=1, strain=0, probe=probe, ambient_K=300,
                        loaded_k_W_mK={"pad": .4}, contact_resistance=.001)
        session, = cycles["history"]([target], 306, [0, 1, 4], .005, record_probe=True, **protocol)
        expected = sensor["predict"]([1, 4], 306, 300, 1000, 400, .001, 3.)
        start, early, end = session["contact"]
        self.assertEqual(start["probe_center_K"], 306.)
        self.assertNotIn("front_W_m2", start)
        self.assertTrue(early["cell_scale_unresolved"])
        self.assertFalse(end["cell_scale_unresolved"])
        self.assertAlmostEqual(end["probe_center_K"], expected["sensor_K"][-1], delta=.001)
        self.assertAlmostEqual(end["front_J_m2"]/expected["transferred_J_m2"][-1], 1., delta=.002)
        self.assertGreater(end["probe_center_K"], end["probe_face_K"])

    def test_each_history_matches_controls_and_finite_probe_balance(self):
        self.test["protocol"].update(probe_back_resistance=.1)
        original = deepcopy((self.test, self.options, self.layout, self.compression))
        out = self.run_forecast()
        self.assertEqual(original, (self.test, self.options, self.layout, self.compression))
        self.assertEqual(out["colour"], "Estimated")
        self.assertFalse(out["admitted"] or out["grants"])
        self.assertNotIn("choice_by_minimum_paired_heat", out)
        self.assertEqual((len(out["uniform"]), len(out["cases"])), (4, 16))
        self.assertEqual(out["compatible"]["case_indices"], list(range(16)))
        for resistance in self.options["face_grid_m2K_W"]:
            profile = self.options["profile"]
            design = dict(self.layout, profiles={profile: self.layout["profiles"][profile]},
                          face_resistance_m2K_W={profile: resistance})
            direct = foam["layouts"](self.pack, "PUF-PCM5.0", self.test, design,
                                     self.options["freeze_grid_s"], self.compression)
            matching = [r for r in out["cases"] if r["face_resistance_m2K_W"] == resistance]
            for case, ref in zip(matching, direct["designs"][profile]["cases"], strict=True):
                self.assertEqual(case["load"], ref["load"])
                self.assertEqual(case["uniform_index"], ref["uniform_index"])
                self.assertEqual(case["interface_m2K_W"], ref["interface_m2K_W"])
                control = out["uniform"][case["uniform_index"]]
                for row, standard, baseline, delta in zip(case["contacts"], ref["contacts"],
                                                           control["contacts"], case["gain_J_m2"], strict=True):
                    self.assertEqual(standard, {k: row[k] for k in standard})
                    self.assertEqual(delta, row["front_J_m2"]-baseline["front_J_m2"])
                    self.assertEqual([p["time_s"] for p in row["trace"]], [1, 10, 40])
                    for p in row["trace"]:
                        self.assertAlmostEqual(p["probe_face_K"]-p["article_face_K"], resistance*p["front_W_m2"])
                        self.assertAlmostEqual(p["front_J_m2"]-p["probe_supply_J_m2"],
                                               7000*(303.15-p["probe_mean_K"]), delta=.0001)
        self.assertGreater(matching[0]["contacts"][0]["trace"][-1]["probe_supply_J_m2"], 0.)

    def test_exclude_unresolved_and_final_use_from_all_predictors(self):
        out = self.run_forecast()
        signals = study["signals"]
        columns = signals(out["cases"], out["uniform"])
        self.assertEqual(set(columns), {(use, channel, time) for use in (1, 2) for channel, time in
                                       (("probe_center", 10), ("probe_center", 40), ("rest_face", 20))})
        for r in [*out["cases"], *out["uniform"]]:
            r["contacts"][-1] = {}
        self.assertEqual(columns, signals(out["cases"], out["uniform"]))
        out["cases"][0]["contacts"][0]["rest_unresolved"] = True
        self.assertNotIn((1, "rest_face", 20), signals(out["cases"], out["uniform"]))
        a, b = columns[1, "probe_center", 10][0]
        obs = {"source": "synthetic test", "pressure_Pa": 50000, "profile": "loaded-front",
               "specimen": "PUF-PCM5.0", "contact_s": 40, "rest_s": 20,
               "samples": [reading("probe_center", 1, 10, a, b)]}
        self.assertIn(0, self.run_forecast(obs)["compatible"]["case_indices"])
        for field, value in (("source", ""), ("pressure_Pa", 1), ("profile", "other"), ("samples", None),
                             ("specimen", "PW05"), ("contact_s", 41), ("rest_s", True)):
            with self.assertRaisesRegex(ValueError, "matching specimen"):
                self.run_forecast(dict(obs, **{field: value}))

    def test_plan_from_latest_reading_preserves_both_the_forecast_and_full_plan(self):
        args = (self.pack, "PUF-PCM5.0", self.test, self.layout, self.options, self.compression)
        with self.assertRaisesRegex(ValueError, "requires --readings"):
            study["run"](*args, plan_next=True)
        original = self.run_forecast()
        signals = study["signals"](original["cases"], original["uniform"])
        samples = [reading(k[1], k[0], k[2], *signals[k][0]) for k in [(1, "rest_face", 20), (1, "probe_center", 40)]]
        obs = dict(source="illustrative simulation", pressure_Pa=50000, profile="loaded-front",
                   specimen="PUF-PCM5.0", contact_s=40, rest_s=20, samples=samples)
        before = deepcopy(obs)
        report = study["run"](*args, obs, plan_next=True, plan_readings=True)
        plan = report.pop("next_plan")
        self.assertEqual(obs, before)
        self.assertEqual(report, study["run"](*args, obs, plan_readings=True))
        self.assertEqual(plan["after"], dict(use=1, channel="rest_face", time_s=20))
        self.assertEqual(plan["eligible"], 3)
        self.assertTrue(all(row["use"] == 2 for row in plan["samples"]))
        self.assertEqual(plan["matching_cases"], len(report["compatible"]["case_indices"]))

    def test_refuse_invalid_grids_and_unsupported_inputs(self):
        original = deepcopy(self.options)
        for field, value in (("error_K", -1), ("error_K", True), ("profile", "uniform"),
                             ("face_grid_m2K_W", []), ("face_grid_m2K_W", [.1, .1]),
                             ("face_grid_m2K_W", [0, True]), ("freeze_grid_s", None),
                             ("freeze_grid_s", [60, 60]), ("source", " "), ("extra", 12)):
            self.options = dict(original, **{field: value})
            with self.assertRaises(ValueError):
                self.run_forecast()
        self.options = dict(original, face_grid_m2K_W=list(range(32)), freeze_grid_s=list(range(16)))
        with self.assertRaisesRegex(ValueError, "reduce"):
            self.run_forecast()
        self.options = original
        self.layout.update(face_resistance_m2K_W={"loaded-front": .12})
        with self.assertRaisesRegex(ValueError, "surface overrides"):
            self.run_forecast()

    def test_refinement_retains_both_predictions_for_any_compatible_case(self):
        self.options.update(face_grid_m2K_W=[.005], freeze_grid_s=[60])
        original = deepcopy(self.test)
        base = study["run"](self.pack, "PUF-PCM5.0", self.test, self.layout, self.options,
                            self.compression, refine=True)
        details = base.pop("refinement")
        self.assertEqual(self.test, original)
        self.assertEqual(base, self.run_forecast())
        self.test.update(cells=16, step_s=1)
        self.test["protocol"].update(rest_step_s=1)
        self.test["protocol"]["probe"]["cells"] *= 2
        fine = self.run_forecast()
        self.assertEqual(details["test"], self.test)
        self.assertEqual(details["last_gain_J_m2"], [r["gain_J_m2"][-1] for r in fine["cases"]])
        self.assertEqual(details["fine_compatible"], fine["compatible"])
        # Disjoint candidate sets, a zero margin and a reversal on the finer grid.
        base["compatible"]["case_indices"] = [0]
        fine["compatible"]["case_indices"] = [1]
        for i, (x, y) in enumerate(((3., -4.), (0., 2.), (10., 15.), (-12., -20.))):
            base["cases"][i]["gain_J_m2"][-1] = x
            fine["cases"][i]["gain_J_m2"][-1] = y
        combined = study["refinement"](base, fine)
        self.assertEqual(combined["sign_changes"], [0, 1])
        self.assertEqual(combined["combined"], {"case_indices": [0, 1], "last_use": "ambiguous",
                                                "minimum_gain_J_m2": -4., "maximum_gain_J_m2": 3.})
        fine["cases"].reverse()
        with self.assertRaisesRegex(ValueError, "unaligned"):
            study["refinement"](base, fine)

    def test_surface_scenarios_do_not_become_ranking_options(self):
        design = dict(self.layout, profiles={"a": [4, 0], "b": [4, 0]},
                      face_resistance_m2K_W={"a": .01, "b": .02})
        with self.assertRaisesRegex(ValueError, "duplicate"):
            foam["layouts"](self.pack, "PUF-PCM5.0", self.test, design, compression=self.compression)

    def test_reading_plan_preserves_forecast_and_excludes_unresolved_or_final_samples(self):
        args = self.pack, "PUF-PCM5.0", self.test, self.layout, self.options, self.compression
        for refine in (False, True):
            expected = study["run"](*args, refine=refine)
            planned = study["run"](*args, refine=refine, plan_readings=True)
            plan = planned.pop("reading_plan")
            self.assertEqual(planned, expected)
            self.assertEqual(plan["eligible"], 6)
            for sample in plan["samples"]:
                self.assertIn(sample["use"], (1, 2))
                self.assertIn((sample["channel"], sample["time_s"]),
                              (("probe_center", 10), ("probe_center", 40), ("rest_face", 20)))


class SignalComparison(unittest.TestCase):
    def test_plan_conditions_on_whole_history_and_retains_sign_changes(self):
        key = (1, "probe_center", 60)
        rest = (1, "rest_face", 20)
        x = {key: [(300, 300), (310, 310)], rest: [(290, 290), (291, 290)]}
        y = {key: [(310, 310), (300, 300)], rest: [(291, 290), (291, 290)]}
        grids = [([1, 0], x), ([-1, 0], y)]
        plan = study["minimum_samples"]
        out = plan(grids, .25, after=key, matches=[[0], [1]])
        # Case 0 matches only the first grid. Its gain changes sign on refinement.
        # Its incompatible second-grid thermometer cannot obscure the 1 K gap.
        self.assertEqual(out["sign_changes"], [0])
        self.assertEqual(out["samples"], [dict(use=1, channel="rest_face", time_s=20)])
        self.assertEqual((out["opposite_pairs"], out["indistinguishable_pairs"]), (2, 1))
        touching = plan(grids, .5, after=key, matches=[[0], [1]])
        self.assertEqual((touching["samples"], touching["indistinguishable_pairs"]), ([], 2))
        done = plan(grids, .25, after=rest, matches=[[0], [1]])
        self.assertEqual((done["eligible"], done["samples"], done["indistinguishable_pairs"]), (0, [], 2))
        self.assertEqual(done["precision"], dict(identical_pairs=2, smallest_positive_gap_K=None, witness=None))
        known = plan(grids, .25, after=key, matches=[[1], [1]])
        self.assertEqual((known["opposite_pairs"], known["samples"]), (0, []))
        self.assertEqual(known["precision"], dict(identical_pairs=0, smallest_positive_gap_K=None, witness=None))
        for matches in ([[0]], [[0], []], [[0], [2]], [[0], [1, 1]], [[True], [1]]):
            with self.assertRaises(ValueError):
                plan(grids, .25, after=key, matches=matches)
        for bad in ((float("nan"), 300), (300, True), (300,), (300, float("inf"))):
            invalid = {**x, rest: [bad, x[rest][1]]}
            with self.assertRaisesRegex(ValueError, "paired finite"):
                plan([([1, -1], invalid)], .25, after=key, matches=[[0, 1]])

    def test_future_precision_uses_hardest_fixed_history_and_strict_sensor_limit(self):
        past, earlier, later = (1, "probe_center", 1), (1, "rest_face", 5), (2, "probe_center", 1)
        # The second case can fit on either grid. It differs from case 0 by
        # 2 K then 0 K on grid 0, or 0 K then 1 K on grid 1, in the control.
        x = {past: [(300, 300)]*3, earlier: [(300, 300), (300, 302), (300, 300)],
             later: [(300, 300)]*3}
        y = {past: x[past], earlier: x[later], later: [(300, 300), (300, 301), (300, 300)]}
        grids = [([1, -1, 0], data) for data in (x, y)]
        for error, count in ((.5, 2), (.499, 1)):
            plan = study["minimum_samples"](grids, error, matches=[[0, 1, 2], [1]], after=past)
            self.assertEqual(plan["indistinguishable_pairs"], count)
            self.assertEqual(plan["precision"], dict(identical_pairs=1, smallest_positive_gap_K=1,
                witness=dict(positive=0, nonpositive=1, grids=[0, 1], use=2, channel="probe_center", time_s=1)))
        self.assertEqual(len(plan["samples"]), 2)
        self.assertNotIn("precision", study["minimum_samples"](grids, .5))

    def test_dense_first_probe_and_rest_leave_different_questions(self):
        grids, error = dense_study()
        self.assertEqual(error, .01)
        first, rest = (1, "probe_center", 60), (1, "rest_face", 300)
        for keys in ([first], [first, rest]):
            samples = [reading(k[1], k[0], k[2], *grids[1][1][k][49]) for k in keys]
            fits = [study["compatible"](g, c, .01, samples)["case_indices"] for g, c in grids]
            plan = study["minimum_samples"](grids, .01, after=keys[-1], matches=fits)
            if len(keys) == 1:
                self.assertEqual(plan["matching_histories_by_grid"], [42, 36])
                self.assertEqual(plan["samples"], [dict(use=1, channel="rest_face", time_s=300)])
                self.assertEqual((plan["opposite_pairs"], plan["indistinguishable_pairs"]), (448, 136))
            else:
                self.assertEqual(plan["matching_cases"], 14)
                self.assertEqual(plan["samples"], [])
                self.assertEqual((plan["opposite_pairs"], plan["indistinguishable_pairs"]), (28, 28))
                self.assertEqual(plan["precision"]["identical_pairs"], 2)
                self.assertAlmostEqual(plan["precision"]["smallest_positive_gap_K"], .00014802873545, places=11)

    def test_smallest_schedule_preserves_the_same_opposing_pairs_on_both_grids(self):
        grids, error = dense_study()
        plan = study["minimum_samples"](grids, error)
        chosen = [(s["use"], s["channel"], s["time_s"]) for s in plan["samples"]]
        self.assertEqual(chosen, [(1, "probe_center", 60), (1, "rest_face", 300)])
        (base, x), (fine, y) = grids
        pos = [i for i, v in enumerate(base) if max(v, fine[i]) > 0]
        neg = [i for i, v in enumerate(base) if min(v, fine[i]) <= 0]

        def ambiguous(keys):
            # For each grid pair intersect the closed observation intervals directly.
            return {(i, j) for i, j in product(pos, neg) for a, b in product((x, y), repeat=2)
                    if all(abs(u-v) <= 2*error for k in keys for u, v in zip(a[k][i], b[k][j], strict=True))}

        self.assertEqual(len(pos)*len(neg), plan["opposite_pairs"])
        all_samples = ambiguous(x)
        self.assertEqual(len(all_samples), 384)
        self.assertEqual(len(all_samples), plan["indistinguishable_pairs"])
        self.assertEqual(ambiguous(chosen), all_samples)
        for key in x:
            self.assertGreater(ambiguous([key]), all_samples)

    def test_readings_do_not_switch_grids_and_ties_keep_the_earliest_finish(self):
        first, second = (1, "probe_center", 60), (1, "rest_face", 300)
        clear = [(300, 300), (300, 301)]
        touching = [(300, 300), (300.5, 300)]
        x = {first: clear, second: touching}
        y = {first: touching, second: clear}
        plan = study["minimum_samples"]
        result = plan([([1, 0], x), ([1, -1], y)], .25)
        self.assertEqual(result["indistinguishable_pairs"], 0)
        self.assertEqual(len(result["samples"]), 2)
        self.assertEqual(plan([([1, 0], {second: clear, first: clear})], .25)["samples"],
                         [dict(use=1, channel="probe_center", time_s=60)])
        for gains in ([1, 0], [0, -1]):
            self.assertEqual(plan([(gains, {first: touching})], .25)["samples"], [])
        # No single case changes histories between samples, even on a sign reversal.
        flipped = plan([([1, 0], x), ([-1, 0], x)], .25)
        self.assertEqual((flipped["opposite_pairs"], flipped["indistinguishable_pairs"]), (2, 1))
        self.assertEqual(len(flipped["samples"]), 1)
        common = plan([([1, 0], x), ([1, 0], {second: clear})], .25)
        self.assertEqual((common["eligible"], common["indistinguishable_pairs"]), (1, 1))
        with self.assertRaisesRegex(ValueError, "align"):
            plan([([1], x)], .25)
        with self.assertRaisesRegex(ValueError, "1 to 16"):
            plan([([1, 0], {(1, "probe_center", t): clear for t in range(2, 19)})], .25)

    def test_closed_error_intervals_and_persistent_pair_identity(self):
        columns = {(1, "probe_center", 6): [(300, 300), (300.5, 300), (301, 300)],
                   (1, "rest_face", 9): [(293, 293), (294, 293), (293, 293)]}
        gains = [1, -2, 0]
        score = study["discrimination"]
        self.assertEqual(score(gains, columns, .25)["opposite_pairs"], 2)
        prefix, = score(gains, columns, .25)["prefixes"]
        self.assertEqual(prefix["indistinguishable_pairs"], 0)
        self.assertEqual(prefix["best_single_sample"]["minimum_gap_K"], .5)
        self.assertEqual(prefix["closest_pair"]["maximum_gap_K"], 1.)
        self.assertEqual(score(gains, columns, .5)["prefixes"][0]["indistinguishable_pairs"], 2)
        self.assertEqual(score([1, 2, 3], columns, .1)["prefixes"], [])
        match = study["compatible"]
        first = reading("probe_center", 1, 6, 300.25, 300)
        both = match(gains, columns, .25, [first])
        self.assertEqual(both["last_use"], "ambiguous")
        self.assertEqual(both["case_indices"], [0, 1])
        second = reading("rest_face", 1, 9, 294, 293)
        self.assertEqual(match(gains, columns, .25, [first, second])["case_indices"], [1])
        with self.assertRaisesRegex(ValueError, "no single"):
            match(gains, columns, .25, [dict(first, candidate_K=301), second])
        with self.assertRaisesRegex(ValueError, "no single"):
            match(gains, columns, .25, [dict(first, uniform_K=299)])
        for bad in ([], [first, first], [dict(first, use=True)], [dict(first, use=2)],
                    [dict(first, time_s=1)], [dict(first, channel="face")],
                    [dict(first, candidate_K=True)], [dict(first, uniform_K=0)], [dict(first, gain=1)]):
            with self.assertRaises(ValueError):
                match(gains, columns, .25, bad)


if __name__ == "__main__":
    unittest.main(verbosity=2)

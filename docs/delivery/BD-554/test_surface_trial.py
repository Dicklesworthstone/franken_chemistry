"""Independent extrema, uncertainty and custody checks for the two-feed trial."""
from fractions import Fraction as Q
from itertools import product
import json
from pathlib import Path
import subprocess
import sys
import unittest

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import surface_trial as trial


def batch(t, d=980, dt=Q(1, 10), dd=Q(1, 5)):
    return dict(code="illustrative", unresolved=[], tension_mN_m=(t-dt, t+dt), density_kg_m3=(d-dd, d+dd))


def group(*values):
    return [batch(*values) for _ in range(3)]


class TwoFeeds(unittest.TestCase):
    def test_public_command_ranks_all_routes_and_retains_the_losing_estimator(self):
        output = subprocess.check_output([sys.executable, "-IB", "-Werror", HERE/"surface_trial.py", "compare"])
        result = json.loads(output)
        self.assertEqual((result["colour"], result["admitted"], result["grants"]), ("Estimated", False, []))
        self.assertFalse(result["independent_custody_verified"])
        self.assertEqual((result["eligible_paths"], result["reported_passing_paths"]), (161, 0))
        models = result["variants"]
        self.assertEqual(set(models), {"ideal", "unifac", "volume", "fourth", "mole"})
        self.assertEqual(models["ideal"]["ids"], [f"chang-12-{i}" for i in range(36, 40)])
        self.assertEqual(models["unifac"]["ids"], [f"chang-12-{i}" for i in range(29, 33)])
        self.assertEqual(models["ideal"]["ids"], models["fourth"]["ids"])
        self.assertEqual(result["distinct_selections"], 4)
        self.assertFalse(any(v["reported_pass"] for v in models.values()))
        self.assertEqual([round(x, 2) for x in models["ideal"]["predicted_mN_m"]], [29.24, 31.08])
        self.assertFalse(result["grid_screen_after_reveal"]["uncalibrated"]["nominal_within_limits"])
        self.assertEqual(result["grid_points"], 41)
        self.assertEqual([x["fraction_B"] for x in result["supplementary_points"]], [.55, .725])
        panel = result["joint_screen_after_reveal"]
        self.assertAlmostEqual(panel["slack_mN_m"], .345974064763295)
        self.assertAlmostEqual(panel["slack_kg_m3"], 1.0001388442857)
        for key in ("slack_mN_m", "slack_kg_m3"):
            self.assertGreater(result["five_point_screen_after_reveal"][key], panel[key])

    def test_all_grid_masses_close_and_the_quarter_is_not_rounded(self):
        path, _ = trial.design()
        for i, point in enumerate(path):
            f = Q(i, 40)
            self.assertEqual(sum(point["grams"].values()), 100)
            for key in trial.COMPONENTS:
                self.assertEqual(point["grams"][key],
                                 path[0]["grams"][key]*(1-f) + path[-1]["grams"][key]*f)
        self.assertEqual(path[10]["grams"]["PG"], Q("57.775"))

    def test_tight_range_against_enumeration_including_a_wide_single_interval(self):
        # The open interior can minimize the range. Include all integer points, not just corners.
        bands = [(0, 0), (0, 4), (1, 2), (3, 4), (2, 2)]
        for box in product(bands, repeat=3):
            spans = [max(p)-min(p) for p in product(*(range(a, b+1) for a, b in box))]
            self.assertEqual(trial.span(box), (min(spans), max(spans)), box)

    def test_guarded_limits_use_extreme_means_but_every_batch_must_be_in_band(self):
        def decision(*groups, density=True):
            return trial.assess(groups, density_limit=density)["decision"]
        self.assertEqual(decision(group(29), group(Q("30.8"))), "within")
        self.assertEqual(decision(group(29), group(Q("30.800000000000001"))), "unresolved")
        self.assertEqual(decision(group(29), group(Q("31.21"))), "outside")
        self.assertEqual(decision(group(30), group(30, 990)), "unresolved")
        self.assertEqual(decision(group(30), group(30, 991)), "outside")
        self.assertEqual(decision(group(30), group(30, 991), density=False), "within")
        self.assertEqual(decision(group(30), [batch(27), batch(31), batch(31)]), "outside")
        # The displayed spread rounds to the limit. The exact decision must survive serialization.
        raw = trial.assess([group(29), group(Q("30.8") + Q("1e-17"))], density_limit=False)
        shown = json.loads(trial.encode(raw))
        self.assertEqual(shown["point_means"]["spread_mN_m"][1], 2)
        self.assertEqual(Q(shown["exact_worst_margins"]["spread_mN_m"]), -Q("1e-17"))
        self.assertNotIn("spread_kg_m3", shown["exact_worst_margins"])
        # Clipping one uncertain replicate to the band can force the whole mean above 30.
        high = [batch(28, 980, 3), batch(Q("31.9")), batch(Q("31.9"))]
        self.assertEqual(decision(group(Q("28.1")), high), "outside")

    def test_evaporation_and_component_exchange_cannot_hide_behind_total_mass(self):
        target = {"IPA": 19, "PG": 66, "water": 15}
        row = dict(code="a", batch="a", grams={k: [v, Q(".001")] for k, v in target.items()},
                   before_g=[100, Q(".001")], after_g=[100, Q(".001")],
                   before_K=[trial.TARGET, Q(".01")], after_K=[trial.TARGET, Q(".01")],
                   tension_mN_m=[30, Q(".01")], density_kg_m3=[980, Q(".05")])
        limits = dict.fromkeys(trial.LIMITS, Q(".02"))
        self.assertEqual(trial.inspect(row, target, limits)["unresolved"], [])
        row["grams"]["IPA"][0] -= 1
        row["grams"]["water"][0] += 1
        row["after_g"][0] -= Q(".019")
        row["after_K"][0] += Q(".1")
        measured = trial.inspect(row, target, limits)
        self.assertCountEqual(measured["unresolved"], ["component_error_g", "mass_change_g", "temperature_error_K"])
        self.assertEqual(trial.assess([[measured]*3, group(30)], density_limit=True)["decision"], "unresolved")

    def test_invalid_uncertainty_and_repeated_fields_refuse(self):
        for pair in ([1, 0], [False, 1], [1, 1], [1, -1], [30], "30", None):
            with self.assertRaises(ValueError):
                trial.interval(pair)
        for raw in ('{"a":3,"a":4}', '{"a":NaN}', '{"a":1e999}'):
            with self.assertRaises(ValueError):
                trial.decode(raw)

    def test_sample_labels_are_specific_to_the_study_and_preassigned_inputs(self):
        groups = ["blend-0", "blend-50", "direct-50", "blend-100"]
        original = trial.schedule(groups, "a", "b", "c")
        self.assertEqual(original, trial.schedule(reversed(groups), "a", "b", "c"))
        self.assertCountEqual([(r["point"], r["replicate"]) for r in original], product(groups, range(1, 4)))
        for changed in (("x", "b", "c"), ("a", "x", "c"), ("a", "b", "x")):
            fresh = trial.schedule(groups, *changed)
            self.assertTrue({r["code"] for r in original}.isdisjoint(r["code"] for r in fresh))

    def test_score_keeps_each_batch_and_separates_midpoint_from_primary_screen(self):
        # Exercise the scorer with an illustrative panel on public compositions.
        # No private control composition or experimental observation is needed.
        path, design_hash = trial.design()
        groups = {f"blend-{25*i}": dict(route="revised", grams=path[10*i]["grams"]) for i in range(5)}
        groups["direct-50"] = dict(route="direct", grams=path[20]["grams"])
        for route in ("ideal", "unifac"):
            for i in range(4):
                groups[f"{route}-{i}"] = dict(route=route, grams=path[10*i]["grams"])
        protocol = dict(groups=groups, settings=dict.fromkeys(trial.LIMITS, .1) | {"extend_grid": False},
                        schedule=trial.schedule(groups, "illustrative", "public", design_hash))
        key = protocol["commitment"] = trial.digest(trial.encode(protocol).encode())
        data = trial.blank_observations(protocol)
        self.assertEqual(len(data["rows"]), 42)
        self.assertNotIn("blend-", trial.encode(data))
        data.update(source="arithmetic example", origin="illustrative")
        for slot, row in zip(protocol["schedule"], data["rows"], strict=True):
            target = groups[slot["point"]]
            row.update(batch=row["code"], grams={k: [v, .001] for k, v in target["grams"].items()},
                       before_g=[100, .01], after_g=[100, .01], before_K=[298.15, .01], after_K=[298.15, .01],
                       tension_mN_m=[33 if target["route"] == "direct" else 30, .05], density_kg_m3=[980, .2])
        raw = trial.encode(data).encode()
        result = trial.score(protocol, key, raw)
        self.assertEqual(result["screens"]["revised"]["decision"], "within")
        self.assertEqual(result["screens"]["revised_with_direct_midpoint"]["decision"], "outside")
        self.assertEqual(result["direct_minus_blended_midpoint"]["mean_mN_m"], [Q("2.9"), Q("3.1")])
        self.assertEqual(sum(len(p["batches"]) for p in result["points"].values()), 42)
        self.assertFalse(result["admitted"])
        self.assertEqual(result["grants"], [])
        data["rows"][0]["batch"] = data["rows"][1]["batch"]
        with self.assertRaisesRegex(ValueError, "repeated batch"):
            trial.score(protocol, key, trial.encode(data).encode())
        protocol["settings"]["mass_closure_g"] = 1
        with self.assertRaisesRegex(ValueError, "commitment"):
            trial.score(protocol, key, raw)

    def test_public_forecast_must_not_stand_in_for_missing_control_compositions(self):
        settings = dict(study="demo", seed="1", source="illustrative", extend_grid=False,
                        **dict.fromkeys(trial.LIMITS, 1))
        with self.assertRaisesRegex(ValueError, "original complete"):
            trial.plan(trial.encode(settings), trial.archive("forecast.json"))


if __name__ == "__main__":
    unittest.main()

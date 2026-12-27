"""Binding and ledger controls for exposure.py duty. No acquired observations."""
from copy import deepcopy
from fractions import Fraction as F
from math import nextafter, inf
from pathlib import Path
import runpy
import unittest

HERE = Path(__file__).resolve().parent
fixtures = runpy.run_path(str(HERE / "test_slab.py"))
api = fixtures["api"]
duty = runpy.run_path(str(HERE / "reheat_duty.py"))


def example(counted=False):
    report, heating = fixtures["counted_articles" if counted else "article"]()
    heating["melt_fraction"] = [[301, 0], [302, .25], [303, .25], [304, 1]]
    return report, heating


def prepare(report, heating, q="0.1", step="0.01"):
    api["prepare_histories"](report, heating)
    return duty["prepare"](report, heating, q, step)


def two_stages():
    report, heating = example()
    stages = report["coupled"]["stages"]
    extra = deepcopy(stages[0])
    extra.update(label="second", elapsed_s="200")
    extra["numerical_diagnostics"]["work_evaluations"] = 20
    stages.append(extra)
    capacity = deepcopy(report["stage_capacities"][0])
    capacity.update(label="second", elapsed_s="200")
    report["stage_capacities"].append(capacity)
    return report, heating


class Reheat(unittest.TestCase):
    def test_melting_weights_are_not_crystallization_weights_or_a_second_discount(self):
        report, heating = example()
        request = prepare(report, heating)
        self.assertEqual(request["chart"], [["301", "0"], ["302", "1/4"], ["303", "1/4"], ["304", "1"]])
        self.assertEqual(request["depth_mm"], "1")
        self.assertEqual(request["duration_s"], "50")
        self.assertEqual(request["flux_W_m2"], "1/10")
        self.assertEqual(request["step_W_m2"], "1/100")
        article, = request["stages"][0]["articles"]
        # Released 80 J (one half of cooling), recovered 50 J (one quarter of melting).
        self.assertEqual(article, dict(source="light", origin="illustrative", count=1, mass_g="10",
                                       initial_K="300", recovered_fraction="1/4", available_J=["50", "50"]))

    def test_recipe_has_its_own_selected_mass_and_binding(self):
        report, heating, _ = fixtures["Recharged"]().recipe_article()
        heating["melt_fraction"] = [[301, 0], [302, 1]]
        row, = prepare(report, heating)["stages"][0]["articles"]
        self.assertEqual((row["mass_g"], row["origin"], row["available_J"]), ("10", "computed", ["50", "50"]))
        with self.assertRaises(ValueError):
            prepare(report, dict(heating, capsule_slot="another"))
        with self.assertRaises(ValueError):
            prepare(dict(report, selected_inventory={}), heating)
        weighed, test = example()
        with self.assertRaises(ValueError):
            prepare(dict(weighed, thermal_inventory=report["thermal_inventory"]), test)

    def test_counted_order_and_the_individual_states_survive(self):
        sample, test = example(True)
        request = prepare(sample, test)
        sample["observations"].reverse()
        self.assertEqual(prepare(sample, test), request)
        self.assertEqual([(a["source"], a["count"], a["mass_g"], a["initial_K"], a["recovered_fraction"],
                           a["available_J"]) for a in request["stages"][0]["articles"]],
                         [("heavy", 3, "11", "601/2", "1/8", ["25", "25"]),
                          ("light", 1, "10", "300", "1/4", ["50", "50"])])

    def test_a_bad_member_or_mean_never_yields_a_common_answer(self):
        for change in ("count", "mean", "units", "budget", "grants", "recipe", "work"):
            sample, test = example(True)
            member = sample["observations"][0]
            report = member["report"]
            if change == "count":
                member["count"] = True
            elif change == "mean":
                sample["stage_means"][0]["available_total"]["lo"] = 90
            elif change == "units":
                report["stage_capacities"][0]["next_melt_capacity"]["available_total"]["unit"] = "J/g"
            elif change == "budget":
                report["coupled"]["controls"]["maximum_work"] += 1
            elif change == "grants":
                report["coupled"]["grants"] = ["bad"]
            elif change == "recipe":
                report["recipe_blake3"] = "c"*64
            else:
                sample["work_evaluations"] = 10
            with self.subTest(change=change), self.assertRaises(ValueError):
                prepare(sample, test)

    def test_prior_stage_label_energy_and_work_are_checked_too(self):
        report, test = two_stages()
        self.assertEqual([s["elapsed_s"] for s in prepare(report, test)["stages"]], ["100", "200"])
        for change in ("empty", "duplicate", "released", "elapsed", "work", "max", "truncated", "balance"):
            row = deepcopy(report)
            first, later = row["coupled"]["stages"]
            inventory = row["stage_capacities"][0]
            if change in ("empty", "duplicate"):
                first["label"] = inventory["label"] = "" if change == "empty" else later["label"]
            elif change == "released":
                first["released_crystallization_energy_j"] = 50
            elif change == "elapsed":
                first["elapsed_s"] = inventory["elapsed_s"] = "99"
            elif change == "work":
                first["numerical_diagnostics"]["work_evaluations"] = 20
            elif change == "max":
                row["coupled"]["controls"]["maximum_work"] = 20_000_001
            elif change == "truncated":
                row["stage_capacities"].pop(0)
            else:
                inventory["next_melt_capacity"]["available_total"]["hi"] = 51
            with self.subTest(change=change), self.assertRaises(ValueError):
                prepare(row, test)

    def test_outward_rounding_matters_even_inside_the_legacy_balance_tolerance(self):
        report, test = example()
        result = report["stage_capacities"][0]["next_melt_capacity"]["available_total"]
        result.update(lo=nextafter(50., -inf), hi=nextafter(50., inf))
        report["final_next_melt_capacity"]["available_total"] = result.copy()
        row, = prepare(report, test)["stages"][0]["articles"]
        self.assertEqual(list(map(F, row["available_J"])), [F(result["lo"]), F(result["hi"])])
        result["lo"] = result["hi"]
        report["final_next_melt_capacity"]["available_total"] = result.copy()
        with self.assertRaisesRegex(ValueError, "enclose"):
            prepare(report, test)

    def test_invalid_charts_dimensions_and_unrelated_grid_controls_refuse(self):
        r, t = example()
        for field, value in (
            ("area_m2", 0), ("thickness_m", True), ("hot_K", 300), ("resistance_before", -1),
            ("cp_J_kgK", 1), ("k_W_mK", 1e-13), ("cells", True), ("step_s", 0),
            ("times_s", [1, 2]), ("times_s", [0, 20, 20]), ("times_s", [0, 20, 19]),
            ("melt_fraction", [[301, 0], [301, 1]]), ("melt_fraction", [[300, 0], [302, 1]]),
            ("melt_fraction", [[301, 0], [302, .2]]), ("melt_fraction", [[301 + i, i/32] for i in range(33)]),
            ("heating_source", ""), ("weighing_record_blake3", "d"*64), ("probe", {}),
        ):
            with self.subTest(field=field, value=value), self.assertRaises(ValueError):
                prepare(r, dict(t, **{field: value}))

    def test_controller_must_land_exactly_on_a_positive_request(self):
        r, t = example()
        for q, step in [("0", None), ("1e3", None), ("1/2", None), ("-1", None), ("1", "0.3"),
                        ("１", None), ("1", "0"), ("51", "2"), ("2", "0.000000000001")]:
            with self.subTest(q=q, step=step), self.assertRaises(ValueError):
                prepare(r, t, q, step)
        self.assertEqual(prepare(r, t, "1", "0.000000000001")["step_W_m2"], "1/1000000000000")
        self.assertIsNone(prepare(r, t, "1", None)["step_W_m2"])

    def test_replay_decimals_are_never_rounded_onto_a_threshold(self):
        def decode(raw):
            return duty["decode_settings"](raw, api["m"]["unique"])
        self.assertEqual(decode(b'{"x":[0.1,1e-12]}'), {"x": [.1, 1e-12]})
        for raw in (b'null', b'{"x":0.10000000000000001}', b'{"x":1e-500}', b'{"x":NaN}',
                    b'{"x":1e999}', b'{"x":1,"x":1}'):
            with self.subTest(raw=raw), self.assertRaises(ValueError):
                decode(raw)


class ScanTargets(unittest.TestCase):
    def test_exact_partition_including_a_single_supported_heat(self):
        def contains(band, value):
            if not band or value < F(band["lo"]):
                return False
            return value <= F(band["hi"]) if band["hi_inclusive"] else value < F(band["hi"])

        for hi in (F(1), F(2), F("201/100")):
            for required in (F(0), F(1), F(4, 3), F(2), hi, F(3), None):
                for proven in (required, F(2), F(3), None):
                    if proven is not None and (required is None or required > proven):
                        continue
                    bands = duty["scan_ranges"](F(1), hi, required, proven)
                    for x in (F(1), hi, F(999, 1000), hi+F(1, 100000), F(4, 3), F(199, 100), F(2)):
                        expected = "unresolved"
                        if required is None or x < required:
                            expected = "excluded"
                        elif proven is not None and x >= proven:
                            expected = "sufficient"
                        self.assertEqual([k for k, b in bands.items() if contains(b, x)],
                                         [expected] if 1 <= x <= hi else [])
                    for band in bands.values():
                        if band is None:
                            continue
                        grid = [i for i in range(99, 203) if contains(band, F(i, 100))]
                        self.assertEqual(band["at_hundredths"], [f"{i/100:.2f}" for i in (min(grid), max(grid))]
                                         if grid else None)

    def test_strict_decimal_and_rational_cutoffs_do_not_leak(self):
        split = duty["scan_ranges"](F(190), F(210), F("200.89"), F("200.890001"))
        self.assertEqual(split["excluded"]["at_hundredths"], ["190.00", "200.88"])
        self.assertEqual(split["sufficient"]["at_hundredths"], ["200.90", "210.00"])
        self.assertEqual(split["unresolved"]["at_hundredths"], ["200.89", "200.89"])
        small = duty["scan_ranges"](F(1), F(2), F(4, 3), F("1.334"))
        self.assertIsNone(small["unresolved"]["at_hundredths"])
        self.assertEqual(small["unresolved"]["lo"], "4/3")
        with self.assertRaises(ValueError):
            duty["scan_ranges"](F(190), F(210), F(201), F(200))

    def test_common_support_uses_two_different_limiting_articles(self):
        sample, heating = example(True)
        stages = prepare(sample, heating)["stages"]
        # This unit test exercises just the inverse projection on a declared scan range.
        # Effective weights are 1/4 and 1/2 g. The two articles need 92 and 90,
        # and suffice from 96 and 104 J/g-core respectively.
        for row in sample["observations"]:
            row["report"]["melting_dsc"]["enthalpy"]["quantity"].update(lo="85", hi="110")
        stage, = stages
        heavy, light = stage.pop("articles")
        stage["observations"] = [heavy, light]
        heavy["heat_targets"] = dict(necessary_J="23", sufficient_J="24")
        light["heat_targets"] = dict(necessary_J="45", sufficient_J="52")
        duty["project_scan"](sample, stages)
        common = stage["scan_targets"]
        self.assertEqual(common["necessary_set_by"], ["heavy"])
        self.assertEqual(common["sufficient_set_by"], ["light"])
        self.assertEqual(common["excluded"]["at_hundredths"], ["85.00", "91.99"])
        self.assertEqual(common["unresolved"]["at_hundredths"], ["92.00", "103.99"])
        self.assertEqual(common["sufficient"]["at_hundredths"], ["104.00", "110.00"])
        heavy["recovered_fraction"] = "0"
        duty["project_scan"](sample, stages)
        self.assertEqual(stage["scan_targets"]["excluded"]["at_hundredths"], ["85.00", "110.00"])
        heavy["heat_targets"].update(necessary_J="0", sufficient_J="0")
        duty["project_scan"](sample, stages)
        self.assertEqual(stage["scan_targets"]["necessary_set_by"], ["light"])
        sample["observations"][0]["report"]["melting_dsc"]["enthalpy"]["quantity"]["hi"] = "109"
        with self.assertRaisesRegex(ValueError, "one common"):
            duty["project_scan"](sample, stages)

    def test_joint_heat_remains_tied_to_its_selected_coordinate(self):
        recipe, _, _ = fixtures["Recharged"]().recipe_article()
        recipe["melting_dsc"]["enthalpy"]["quantity"].update(lo="90", hi="110")
        recipe["selected_realization"]["melting_segment"] = dict(enthalpy_j_per_g_core="100")
        self.assertEqual(duty["retained_scan"](recipe), (100, 100))
        for value, expected in (("0", F(0)), ("1", None), (None, None)):
            self.assertEqual(duty["per_core"](value, F(0)), expected)
        with self.assertRaises(ValueError):
            duty["per_core"]("-1", F(1))


if __name__ == "__main__":
    unittest.main()

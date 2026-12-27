"""Run with python3 -IB docs/delivery/FW-73/test_repeat.py (NumPy and SciPy)."""
import contextlib
import io
import json
import math
import runpy
import subprocess
import sys
import tomllib
import unittest
from fractions import Fraction as F
from pathlib import Path

HERE = Path(__file__).resolve().parent
COMMAND = HERE / "repeat.py"
m = runpy.run_path(str(COMMAND))
model = runpy.run_path(str(HERE / "accuracy.py"))
s = model["flatten"](tomllib.loads((HERE / "scenario.toml").read_text(encoding="utf-8")))
EXAMPLE = "26.19 113.4 --shifts 2 2 --shifts 4 2"
ENDPOINTS = ("first_60s", "first_1800s", "repeat_60s", "repeat_1800s")


def compare(argv):
    return m["compare"](m["parse"](argv.split()))


def uninterrupted(cells, rest_s):
    """Independent schedule and heat accounting for the 4 K rival. Never call carry, drive or report.

    Keep one column alive. At each switch change just the exposed surface conductance in its flux
    operator and Jacobian. Reconstruct cumulative heat from the implicit boundary flux and check it
    against absolute enthalpy. This shares the cell integrator, so it cannot test the constitutive law.
    """
    t0 = 295.15
    mid = 299.34
    layer = {
        "name": "specimen", "cells": cells, "thickness_m": .025, "rho_kg_m3": 118.2, "k_W_mK": .039,
        "cp_J_kgK": 1620, "initial_K": t0, "initial_J_g": 0., "resistance_before": .03,
        "melt": [[mid - 1.315, 0.], [mid + 1.315, 11.34]],
        "freeze": [[mid - 5.315, 0.], [mid - 2.685, 11.34]],
    }
    col = model["slab"]["Column"]([layer], None)
    history = []
    heat = []
    for duration, coarse_step, resistance, boundary in [
        (60, 1, .03, 307.15), (1740, 10, .03, 307.15), (rest_s, 60, .10, t0),
        (60, 1, .03, 307.15), (1740, 10, .03, 307.15),
    ]:
        col.g[0] = 1 / (resistance + .025 / (2 * cells * .039))
        col.diag[0] = col.g[0] + col.g[1]
        steps = duration // coarse_step * (cells // 100)
        dt = duration / steps
        for _ in range(steps):
            if not col.step(dt, boundary, t0):
                raise ArithmeticError("uninterrupted reference needed a subdivision")
            heat.append(dt * col.g[0] * (boundary - col.t[0]))
        stored = 118.2 * .025 * (1620 * (col.t.mean() - t0) + 1000 * col.q.mean())
        if not math.isclose(math.fsum(heat), stored, abs_tol=.001, rel_tol=0):
            raise ArithmeticError("boundary and stored energies differ")
        history.append((stored, col.t.mean(), 118.2 * .025 * 1000 * col.q.mean()))
    return history


class History(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        p = subprocess.run([sys.executable, "-IB", str(COMMAND), *EXAMPLE.split(), "--json"],
                           cwd=HERE.parent, timeout=180, check=True, stdout=subprocess.PIPE, text=True)
        cls.result = json.loads(p.stdout)
        cls.good, cls.reversal = cls.result["cases"]

    def test_two_exposed_controls_on_both_grids(self):
        report = self.result
        self.assertEqual((report["colour"], report["admitted"], report["grants"]), ("Estimated", False, []))
        self.assertEqual(report["product_verdict"], "Indeterminate")
        self.assertIn("OPEN-OWN-11", report["product_threshold"])
        self.assertIn("lot", report["next_measurement"])
        self.assertEqual(report["protocol"]["rest_s"], 28800)
        self.assertEqual(report["leader_across_cases"], dict(zip(ENDPOINTS, ["rival"] * 2 + ["unresolved"] * 2)))
        for case, winner, second in [(self.good, "rival", [.458, .459]), (self.reversal, "reference", [-6.024, -6.023])]:
            self.assertEqual(case["leader"], dict(zip(ENDPOINTS, ["rival"] * 2 + [winner] * 2)))
            self.assertEqual([g["cells"] for g in case["grids"]], [100, 200])
            for grid, a, b in zip(case["grids"], [.458, .459], second, strict=True):
                for k in ENDPOINTS:
                    delta = grid["difference_kJ_m2"][k]
                    self.assertAlmostEqual(delta, (grid["rival"][k]["front_J_m2"] -
                                                   grid["reference"][k]["front_J_m2"]) / 1000)
                self.assertAlmostEqual(grid["difference_kJ_m2"]["first_1800s"], a, delta=.001)
                self.assertAlmostEqual(grid["difference_kJ_m2"]["repeat_1800s"], b, delta=.001)

    def test_uninterrupted_slab_and_absolute_energy_across_both_switches(self):
        for grid in self.reversal["grids"]:
            rows = uninterrupted(grid["cells"], 28800)
            for (heat, mean, inventory), k, start in zip(rows, [*ENDPOINTS[:2], "after_rest", *ENDPOINTS[2:]],
                                                         [0., 0., rows[1][0], rows[2][0], rows[2][0]], strict=True):
                item = grid["rival"][k]
                self.assertAlmostEqual(item["front_J_m2"], heat - start, delta=.001)
                self.assertAlmostEqual(item["mean_K"], mean, delta=1e-7)
                self.assertAlmostEqual(item["inventory_J_m2"], inventory, delta=.001)
                self.assertLess(abs(item["residual_J_m2"]), .001)
                self.assertEqual(item["rear_J_m2"], 0.)

    def test_first_contact_matches_fw73_and_second_does_not_reset(self):
        for grid, factor in zip(self.reversal["grids"], [1, 2], strict=True):
            for key, tm, h in [("reference", 25.69, 103.4), ("rival", 26.19, 113.4)]:
                direct = model["contact"](s, tm, h, 100 * factor, [60, 1800], factor)
                for k, want in zip(ENDPOINTS[:2], direct, strict=True):
                    self.assertAlmostEqual(grid[key][k]["front_J_m2"] / 1000, want["heat_kJ_m2"], delta=1e-6)
            a = grid["rival"]
            self.assertGreater(a["first_1800s"]["front_J_m2"] - a["repeat_1800s"]["front_J_m2"], 6000)
            self.assertGreater(a["after_rest"]["inventory_J_m2"], 0.)

    def test_inventory_is_neither_full_capacity_nor_total_heat(self):
        for case, loaded, capacity in [(self.good, 1., .831), (self.reversal, .480, .399)]:
            a = case["grids"][1]["rival"]
            self.assertEqual(a["initial_inventory_J_m2"], 0.)
            self.assertAlmostEqual(a["released_fraction_of_unloading_inventory"], loaded, delta=.001)
            self.assertAlmostEqual(a["released_fraction_of_full_capacity"], capacity, delta=.001)
            self.assertAlmostEqual(a["released_J_m2"], -a["after_rest"]["transition_J_m2"], delta=.001)
            self.assertLess(a["released_J_m2"], -a["after_rest"]["front_J_m2"])
            self.assertAlmostEqual(a["released_J_m2"] / (118.2 * .025 * .1 * 113400),
                                   a["released_fraction_of_full_capacity"])

    def test_preloaded_and_inert_foams(self):
        unmelted = m["history"](model, s, 60, 38., 180., 4., 1)
        self.assertIsNone(unmelted["released_fraction_of_unloading_inventory"])
        self.assertEqual(unmelted["released_fraction_of_full_capacity"], 0.)
        self.assertEqual(unmelted["first_1800s"]["transition_J_m2"], 0.)
        partial = m["history"](model, s, 60, 22., 180., 0., 1)
        self.assertAlmostEqual(partial["initial_inventory_J_m2"], 118.2 * .025 * .1 * 180000 / 2)
        first = partial["first_1800s"]
        self.assertAlmostEqual(partial["initial_inventory_J_m2"] + first["transition_J_m2"],
                               first["inventory_J_m2"])
        self.assertAlmostEqual(partial["released_fraction_of_unloading_inventory"],
                               partial["released_J_m2"] / first["inventory_J_m2"])

    def test_only_paired_alternatives_are_computed_and_order_cannot_choose_a_winner(self):
        swapped = compare("26.19 113.4 --shifts 4 2 --shifts 2 2")
        self.assertEqual(self.result, {**swapped, "cases": list(reversed(swapped["cases"]))})
        matched = compare("25.69 103.4 --shifts 1 1 --shifts 7 7 --rest-minutes 480")
        self.assertEqual(matched["protocol"]["rest_s"], 28800)
        self.assertEqual(len(matched["cases"]), 2)
        for case in matched["cases"]:
            self.assertEqual(case["leader"], dict.fromkeys(ENDPOINTS, "unresolved"))
            for grid in case["grids"]:
                self.assertEqual(grid["rival"], grid["reference"])
                self.assertEqual(grid["difference_kJ_m2"], dict.fromkeys(ENDPOINTS, 0.))
        for a, b in zip(*(case["grids"] for case in matched["cases"]), strict=True):
            self.assertLess(a["reference"]["after_rest"]["inventory_J_m2"],
                            b["reference"]["after_rest"]["inventory_J_m2"])

    def test_short_rest_can_cool_the_surface_while_melting_continues_inside(self):
        # After only one minute neither freezing curve has been reached. A colder face can coexist
        # with extra latent energy in the interior. Reporting a positive recovery here is wrong.
        brief = compare("25.69 103.4 --shifts 1 1 --shifts 7 7 --rest-minutes 1")
        self.assertEqual(brief["protocol"]["rest_s"], 60)
        for a, b in zip(*(case["grids"] for case in brief["cases"]), strict=True):
            held = a["reference"]["after_rest"]
            self.assertEqual(held, b["reference"]["after_rest"])
            self.assertLess(held["front_J_m2"], 0.)
            self.assertLess(a["reference"]["released_J_m2"], 0.)
            self.assertGreater(held["transition_J_m2"], 0.)
            self.assertLess(abs(held["residual_J_m2"]), .001)
        self.assertIn("stored", m["summary"](brief))
        self.assertNotIn("released -", m["summary"](brief))

    def test_first_contact_against_the_separate_temperature_solver(self):
        solve = runpy.run_path(str(HERE / "energy_balance.py"))["direct"]
        for who, t, h in [("rival", 26.19, 113.4), ("reference", 25.69, 103.4)]:
            for sec in (60, 1800):
                total, error = solve(t, h, sec)
                record = self.reversal["grids"][0][who][f"first_{sec}s"]
                self.assertLess(error, .001)
                self.assertAlmostEqual(total, record["front_J_m2"] / 1000, delta=1e-6)

    def test_text_represents_each_case_and_scope(self):
        text = m["summary"](self.result)
        for phrase in ("Estimated", "30 min", "repeat unresolved", "No admission", "48.0%", "39.9%", "supercooling"):
            self.assertIn(phrase, text)

    def test_first_contact_cannot_resolve_the_listed_shifts_but_a_rest_pair_can(self):
        meter = m["rest_meter"]()["assess"]
        limits = tuple(map(F, ("0.995", "1.005", "-1", "1", "100")))
        first = (60340, 59880)
        for prior in (None, first):
            joint = meter(self.result, limits, prior)
            self.assertEqual(joint["minimal_rest_readings"], [["rival", "reference"]])
            gaps = joint["minimum_gap_J_m2"]
            self.assertEqual((gaps["rival"], gaps["reference"]), (0, 0))
            self.assertGreater(gaps["paired"], 6900)
            for pair, expected in (((-60340, -59880), "rival"), ((-45800, -59880), "reference")):
                report = meter(self.result, limits, prior, pair)
                self.assertEqual((report["status"], report["repeat_leader"]), ("same_leader", expected))
                fits = [c for c in report["cases"] if c["compatible"]]
                self.assertEqual(len(fits), 1)
                w = fits[0]["witness"]
                self.assertTrue(limits[0] <= w["gain"] <= limits[1] and limits[2] <= w["zero_W_m2"] <= limits[3])
                for stage, seconds, data in (("first_1800s", 1800, prior), ("after_rest", 28800, pair)):
                    if data is None:
                        continue
                    for role, total in zip(("rival", "reference"), data, strict=True):
                        channel = w["channels"][stage][role]
                        q, error = channel["heat_J_m2"], channel["indication_error_J_m2"]
                        a, b = fits[0]["front_stress_J_m2"][stage][role]
                        self.assertTrue(a <= q <= b and abs(error) <= 100)
                        self.assertEqual(q/w["gain"] + seconds*w["zero_W_m2"] + error, total)
        self.assertEqual(meter(self.result, (*limits[:4], F(10000)))["status"], "overlap")
        narrow = (*limits[:2], F("-0.1"), F("0.1"), F(100))
        self.assertEqual(meter(self.result, narrow, first)["minimal_rest_readings"], [["rival"]])

    def test_marginally_plausible_indications_can_rule_out_both_histories(self):
        meter = m["rest_meter"]()["assess"]
        limits = tuple(map(F, ("0.995", "1.005", "-1", "1", "100")))
        first = (60340, 59880)
        for rest, missing in (((-52800, None), "reference"), ((None, -60000), "rival")):
            partial = meter(self.result, limits, first, rest)
            self.assertEqual(partial["minimal_rest_readings"], [[missing]])
            self.assertTrue(all(c["compatible"] for c in partial["cases"]))
        bad = meter(self.result, limits, first, (-52800, -60000))
        self.assertEqual((bad["status"], bad["repeat_leader"]), ("inconsistent", None))
        self.assertTrue(all(c["conflict_by_stage"] == "after_rest" for c in bad["cases"]))
        wrong = meter(self.result, limits, (-60340, 59880))
        self.assertTrue(all(c["conflict_by_stage"] == "first_1800s" for c in wrong["cases"]))
        self.assertEqual(self.result["leader_across_cases"]["repeat_1800s"], "unresolved")

    def test_cli_uses_signed_totals_and_keeps_the_unconditioned_result(self):
        flags = "--meter 0.995 1.005 -1 1 100 --first-j-m2 60340 59880 --rest-j-m2 -45800 -59880"
        args = [sys.executable, "-IB", "-Werror", str(COMMAND), *EXAMPLE.split(), *flags.split()]
        run = subprocess.run([*args, "--json"], cwd=HERE.parent, check=True, capture_output=True, timeout=180)
        result = json.loads(run.stdout)
        trial = result.pop("rest_meter")
        self.assertEqual(result, self.result)
        self.assertEqual(trial["repeat_leader"], "reference")
        self.assertEqual(trial["indicated_J_m2"]["after_rest"]["rival"], "-45800")
        text = subprocess.run(args, cwd=HERE.parent, check=True, capture_output=True, timeout=180).stdout
        self.assertIn(b"repeat unresolved", text)
        self.assertIn(b"repeat \xc2\xb7 reference", text)
        self.assertIn(b"No admission", text)


class MeterGeometry(unittest.TestCase):
    # Exact toy heats. The same zero can move both indications along a
    # diagonal but cannot change their difference.
    @staticmethod
    def pair():
        def case(shift, leader, a, b):
            row = {r: {"first_1800s": {"front_J_m2": 10}, "after_rest": {"front_J_m2": q}}
                   for r, q in (("rival", a), ("reference", b))}
            return dict(leader={"repeat_1800s": leader}, grids=[row, row], rival_shift_K=shift,
                        reference_shift_K=0)
        return dict(protocol={"contact_s": 1, "rest_s": 1}, balance_tolerance_J_m2=0,
                    cases=[case(1, "rival", 0, 0), case(2, "reference", 2, -2)])

    def test_minimum_separation_closed_boundary_and_constant_meter(self):
        assess = m["rest_meter"]()["assess"]
        raw = self.pair()
        fixed = tuple(map(F, (1, 1, -5, 5)))
        result = assess(raw, (*fixed, F(0)))
        self.assertEqual(result["minimum_gap_J_m2"], dict(rival=0, reference=0, paired=2))
        self.assertEqual(result["minimal_rest_readings"], [["rival", "reference"]])
        # At error one the record (+1, -1) is possible on both histories.
        self.assertEqual(assess(raw, (*fixed, F(1)), rest=(1, -1))["status"], "overlap")
        less = assess(raw, (*fixed, F("0.999999999")))
        self.assertEqual(less["minimum_gap_J_m2"]["paired"], F(2, 10**9))
        self.assertEqual(less["status"], "separable")
        exact = (*fixed, F(0))
        before = assess(raw, exact, first=(10, None))
        self.assertEqual(before["minimal_rest_readings"], [["rival"], ["reference"]])
        self.assertEqual(assess(raw, exact, first=(10, 10), rest=(1, 1))["status"], "inconsistent")
        self.assertEqual(assess(raw, exact, rest=(1, 1))["repeat_leader"], "rival")
        raw["cases"][0]["leader"]["repeat_1800s"] = "unresolved"
        self.assertEqual(assess(raw, exact)["status"], "unresolved_on_grids")
        self.assertEqual(assess(raw, exact, rest=(2, -2))["repeat_leader"], "reference")

    def test_extra_error_is_for_new_indications_only(self):
        meter = m["rest_meter"]()
        raw = self.pair()
        limits = tuple(map(F, (1, 1, -5, 5, 0)))
        pair = meter["assess"](raw, limits)
        self.assertEqual(pair["new_reading_error_exclusive_J_m2"], {"paired": 1})
        # Rival already measured exactly at zero. The reference would read
        # 0 or -4, so an error of 2 permits -2 under both alternatives.
        late = meter["assess"](raw, limits, rest=(0, None))
        self.assertEqual(late["new_reading_error_exclusive_J_m2"]["reference"], 2)
        self.assertNotIn("rival", late["new_reading_error_exclusive_J_m2"])
        for case, expected in zip(late["cases"], (0, -4), strict=True):
            self.assertEqual(case["rest_indicated_J_m2"]["reference"], (expected, expected))
        # Applying 2 to the previous reading as well would already erase the gap.
        wide = meter["assess"](raw, (*limits[:-1], F(2)), rest=(0, None))
        self.assertEqual(wide["status"], "overlap")
        self.assertEqual(wide["new_reading_error_exclusive_J_m2"], {})
        endpoint = meter["endpoint"]
        for value in (F(-1, 3), F(-1, 99999), F(2, 99999), F(4, 3)):
            self.assertLessEqual(F(endpoint(value)), value)
            self.assertGreaterEqual(F(endpoint(value, True)), value)

    def test_sensitivity_covers_both_orders_and_one_change_each_way(self):
        trial = m["rest_meter"]()
        c = self.pair()["cases"][0]
        self.assertEqual(trial["stress"](c, "after_rest", "reference", F(".001")),
                         (F("-.001"), F(".001")))
        c["grids"][0] = {"reference": {"after_rest": {"front_J_m2": -6}}}
        for _ in range(2):
            self.assertEqual(trial["stress"](c, "after_rest", "reference", F(".001")), (-12, 6))
            c["grids"].reverse()


class Limits(unittest.TestCase):
    def test_ties_crossings_and_tiny_margins_stay_unresolved(self):
        for estimates in ((0, 0), (1, -1), (-.1, -.2), (1, 3), (1e-9, 1e-9)):
            self.assertEqual(m["leader"](estimates), "unresolved")
        for sign, name in ((1, "rival"), (-1, "reference")):
            self.assertEqual(m["leader"]([sign * .2, sign * .21]), name)

    def test_full_request_validated_before_solving(self):
        for cmd in ["", "26.19 113.4", "26.19 113.4 --shifts 4", EXAMPLE + " --shifts 2.0 2",
                    EXAMPLE + " --rest-minutes 0", EXAMPLE + " --rest-minutes 1441",
                    EXAMPLE + " --rest-minutes 2.5", EXAMPLE + " --rest-minutes=60 --rest-minutes 60",
                    EXAMPLE + " --shifts 9 0", EXAMPLE + " --shifts 1 -0.01", EXAMPLE + " --json --json",
                    EXAMPLE + " --threshold 90", "17.999 100 --shifts 1 2", "38 250.001 --shifts 0 0",
                    "true 100 --shifts 0 0", "NaN 100 --shifts 0 0", "20 inf --shifts 0 0",
                    "18 250 " + " ".join(f"--shifts {i} 0" for i in range(9))]:
            with self.subTest(command=cmd), contextlib.redirect_stdout(io.StringIO()) as out:
                self.assertEqual(m["main"](cmd.split()), 2)
                result = json.loads(out.getvalue())
                code = "FCHEM-RUNG-BUDGET" if cmd.startswith("18 250 ") else "FCHEM-RUNG-OUT-OF-DOMAIN"
                self.assertEqual(result["refusal"], code)
                self.assertFalse(result["admitted"])
                self.assertFalse(result["grants"])
                self.assertTrue(result["next_step"])
                self.assertNotIn("cases", result)

    def test_malformed_or_duplicate_observations_never_start_a_simulation(self):
        meter = "--meter 0.8 1.2 -1 1 100"
        for flags in ("--meter 0 1 0 0 0", "--meter 2 1 0 0 0", "--meter 1 1 1 0 0", "--meter 1 1 0 0 -1",
                      "--first-j-m2 1 2", "--rest-j-m2 1 -", meter + " " + meter, meter + " --rest-j-m2 - -",
                      meter + " --first-j-m2 0 0 --first-j-m2 0 0", meter + " --rest-j-m2 NaN 1",
                      meter + " --rest-j-m2 -1 1 --rest-j-m2 - 3"):
            with self.subTest(flags=flags), self.assertRaises(ValueError):
                m["parse"]((EXAMPLE + " " + flags).split())
        option = m["parse"]((EXAMPLE + " " + meter + " --rest-j-m2 -0.25 -").split())
        self.assertEqual(option.rest_j_m2, [F("-0.25"), None])

    def test_dependency_failure_is_a_refusal_not_a_traceback(self):
        p = subprocess.run([sys.executable, "-IBS", str(COMMAND), *EXAMPLE.split(), "--json"],
                           timeout=60, check=False, stdout=subprocess.PIPE, text=True)
        self.assertEqual(p.returncode, 2)
        item = json.loads(p.stdout)
        self.assertIn("numpy", item["reason"])
        self.assertIn("NumPy", item["next_step"])

    def test_full_budget_and_valid_endpoints(self):
        allowed = "18 250 --rest-minutes 1440 " + " ".join(f"--shifts {i} 8" for i in range(8))
        args = m["parse"](allowed.split())
        self.assertEqual(len(args.shifts), 8)
        self.assertEqual(m["parse"](["38", "50", "--shifts", "8", "0", "--rest-minutes", "1"]).rest_minutes, 1)


if __name__ == "__main__":
    unittest.main()

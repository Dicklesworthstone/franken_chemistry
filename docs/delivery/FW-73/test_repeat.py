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

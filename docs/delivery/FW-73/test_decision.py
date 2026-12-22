"""Run with python3 -IB docs/delivery/FW-73/test_decision.py. Direct checks also require NumPy and SciPy."""
import contextlib
import io
import json
import runpy
import tomllib
import unittest
from fractions import Fraction as F
from pathlib import Path

HERE = Path(__file__).resolve().parent
m = runpy.run_path(str(HERE / "decision.py"))


def report(command):
    return m["compare"](m["parse"](command.split()))


def published(command):
    """Reproduce the old interpolant with its original pinned bytes. Never use it to choose a foam."""
    doc = m["_table"](m["checked"](HERE / "result.json", m["RESULT"]))
    return m["_compare"](m["parse"](command.split()), doc, m["RESULT"])[0]


class Contact(unittest.TestCase):
    def test_report_keeps_the_inputs_that_produced_the_decision(self):
        args = m["parse"](["contact", "26.19", "113.4", "--errors", ".2", "2", "--reference-errors", "0", "0"])
        result = m["compare"](args)
        self.assertEqual(result["box"], "unresolved")
        args.errors[1] = 0
        self.assertEqual(m["compare"](args)["box"], "rival")
        args.seconds = "60"
        self.assertEqual(result["inputs"]["errors"], [F("0.2"), 2])
        self.assertEqual(result["inputs"]["seconds"], "1800")
        result["inputs"]["reference_errors"][1] = 5
        self.assertEqual(args.reference_errors, [0, 0])

    def test_overnight_crossover_beyond_the_original_eight_kelvin_scan(self):
        def overnight(t):
            return report(f"contact {t} 203.4 --seconds 28800")
        self.assertEqual(overnight("25.69")["one_axis_limits"]["melting_K"]["up"],
                         {"distance": 8.234, "at": "boundary"})
        self.assertEqual(overnight("33.923")["nominal"], "rival")
        self.assertEqual(overnight("33.924")["nominal"], "rival")
        self.assertEqual(overnight("33.925")["nominal"], "reference")
        for t in ("33.923", "33.924", "33.925"):
            self.assertEqual(overnight(t)["box"], "unresolved")
        self.assertEqual(overnight("33.91")["box"], "rival")
        self.assertEqual(overnight("33.94")["box"], "reference")

    def test_first_tie_is_measured_from_the_rival(self):
        result = report("contact 26.19 113.4")
        self.assertEqual(result["nominal"], "rival")
        self.assertEqual(result["one_axis_limits"]["melting_K"], {
            "down": {"distance": 3.619, "at": "boundary"}, "up": {"distance": 0.323, "at": "boundary"},
        })
        heat = result["one_axis_limits"]["fusion_J_g"]
        self.assertEqual(heat["down"], {"distance": 4.138, "at": "boundary"})
        self.assertEqual(heat["up"], {"distance": 136.6, "at": "edge"})
        self.assertEqual(report("contact 26.79 113.4")["nominal"], "reference")
        self.assertEqual(report("contact 26.69 110.8")["nominal"], "reference")
        self.assertEqual(report("contact 26.69 121.8")["nominal"], "rival")

    def test_two_errors_can_reverse_a_preference_even_when_neither_alone_can(self):
        a = "contact 26.19 113.4 --errors "
        for errors in ("0.2 0", "0 2"):
            self.assertEqual(report(a + errors)["box"], "rival")
        joint = report(a + "0.2 2")
        self.assertEqual(joint["box"], "unresolved")
        self.assertEqual(joint["box_difference"], [-0.136805, 1.060156])
        self.assertEqual(report("contact 26.19 113.4 --reference-errors 0 5")["box"], "unresolved")

    def test_which_reference_input_can_settle_the_example(self):
        a = "contact 26.19 113.4 --reference-errors "
        both = report(a + ".3 5")
        self.assertEqual((both["nominal"], both["box"]), ("rival", "unresolved"))
        self.assertEqual(both["box_difference"], [-0.619697, 1.528571])
        self.assertEqual(report(a + "0 5")["box"], "unresolved")
        self.assertEqual(report(a + ".3 0")["box"], "unresolved")
        self.assertEqual(report(a + ".28 0")["box"], "rival")
        for heat, verdict in [("93.4", "reference"), ("133.4", "rival")]:
            self.assertEqual(report(f"contact 26.19 {heat} --reference-errors .3 5")["box"], verdict)

    def test_best_candidate_is_between_two_losing_endpoints(self):
        for t in (18, 38):
            self.assertEqual(report(f"contact {t} 113.4")["box"], "reference")
        self.assertEqual(report("contact 28 113.4 --errors 10 0")["box"], "unresolved")

    def test_strict_ties_including_the_long_contact_plateau(self):
        for dwell, allowance in ((60, .052), (1800, .096), (28800, .122)):
            r = report(f"contact 25.69 103.4 --seconds {dwell}")
            self.assertEqual((r["nominal"], r["box"]), ("tie", "unresolved"))
            self.assertEqual(r["numerical_allowance"], allowance)
            self.assertEqual(r["checks_per_surface"], 4520)
            self.assertEqual(r["box_difference"], [-allowance, allowance])
            self.assertEqual(r["one_axis_limits"]["melting_K"]["up"]["at"], "tie")
        plateau = report("contact 28 103.4 --errors 4 0 --seconds 28800")
        self.assertEqual((plateau["nominal"], plateau["box"]), ("tie", "unresolved"))
        self.assertEqual(plateau["box_difference"], [-.122, .122])
        self.assertEqual(report("contact 28 103.4 --errors 4 0.001 --seconds 28800")["box"], "unresolved")


class Recharge(unittest.TestCase):
    def test_the_heat_can_decide_the_outcome(self):
        self.assertEqual(report("recharge 23.1 100")["box"], "meets")
        self.assertEqual(report("recharge 23.1 150")["box"], "below")
        self.assertEqual(report("recharge 23.1 125 --errors 0 25")["box"], "unresolved")
        self.assertEqual(report("recharge 23.1 100 --threshold 0.95")["box"], "below")
        self.assertEqual(report("recharge 23.1 150 --threshold 0.8")["box"], "meets")

    def test_freezing_range_and_margins_in_the_chart(self):
        def compare(t):
            return report(f"recharge {t} 100 --supercooling 4 --supercooling-error .10")
        result = compare("27.10")
        self.assertEqual((result["nominal"], result["box"]), ("meets", "unresolved"))
        self.assertEqual(result["box_difference"], [-0.03003, 0.05158])
        self.assertEqual(result["numerical_allowance"], .003)
        self.assertEqual(result["checks_per_surface"], 3592)
        self.assertEqual(result["one_axis_limits"]["supercooling_K"]["up"],
                         {"distance": .028, "at": "boundary"})
        self.assertEqual(compare("26.90")["box"], "below")
        self.assertEqual(compare("27.30")["box"], "meets")

    def test_liquid_start_and_freezing_limits_use_different_errors(self):
        near_cap = "recharge 32.68 100 --supercooling 5 --supercooling-error .2"
        self.assertEqual(report(near_cap)["box"], "meets")
        with self.assertRaisesRegex(ValueError, "fully liquid"):
            report(near_cap + " --errors .01 0")
        widest = "100 --supercooling 4 --supercooling-error 4"
        self.assertEqual(report("recharge 28 " + widest)["box_difference"], [-.903, .103])
        for t in ("27.99", "28.01"):
            with self.assertRaisesRegex(ValueError, "outside"):
                report(f"recharge {t} {widest}")

    def test_equality_meets_threshold_including_flat_intervals(self):
        self.assertEqual(m["decision"](F(0), True), "meets")
        limits = m["limits"](list(map(F, [0, 1, 2, 3])), F(2), lambda x: min(0, x - 1), True)
        self.assertEqual(limits["down"], {"distance": 1, "at": "boundary"})
        self.assertEqual(limits["up"], {"distance": 1, "at": "edge"})

    def test_exact_touch_after_widening_does_not_settle_the_requirement(self):
        for command in ("recharge 23.06352 62", "recharge 23.27 156.828 --threshold 0.95"):
            r = report(command)
            self.assertEqual((r["nominal"], r["box"], r["verdict"]), ("meets", "unresolved", "Indeterminate"))
            self.assertEqual(r["exact_difference"], {"center": "3/1000", "lo": "0", "hi": "3/500"})
        # This slightly positive lower margin also prints as zero. Decide on the exact sign.
        above = report("recharge 23.063520001 62")
        self.assertEqual(above["box_difference"][0], 0)
        self.assertGreater(F(above["exact_difference"]["lo"]), 0)
        self.assertEqual((above["box"], above["verdict"]), ("meets", "Satisfied"))
        self.assertEqual(report("recharge 23.063519999 62")["verdict"], "Indeterminate")
        self.assertEqual(report("recharge 23 62")["verdict"], "Violated")

    def test_precision_stops_at_the_first_exact_touch(self):
        r = report("recharge 23.07352 62 --errors .02 0 --precision")
        self.assertEqual(r["single_error_limits"]["melting_K"], {
            "at_zero": "meets", "step": .01, "last_resolving": 0, "first_unresolved": .01,
        })

    def test_supercooling_and_melting_errors_accumulate(self):
        a = "recharge 27.1 100 --supercooling 4"
        self.assertEqual(report(a)["box_difference"], report("recharge 23.1 100")["box_difference"])
        limits = report(a)["one_axis_limits"]
        self.assertEqual(limits["melting_K"]["down"], limits["supercooling_K"]["up"])
        self.assertEqual(report(a + " --errors .02 0")["box"], "meets")
        self.assertEqual(report(a + " --errors .02 0 --supercooling-error .02")["box"], "unresolved")
        self.assertEqual(report("recharge 32.685 150 --supercooling 8")["one_axis_limits"]["melting_K"]["up"],
                         {"distance": 0, "at": "edge"})


class Precision(unittest.TestCase):
    def test_other_errors_remain_and_old_results_do_not_change(self):
        command = "contact 26.19 113.4 --errors .2 2"
        full = report(command + " --precision")
        self.assertIn("chart", full.pop("precision_scope"))
        rows = full.pop("single_error_limits")
        self.assertEqual(rows, {
            "melting_K": {"at_zero": "rival", "step": .01, "last_resolving": .1, "first_unresolved": .11},
            "fusion_J_g": {"at_zero": "rival", "step": .1, "last_resolving": .7, "first_unresolved": .8},
        })
        self.assertTrue(full["inputs"].pop("precision"))
        self.assertEqual(full, report(command))
        for errors, answer in [(".10 2", "rival"), (".11 2", "unresolved"),
                               (".2 .7", "rival"), (".2 .8", "unresolved")]:
            self.assertEqual(report("contact 26.19 113.4 --errors " + errors)["box"], answer)
        self.assertEqual(report(command + " --seconds 28800 --precision")["single_error_limits"], {})

    def test_a_reference_measurement_might_not_be_enough(self):
        command = "contact 26.19 113.4 --precision --reference-errors "
        rows = report(command + ".3 5")["single_error_limits"]
        self.assertEqual(rows["reference_melting_K"],
                         {"at_zero": "unresolved", "step": .01, "last_resolving": None, "first_unresolved": 0})
        self.assertEqual(rows["reference_fusion_J_g"],
                         {"at_zero": "unresolved", "step": .1, "last_resolving": None, "first_unresolved": 0})
        self.assertEqual(report(command + ".3 .2")["box"], "unresolved")
        self.assertEqual(report(command + ".3 .3")["box"], "unresolved")
        self.assertEqual(report(command + ".25 5")["single_error_limits"]["reference_fusion_J_g"],
                         {"at_zero": "rival", "step": .1, "last_resolving": .3, "first_unresolved": .4})
        self.assertEqual(report(command + ".25 .3")["box"], "rival")
        self.assertEqual(report(command + ".25 .4")["box"], "unresolved")
        self.assertEqual(report(command + "0 5")["box"], "unresolved")
        all_four = report(command + ".3 5 --errors .2 2")["single_error_limits"]
        self.assertEqual(len(all_four), 4)
        self.assertTrue(all(row["last_resolving"] is None for row in all_four.values()))

    def test_zero_is_distinct_from_no_solution_and_a_tie_is_not_a_win(self):
        rows = report("contact 25.69 103.4 --precision --errors .05 0")["single_error_limits"]
        self.assertEqual(rows, {
            "melting_K": {"at_zero": "unresolved", "step": .01, "last_resolving": None, "first_unresolved": 0},
        })
        command = "recharge 27.1 100 --supercooling 4 --precision --supercooling-error "
        both = report(command + ".02 --errors .02 0")["single_error_limits"]
        self.assertEqual(set(both), {"melting_K", "supercooling_K"})
        for row in both.values():
            self.assertEqual(row, {"at_zero": "meets", "step": .01, "last_resolving": 0, "first_unresolved": .01})
        for original, upper in [(".1", .03), (".029", .029)]:
            row = report(command + original)["single_error_limits"]["supercooling_K"]
            self.assertEqual(row, {"at_zero": "meets", "step": .01, "last_resolving": .02, "first_unresolved": upper})
        with self.assertRaises(ValueError):
            report(command + "4.001")
        with self.assertRaises(ValueError):
            report(command + ".02 --precision")

    def test_equal_threshold_and_tie_plateau_keep_their_own_verdicts(self):
        # A recharge threshold is inclusive. Ties between materials also have their own decision.
        limit = m["single_error_limit"]
        for stable in ("meets", "tie", "reference", "below"):
            self.assertEqual(limit(F(".191"), 100, lambda w, verdict=stable: verdict if w <= F(".19") else "unresolved"),
                             {"at_zero": stable, "step": .01, "last_resolving": .19, "first_unresolved": .191})


class Scope(unittest.TestCase):
    def test_original_nodes_and_nominal_crossings_stay_reproducible(self):
        self.assertEqual(published("contact 26.19 113.4 --errors .2 2")["box_difference"],
                         [-.082907, .916284])
        self.assertEqual(published("contact 26.19 113.4 --reference-errors .3 5")["box_difference"],
                         [-.541444, 1.375038])
        self.assertEqual(published("contact 33.924 203.4 --seconds 28800")["nominal"], "reference")
        self.assertEqual(published("recharge 27.10 100 --supercooling 4 --supercooling-error .1")["box_difference"],
                         [-.027, .0482])
        old = m["_table"](m["checked"](HERE / "result.json", m["RESULT"]))
        new = m["_table"](m["checked"](m["TABLE"], m["TABLE_SHA256"]))
        self.assertEqual((new["colour"], new["grants"]), ("Estimated", []))
        for key in ("60", "1800", "28800", "recharge"):
            def surface(doc):
                if key == "recharge":
                    return doc["grid"]["recharge_melting_point_C"], doc["recharge"]["fraction"]
                return doc["grid"]["melting_point_C"], doc["contact"][key]["heat_kJ_m2_by_melting_point_and_fusion_heat"]

            old_t, old_values = surface(old)
            new_t, new_values = surface(new)
            grid = m["Grid"](new_t, new["grid"]["fusion_heat_J_g"], new_values)
            for t, row in zip(old_t, old_values, strict=True):
                for h, value in zip(old["grid"]["fusion_heat_J_g"], row, strict=True):
                    self.assertLessEqual(abs(grid.at(t, h) - value), F(".00056"), (key, t, h))
            # A single chart contour is justified only by monotonicity in the traced direction.
            for row in (zip(*new_values, strict=True) if key == "recharge" else new_values):
                self.assertEqual(list(row), sorted(row))

    def test_offline_chart_uses_the_same_reviewed_grid(self):
        page = (HERE / "decision.html").read_text(encoding="utf-8")
        marker = '<script id="data" type="application/json">'
        self.assertEqual(page.count(marker), 1)
        embedded = page.split(marker)[1].split("</script>")[0]
        reference = m["checked"](m["TABLE"], m["TABLE_SHA256"])
        self.assertEqual(embedded, "\n" + reference)
        self.assertIn(m["TABLE_SHA256"], page)
        self.assertIn("default-src 'none'", page)

    def test_historical_near_misses_are_unresolved_on_the_refined_grid(self):
        for command, verdict, bounds in (
            ("contact 25.41 100.2", "reference", [-0.000163, -0.000162]),
            ("recharge 23.07 95.4", "below", [-0.000011, -0.000010]),
        ):
            result = published(command)
            self.assertEqual(result["box"], verdict)
            self.assertEqual(result["box_difference"], bounds)
            self.assertEqual(report(command)["box"], "unresolved")

    def test_refuse_unsupported_errors_inputs_and_start_temperatures(self):
        for command in (
            "contact 26.1 nan", "contact 20 1e99999", "contact 17 150", "contact 38 150 --errors .1 0",
            "contact 20 50 --errors 0 .01", "contact 26 250 --errors 0 -1", "contact 26 300",
            "contact 23 100 --reference-errors 0 54", "contact 23 100 --reference-errors -1 0",
            "contact 23 100 --seconds 60 --seconds=28800", "contact 26 100 --seconds 5",
            "recharge 32.686 150 --supercooling 8", "recharge 32.68 100 --supercooling 6 --errors .01 0",
            "recharge 23 100 --supercooling-error 1", "recharge 29 150 --supercooling 9",
            "recharge 30 100 --supercooling 8 --supercooling-error .01", "recharge 27 100 --errors 1.1 0",
        ):
            with self.subTest(command=command), contextlib.redirect_stdout(io.StringIO()) as out:
                self.assertEqual(m["main"](command.split()), 2)
                r = json.loads(out.getvalue())
                self.assertEqual(r["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
                self.assertTrue(r["next_step"])
                self.assertFalse(r["admitted"] or r["grants"] or "box" in r)

    def test_do_not_interpolate_through_a_refusal_or_replace_the_published_result(self):
        with self.assertRaisesRegex(ValueError, "changed"):
            m["checked"](HERE / "result.json", "0" * 64)
        with self.assertRaisesRegex(ValueError, "changed"):
            m["checked"](m["TABLE"], "0" * 64)
        grid = m["Grid"]([F(0), F(1)], [F(0), F(1)], [[F(1), F(2)], [F(1), None]])
        self.assertEqual(grid.at(0, 1), 2)
        with self.assertRaisesRegex(ValueError, "refused"):
            grid.at(F("0.5"), F("0.5"))

    def test_no_authority_on_either_success_path(self):
        for command in ("contact 26.19 113.4", "recharge 23.1 100"):
            with contextlib.redirect_stdout(io.StringIO()) as out:
                self.assertEqual(m["main"](command.split()), 0)
                r = json.loads(out.getvalue())
                self.assertEqual((r["colour"], r["admitted"], r["grants"]), ("Estimated", False, []))


class Direct(unittest.TestCase):
    def test_guide_decisions_against_the_independent_energy_balance(self):
        # This solver balances stored energy directly. It imports neither the grid nor its generator.
        solve = runpy.run_path(str(HERE / "energy_balance.py"))["direct"]
        reference, _ = solve(25.69, 103.4, 1800)
        cases = (
            ("contact 26.19 113.4 --errors 0.20 2", (25.99, 26.19, 26.39), (111.4, 113.4, 115.4), "Indeterminate"),
            ("contact 23.5 88 --errors 0.1 1", (23.4, 23.5, 23.6), (87, 88, 89), "Satisfied"),
            # Use freezing points after the supercooling shift, with the same heat at both ends.
            ("recharge 27.10 100 --supercooling 4 --supercooling-error 0.10",
             (23, 23.1, 23.2), (100,), "Indeterminate"),
        )
        for command, temps, heats, verdict in cases:
            operation = command.split()[0]
            cooling = operation == "recharge"
            result, _, low, high = m["compare_exact"](m["parse"](command.split()))
            self.assertEqual(result["verdict"], verdict)
            values = []
            for t in temps:
                for h in heats:
                    actual, residual = solve(t, h, 28800 if cooling else 1800, cooling)
                    gap = actual - (.9 if cooling else reference)
                    _, _, a, b = m["compare_exact"](m["parse"]([operation, str(t), str(h)]))
                    with self.subTest(command=command, temperature_C=t, heat_J_g=h):
                        self.assertLessEqual(residual, .001)
                        self.assertTrue(low <= gap <= high and a <= gap <= b, gap)
                    values.append(gap)
            self.assertGreater(max(values), 0)
            if verdict == "Satisfied":
                self.assertGreater(min(values), 0)
            else:
                self.assertLess(min(values), 0)

    def test_coarse_grid_reversed_the_winner_near_room_temperature(self):
        question = "contact 23.5 88 --errors .1 1"
        old = published(question)
        self.assertEqual((old["box"], old["box_difference"]), ("reference", [-.70591, -.251945]))
        got, center, low, high = m["compare_exact"](m["parse"](question.split()))
        self.assertEqual((got["box"], got["box_difference"]), ("rival", [.225298, .918899]))
        self.assertGreater(center, 0)
        solver = runpy.run_path(str(HERE / "accuracy.py"))
        scenario = solver["flatten"](tomllib.loads((HERE / "scenario.toml").read_text(encoding="utf-8")))
        for factor in (1, 2):
            def heat(t, h):
                return solver["contact"](scenario, t, h, 100 * factor, [1800], factor)[0]["heat_kJ_m2"]

            reference = heat(25.69, 103.4)
            for t in (23.4, 23.5, 23.6):
                for h in (87, 88, 89):
                    actual = heat(t, h) - reference
                    self.assertTrue(0 < float(low) <= actual <= float(high), (factor, t, h, actual))
                    point = report(f"contact {t} {h}")
                    lo, hi = point["box_difference"]
                    self.assertTrue(lo <= actual <= hi, (factor, t, h, actual))

    def test_three_reversals_survive_mesh_and_time_refinement(self):
        # Direct endpoints, without using the stored table or its interpolation.
        solver = runpy.run_path(str(HERE / "accuracy.py"))
        s = solver["flatten"](tomllib.loads((HERE / "scenario.toml").read_text(encoding="utf-8")))
        for factor in (1, 2):
            def heat(t, h, refine=factor):
                return solver["contact"](s, t, h, 100 * refine, [1800], refine)[0]["heat_kJ_m2"]

            ref = heat(25.69, 103.4)
            self.assertGreater(heat(26.19, 113.4), ref)
            self.assertLess(heat(26.79, 113.4), ref)
            self.assertLess(heat(26.69, 110.8), ref)
            self.assertGreater(heat(26.69, 121.8), ref)
            for fusion in (100, 150):
                room = s["recharge.room_C"] + solver["C"]
                history = [[0, room, room], [s["recharge.duration_s"], room, room]]
                layer = solver["layer"](s, 23.1, fusion, s["contact.temperature_C"], 0, 50 * factor, full=True)
                layer["resistance_before"] = s["recharge.surface_resistance_m2K_W"]
                run = solver["slab"]["simulate"]([layer], history, 60 / factor)
                last = run["history"][-1]["layers"]["foam"]
                fraction = 1 - last["inventory_J_m2"] / last["full_transition_J_m2"]
                if fusion == 100:
                    self.assertGreater(fraction, .9)
                else:
                    self.assertLess(fraction, .9)


if __name__ == "__main__":
    unittest.main()

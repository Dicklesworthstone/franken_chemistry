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
                         {"distance": 8.233, "at": "boundary"})
        self.assertEqual(overnight("33.923")["nominal"], "rival")
        self.assertEqual(overnight("33.924")["nominal"], "reference")

    def test_first_tie_is_measured_from_the_rival(self):
        result = report("contact 26.19 113.4")
        self.assertEqual(result["nominal"], "rival")
        self.assertEqual(result["one_axis_limits"]["melting_K"], {
            "down": {"distance": 3.575, "at": "boundary"}, "up": {"distance": 0.289, "at": "boundary"},
        })
        heat = result["one_axis_limits"]["fusion_J_g"]
        self.assertEqual(heat["down"], {"distance": 3.864, "at": "boundary"})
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
        self.assertEqual(joint["box_difference"], [-0.082907, 0.916284])
        self.assertEqual(report("contact 26.19 113.4 --reference-errors 0 5")["box"], "unresolved")

    def test_which_reference_input_can_settle_the_example(self):
        a = "contact 26.19 113.4 --reference-errors "
        both = report(a + ".3 5")
        self.assertEqual((both["nominal"], both["box"]), ("rival", "unresolved"))
        self.assertEqual(both["box_difference"], [-0.541444, 1.375038])
        self.assertEqual(report(a + "0 5")["box"], "unresolved")
        self.assertEqual(report(a + ".3 0")["box"], "rival")
        for heat, verdict in [("93.4", "reference"), ("133.4", "rival")]:
            self.assertEqual(report(f"contact 26.19 {heat} --reference-errors .3 5")["box"], verdict)

    def test_best_candidate_is_between_two_losing_endpoints(self):
        for t in (18, 38):
            self.assertEqual(report(f"contact {t} 113.4")["box"], "reference")
        self.assertEqual(report("contact 28 113.4 --errors 10 0")["box"], "unresolved")

    def test_strict_ties_including_the_long_contact_plateau(self):
        for dwell in (60, 1800, 28800):
            r = report(f"contact 25.69 103.4 --seconds {dwell}")
            self.assertEqual((r["nominal"], r["box"]), ("tie", "tie"))
            self.assertEqual(r["one_axis_limits"]["melting_K"]["up"]["at"], "tie")
        self.assertEqual(report("contact 28 103.4 --errors 4 0 --seconds 28800")["box"], "tie")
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
        self.assertEqual(result["box_difference"], [-0.027, 0.0482])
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
        self.assertEqual(report("recharge 28 " + widest)["box_difference"], [-.9, .1])
        for t in ("27.99", "28.01"):
            with self.assertRaisesRegex(ValueError, "outside"):
                report(f"recharge {t} {widest}")

    def test_equality_meets_threshold_including_flat_intervals(self):
        self.assertEqual(m["decision"](F(0), True), "meets")
        limits = m["limits"](list(map(F, [0, 1, 2, 3])), F(2), lambda x: min(0, x - 1), True)
        self.assertEqual(limits["down"], {"distance": 1, "at": "boundary"})
        self.assertEqual(limits["up"], {"distance": 1, "at": "edge"})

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
            "melting_K": {"at_zero": "rival", "step": .01, "last_resolving": .14, "first_unresolved": .15},
            "fusion_J_g": {"at_zero": "rival", "step": .1, "last_resolving": 1.2, "first_unresolved": 1.3},
        })
        self.assertTrue(full["inputs"].pop("precision"))
        self.assertEqual(full, report(command))
        for errors, answer in [(".14 2", "rival"), (".15 2", "unresolved"),
                               (".2 1.2", "rival"), (".2 1.3", "unresolved")]:
            self.assertEqual(report("contact 26.19 113.4 --errors " + errors)["box"], answer)
        self.assertEqual(report(command + " --seconds 28800 --precision")["single_error_limits"], {})

    def test_a_reference_measurement_might_not_be_enough(self):
        command = "contact 26.19 113.4 --precision --reference-errors "
        rows = report(command + ".3 5")["single_error_limits"]
        self.assertEqual(rows["reference_melting_K"],
                         {"at_zero": "unresolved", "step": .01, "last_resolving": None, "first_unresolved": 0})
        self.assertEqual(rows["reference_fusion_J_g"],
                         {"at_zero": "rival", "step": .1, "last_resolving": .2, "first_unresolved": .3})
        self.assertEqual(report(command + ".3 .2")["box"], "rival")
        self.assertEqual(report(command + ".3 .3")["box"], "unresolved")
        self.assertEqual(report(command + "0 5")["box"], "unresolved")
        all_four = report(command + ".3 5 --errors .2 2")["single_error_limits"]
        self.assertEqual(len(all_four), 4)
        self.assertTrue(all(row["last_resolving"] is None for row in all_four.values()))

    def test_zero_is_distinct_from_no_solution_and_a_tie_is_not_a_win(self):
        rows = report("contact 25.69 103.4 --precision --errors .05 0")["single_error_limits"]
        self.assertEqual(rows, {
            "melting_K": {"at_zero": "tie", "step": .01, "last_resolving": 0, "first_unresolved": .01},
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
    def test_offline_chart_uses_the_same_reviewed_grid(self):
        page = (HERE / "decision.html").read_text(encoding="utf-8")
        marker = '<script id="data" type="application/json">'
        self.assertEqual(page.count(marker), 1)
        embedded = page.split(marker)[1].split("</script>")[0]
        reference = m["checked"](HERE / "result.json", m["RESULT"])
        self.assertEqual(json.loads(embedded, parse_float=F), json.loads(reference, parse_float=F))
        self.assertIn(m["RESULT"], page)
        self.assertIn("default-src 'none'", page)

    def test_small_deficits_still_lose_at_the_display_boundary(self):
        # The offline chart exercises both examples in test_decision_ui.mjs.
        for command, verdict, bounds in (
            ("contact 25.41 100.2", "reference", [-0.000163, -0.000162]),
            ("recharge 23.07 95.4", "below", [-0.000011, -0.000010]),
        ):
            result = report(command)
            self.assertEqual(result["box"], verdict)
            self.assertEqual(result["box_difference"], bounds)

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

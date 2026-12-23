"""Independent cuts and forward checks for the two-test melting window."""
import io
import json
import runpy
import subprocess
import sys
import unittest
from bisect import bisect_left
from contextlib import redirect_stdout
from fractions import Fraction as F
from itertools import combinations, pairwise, product
from pathlib import Path

HERE = Path(__file__).resolve().parent
m = runpy.run_path(str(HERE / "both.py"))
chart = runpy.run_path(str(HERE / "decision.py"))
YES, NO, MAYBE = "Satisfied", "Violated", "Indeterminate"
EXAMPLE = "26 27.5 --pair 113.4 4 --threshold 0.9"


def result(args):
    return m["solve"](m["parse"](args.split()))


def label(rows, t):
    hits = [r["verdict"] for r in rows
            if (r["low_C"] < t or r["include_low"] and r["low_C"] == t)
            and (t < r["high_C"] or r["include_high"] and t == r["high_C"])]
    if len(hits) != 1:
        raise AssertionError(f"{t} has {len(hits)} answers")
    return hits[0]


def signs(rows):
    return [r["verdict"] for r in rows]


def direct(x, y, xs, ys, grid):
    # Independent endpoint interpolation, including exact knots. Nothing calls Grid or weights.
    def blend(z, axis, at):
        i = bisect_left(axis, z)
        if axis[i] == z:
            return at(i)
        a, b = axis[i - 1], axis[i]
        return ((z - a) * at(i) + (b - z) * at(i - 1)) / (b - a)
    return blend(y, ys, lambda j: blend(x, xs, lambda i: grid[i][j]))


class Intervals(unittest.TestCase):
    def test_success_only_inside_a_cell_and_every_edge_belongs_once(self):
        def left(t):
            return t - F(1, 3), t - F(1, 4)

        def right(t):
            return F(2, 3) - t, F(3, 4) - t

        a, b = [m["roots"]([F(0), F(1)], fn)[0] for fn in (left, right)]
        rows = m["regions"](a | b, lambda t: m["both"](m["verdict"](left(t)), m["verdict"](right(t))))
        self.assertEqual(signs(rows), [NO, MAYBE, YES, MAYBE, NO])
        self.assertEqual([r["low_C"] for r in rows], [0, F(1, 4), F(1, 3), F(2, 3), F(3, 4)])
        for x in (F(1, 4), F(1, 3), F(2, 3), F(3, 4)):
            self.assertEqual(label(rows, x), MAYBE)
        self.assertEqual(label(rows, F(1, 2)), YES)
        self.assertEqual([label(rows, x) for x in (0, 1)], [NO, NO])

    def test_singleton_tangency_plateau_and_reentry(self):
        for width in (0, 1):
            def value(x):
                return min(0, x - 1, 1 + width - x)

            rows = m["regions"](map(F, range(4)), lambda x: m["verdict"]((value(x), value(x))))
            self.assertEqual(signs(rows), [NO, MAYBE, NO])
            middle = rows[1]
            self.assertTrue(middle["include_low"] and middle["include_high"])
            self.assertEqual((middle["low_C"], middle["high_C"]), (1, 1 + width))
        rows = m["regions"](map(F, range(5)), lambda x: YES if x != 2 else MAYBE)
        self.assertEqual(signs(rows), [YES, MAYBE, YES])
        for x in (1, 2, 3):
            self.assertEqual(label(rows, x), MAYBE if x == 2 else YES)

    def test_all_one_to_three_state_sign_patterns(self):
        values = list(product((-1, 0, 1), repeat=2))
        counts = {YES: 0, NO: 0, MAYBE: 0}
        for size in (1, 2, 3):
            for states in combinations(values, size):
                got = m["consensus"](m["both"](m["verdict"]((x, x)), m["verdict"]((y, y))) for x, y in states)
                joint = [min(*pair) for pair in states]
                self.assertEqual(got, YES if min(joint) > 0 else NO if max(joint) < 0 else MAYBE)
                counts[got] += 1
        self.assertEqual(counts, {YES: 1, NO: 25, MAYBE: 103})
        with self.assertRaises(ValueError):
            m["consensus"]([])


class Foam(unittest.TestCase):
    def test_separate_successes_at_opposite_ends_do_not_make_a_joint_success(self):
        report = result(EXAMPLE)
        case, = report["cases"]
        self.assertEqual(signs(case["contact"]), [YES, MAYBE, NO])
        self.assertEqual(signs(case["recharge"]), [NO, MAYBE, YES])
        self.assertEqual(signs(case["together"]), [NO])
        self.assertEqual(report["conditional_verdict"], NO)
        self.assertLess(case["contact"][1]["high_C"], F("26.75"))
        self.assertGreater(case["recharge"][1]["low_C"], F("26.75"))
        self.assertEqual(report["product_verdict"], MAYBE)
        self.assertIn("ThresholdUnset", report["product_threshold"])
        self.assertEqual((report["admitted"], report["grants"], report["colour"]), (False, [], "Estimated"))

    def test_the_second_pair_cannot_borrow_the_better_freezing_shift(self):
        first = "26.19 26.19 --threshold 0.9 --pair 113.4 2"
        self.assertEqual(result(first)["conditional_verdict"], YES)
        mixed = result(first + " --pair 113.4 4")
        self.assertEqual([signs(c["together"]) for c in mixed["cases"]], [[YES], [NO]])
        self.assertEqual(label(mixed["across_pairs"], F("26.19")), MAYBE)
        self.assertEqual(mixed["conditional_verdict"], MAYBE)
        broad = result(EXAMPLE + " --pair 155 2")
        reverse = result("26 27.5 --pair 155 2 --pair 113.4 4 --threshold 0.9")
        self.assertEqual(broad["cases"], list(reversed(reverse["cases"])))
        self.assertEqual(broad["across_pairs"], reverse["across_pairs"])
        self.assertEqual(broad["cases"][0], result(EXAMPLE)["cases"][0])
        self.assertEqual(broad["cases"][1], result("26 27.5 --pair 155 2 --threshold 0.9")["cases"][0])

    def test_envelopes_equal_forward_queries_with_uncertain_reference(self):
        for dwell, threshold in product(("60", "1800", "28800"), ("0.8", "0.9", "0.95")):
            args = f"--seconds {dwell} --reference-errors .3 5"
            case, = result(f"26 27.5 --pair 113.4 4 --threshold {threshold} {args}")["cases"]
            for field, mode, options in (
                ("contact_difference_kJ_m2", "contact", args),
                ("recharge_minus_threshold", "recharge", f"--supercooling 4 --threshold {threshold}"),
            ):
                q = chart["parse"](f"{mode} 26.75 113.4 --errors .75 0 {options}".split())
                _, _, lower, upper = chart["compare_exact"](q)
                self.assertEqual(case[field], [lower, upper])

    def test_independent_point_values_at_all_breaks_and_in_between(self):
        doc = json.loads(chart["TABLE"].read_bytes(), parse_float=F)
        axes = doc["grid"]
        contact_x = axes["melting_point_C"]
        freezing_x = axes["recharge_melting_point_C"]
        y = axes["fusion_heat_J_g"]
        rest = doc["recharge"]
        for seconds, target in product(("60", "1800", "28800"), ("0.8", "0.9", "0.95")):
            answer = result(f"24 29 --pair 113.4 2 --pair 156.7 4 --seconds {seconds} --threshold {target}")
            q = doc["contact"][seconds]
            qt = q["heat_kJ_m2_by_melting_point_and_fusion_heat"]
            ref = direct(F("25.69"), F("103.4"), contact_x, y, qt)
            boundaries = {F(24), F(29)}
            all_regions = [answer["across_pairs"]]
            for case in answer["cases"]:
                all_regions.extend(case[name] for name in ("contact", "recharge", "together"))
            for rows in all_regions:
                self.assertEqual((rows[0]["low_C"], rows[-1]["high_C"]), (24, 29))
                self.assertTrue(rows[0]["include_low"] and rows[-1]["include_high"])
                for a, b in pairwise(rows):
                    self.assertEqual(a["high_C"], b["low_C"])
                    self.assertNotEqual(a["include_high"], b["include_low"])
                    self.assertNotEqual(a["verdict"], b["verdict"])
                    boundaries.add(a["high_C"])
            probes = {F(k, 10) for k in range(240, 291)} | boundaries
            probes.update((2 * a + b) / 3 for a, b in pairwise(sorted(boundaries)))
            for t in probes:
                classes = []
                for case in answer["cases"]:
                    h, s = case["core_fusion_J_g"], case["supercooling_K"]
                    heat = direct(t, h, contact_x, y, qt) - ref
                    recovery = direct(t - s, h, freezing_x, y, rest["fraction"]) - F(target)
                    for name, margin, spread in (("contact", heat, 2 * q["allowance"]),
                                                 ("recharge", recovery, rest["allowance"])):
                        expected = YES if margin > spread else NO if margin < -spread else MAYBE
                        self.assertEqual(label(case[name], t), expected, (name, t, h, s))
                    lower = min(heat - 2 * q["allowance"], recovery - rest["allowance"])
                    upper = min(heat + 2 * q["allowance"], recovery + rest["allowance"])
                    classes.append(YES if lower > 0 else NO if upper < 0 else MAYBE)
                    self.assertEqual(label(case["together"], t), classes[-1])
                expected = classes[0] if classes[0] == classes[1] else MAYBE
                self.assertEqual(label(answer["across_pairs"], t), expected)

    def test_refuse_the_entire_request_if_one_alternative_is_unsupported(self):
        good = "24 28 --pair 50 4 --pair 250 0 --threshold 0.95"
        self.assertEqual(len(result(good)["cases"]), 2)
        invalid = [
            "", "26 27 --pair 113.4 4", "26 27 --threshold 0.9", good + " --threshold 0.9",
            good + " --pair 155 5", good + " --pair 155 -0.00001", good + " --pair 250.001 0",
            good + " --pair 50.0 4.0", good + " --seconds 0", good + " --reference-errors -1 0",
            good + " --reference-errors 0 60", good + " --reference-errors 10 0",
            "27 26 --pair 113.4 2 --threshold 0.9", "31 33 --pair 113.4 6 --threshold 0.9",
            good.replace("24", "NaN"), good.replace("250", "1e3"), good.replace("0.95", "0.99"),
            good.replace("24", "23.999999999"), good.replace("28", "28.000000001"),
            good + " --product", good + " --thresh 0.8", good + " --pair 10 0",
            good + " " + " ".join(f"--pair {j} 3" for j in range(100, 107)),
        ]
        for case in invalid:
            with self.subTest(args=case), redirect_stdout(io.StringIO()) as output:
                self.assertEqual(m["main"](case.split()), 2)
                report = json.loads(output.getvalue())
                self.assertEqual(report["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
                self.assertFalse(report["admitted"])
                self.assertEqual(report["grants"], [])
                self.assertTrue(report["next_measurement"])
                self.assertNotIn("cases", report)

    def test_cli_json_keeps_rational_endpoints_and_is_reproducible_outside_root(self):
        def run(*options):
            return subprocess.run([sys.executable, "-IB", str(HERE / "both.py"), *EXAMPLE.split(), *options],
                                  cwd=HERE.parents[3], stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                                  check=True, timeout=60).stdout

        data = run("--json")
        self.assertEqual(data, run("--json"))
        doc = json.loads(data)
        case = doc["cases"][0]
        self.assertEqual(F(case["contact"][0]["high_C"]), F(473250277, 17894500))
        self.assertEqual(doc["grid_sha256"], chart["TABLE_SHA256"])
        self.assertEqual(doc["scenario_sha256"], chart["SCENARIO"])
        self.assertIn("fully melted", doc["protocol"])
        self.assertEqual(F(case["recharge_minus_threshold"][1]), F("0.103"))
        human = run().decode()
        self.assertIn("0–100% capacity", human)
        self.assertIn("to +0.1 of full capacity", human)
        self.assertNotIn("to +0.103 of full capacity", human)
        for phrase in ("Estimated", "[26, 27.5]  Violated", "Product threshold unset", "No repeat-use"):
            self.assertIn(phrase, human)


class Readings(unittest.TestCase):
    base = "26.18 26.20 --pair 113.4 2 --pair 113.4 4 --threshold 0.9"
    both = base + " --measure 0.49 0.49 1 1"

    def check_trials(self, plan, cases):
        """Replay a possible record and each proposed explanation in the original coordinates."""
        channels = ("melting_C", "freezing_C", "fusion_J_g")
        errors = plan["errors"]
        widths = [errors[k] for k in ("melting_K", "freezing_K", "fusion_J_g")]
        for r in plan["trials"]:
            if r["decides"]:
                self.assertNotIn("explanations", r)
                continue
            states = r["explanations"]
            self.assertIn({s["verdict"] for s in states}, ({MAYBE}, {YES, NO}))
            for state in states:
                t, b = state["melting_C"], state["offset_K"]
                h, d = state["core_fusion_J_g"], state["supercooling_K"]
                case, = (c for c in cases if (c["core_fusion_J_g"], c["supercooling_K"]) == (h, d))
                self.assertEqual(label(case["together"], t), state["verdict"])
                self.assertLessEqual(abs(b), errors["common_offset_K"])
                for key, expected, err in zip(channels, [t + b, t - d + b, h], widths):
                    obs = r["possible_readings"][key]
                    if key not in r["additional"]:
                        self.assertEqual(obs, plan["readings"][key])
                    if obs is not None:
                        self.assertLessEqual(abs(obs - expected), err)
                    else:
                        self.assertNotIn(key, r["additional"])

    def test_small_whole_number_instruments_by_forward_enumeration(self):
        # For integer bounds every feasible common record here has an integer
        # representative. Floor t, t+offset and both readings simultaneously.
        # All constraints on differences survive. Counts refer to this grid only.
        offers = ("melting_C", "freezing_C", "fusion_J_g")
        cells = [(F(100), F(2), YES), (F(101), F(3), NO), (F(102), F(4), YES)]
        cases = [{"core_fusion_J_g": h, "supercooling_K": d, "together": [
            {"low_C": F(26), "high_C": F(27), "include_low": True, "include_high": True, "verdict": label}
        ]} for h, d, label in cells]
        for errors in product(range(2), repeat=4):
            full = set()
            for h, d, answer in cells:
                for t, b, m1, f1, h1 in product((26, 27), *(range(-q, q + 1) for q in (errors[3], *errors[:3]))):
                    full.add(((t + b + m1, t - d + b + f1, h + h1), answer))
            for observed in ((None, None, None), (26, None, None), (None, 24, None),
                             (None, None, 101), (27, 24, None), (26, 23, 101)):
                actual = m["measurement_plan"](cases, list(map(F, errors)), observed)
                consistent = [(values, tag) for values, tag in full if all(
                    v is None or v == x for v, x in zip(observed, values))]
                unseen = [i for i, v in enumerate(observed) if v is None]
                expected = []
                for size in range(len(unseen) + 1):
                    for group in combinations(unseen, size):
                        outcomes = {}
                        for values, tag in consistent:
                            readings = tuple(values[i] for i in group)
                            outcomes.setdefault(readings, set()).add(tag)
                        if all(len(tags) == 1 for tags in outcomes.values()):
                            expected.append([offers[i] for i in group])
                winners = [g for g in expected if len(g) == len(expected[0])]
                self.assertEqual(len(actual["trials"]), 2 ** len(unseen))
                self.assertEqual([r["additional"] for r in actual["trials"] if r["decides"]], expected)
                self.assertEqual(actual["choices"], winners)
                self.check_trials(actual, cases)

    def test_bias_cancels_only_in_the_joint_trial_and_closed_errors_touch(self):
        for err, count in [("0.49", 2), (".499999999", 2), ("0.5", None), ("0.500000001", None)]:
            doc = result(self.base + f" --measure {err} {err} 1 1")
            plan = doc["measurement"]
            self.assertEqual(plan["minimum_additional"], count)
            self.assertEqual(len(plan["trials"]), 8)
            choice = ["melting_C", "freezing_C"]
            self.assertEqual(plan["choices"], [choice] if count else [])
            self.assertEqual([t["decides"] for t in plan["trials"]],
                             [bool(count) and set(choice) <= set(t["additional"]) for t in plan["trials"]])
            self.check_trials(plan, doc["cases"])
        no_bias = result(self.base + " --measure .49 .49 1 0")["measurement"]
        self.assertEqual(no_bias["choices"], [["freezing_C"]])

    def test_partial_reading_reuses_the_same_calibration_and_narrows_the_true_range(self):
        partial = result(self.both + " --read 26.19 - -")["measurement"]
        self.assertEqual(partial["choices"], [["freezing_C"]])
        self.assertEqual(len(partial["trials"]), 4)
        for freeze, ans in [("24.19", YES), ("22.19", NO)]:
            doc = result(self.both + f" --read 26.19 {freeze} -")
            self.assertEqual((doc["prior_verdict"], doc["conditional_verdict"]), (MAYBE, ans))
            self.assertEqual((doc["product_verdict"], doc["admitted"], doc["grants"]), (MAYBE, False, []))
            plan = doc["measurement"]
            self.assertEqual((plan["minimum_additional"], plan["choices"]), (0, [[]]))
            self.assertEqual(len(plan["survivors"]), 1)
        # at most 1 K offset with exact melt 25.19 restricts the original 26.18–26.20 support.
        cut = result(self.base + " --measure 0 0 1 1 --read 25.19 - 112.4")["measurement"]
        self.assertEqual(len(cut["survivors"]), 2)
        for row in cut["survivors"]:
            region, = row["together"]
            self.assertEqual([region["low_C"], region["high_C"]], [F("26.18"), F("26.19")])
            self.assertTrue(region["include_high"])

    def test_uncertainty_at_one_material_survives_perfect_measurements(self):
        doc = result("26 27.5 --pair 113.4 2 --threshold 0.9 --measure 0 0 0 0")
        p = doc["measurement"]
        self.assertEqual((p["minimum_additional"], p["choices"]), (None, []))
        self.assertTrue(all(len(t["explanations"]) == 1 for t in p["trials"]))
        self.check_trials(p, doc["cases"])
        # A clipped singleton at an originally open boundary belongs only to the tie.
        tie = m["regions"]([F(0), F(1), F(2)], lambda x: YES if x < 1 else NO if x > 1 else MAYBE)
        c = {"core_fusion_J_g": F(100), "supercooling_K": F(2), "together": tie}
        row = m["compatible"](c, [F(0)] * 4, [F(1), None, None])
        self.assertEqual(row["together"], [tie[1]])

    def test_all_shortest_choices_and_disagreement_eliminated_by_heat_alone(self):
        query = self.base.replace("113.4 4", "103.4 4") + " --measure 0.1 0.1 4 0"
        plan = result(query)["measurement"]
        self.assertEqual(plan["choices"], [["freezing_C"], ["fusion_J_g"]])
        doc = result(query + " --read - - 109.4")
        self.assertEqual(doc["conditional_verdict"], YES)
        # At half the gap the shared heat endpoint is compatible with both.
        edge = result(query.replace("0.1 4 0", "0.1 5 0") + " --read - - 108.4")
        self.assertEqual(edge["measurement"]["choices"], [["freezing_C"]])
        self.check_trials(edge["measurement"], edge["cases"])

    def test_inconsistent_or_invalid_readings_cannot_succeed_vacuously(self):
        for args in (self.base + " --read 26 - -", self.both + " --read - - -",
                     self.both + " --read - - 114.400000001", self.both + " --read 26.19 23.19 -",
                     self.both + " --read 26.19 24.19 NaN", self.both + " --read - - 113 --read - - 113",
                     self.both + " --measure 0 0 0 0", self.base + " --measure 0 0 0 -.01",
                     self.base + " --measure 0 0 -1 0", self.both + " --read 26.2 24.2"):
            with self.subTest(args=args), redirect_stdout(io.StringIO()) as out:
                self.assertEqual(m["main"](args.split()), 2)
                doc = json.loads(out.getvalue())
                self.assertEqual(doc["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
                self.assertNotIn("measurement", doc)
                self.assertEqual((doc["admitted"], doc["grants"]), (False, []))

    def test_command_shows_decision_or_replays_explanations(self):
        for extra, phrase in [("", "melting midpoint + freezing midpoint"), (" --read 26.19 24.19 -", "No more readings"),
                              (" --read 26.19 - -", "Fewest additional readings · 1")]:
            with redirect_stdout(io.StringIO()) as out:
                self.assertEqual(m["main"]((self.both + extra).split()), 0)
                self.assertIn(phrase, out.getvalue())
        touch = self.base + " --measure 0.5 0.5 1 1"
        with redirect_stdout(io.StringIO()) as out:
            self.assertEqual(m["main"](touch.split()), 0)
            self.assertIn("One possible record", out.getvalue())
        with redirect_stdout(io.StringIO()) as out:
            self.assertEqual(m["main"]((touch + " --json").split()), 0)
            witness = json.loads(out.getvalue())["measurement"]["trials"][-1]["possible_readings"]
        values = [f"{float(F(v)):.2f}" for v in witness.values()]
        read = result(touch + " --read " + " ".join(values))
        self.assertEqual(read["conditional_verdict"], MAYBE)
        self.assertEqual(len(read["measurement"]["survivors"]), 2)


if __name__ == "__main__":
    unittest.main()

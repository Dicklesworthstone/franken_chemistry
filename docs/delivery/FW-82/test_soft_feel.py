"""Checks on invented steps and strips. The oracle never calls the residual solver."""
from fractions import Fraction as F
from itertools import product
import json
from pathlib import Path
from random import Random
import runpy
import subprocess
import sys
import unittest

HERE = Path(__file__).resolve().parent
CMD = HERE / "soft_feel.py"
RAW = (HERE / "glass-step.toml").read_bytes()
CSV = (HERE / "instrument-shear.csv").read_bytes()
DIRECT = b"strip-A,synthetic-dry,shear,33,0.1,0.2,1,3.1,3.3,1.9,2.1,20,5,1\n"
TOOL = runpy.run_path(str(CMD))
evaluate, Refused = TOOL["evaluate"], TOOL["Refused"]
half_step, Ambiguous = TOOL["STEP"]["half_step"], TOOL["STEP"]["Ambiguous"]


def root(t, y):
    """Intersect the observed trace with the mean of its own two extrapolated lines."""
    glass = (y[1] - y[0]) / (t[1] - t[0])
    rubber = (y[-1] - y[-2]) / (t[-1] - t[-2])

    def height(x):
        return (y[0] + (x-t[0])*glass + y[-1] + (x-t[-1])*rubber) / 2

    for i in range(2, len(t)-1):
        if y[i] >= height(t[i]):
            slope = (y[i] - y[i-1]) / (t[i] - t[i-1])
            return t[i-1] + (height(t[i-1]) - y[i-1]) / (slope - (glass + rubber)/2)
    raise AssertionError("no crossing")


def run(*args, data=None, code=0):
    result = subprocess.run([sys.executable, "-IB", "-W", "error", str(CMD), *args],
                            input=data, capture_output=True, check=False, timeout=45)
    if result.returncode != code or b"Traceback" in result.stderr:
        raise AssertionError((result.returncode, result.stdout[:200], result.stderr[:500]))
    return result


def cli_report(raw):
    try:
        report = json.loads(raw)
    except ValueError as exc:
        raise AssertionError(f"Invalid CLI response {raw[:160]!r}") from exc
    if report.get("admitted") is not False or report.get("grants") != []:
        raise AssertionError("A soft-feel result must keep the admission boundary explicit")
    return report


class StepTests(unittest.TestCase):
    def test_extrapolations_are_exactly_the_same_samples(self):
        # The ordinate at t=1 raises F(1) but lowers F(2). Taking the largest
        # F at both endpoints separately would give the impossible 10/7.
        t = list(map(F, range(5)))
        p = [(F(0), F(0)), (F(0), F(1))] + [(F(4), F(4))]*3
        results = half_step(t, p)
        self.assertEqual([v for v, _ in results], [F(3, 2), F(8, 5)])
        for v, y in results:
            self.assertEqual(root(t, y), v)

    def test_both_vertices_unique_but_interior_repeats(self):
        t = list(map(F, range(6)))
        fixed = [F(0), F(3, 8), F(1, 8), F(1), F(1)]
        right = [(v, v) for v in fixed]
        for corner in (F(0), F(1)):
            half_step(t, [(corner, corner)] + right)
        # At 5/16 the residual at t=2 is positive and at t=3 negative.
        for pair in ((F(5, 16), F(5, 16)), (F(0), F(1))):
            with self.assertRaisesRegex(Ambiguous, "repeat"):
                half_step(t, [pair] + right)

    def test_shared_uncertainty_can_straddle_two_knots_without_repeating(self):
        t = list(map(F, range(6)))
        fixed = [F(0), F(1, 8), F(1, 4), F(1), F(1)]
        p = [(F(0), F(1))] + [(v, v) for v in fixed]
        lo, hi = half_step(t, p)
        self.assertLess(lo[0], 2)
        self.assertGreater(hi[0], 3)
        for i in range(17):
            self.assertTrue(lo[0] <= root(t, [F(i, 16)] + fixed) <= hi[0])

    def test_ties_reversals_and_plateaus(self):
        for powers in ((0, 0, 1, 1, 2, 2), (0, 0, 2, 0, 2, 2), (1, 1, 1, 1), (0, 1, 2, 3)):
            with self.assertRaises(Ambiguous):
                half_step(list(map(F, range(len(powers)))), [(F(x), F(x)) for x in powers])

    def test_independent_oracle_over_uneven_grids_and_all_vertices(self):
        rng = Random(6371)
        for n in range(4, 9):
            for _ in range(6):
                t = list(map(F, sorted(rng.sample(range(1, 37), n))))
                # A steep linear segment between two sloping baselines.
                values = [2*x + 40*max(0, min(t[-2]-t[1], x-t[1])) for x in t]
                powers = [(x-F(rng.randrange(5), 100), x+F(rng.randrange(6), 100)) for x in values]
                roots = [root(t, v) for v in product(*powers)]
                got = half_step(t, powers)
                self.assertEqual([v for v, _ in got], [min(roots), max(roots)])
                for v, witness in got:
                    self.assertTrue(all(a <= x <= b for x, (a, b) in zip(witness, powers, strict=True)))
                    self.assertEqual(root(t, witness), v)
                moved = [(7*a+11-6*x, 7*b+11-6*x) for (a, b), x in zip(powers, t, strict=True)]
                self.assertEqual([v for v, _ in got], [v for v, _ in half_step(t, moved)])


class TrialTests(unittest.TestCase):
    def refuses(self, code, *args):
        with self.assertRaises(Refused) as cm:
            evaluate(*args)
        self.assertEqual(cm.exception.code, "FCHEM-" + code)
        self.assertTrue(cm.exception.action)

    def test_a_direct_hz_reading_is_not_a_fitted_spectrum(self):
        header = CSV.splitlines(keepends=True)[0]
        point = header + DIRECT
        reading = evaluate(RAW, point)["shear"]
        self.assertEqual((reading["rows"], reading["basis"]), (1, "direct"))
        self.assertEqual(reading["storage_MPa"], ["31/10", "33/10"])
        self.assertEqual(reading["loss_MPa"], ["19/10", "21/10"])
        self.assertEqual(reading["storage_MPa"], evaluate(RAW, CSV+DIRECT)["shear"]["storage_MPa"])
        same = point + DIRECT.replace(b"3.1,3.3", b"3.2,3.4")
        self.assertEqual(evaluate(RAW, same)["shear"]["storage_MPa"], ["16/5", "33/10"])
        self.refuses("PROT-EXTRACT-UNDEFINED", RAW, point + DIRECT.replace(b"1.9,2.1", b"1.1,1.2"))
        self.refuses("PROT-OUT-OF-BAND", RAW, header + CSV.splitlines(keepends=True)[1])
        self.refuses("PROT-OUT-OF-BAND", RAW, same.replace(b",1,3.", b",1.00001,3."))
        self.refuses("ID-POOLED-METHOD", RAW, point.replace(b"shear", b"tension"))
        self.refuses("ID-POOLED-METHOD", RAW, point.replace(b"strip-A", b"strip-B"))
        self.refuses("PROT-STRAIN-DOMAIN", RAW, point.replace(b"0.1,0.2", b"0.3,0.2"))
        self.refuses("CLM-UNSTATED-UNCERTAINTY", RAW, point.replace(b"3.1,3.3", b"3.1,"))
        angular = (HERE / "synthetic-shear.csv").read_bytes().splitlines(keepends=True)
        one_radian = angular[0]+angular[1].replace(b",10,", b",1,")
        self.refuses("IO-ANALYTICAL-CONVENTION", RAW, one_radian)
        for short in (point, same, one_radian):
            with self.assertRaises(Refused):
                TOOL["DMA"]["observations"](short)
            with self.assertRaises(Refused):
                TOOL["DMA"]["analyze"](short, None, at_hz=["33", "1"], unlisted_times=True)

    def test_frozen_example_and_strict_margin(self):
        result = evaluate(RAW, CSV, ["284", "286"], ["2.9", "3.1"], "20")
        self.assertEqual(result["dsc"]["indicated_K"], ["1705/6", "1715/6"])
        self.assertEqual(result["dsc"]["midpoint_K"], ["8519/30", "8581/30"])
        self.assertEqual(result["shear"]["basis"], "passive-interpolation-outer")
        self.assertEqual(result["shear"]["storage_MPa"], ["3", "3"])
        self.assertEqual(result["shear"]["loss_MPa"], ["2", "2"])
        self.assertEqual(result["shear"]["dimensions_mm"]["thickness"], "1")
        self.assertEqual(result["both_trials"], "unresolved")
        self.assertEqual(result["temperature_check"]["relation"], "above")
        ok = evaluate(RAW, CSV, ["283", "287"], ["3", "3"], "20.15")
        self.assertEqual(ok["both_trials"], "inside")
        self.assertEqual(ok["temperature_check"]["relation"], "unresolved")
        self.assertEqual(ok["product_verdict"], "Indeterminate")
        self.assertEqual((ok["admitted"], ok["grants"], ok["claim_class"]), (False, [], "Estimated"))
        exact = RAW.replace(b'"3.73", "3.87"', b'"3.8", "3.8"').replace(b'"-0.2", "0.2"', b'"0", "0"')
        edge = evaluate(exact, CSV, ["285", "285"], ["2", "2.99"], "21.15")
        self.assertEqual(edge["dsc"]["trial"]["relation"], "inside")
        self.assertEqual(edge["both_trials"], "outside")
        self.assertEqual(edge["temperature_check"]["relation"], "not-above")

    def test_signed_power_and_correction_witness(self):
        doc = TOOL["parse"](RAW)
        dsc = evaluate(RAW)["dsc"]
        self.assertEqual(dsc["axes"]["mass_mg"], "10")
        doc["sign"] = "endotherm-negative"
        for row in doc["samples"]:
            row[1:] = ["-"+row[2], "-"+row[1]]
        neg = TOOL["scan"](doc)
        self.assertEqual(neg["midpoint_K"], dsc["midpoint_K"])
        t = [F(270)+F(sec)/10 for sec, _, _ in doc["samples"]]
        for w, v in zip(neg["witnesses"], neg["midpoint_K"], strict=True):
            y = list(map(F, w["power_mW"]))
            for x, (_, a, b) in zip(y, doc["samples"], strict=True):
                self.assertTrue(F(a) <= x <= F(b))
            self.assertEqual(root(t, [-x for x in y]) + F(w["correction_K"]), F(v))
        self.assertNotIn("both_trials", evaluate(RAW, window=["284", "287"]))

    def test_no_model_replaces_a_reading_and_repeats_intersect(self):
        observed = CSV + DIRECT + DIRECT.replace(b"3.1,3.3", b"3.2,3.4")
        direct = evaluate(RAW, observed, ["282", "288"], ["3.25", "4"])
        self.assertEqual(direct["shear"]["storage_MPa"], ["16/5", "33/10"])
        self.assertEqual(direct["shear"]["basis"], "direct")
        self.assertEqual(direct["both_trials"], "unresolved")
        for a, b in ((b"3.1,3.3", b"3.31,3.4"), (b"1.9,2.1", b"1.1,1.2")):
            self.refuses("PROT-EXTRACT-UNDEFINED", RAW, observed + DIRECT.replace(a, b))

    def test_method_identity_and_event(self):
        for key, code in (("mass_mg", "PROT-MASS-MISSING"), ("thermal_history", "ID-MISSING-AXIS"),
                          ("cooling_rate_K_min", "ID-MISSING-AXIS"), ("heating_rate_K_min", "ID-MISSING-AXIS"),
                          ("baseline", "PROT-BASELINE-UNSTATED"), ("correction_K", "ID-MISSING-AXIS"),
                          ("matched_by", "ID-MISSING-AXIS"), ("support", "ID-MISSING-AXIS")):
            lines = [s for s in RAW.splitlines() if not s.startswith(key.encode()+b" =")]
            self.refuses(code, b"\n".join(lines))
        for before, after, code in (
                (b"second-heating", b"cooling", "ID-POOLED-METHOD"),
                (b"tg_dsc_midpoint", b"tg_dsc_onset", "ID-POOLED-METHOD"),
                (b"linear-anchors", b"tangent", "PROT-EXTRACT-UNDEFINED"),
                (b"isolated-glass-step", b"overlap", "PROT-OVERLAP"),
                (b"isolated-glass-step", b"two-glass-steps", "PROT-TWO-TG"),
                (b"endotherm-positive", b"endotherm-negative", "PROT-EXTRACT-UNDEFINED"),
                (b"synthetic-dry", b"synthetic-wet", "ID-POOLED-METHOD"),
                (b'origin = "synthetic"', b'origin = "instrument"', "ID-POOLED-METHOD"),
                (b'temperature_C = "33"', b'temperature_C = "38"', "PROT-OUT-OF-BOX")):
            self.refuses(code, RAW.replace(before, after, 1))

    def test_axis_bounds_and_input_sizes(self):
        invalid = "IO-ANALYTICAL-CONVENTION"
        for before, after in ((b'"50",', b'"0",'), (b'"0",   "3"', b'"1",   "3"'),
                              (b'"3.87"', b'"3.70"'), (b'"3.87"', b'3.87'),
                              (b'"3.87"', b'"NaN"'), (b'"3.87"', b'"4.0000000000001"'),
                              (b'"6"', b'"-1"'), (b'"-0.2"', b'"0.3"'), (b'"270"', b'"0.1"')):
            self.refuses(invalid, RAW.replace(before, after, 1))
        for raw in (b"\xff", RAW+b"admitted=true\n", RAW+b"origin = 'instrument'", RAW+b"q=" + b"["*1500):
            self.refuses(invalid, raw)
        self.refuses("WK-BUDGET", b"x"*65537)
        self.refuses("WK-BUDGET", RAW.replace(b"samples = [", b"samples = [" + b'["0","0","0"],'*506))
        for args in ((RAW, None, ["300", "270"]), (RAW, None, None, ["2", "3"]),
                     (RAW, None, None, None, "0"), (RAW, CSV, None, None, "-1")):
            self.refuses(invalid, *args)

    def test_companion_must_cover_this_isotherm_and_frequency(self):
        self.refuses("ID-MISSING-AXIS", RAW.split(b"[dma]")[0], CSV)
        for a, b in ((b"strip-A", b"strip-B"), (b"synthetic-dry", b"humid"),
                     (b"shear", b"tension"), (b",33,", b",34,")):
            self.refuses("ID-POOLED-METHOD", RAW, CSV.replace(a, b))
        self.refuses("PROT-STRAIN-DOMAIN", RAW, CSV.replace(b",0.1,0.2,", b",0.3,0.2,"))
        self.refuses("PROT-OUT-OF-BAND", RAW, CSV.replace(b",0.5,", b",1.5,"))
        self.refuses("PROT-EXTRACT-UNDEFINED", RAW, CSV.replace(b"4.2,4.2", b"0.1,0.1"))
        self.refuses("ID-POOLED-METHOD", RAW, CSV.replace(b"20,5,1", b"20,5,2", 1))
        self.refuses("ID-POOLED-METHOD", RAW, (HERE / "synthetic-shear.csv").read_bytes())

    def test_incomplete_trial_refuses_before_reading_any_input(self):
        cases = [
            (["--work-max", "3"], "--probe", "FCHEM-ID-MISSING-AXIS"),
            (["--storage-mpa", "2", "4"], "--sweep", "FCHEM-IO-ANALYTICAL-CONVENTION"),
            (["--margin-k", "4"], "--sweep", "FCHEM-IO-ANALYTICAL-CONVENTION"),
            (["--probe", "absent.tack"], "--sweep", "FCHEM-ID-MISSING-AXIS"),
        ]
        for flags, expected, code in cases:
            with self.subTest(flags=flags):
                result = cli_report(run("absent.toml", *flags, "--json", code=2).stdout)
                self.assertEqual(result["code"], code)
                self.assertIn(expected, result["reason"])
                self.assertEqual((result["admitted"], result["grants"]), (False, []))

        # Keep the writer open. EOF would conceal an unwanted stdin read.
        with subprocess.Popen([sys.executable, "-IB", str(CMD), "-", "--work-max", "3", "--json"],
                              stdin=subprocess.PIPE, stdout=subprocess.PIPE) as child:
            self.assertEqual(child.wait(timeout=10), 2)
            self.assertIn("--probe", cli_report(child.stdout.read())["reason"])

    def test_real_cli_stdin_replay_and_typed_mutations(self):
        args = (str(HERE / "glass-step.toml"), "--sweep", str(HERE / "instrument-shear.csv"),
                "--window-k", "283", "287", "--storage-mpa", "3", "3", "--margin-k", "20")
        saved = run(*args, "--json").stdout
        self.assertIn(b"Replay matched", run(*args, "--replay", "-", data=saved).stdout)
        self.assertEqual(saved, run("-", *args[1:], "--json", data=RAW).stdout)
        self.assertEqual(saved, run(args[0], "--sweep", "-", *args[3:], "--json", data=CSV).stdout)
        renamed = run(*args, "--replay", "-", "--json", data=saved.replace(b"pan-A", b"pan-B"), code=2)
        self.assertIn(b"FCHEM-GYM-REPLAY-DIFFERS", renamed.stdout)
        for changed in (saved.replace(b"false", b"0"), saved.replace(b"Estimated", b"Verified"),
                        saved.replace(b"8519/30", b"284"), saved.replace(b"387/100", b"19/5"),
                        saved.replace(b'"admitted": false', b'"admitted": true, "admitted": false')):
            self.assertNotEqual(saved, changed)
            refused = run(*args, "--replay", "-", "--json", data=changed, code=2)
            self.assertEqual(cli_report(refused.stdout)["claim_class"], "Refused")
        for case in (("-", "--sweep", "-"), (*args, "--margin-k", "22"), (*args, "--product")):
            answer = cli_report(run(*case, "--json", data=RAW, code=2).stdout)
            self.assertEqual((answer["admitted"], answer["grants"]), (False, []))
            self.assertTrue(answer["next_actions"])
            self.assertTrue(answer["code"].startswith("FCHEM-"))


PROBE = (HERE / "dry-strip.tack").read_bytes()
LOW = PROBE.replace(b"0.001,3", b"0.001,1")


def compare(trace=PROBE, scan=RAW, sweep=CSV, maximum="20"):
    return evaluate(scan, sweep, ["283", "287"], ["2.9", "3.1"], probe=trace, work_max=maximum)


class MatchedWithdrawal(unittest.TestCase):
    def test_stiff_low_work_and_soft_high_work_are_different_failures(self):
        # Shift only the simulated glass step and use a direct 1 Hz reading on its companion.
        hard = RAW.replace(b'start_K = "270"', b'start_K = "300"')
        stiff = CSV.splitlines(keepends=True)[0] + DIRECT.replace(b"3.1,3.3", b"20,20")
        for raw, sweep, expected in ((RAW, CSV, "inside"), (hard, stiff, "outside")):
            for trace, side in ((LOW, "inside"), (PROBE, "outside")):
                with self.subTest(mechanical=expected, work=side):
                    report = compare(trace, raw, sweep)
                    for method in ("dsc", "shear"):
                        self.assertEqual(report[method]["trial"]["relation"], expected)
                    self.assertEqual(report["both_trials"], expected)
                    self.assertEqual(report["probe"]["trial"]["relation"], side)
                    self.assertEqual(report["probe"]["work_J_m2"], "15/2" if trace == LOW else "105/4")
                    self.assertEqual(report["product_verdict"], "Indeterminate")
                    self.assertEqual((report["admitted"], report["grants"]), (False, []))
        without = compare(trace=None, maximum=None)
        self.assertNotIn("probe", without)
        self.assertTrue(any("measure probe work" in line for line in without["next_actions"]))
        self.assertNotIn("trial", compare(maximum=None)["probe"])

    def test_work_uses_a_clipped_triangle_and_one_inclusive_maximum(self):
        # From -1 N to 3 N the first 1/4 mm remains compressed.
        # 3*(3/4 + 1)/2 mJ over 1 cm² gives 26.25 J/m².
        p = compare()["probe"]
        self.assertEqual(p["work_range_J_m2"], ["189/8", "231/8"])
        self.assertEqual((p["peak_Pa"], p["peak_range_Pa"]), ("30000", ["27000", "33000"]))
        self.assertEqual(p["method"]["temperature_k"], "6123/20")
        self.assertEqual(p["method"]["film_thickness_m"], "1/1000")
        self.assertTrue(p["positive_tension"])
        boundary = compare(maximum="28.875")
        self.assertEqual(boundary["probe"]["trial"]["relation"], "inside")
        text = TOOL["summary"](boundary)
        self.assertIn("Work [23.625, 28.875] J/m²", text)
        self.assertIn("Work ≤ 28.875 J/m² · inside", text)
        self.assertIn("midpoint (283.9666, 286.0334) K", text)
        exact = compare(PROBE.replace(b"0.9,1.1", b"1,1"), maximum="26.249999999999")
        self.assertEqual(exact["probe"]["trial"]["relation"], "outside")
        self.assertIn("Work 26.25 J/m²", TOOL["summary"](exact))
        for limit, cut in (("23.625", "9/10"), ("26.25", "1")):
            result = compare(maximum=limit)
            self.assertEqual(result["probe"]["trial"]["last_gain_inside"], cut)
            self.assertEqual(result["probe"]["trial"]["relation"], "unresolved")
            self.assertTrue(any("gain" in action for action in result["next_actions"]))
        zero = compare(trace=PROBE.replace(b"0.001,3", b"0.001,-0.5"), maximum="0")
        self.assertEqual(zero["probe"]["work_range_J_m2"], ["0", "0"])
        self.assertFalse(zero["probe"]["positive_tension"])
        self.assertTrue(any("No tensile" in action for action in zero["next_actions"]))

    def test_signed_areas_by_inserting_the_actual_baseline_intersections(self):
        rng = Random(301)
        for _ in range(75):
            x, y = [F(0)], [F(-1)]
            for _ in range(rng.randint(1, 14)):
                x.append(x[-1]+F(rng.randint(1, 25), 100000))
                y.append(F(rng.randint(-9, 40), 10))
            x.append(x[-1]+F(1, 1000))
            y.append(F(0))
            vertices = []
            for i, (s, f) in enumerate(zip(x, y, strict=True)):
                if i and y[i-1]*f < 0:
                    vertices.append((s + (x[i-1]-s)*f/(f-y[i-1]), F(0)))
                vertices.append((s, max(F(0), f)))
            work = sum((b-a)*(u+v)/2 for (a, u), (b, v) in zip(vertices, vertices[1:])) * 10000
            lines = [v for v in PROBE.splitlines() if not v.startswith(b"sample=")]
            data = lines + [f"sample={a},{b}".encode() for a, b in zip(x, y, strict=True)]
            p = compare(b"\n".join(data))["probe"]
            self.assertEqual(F(p["work_J_m2"]), work)
            self.assertEqual(list(map(F, p["work_range_J_m2"])), [9*work/10, 11*work/10])
            self.assertEqual(F(p["peak_Pa"]), max(y)*10000)

    def test_rejects_unmatched_or_malformed_site_and_exposure(self):
        measured = RAW.replace(b'origin = "synthetic"', b'origin = "instrument"')
        real_trace = PROBE.replace(b"synthetic-control", b"declared-measurement")
        self.assertEqual(compare(real_trace, measured)["origin"], "instrument")
        for key, value in ((b"specimen", b"film-B"), (b"checkpoint", b"wet"), (b"probe_site", b"used"),
                           (b"exposure_protocol", b"other"), (b"trace_source", b"elsewhere"),
                           (b"temperature_k", b"298"), (b"film_thickness_m", b"0.0001"),
                           (b"origin", b"declared-measurement")):
            with self.subTest(key=key):
                original = next(line for line in PROBE.splitlines() if line.startswith(key+b"="))
                with self.assertRaises(Refused) as err:
                    compare(PROBE.replace(original, key+b"="+value))
                self.assertEqual(err.exception.code, "FCHEM-ID-POOLED-METHOD")
        for raw in (RAW.split(b"[probe]")[0], RAW.replace(b"film-A", b"strip-A"),
                    RAW.replace(b"film-A", b"pan-A"), RAW.replace(b'"fresh"', b'"used"'),
                    RAW.replace(b'"synthetic-dry"\nspecimen', b'"wet"\nspecimen')):
            with self.subTest(scan=raw[-80:]), self.assertRaises(Refused):
                compare(scan=raw)
        for args in (dict(trace=None), dict(sweep=None), dict(maximum="-1"), dict(maximum="NaN")):
            with self.assertRaises(Refused):
                compare(**args)

    def test_declared_calibration_limits_move_the_work_trial_only(self):
        baseline = compare()
        trace = (HERE / "dry-strip-bounds.tack").read_bytes()
        report = compare(trace)
        for key in ("dsc", "shear", "both_trials", "product_verdict", "admitted", "grants"):
            self.assertEqual(report[key], baseline[key])
        p = report["probe"]
        self.assertEqual((p["work_J_m2"], p["peak_Pa"]), ("105/4", "30000"))
        # At b=1 the two positive triangles have height 2 N and bases
        # 1/2 and 2/3 mm. Lower work is (7/6) mJ * .9 * .8 / 110 mm².
        self.assertEqual(p["work_range_J_m2"], ["84/11", "77/2"])
        self.assertEqual(p["peak_range_Pa"], ["180000/11", "110000/3"])
        self.assertEqual(p["trial"], {"max_work_J_m2": "20", "relation": "unresolved"})
        self.assertEqual(p["minimum_settings"], dict(baseline_offset_n="1", force_gain="9/10",
                                                      separation_gain="4/5", original_area_m2="11/100000"))
        self.assertEqual(p["maximum_settings"], dict(baseline_offset_n="0", force_gain="11/10",
                                                      separation_gain="6/5", original_area_m2="9/100000"))
        for limit, side in (("38.5", "inside"), ("38.499999999999", "unresolved"),
                            ("7.636363636363", "outside"), ("7.636363636364", "unresolved")):
            self.assertEqual(compare(trace, maximum=limit)["probe"]["trial"]["relation"], side)
        text = TOOL["summary"](report)
        self.assertIn("Work (7.6363, 38.5] J/m²", text)
        self.assertNotIn("up to force gain", text)

    def test_signed_protocol_control_at_all_sixteen_calibrations(self):
        # The tensile base on the rising side is (2-b)/2 mm and
        # on the falling side (2-b) mm. Include the sloped tails.
        raw = (HERE / "dry-strip-bounds.tack").read_bytes()
        raw = raw.replace(b"sample=0,-1", b"sample=0,-2").replace(b"sample=0.002,0", b"sample=0.005,-1")
        raw = raw.replace(b"sample=0.001,3", b"sample=0.002,2").replace(b"offset_n=0,1", b"offset_n=-0.5,0.5")
        observed = compare(raw)["probe"]
        corners = product((F(-1, 2), F(1, 2)), (F(9, 10), F(11, 10)), (F(4, 5), F(6, 5)), (90, 110))
        work, peak = [], []
        for b, force, stretch, area in corners:
            work.append(750*(2-b)**2*force*stretch/area)
            peak.append(10**6*(2-b)*force/area)
        self.assertEqual((observed["work_J_m2"], observed["peak_Pa"]), ("30", "20000"))
        self.assertEqual(observed["work_range_J_m2"], list(map(str, (min(work), max(work)))))
        self.assertEqual(observed["peak_range_Pa"], list(map(str, (min(peak), max(peak)))))

    def test_individual_corrections_and_tension_across_zero(self):
        for a, b, expected in ((b"offset_n=0,0", b"offset_n=0,1", ["21/2", "231/8"]),
                               (b"gain=1,1", b"gain=1,2", ["189/8", "231/4"]),
                               (b"0.0001,0.0001", b"0.0001,0.0002", ["189/16", "231/8"])):
            p = compare(PROBE.replace(a, b), maximum="25")["probe"]
            self.assertEqual(p["work_range_J_m2"], expected)
            self.assertNotIn("last_gain_inside", p["trial"])
        zero = (PROBE.replace(b"0.001,3", b"0.001,0").replace(b"0.002,0", b"0.002,-1")
                .replace(b"offset_n=0,0", b"offset_n=-0.5,0.5"))
        answer = compare(zero, maximum="0")
        p = answer["probe"]
        self.assertFalse(p["positive_tension"])
        self.assertEqual(p["work_range_J_m2"], ["0", "11/4"])
        self.assertEqual(p["trial"]["relation"], "unresolved")
        self.assertIn("zero determines", " ".join(answer["next_actions"]))

    def test_every_calibrated_limit_applies_before_the_trial(self):
        # Upper calibrated peak is exactly 10 MPa on the boundary.
        trace = PROBE.replace(b"0.001,3", b"0.001,4").replace(b"0.9,1.1", b"0.9,250")
        self.assertEqual(compare(trace)["probe"]["peak_range_Pa"][1], "10000000")
        for a, b, cause in ((b"0.9,1.1", b"0.9,400", "10 MPa"),
                            (b"gain=1,1", b"gain=1,51", "travel"),
                            (b"0.0001,0.0001", b"0.0001,0.011", "area"),
                            (b"offset_n=0,0", b"offset_n=-0.1,0", "baseline")):
            with self.subTest(a=a), self.assertRaisesRegex(Refused, cause) as err:
                compare(PROBE.replace(a, b))
            self.assertEqual(err.exception.code, "FCHEM-PROT-EXTRACT-UNDEFINED")
            self.assertTrue(err.exception.action)

    def test_wider_calibration_live_replay_binds_inputs_and_extremes(self):
        trace = HERE / "dry-strip-bounds.tack"
        args = (str(HERE / "glass-step.toml"), "--sweep", str(HERE / "instrument-shear.csv"),
                "--work-max", "20", "--json", "--probe")
        saved = run(*args, str(trace)).stdout
        self.assertEqual(run(*args, "-", data=trace.read_bytes()).stdout, saved)
        self.assertEqual(run(*args, str(trace), "--replay", "-", data=saved).stdout, saved)
        modified = saved.replace(b"84/11", b"85/11")
        self.assertNotEqual(modified, saved)
        for name, raw in ((trace, modified), (HERE / "dry-strip.tack", saved)):
            err = cli_report(run(*args, str(name), "--replay", "-", data=raw, code=2).stdout)
            self.assertEqual(err["code"], "FCHEM-GYM-REPLAY-DIFFERS")
            self.assertNotIn("probe", err)

    def test_units_direction_and_control_data(self):
        for key, value in ((b"0.9,1.1", b"0.9,0.99"), (b"0.9,1.1", b"0,1.1"), (b"0.9,1.1", b"2,1"),
                           (b"offset_n=0,0", b"offset_n=0.1,1"), (b"gain=1,1", b"gain=1.1,2"),
                           (b"0.0001,0.0001", b"0.00015,0.0002"), (b"0.001,3", b"0.001,-4"),
                           (b"0.001,3", b"0.001,501"), (b"0.002,0", b"0.002,1"),
                           (b"humidity=0.25", b"humidity=25"), (b"0.002,0", b"0.0002,0")):
            with self.subTest(key=key, value=value), self.assertRaises(Refused) as err:
                compare(PROBE.replace(key, value))
            self.assertEqual(err.exception.code, "FCHEM-PROT-EXTRACT-UNDEFINED")
            self.assertTrue(err.exception.action)
        for trace in (PROBE+b"approved=true\n", PROBE+b"origin=synthetic-control\n", b"\xff", b"", b"x"*65537,
                      PROBE.replace(b"probe_material=steel\n", b""), PROBE.replace(b"force_gain=0.9,1.1\n", b"")):
            with self.assertRaises(Refused):
                compare(trace)

    def test_humidity_percent_points_back_to_the_companion_trace(self):
        for value in (b"25", b"25%"):
            trace = PROBE.replace(b"relative_humidity=0.25", b"relative_humidity=" + value)
            reply = run(str(HERE / "glass-step.toml"), "--sweep", str(HERE / "instrument-shear.csv"),
                        "--work-max", "20", "--probe", "-", "--json", data=trace, code=2)
            msg = cli_report(reply.stdout)
            self.assertEqual(msg["code"], "FCHEM-PROT-EXTRACT-UNDEFINED")
            self.assertIn("film-A/dry-return/left", msg["reason"])
            self.assertIn("relative_humidity", msg["reason"])
            self.assertIn("0.5", msg["next_actions"][0])
            self.assertIs(msg["admitted"], False)
            self.assertEqual(msg["grants"], [])
            self.assertNotIn("probe", msg)

    def test_command_stdin_replay_and_diagnostic(self):
        pair = (str(HERE / "glass-step.toml"), "--sweep", str(HERE / "instrument-shear.csv"),
                "--window-k", "283", "287", "--storage-mpa", "2.9", "3.1")
        opts = (*pair, "--work-max", "20", "--probe")
        args = (*opts, str(HERE / "dry-strip.tack"))
        saved = run(*args, "--json").stdout
        self.assertEqual(saved, run(*opts, "-", "--json", data=PROBE).stdout)
        self.assertEqual(cli_report(saved), compare())
        text = run(*args).stdout.decode()
        self.assertIn("Tg and G′ trials · inside", text)
        self.assertIn("Work ≤ 20 J/m² · outside", text)
        self.assertIn(b"Replay matched", run(*args, "--replay", "-", data=saved).stdout)
        for changed in (saved.replace(b"105/4", b"105/5"), saved.replace(b"outside", b"inside"),
                        saved.replace(b"unused-left", b"used"), saved.replace(b"dry-return", b"wet")):
            self.assertNotEqual(saved, changed)
            self.assertIn(b"REPLAY-DIFFERS", run(*args, "--replay", "-", "--json", data=changed, code=2).stdout)
        for trial in ((*pair, "--work-max", "20"), (*args, "--product"), (*args, "--work-max", "21"),
                      (*args, "--probe", "-"), (*opts, "-", "--replay", "-")):
            msg = cli_report(run(*trial, "--json", data=PROBE, code=2).stdout)
            self.assertEqual(msg["claim_class"], "Refused")
            self.assertTrue(msg["next_actions"])


if __name__ == "__main__":
    unittest.main()

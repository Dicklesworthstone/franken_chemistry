"""Synthetic signed records only. The final contact is scored against the earlier prediction."""
from fractions import Fraction as F
from hashlib import sha256
import json
import os
from pathlib import Path
import runpy
import subprocess
import sys
import tomllib
import unittest

HERE = Path(__file__).resolve().parent
APP = HERE / "repeat.py"
EARLY = HERE / "first-rest.json"
SECOND = HERE / "second-contact.json"
ARGS = "26.19 113.4 --shifts 2 2 --shifts 4 2".split()
app = runpy.run_path(str(APP))
api = app["trace_reader"]()
meter = app["rest_meter"]()
Invalid = api["bins"]["Invalid"]
SCENARIO = runpy.run_path(str(HERE / "accuracy.py"))["flatten"](tomllib.loads((HERE / "scenario.toml").read_text()))


def encode(value):
    return json.dumps(value).encode()


def prepare(raw):
    return api["early"](raw, app["parse"](ARGS), SCENARIO, 28800)


def command(*options, data=b"", code=0):
    result = subprocess.run([sys.executable, "-IB", "-Werror", str(APP), *ARGS, *options],
                            timeout=180, capture_output=True, input=data, cwd=HERE.parent)
    if result.returncode != code or result.stderr:
        raise AssertionError((result.returncode, result.stdout[:250], result.stderr[:250]))
    return result.stdout


class FluxRecords(unittest.TestCase):
    def test_signed_weighted_integrals_and_equivalent_subdivision(self):
        original = EARLY.read_bytes()
        trace, calibration, first, rest = prepare(original)
        self.assertEqual((first, rest), ((60340, 59880), (-45800, -59880)))
        self.assertEqual(calibration, (F(".995"), F("1.005"), -1, 1, 100))
        self.assertEqual(trace["input_sha256"], sha256(original).hexdigest())
        self.assertEqual(api["later"](SECOND.read_bytes(), trace)[1], (53860, 59880))
        record = json.loads(original)
        # The first 2,000 s of rest can include a short positive flux into the rival.
        record["rest"][:1] = [["0", "1000", "2", "-16.54"], ["1000", "2000", "-21", "-16.54"]]
        split, *values = prepare(encode(record))
        self.assertEqual(values, [calibration, first, rest])
        self.assertNotEqual(split["input_sha256"], trace["input_sha256"])
        with self.assertRaisesRegex(Invalid, "different earlier record"):
            api["later"](SECOND.read_bytes(), split)

    def test_malformed_early_records_never_supply_heat(self):
        original = EARLY.read_bytes()
        for raw in (b"[]", b"\xff", original.replace(b'"rest":', b'"rest":[], "rest":'),
                    original.replace(b'"28.05"', b"28.05"), original.replace(b'"28.05"', b"NaN")):
            with self.assertRaises(Invalid):
                prepare(raw)
        for path, bad in (
            (("schema",), "fchem.foam-plate.v1"), (("origin",), "inferred"), (("source",), ""),
            (("articles", "reference", "lot"), " "), (("articles", "rival", "coupon"), "B-20"),
            (("articles", "rival", "coupon"), "B-20\u3164"), (("articles", "rival", "melting_C"), "26.20"),
            (("articles", "reference", "fusion_J_g"), "103.5"), (("duty", "contact_s"), "1801"),
            (("duty", "initial_branch"), "frozen"), (("duty", "initial_foam_K"), "22"),
            (("duty", "rest_K"), "295"), (("duty", "contact_K"), "307"), (("duty", "rest_s"), "3600"),
            (("duty", "rear"), "exposed"), (("duty", "loaded_thickness_m"), "0.02"),
            (("duty", "contact_resistance_m2K_W"), "0.03001"), (("duty", "rest_resistance_m2K_W"), "0.2"),
            (("meter", "gain"), ["0", "1"]), (("meter", "zero_W_m2"), ["1", "-1"]),
            (("meter", "direction"), "out-of-foam"), (("error_J_m2",), "-0.1"),
            (("first", 0, 0), "1"), (("rest", 0, 1), "1999.999999999999"),
            (("first", 1, 1), "1801"), (("rest", 1, 1), "28799"),
            (("flux_columns", 2), "reference_W_m2"), (("repeat",), []),
        ):
            with self.subTest(path=path), self.assertRaises(Invalid):
                doc = json.loads(original)
                root = doc
                for key in path[:-1]:
                    root = root[key]
                root[path[-1]] = bad
                prepare(encode(doc))

    def test_repeat_identity_clock_and_caps(self):
        trace = prepare(EARLY.read_bytes())[0]
        doc = json.loads(SECOND.read_bytes())
        for k, value in (("first_rest_sha256", "1"*64), ("direction", "out-of-foam"), ("contact_s", "1801"),
                         ("origin", "reported"), ("coupons", dict(rival="B-20", reference="A-14")),
                         ("repeat", [["0", "1799", "5", "7"]]), ("meter", {}), ("source", "")):
            with self.subTest(k=k), self.assertRaises(Invalid):
                api["later"](encode(dict(doc, **{k: value})), trace)
        rows = [[f"{i/4:.2f}", f"{(i+1)/4:.2f}", "-2", "1"] for i in range(4095)]
        rows.append([rows[-1][1], "1800", "-2", "1"])
        doc["repeat"] = rows
        self.assertEqual(api["later"](encode(doc), trace)[1], (-3600, 1800))
        rows.append(rows[-1])
        with self.assertRaisesRegex(Invalid, "4096"):
            api["later"](encode(doc), trace)
        oversized = command("--trace", "-", "--json", data=b" "*(512*1024+1), code=2)
        self.assertEqual(json.loads(oversized)["refusal"], "FCHEM-WK-BUDGET")

    def test_options_and_stale_forecast_preserve_the_live_record(self):
        for options in (["--check-repeat", "-", SECOND], ["--trace", "-", "--meter", "1", "1", "0", "0", "0"],
                        ["--trace", EARLY, "--trace", "-"], ["--trace", "-", "--check-repeat", EARLY, "-"],
                        ["--trace", EARLY, "--check-repeat", "-", "-"]):
            with self.assertRaises(ValueError):
                app["parse"]([*ARGS, *map(str, options)])
        source, sink = os.pipe()
        with os.fdopen(source, "rb", buffering=0) as live:
            with os.fdopen(sink, "wb") as out:
                out.write(b"still sealed")
            result = subprocess.run([sys.executable, "-IB", "-Werror", str(APP), *ARGS, "--trace", EARLY,
                                     "--check-repeat", EARLY, "-", "--json"], stdin=live, capture_output=True,
                                    timeout=60)
            self.assertEqual(live.read(), b"still sealed")
        self.assertEqual((result.returncode, result.stderr), (2, b""))
        self.assertEqual(json.loads(result.stdout)["refusal"], api["REPLAY"])


class RepeatPrediction(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.options = ["--trace", str(EARLY)]
        cls.report = app["compare"](app["parse"](ARGS + cls.options))
        cls.saved = app["encode"](cls.report).encode() + b"\n"
        cls.prepared = prepare(EARLY.read_bytes())

    def score(self, rival, reference):
        doc = json.loads(SECOND.read_bytes())
        doc["repeat"] = [["0", "1", str(rival), str(reference)], ["1", "1800", "0", "0"]]
        return api["score"](self.report, self.prepared, meter, encode(doc))

    def test_both_grids_explain_all_six_readings_at_one_setting(self):
        base = self.report
        self.assertEqual(base["leader_across_cases"]["repeat_1800s"], "unresolved")
        self.assertEqual(base["rest_meter"]["repeat_leader"], "reference")
        self.assertEqual(base["trace"]["origin"], "synthetic")
        self.assertFalse(base["trace"]["source_documents_verified"])
        self.assertTrue(base["trace"]["source_sha256"]["../BD-554/slab.py"])
        self.assertEqual((base["colour"], base["admitted"], base["grants"]), ("Estimated", False, []))
        check = api["score"](base, self.prepared, meter, SECOND.read_bytes())
        self.assertEqual(check["sign_check"], "agrees")
        observed = check["observed"]
        self.assertEqual(observed["rival_minus_reference_J_m2"], (F("-6251.1"), F("-5790.9")))
        self.assertEqual(observed["indicated_J_m2"], {"rival": 53860, "reference": 59880})
        excluded, actual = check["cases"]
        self.assertTrue(all(g["conflict_by_stage"] == "after_rest" for g in excluded["grids"]))
        for row in [*actual["grids"], actual["sensitivity"]]:
            self.assertTrue(row["compatible"])
            self.assertEqual(row["minimum_worst_gap_J_m2"], 0)
            w = row["witness"]
            self.assertTrue(F(".995") <= w["gain"] <= F("1.005") and abs(w["zero_W_m2"]) <= 1)
            for stage, seconds, signals in (("first_1800s", 1800, (60340, 59880)),
                                            ("after_rest", 28800, (-45800, -59880)),
                                            ("repeat_1800s", 1800, (53860, 59880))):
                for role, value in zip(("rival", "reference"), signals, strict=True):
                    channel = w["channels"][stage][role]
                    residual = channel["indication_error_J_m2"]
                    self.assertLessEqual(abs(residual), 100)
                    self.assertEqual(channel["heat_J_m2"]/w["gain"] + seconds*w["zero_W_m2"] + residual, value)
                    if "cells" in row:
                        grid = base["cases"][1]["grids"][row["cells"]//100-1]
                        self.assertEqual(channel["heat_J_m2"], F(str(grid[role][stage]["front_J_m2"])))

    def test_order_absolute_fit_and_meter_compatibility_are_different_questions(self):
        shifted = self.score(54860, 60880)
        self.assertEqual((shifted["sign_check"], shifted["any_grid_fit"], shifted["sensitivity_fit"]),
                         ("agrees", False, False))
        for grid in shifted["cases"][1]["grids"]:
            self.assertGreater(grid["minimum_worst_gap_J_m2"], 800)
        # Both indicated totals are possible separately. No single meter
        # works on either grid. Only the wider sensitivity ranges fit.
        trial = self.score(53960, 59780)
        self.assertEqual((trial["any_grid_fit"], trial["sensitivity_fit"]), (False, True))
        for grid in trial["cases"][1]["grids"]:
            self.assertTrue(all(grid["individual_fit"].values()))
            self.assertFalse(grid["compatible"])
        self.assertEqual(self.score(59880, 53860)["sign_check"], "disagrees")
        self.assertEqual(self.score(59880, 59880)["sign_check"], "unresolved")
        self.assertEqual(self.score(60080, 59880)["sign_check"], "unresolved")
        self.assertEqual(self.score(60081, 59880)["sign_check"], "disagrees")
        self.assertEqual(app["encode"](self.report).encode()+b"\n", self.saved)

    def test_forecast_replayed_before_opening_repeat(self):
        # A readable but altered saved answer must fail before even looking
        # for the later file. A file error instead would expose the wrong order.
        changed = self.saved.replace(b'"reference_shift_K": 2.0', b'"reference_shift_K": 0.0', 1)
        self.assertNotEqual(changed, self.saved)
        fail = command(*self.options, "--check-repeat", "-", HERE / "absent.repeat", "--json", data=changed, code=2)
        self.assertEqual(json.loads(fail)["refusal"], api["REPLAY"])
        failure = command(*self.options, "--rest-minutes", "479", "--json", code=2)
        self.assertEqual(json.loads(failure)["refusal"], api["POOLED"])
        with self.assertRaisesRegex(Invalid, "No compatible earlier history"):
            api["against"]({"rest_meter": {"repeat_leader": None}}, self.prepared, meter,
                           self.saved, "absent.repeat", self.saved[:-1])

    def test_live_early_and_forecast_reproduce_cli_answer(self):
        saved = command("--trace", "-", "--json", data=EARLY.read_bytes())
        self.assertEqual(self.saved, saved)
        checked = command(*self.options, "--check-repeat", "-", SECOND, "--json", data=saved)
        doc = json.loads(checked)
        result = doc.pop("repeat_check")
        self.assertEqual(doc, json.loads(saved))
        self.assertEqual(result["forecast_sha256"], sha256(saved).hexdigest())
        self.assertEqual(result["input_sha256"], sha256(SECOND.read_bytes()).hexdigest())
        self.assertEqual(result["sign_check"], "agrees")
        self.assertTrue(result["any_grid_fit"])
        self.assertIn("sign check agrees", app["summary"](json.loads(checked)))

    def test_never_join_first_and_rest_from_different_grids(self):
        def grid(cells, first, rest):
            values = dict(first_1800s=first, after_rest=rest, repeat_1800s=7)
            row = {key: dict(front_J_m2=q) for key, q in values.items()}
            return dict(cells=cells, rival=row, reference=row)

        cases = [dict(rival_shift_K=4, reference_shift_K=2, grids=[grid(100, 9, -8), grid(200, 10, -9)])]
        record = dict(protocol=dict(contact_s=1800, rest_s=28800), balance_tolerance_J_m2=.001, cases=cases)
        fixed = (F(1), F(1), F(0), F(0), F(0))
        earlier = ({}, fixed, (9, 9), (-9, -9))
        result = api["histories"](record, earlier, meter, (7, 7))[0]
        self.assertEqual([v["conflict_by_stage"] for v in result["grids"]], ["after_rest", "first_1800s"])
        self.assertTrue(result["sensitivity"]["compatible"])


if __name__ == "__main__":
    unittest.main()

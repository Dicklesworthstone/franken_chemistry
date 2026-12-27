"""Warm shape and corrected mass on one matched synthetic pair."""
from fractions import Fraction as F
from itertools import combinations
import json
from pathlib import Path
from random import Random
import runpy
import unittest

HERE = Path(__file__).resolve().parent
base = runpy.run_path(str(HERE / "test_contact_balance.py"))
PLATE, DATA, WET, BALANCE = (base[k] for k in ("PLATE", "DATA", "WET", "RAW"))
tool, command, encoded = (base[k] for k in ("tool", "command", "encoded"))
HOT = HERE / "hot-shape.json"
RAW = HOT.read_bytes()
LIMITS = ["350", "5", "3"]


def measure(doc=RAW, limits=LIMITS):
    return tool["analyze"](BALANCE, WET, "1", hot_raw=doc if isinstance(doc, bytes) else encoded(doc),
                           limits=limits)["hot_shape"]


def vertices(gain, dose, blank, spike, reference, candidate):
    """Scale every mass change by recovery-corrected gain x and blank by x to give y.

    Dose in [m,n] requires spike*x - y in [m,n]. At fixed x,y the
    upper sample reading must allow nonnegative net mass. Lower readings
    switch between y and the scaled observation at their intersections.
    """
    g = gain[0]
    bottom = [(blank[0], F(0)), (spike[0], -dose[1])]
    top = [(blank[1], F(0)), (spike[1], -dose[0]), (candidate[1], F(0)), (reference[1], F(0))]
    lines = bottom + top + [(candidate[0], F(0)), (reference[0], F(0))]
    corners = [(g, a*g+b) for a, b in lines]
    for (a, b), (c, d) in combinations(lines, 2):
        if a != c:
            x = (d-b)/(a-c)
            corners.append((x, a*x+b))
    values = []
    for x, y in corners:
        if x >= g and max(a*x+b for a, b in bottom) <= y <= min(a*x+b for a, b in top):
            for r in reference:
                for s in candidate:
                    first, second = max(0, r*x-y), max(0, s*x-y)
                    values.append((first, second, second-first))
    return [(min(v), max(v)) for v in zip(*values, strict=True)] if values else None


class HotShape(unittest.TestCase):
    def test_both_draw_heat_and_only_one_holds_shape(self):
        result = measure()
        ref, cand = result["samples"].values()
        self.assertEqual(ref["largest_absolute_percent"], (2, 2))
        self.assertEqual(cand["largest_absolute_percent"], (40, 40))
        self.assertEqual(cand["signed_change_percent"][-1], (-40, -40))
        self.assertEqual(ref["comparison"], dict(front="inside", shape="inside", release="inside"))
        self.assertEqual(cand["comparison"], dict(front="inside", shape="outside", release="inside"))
        self.assertEqual(cand["minimum_margin_K"], 2)
        self.assertIsNone(measure(limits=None)["trial"])
        self.assertEqual(measure(limits=["400", "2", "3"])["samples"]["reference"]["comparison"],
                         dict(front="unresolved", shape="unresolved", release="inside"))

    def test_each_trial_can_be_the_only_binding_one(self):
        doc = json.loads(RAW)
        ref = doc["reference"]
        ref["hot_mm"] = [["125", "125"], ["105", "105"], ["0", "0"], ["0", "0"]]
        # The material has left both registration points despite ample heat uptake.
        liquid = measure(doc)["samples"]["reference"]
        self.assertEqual(liquid["largest_absolute_percent"], (100, 100))
        self.assertEqual(liquid["comparison"], dict(front="inside", shape="outside", release="inside"))
        ref["hot_mm"] = ref["before_mm"]
        self.assertEqual(measure(doc, ["500", "5", "3"])["samples"]["reference"]["comparison"],
                         dict(front="outside", shape="inside", release="inside"))
        ref["collector_mg"][1] = ["50", "50"]
        self.assertEqual(measure(doc)["samples"]["reference"]["comparison"],
                         dict(front="inside", shape="inside", release="outside"))

    def test_swelling_and_a_tie_in_the_uncertainty_interval(self):
        doc = json.loads(RAW)
        ref = doc["reference"]
        ref["before_mm"][0] = ["90", "110"]
        ref["hot_mm"][0] = ["100", "114"]
        row = measure(doc)["samples"]["reference"]
        self.assertEqual(row["signed_change_percent"][0], (F(-100, 11), F(80, 3)))
        self.assertEqual(row["largest_absolute_percent"], (2, F(80, 3)))
        self.assertEqual(row["comparison"]["shape"], "unresolved")

    def test_common_blank_can_resolve_overlapping_releases(self):
        result = measure()["collector"]
        self.assertEqual(result["reference"]["release_mg"], (F(9, 8), F(19, 9)))
        self.assertEqual(result["candidate"]["release_mg"], (F(15, 8), F(25, 9)))
        self.assertEqual(result["candidate_minus_reference"]["release_mg"], (F(2, 3), F(3, 4)))
        self.assertFalse(result["bounds_restricted"])
        doc = json.loads(RAW)
        doc["reference"]["collector_mg"][1] = ["45", "45.25"]
        narrowed = measure(doc)["collector"]
        self.assertTrue(narrowed["bounds_restricted"])
        self.assertEqual(narrowed["blank_change_mg"], (0, F(1, 4)))
        self.assertEqual(narrowed["reference"]["release_mg"][0], 0)

    def test_paired_extrema_and_physical_readings(self):
        rng = Random(7258)

        def band(start, end):
            low = rng.randint(start, end)
            return F(low, 10), F(rng.randint(low, end), 10)

        feasible = 0
        for _ in range(150):
            args = band(5, 14), band(15, 120), band(-12, 8), band(12, 144), band(-8, 105), band(0, 140)
            result = tool["shape"]["collection"](*args)
            expected = vertices(*args)
            self.assertEqual(result is None, expected is None)
            if expected is None:
                continue
            feasible += 1
            for key, interval in zip(("reference", "candidate", "candidate_minus_reference"), expected, strict=True):
                self.assertEqual(result[key]["release_mg"], interval)
                for field, endpoint in zip(("low_example", "high_example"), interval, strict=True):
                    w = result[key][field]
                    for name, (low, high) in zip(("gain", "dose_mg", "blank_change_mg", "spiked_change_mg",
                                                "reference_change_mg", "candidate_change_mg"), args, strict=True):
                        self.assertTrue(low <= w[name] <= high)
                    self.assertTrue(0 < w["recovery"] <= 1)
                    self.assertEqual(w[key], endpoint)
                    x, b = w["gain"]/w["recovery"], w["blank_change_mg"]
                    self.assertEqual(w["dose_mg"], x*(w["spiked_change_mg"]-b))
                    for role in ("reference", "candidate"):
                        self.assertEqual(w[role], x*(w[role+"_change_mg"]-b))
                        self.assertGreaterEqual(w[role], 0)
                    self.assertEqual(w["candidate_minus_reference"], w["candidate"]-w["reference"])
        self.assertTrue(20 < feasible < 140)

    def test_colder_spots_missing_controls_and_mixed_cuts_refuse(self):
        for section, k, value in (
            (None, "origin", "reported"), (None, "balance_sha256", "1"*64),
            (None, "hold_s", "0"), (None, "height_points", ["same", "same"]),
            (None, "mounting", "in a pan"), (None, "temperature_basis", "set point"),
            ("reference", "coupon", "C-7"), ("reference", "coupon", "R-5"),
            ("reference", "coupon", "R-5\u3164"), ("candidate", "coupon", "C-4\ufe0f"),
            ("candidate", "contact_coupon", "C-5"), ("candidate", "material", "other"),
            ("reference", "temperature_source", ""), ("reference", "state", "wet"),
            ("reference", "hold_K", ["302", "305"]), ("candidate", "end_of_melting_K", ["300", "310"]),
            ("collector", "blank_mg", [["10", "10"], ["8", "19"]]),
            ("collector", "spiked_mg", [["40", "40"], ["54", "54"]]),
            ("collector", "recovery_basis", "different"), ("collector", "gain", ["0", "1"]),
            ("reference", "collector_mg", [["45", "46"], ["40", "41"]]),
            ("reference", "hot_mm", [["2", "2"]]), ("reference", "before_mm", [["0", "1"]]*4),
        ):
            with self.subTest(section=section, key=k):
                doc = json.loads(RAW)
                (doc if section is None else doc[section])[k] = value
                with self.assertRaises(tool["Invalid"]) as failure:
                    measure(doc)
                self.assertTrue(failure.exception.code.startswith("FCHEM-") and failure.exception.action)
        for limits in (["200", "1"], ["-1", "5", "3"], [1, 2, 3]):
            with self.assertRaises(tool["Invalid"]):
                measure(limits=limits)

    def test_help_and_missing_or_malformed_hold(self):
        help_text = command("--help")
        for word in (b"--hot-shape", b"FRONT_MIN", b"CHANGE_MAX", b"RELEASE_MAX", b"(%)"):
            self.assertIn(word, help_text)
        for path in (str(HERE), "-"):
            message = json.loads(command(str(PLATE), str(DATA), "--hot-shape", path, "--json", code=2, raw=b"{}"))
            self.assertEqual(message["claim_class"], "Refused")
            self.assertIn("HOT_SHAPE.md", message["next_actions"][0])

    def test_real_invocation_binding_and_replay(self):
        base_args = [str(PLATE), str(DATA)]
        options = ["--limits", *LIMITS]
        args = [*base_args, "--hot-shape", str(HOT), *options]
        plain = json.loads(command(*base_args, "--json"))
        saved = command(*args, "--json")
        report = json.loads(saved)
        self.assertEqual(report["hot_shape"]["samples"]["candidate"]["comparison"]["shape"], "outside")
        self.assertEqual({k: v for k, v in report.items() if k != "hot_shape"}, plain)
        displayed = command(*args)
        self.assertIn(b"height at edge -40%", displayed)
        self.assertIn(b"R-6 with R-4", displayed)
        self.assertIn(b"at least 3 K above end of melting", displayed)
        self.assertIn(b"at least 2 K above end of melting", displayed)
        self.assertIn(b"candidate minus reference", displayed)
        self.assertEqual(command(*base_args, "--hot-shape", "-", *options, "--json", raw=RAW), saved)
        replay = [*args, "--replay", "-"]
        self.assertIn(b"Replay matched.", command(*replay, raw=saved))
        for a, b in ((b"outside", b"inside"), (b"3/4", b"3/5"), (b"false", b"true")):
            self.assertIn(b"REPLAY-DIFFERS", command(*replay, "--json", raw=saved.replace(a, b), code=2))
        for words in ([*base_args, *options], [*args, "--hot-shape", str(HOT)],
                      ["-", str(DATA), "--hot-shape", "-"], [*args, "--approve"]):
            message = json.loads(command(*words, "--json", raw=RAW, code=2))
            self.assertEqual(message["claim_class"], "Refused")
        with self.assertRaises(tool["Invalid"]):
            tool["analyze"](BALANCE+b" ", WET, hot_raw=RAW)


if __name__ == "__main__":
    unittest.main()

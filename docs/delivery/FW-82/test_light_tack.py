"""Observed contrasts on synthetic records only. Optional --fchem checks each exported trace."""

import argparse
from copy import deepcopy
from fractions import Fraction as F
import hashlib
from itertools import pairwise, product
import json
from pathlib import Path
from random import Random
import runpy
import subprocess
import sys
import unittest

HERE = Path(__file__).resolve().parent
CMD = HERE / "light_tack.py"
EXAMPLE = HERE / "light.json"
RAW = EXAMPLE.read_text()
DOC = json.loads(RAW)
LT = runpy.run_path(str(CMD))
Refused = LT["Refused"]
WORK, STRESS = "work_j_m2", "max_stress_pa"


def command(*args, data=None):
    return subprocess.run([sys.executable, "-IB", str(CMD), *args], text=True, input=data,
                          capture_output=True, timeout=40, check=False)


def result(doc):
    return LT["compare"](json.dumps(doc))[0]


def direct(points, zero):
    # Integrate in the displacements, using midpoints after inserting every zero crossing.
    work, peak = F(0), max(0, max(f for x, f in points) - zero)
    for (x, f), (y, g) in pairwise(points):
        knots = [x, y]
        if min(f, g) < zero < max(f, g):
            knots.insert(1, x + (y-x) * (zero-f) / (g-f))
        for a, b in pairwise(knots):
            tension = f - zero + (g-f) * ((a+b) / 2 - x) / (y-x)
            work += (b-a) * max(tension, 0)
    return work, peak


def observed(curves, zero):
    vals = [direct(pts, zero) for pts in curves]
    coefficients = [-1, 1, 1, -1]
    if len(vals) == 8:
        coefficients = [1, -1, -1, 1, *coefficients]
    return tuple(sum(s * p[k] for s, p in zip(coefficients, vals, strict=True)) for k in (0, 1))


def independent(curves):
    # Never reuse the sweep coefficients. Solve the quadratic on each open interval from
    # three independent quadratures, then take all admissible gain and area corners.
    grid = sorted({F(-1), F(1), *(f for pts in curves for x, f in pts if -1 < f < 1)})
    values = {z: observed(curves, z) for z in grid}
    for x, y in pairwise(grid):
        low, high = values[x][0], values[y][0]
        mid = observed(curves, (x+y)/2)[0]
        a = 2*(low + high - 2*mid)
        if a:
            t = (a + low - high) / (2*a)
            if 0 < t < 1:
                vertex = x + t*(y-x)
                values[vertex] = observed(curves, vertex)
    for k in (0, 1):
        points = [obs[k] * force * (travel if k == 0 else 1) / area for obs, force, travel, area in
                  product(values.values(), (F("0.9"), F("1.1")), (F("0.95"), F("1.05")),
                          (F("0.000099"), F("0.000101")))]
        yield [min(points), max(points)]


class Measurements(unittest.TestCase):
    def test_interior_setting_and_sign_lost_by_subtracting_separate_intervals(self):
        report, traces = LT["compare"](RAW)
        self.assertEqual(report["inputs_sha256"], hashlib.sha256(RAW.encode()).hexdigest())
        self.assertEqual(set(traces), set(product(("lower", "higher"), ("light", "dark"), ("before", "after"))))
        self.assertEqual(report["claim_class"], "NoClaim")
        self.assertFalse(report["source_documents_verified"] or report["grants"] or report["admitted"])
        self.assertEqual(report["product_verdict"], "Indeterminate")
        self.assertEqual([r["adjusted"][WORK]["nominal_change"] for r in report["levels"]], [F("6.8"), F("11.625")])
        for level in report["levels"]:
            log = level["exposure"]
            self.assertEqual(log["light"]["radiant_dose_j_m2"], 90000)
            self.assertEqual(log["dark"]["radiant_dose_j_m2"], 0)
            self.assertEqual(log["dark"]["duration_s"], 1800)
            for role in ("light", "dark"):
                for visit, key in (("before", "reference"), ("after", "second")):
                    raw = traces[level["name"], role, visit]
                    self.assertEqual(hashlib.sha256(raw.encode()).hexdigest(), level[role][key]["sha256"])
        work = report["interaction"][WORK]
        self.assertEqual(work["nominal_change"], F("4.825"))
        self.assertLess(work["separate_intervals"][0], 0)
        self.assertGreater(work["shared_change"][0], 0)
        self.assertEqual(work["minimum"]["baseline_offset_n"], -1)
        self.assertEqual(work["maximum"]["baseline_offset_n"], F(19, 23))
        self.assertEqual(work["direction"], "positive")
        self.assertEqual(report["interaction"][STRESS]["nominal_change"], 20000)

    def test_independent_integration_at_every_force_knot_and_turning_point(self):
        rng = Random(391706)
        for trial in range(64):
            doc = deepcopy(DOC)
            curves = []
            for level in doc["levels"]:
                for role in ("light", "dark"):
                    for visit in ("before", "after"):
                        forces = [-1, *(F(rng.randint(-4, 24), 4) for _ in range(rng.randint(2, 6))), -1]
                        xs = [F(0)]
                        for _ in forces[1:]:
                            xs.append(xs[-1] + F(rng.randint(1, 50), 100000))
                        pts = list(zip(xs, map(F, forces), strict=True))
                        level[role][visit]["sample"] = [f"{x},{f}" for x, f in pts]
                        curves.append(pts)
            report = result(doc)
            low, high = report["levels"]
            for row, subset in ((low["adjusted"], curves[:4]), (high["adjusted"], curves[4:]),
                                (report["interaction"], curves)):
                for k, (key, expected) in enumerate(zip((WORK, STRESS), independent(subset), strict=True)):
                    answer = row[key]
                    self.assertEqual(answer["shared_change"], expected, (trial, key))
                    self.assertEqual(answer["nominal_change"], observed(subset, F(0))[k] * 10000)
                    for endpoint, value in zip(("minimum", "maximum"), expected, strict=True):
                        witness = answer[endpoint]
                        scale = witness["force_gain"] * witness["separation_gain"] / witness["original_area_m2"]
                        self.assertEqual(observed(subset, witness["baseline_offset_n"])[k] * scale, value)

    def test_different_monitor_boundaries_preserve_the_same_exposure(self):
        doc = deepcopy(DOC)
        doc["levels"].pop()
        first = result(doc)
        self.assertIsNone(first["interaction"])
        holds = doc["levels"][0]["dark"]["segments"]
        holds[1]["duration_s"] = "1200"
        holds.pop()
        self.assertEqual(result(doc)["levels"][0]["adjusted"], first["levels"][0]["adjusted"])
        doc["levels"][0]["light"]["segments"][0]["black_standard_k"] = "329"
        self.assertEqual(result(doc)["levels"][0]["adjusted"], first["levels"][0]["adjusted"])

    def test_no_humidity_interaction_for_identical_pulls_and_no_change_at_zero_width(self):
        doc = deepcopy(DOC)
        first, second = doc["levels"]
        second["light"]["after"]["sample"] = first["light"]["after"]["sample"]
        for metric in result(doc)["interaction"].values():
            self.assertEqual(metric["shared_change"], [0, 0])
            self.assertEqual(metric["direction"], "zero")
        doc["method"].update(baseline_offset_n="0,0", force_gain="1,1", separation_gain="1,1",
                             area_support_m2="0.0001,0.0001")
        for level in result(doc)["levels"]:
            for row in level["adjusted"].values():
                self.assertEqual(row["shared_change"], [row["nominal_change"]] * 2)


class Refusals(unittest.TestCase):
    def reject(self, doc, code, contains=""):
        with self.assertRaises(Refused) as cm:
            result(doc)
        self.assertEqual(cm.exception.code, code)
        self.assertIn(contains, str(cm.exception))
        self.assertTrue(cm.exception.fix)

    def test_dark_control_is_required_at_every_humidity(self):
        for level in (0, 1):
            doc = deepcopy(DOC)
            doc["levels"][level].pop("dark")
            self.reject(doc, LT["DARK"])
            doc = deepcopy(DOC)
            doc["levels"][level]["dark"]["segments"][1]["irradiance_w_m2"] = "0.01"
            self.reject(doc, LT["DARK"], "irradiance")

    def test_means_cannot_hide_a_temperature_or_humidity_mismatch(self):
        for key, short, long in [("specimen_k", "313", "309"), ("ambient_rh", "0.4", "0.2")]:
            doc = deepcopy(DOC)
            holds = doc["levels"][0]["dark"]["segments"]
            holds[1][key], holds[2][key] = short, long
            self.reject(doc, LT["DARK"], "from 600 to 900 s")
        for duration in ("599", "601"):
            doc = deepcopy(DOC)
            doc["levels"][0]["dark"]["segments"][0]["duration_s"] = duration
            self.reject(doc, LT["DARK"], "durations")
        doc = deepcopy(DOC)
        doc["levels"][1]["dark"]["segments"][1]["specimen_k"] = "319"
        self.reject(doc, LT["DARK"], "temperatures")

    def test_equal_total_dose_with_a_different_irradiance_history(self):
        doc = deepcopy(DOC)
        a, b = doc["levels"][1]["light"]["segments"]
        a["irradiance_w_m2"], b["irradiance_w_m2"] = "30", "60"
        self.reject(doc, LT["MISMATCH"], "irradiance")
        doc = deepcopy(DOC)
        doc["levels"][0]["light"]["radiant_dose_j_m2"] = "90001"
        self.reject(doc, LT["TACK"]["UNDEFINED"], "integral")
        doc = deepcopy(DOC)
        doc["levels"][0]["dark"]["radiant_dose_j_m2"] = "1"
        self.reject(doc, LT["TACK"]["UNDEFINED"], "integral")
        doc = deepcopy(DOC)
        for hold in doc["levels"][0]["light"]["segments"]:
            hold["irradiance_w_m2"] = "0"
        self.reject(doc, LT["TACK"]["UNDEFINED"], "no radiant")

    def test_do_not_pool_reverse_levels_different_temperatures_or_reused_pulls(self):
        doc = deepcopy(DOC)
        doc["levels"].reverse()
        self.reject(doc, LT["MISMATCH"], "humidity")
        doc = deepcopy(DOC)
        for role in ("light", "dark"):
            doc["levels"][1][role]["segments"][0]["specimen_k"] = "307"
        self.reject(doc, LT["MISMATCH"], "temperatures")
        for field in ("specimen", "exposure_protocol"):
            doc = deepcopy(DOC)
            a, b = doc["levels"]
            a["light"][field] = b["dark"][field]
            self.reject(doc, LT["MISMATCH"], field)
        doc = deepcopy(DOC)
        a, b = doc["levels"]
        b["dark"]["after"]["trace_source"] = a["light"]["before"]["trace_source"]
        self.reject(doc, LT["MISMATCH"], "acquisition")
        doc = deepcopy(DOC)
        dark = doc["levels"][0]["dark"]
        dark["after"]["probe_site"] = dark["before"]["probe_site"]
        self.reject(doc, LT["MISMATCH"], "probe site")

    def test_complete_histories_method_and_named_calibration(self):
        for parent, fields in [
            (lambda d: d, "origin material filter lamp band_nm matching_source shared_calibration"),
            (lambda d: d["method"], LT["METHOD"]),
            (lambda d: d["levels"][0]["light"], LT["ARM"]),
            (lambda d: d["levels"][1]["light"]["segments"][0],
             "specimen_k ambient_rh irradiance_w_m2 duration_s black_standard_k"),
            (lambda d: d["levels"][1]["dark"]["before"], LT["VISIT"]),
        ]:
            for key in fields.split():
                doc = deepcopy(DOC)
                parent(doc).pop(key)
                self.reject(doc, LT["TACK"]["MISSING"], key)
        doc = deepcopy(DOC)
        doc["origin"] = "virtual"
        self.reject(doc, "FCHEM-PROT-NO-PHYSICS")

    def test_bounds_and_unphysical_histories(self):
        bad = LT["TACK"]["UNDEFINED"]
        for field, value in [("duration_s", "0"), ("specimen_k", "33"), ("ambient_rh", "50"),
                             ("black_standard_k", "40"), ("irradiance_w_m2", "-1")]:
            doc = deepcopy(DOC)
            doc["levels"][0]["light"]["segments"][0][field] = value
            self.reject(doc, bad)
        doc = deepcopy(DOC)
        doc["levels"][0]["dark"]["segments"] *= 86
        self.reject(doc, bad)
        for field, value in (("band_nm", ["400", "300"]), ("lamp", "another lamp"), ("levels", [])):
            doc = deepcopy(DOC)
            doc[field] = value
            self.reject(doc, bad)


class Command(unittest.TestCase):
    def test_json_human_and_export_modes(self):
        data = command("-", "--json", data=RAW)
        self.assertEqual((data.returncode, data.stderr), (0, ""))
        self.assertEqual(json.loads(data.stdout)["interaction"][WORK]["nominal_change"], "193/40")
        shown = command(EXAMPLE)
        self.assertEqual(shown.returncode, 0, shown.stdout)
        self.assertIn("synthetic-control", shown.stdout)
        self.assertIn("90000 J/m²", shown.stdout)
        self.assertIn("4.825 nominal", shown.stdout)
        self.assertIn("20000 nominal", shown.stdout)
        self.assertIn("No mechanism", shown.stdout)
        out = command(EXAMPLE, "--trace", "lower", "light", "before")
        self.assertEqual(out.returncode, 0, out.stdout)
        self.assertEqual(out.stdout, LT["compare"](RAW)[1]["lower", "light", "before"])

    def test_cli_fails_closed_on_malformed_and_injected_data(self):
        for args in (("--unknown",), ("--json", "--json"), ("--trace", "higher", "no-arm", "after"),
                     ("--trace", "lower", "dark", "before", "--json"),
                     ("--trace", "higher", "light", "before", "--trace", "lower", "dark", "before")):
            response = command(EXAMPLE, *args)
            self.assertEqual(response.returncode, 2)
            self.assertEqual(json.loads(response.stdout)["claim_class"], "Refused")
        for value in ("[]", "[] []", "{", "[" * 2000, " " * (2**20 + 1),
                      RAW.replace('"filter":', '"filter":"one","filter":', 1),
                      RAW.replace("synthetic-lower-dark-site-1", "x\\nsample=0,1"),
                      RAW.replace('"duration_s": "600"', '"duration_s": 600', 1),
                      RAW.replace('"lamp":', '"rate": "9","lamp":', 1)):
            answer = command("-", data=value)
            self.assertEqual(answer.returncode, 2, answer.stdout[:160])
            record = json.loads(answer.stdout)
            self.assertTrue(record["reason"] and record["next_measurement"])
            self.assertFalse(record["grants"] or record["admitted"])
            self.assertNotIn("interaction", record)

    def test_native_unit_checks_apply_before_polarity(self):
        doc = deepcopy(DOC)
        pull = doc["levels"][0]["light"]["before"]
        pull["sample"] = ["0,-1", "0.001,-20", "0.002,1", "0.003,-1"]
        for invalid_area in (False, True):
            if invalid_area:
                doc["method"].update(original_area_m2="10", area_support_m2="9,11")
            reply = command("-", data=json.dumps(doc))
            self.assertEqual(reply.returncode, 2)
            refusal = json.loads(reply.stdout)
            self.assertEqual(refusal["refusal"], "FCHEM-PROT-EXTRACT-UNDEFINED")
            self.assertIn("area" if invalid_area else "below zero", refusal["reason"])


def native_cases(program):
    class Native(unittest.TestCase):
        def test_all_eight_single_curve_envelopes(self):
            report, traces = LT["compare"](RAW)
            for row in report["levels"]:
                for role, visit in product(("light", "dark"), ("before", "after")):
                    source = traces[row["name"], role, visit]
                    control = subprocess.run([program, "--format", "json", "tack", "trace", "-"],
                                             input=source, text=True, capture_output=True, timeout=45, check=False)
                    self.assertEqual(control.returncode, 0, control.stdout + control.stderr)
                    answer = json.loads(control.stdout)
                    self.assertEqual(answer["command"], ["tack", "trace"])
                    self.assertFalse(answer["admitted"] or answer["grants"])
                    exact = answer["payload"]["exact"]
                    for k in (WORK, STRESS):
                        held = row[role][k]["reference" if visit == "before" else "second"]
                        self.assertEqual(F(exact[k]), held["nominal"])
                        self.assertEqual(list(map(F, exact["with_calibration"][k])), [held["lo"], held["hi"]])
    return Native


if __name__ == "__main__":
    parser = argparse.ArgumentParser(allow_abbrev=False, add_help=False)
    parser.add_argument("--fchem", help="also check real tack trace responses")
    flags, rest = parser.parse_known_args()
    if flags.fchem:
        Native = native_cases(flags.fchem)
    unittest.main(argv=[__file__, *rest])

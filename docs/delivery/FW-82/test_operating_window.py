"""Paired heating/cooling window. Use only invented traces and exact arithmetic."""
import argparse
from copy import deepcopy
from fractions import Fraction as F
from itertools import product
import json
from pathlib import Path
from random import Random
import runpy
import subprocess
import sys
import tomllib
import unittest

HERE = Path(__file__).resolve().parent
CMD = HERE / "operating_window.py"
RAW = (HERE / "return-scan.toml").read_bytes()
WINDOW = (HERE / "return-window.json").read_bytes()
DOC = json.loads(WINDOW)
w = runpy.run_path(str(CMD))
Refused, Reading = w["Refused"], w["Reading"]
digest = w["b3"](RAW)
floors = (F("0.6"), F("0.7"), F("0.4"))


def pair(x, y=None):
    return dict(lo=str(x), hi=str(x if y is None else y))


def example(t):
    """Integrate the four triangles as separate pulse areas."""
    src = tomllib.loads(RAW.decode())
    cutoff = (t - 299) * 10
    series = dict(schema="fchem.pcm-retention.v1", property="pcm_latent_retention",
                  source_documents_verified=False, admitted=False, product_verdict="Indeterminate", grants=[],
                  window_K=pair(299, 303), scan_rate_K_min="6", cycles=[])
    for key in ("origin", "mass_basis", "sample", "cycle_kind", "capsule_state", "specimen", "gain_mode"):
        series[key] = src[key]
    ramp = dict(through_K=str(t), elapsed_s=str(cutoff), cycles=[])
    for i, row in enumerate(src["scans"].values()):
        heats = []
        for n in (1, 3):
            _, y, base = row["samples"][n]
            heats.append((F(y) - F(base)) * 10)
        total = sum(heats)
        value = 0
        for j, heat in enumerate(heats):
            x = max(0, min(20, cutoff - 20 * j))
            value += heat * (F(x * x, 200) if x <= 10 else 1 - F((20 - x)**2, 200))
        def calibrated(a):
            return pair(a * F(99, 100), a * F(101, 100))
        series["cycles"].append(dict(scan_id=row["scan_id"], cycle_index=i, trapezoid_mJ=str(total),
                                      full_indicated_mJ=pair(total), total_mJ=calibrated(total), gain_source=row["gain_source"],
                                      correction_gain=pair(*row["correction_gain"]), window_correction_mJ=pair(0),
                                      retention=pair(total / 100), retention_percent=pair(total), tail_method="bounded"))
        ramp["cycles"].append(dict(cycle_index=i, in_window_mJ=str(value), indicated_mJ=pair(value),
                                   total_mJ=calibrated(value), fraction_of_scan=pair(value / total),
                                   fraction_of_initial_full=pair(value / 100)))
    return series, ramp


def report(record=DOC, requested=floors):
    s = w["settings"](record, digest)
    points = set(s.cutoffs)
    if s.favorable_cutoff is not None:
        points.add(s.favorable_cutoff)
    rows = {t: w["reading"](record, *example(t), t) for t in points}
    return w["comparison"](s, rows, requested)


class Window(unittest.TestCase):
    def test_accessible_remelt_is_not_the_product_of_two_fractions(self):
        doc = deepcopy(DOC)
        doc["thermometry"]["correction_K"] = ["0", "0"]
        result = report(doc, None)
        self.assertNotIn("joint_trial", result)
        x = result["observables"]
        self.assertEqual(x["initial_by_limit"], (F("0.75"),) * 2)
        self.assertEqual(x["full_after_rest"], (F("0.8"),) * 2)
        self.assertEqual(x["after_rest_by_limit"], (F("0.2"),) * 2)
        self.assertNotEqual(x["initial_by_limit"][0] * x["full_after_rest"][0], x["after_rest_by_limit"][0])

    def test_overlap_in_every_margin_but_no_shared_temperature_correction(self):
        r = report()
        self.assertEqual(r["indicated_cutoff_K"], (300, 302))
        self.assertEqual(r["observables"]["after_rest_by_limit"], (F(".1"), F(".5")))
        self.assertNotIn("outside", [a["status"] for a in r["trial"].values()])
        self.assertEqual(r["joint_trial"], "excluded")
        joint = r["common_reference"]
        self.assertEqual((joint["correction_K"], joint["cutoff_K"]), (F(".5"), F("300.5")))
        self.assertEqual(joint["after_rest_upper"], F("0.175"))
        self.assertEqual(report(DOC, (*floors[:2], F("0.175")))["joint_trial"], "unresolved")
        self.assertEqual(report(DOC, (*floors[:2], F("0.175000000001")))["joint_trial"], "excluded")

    def test_plate_temperature_is_not_the_face_and_transfer_is_not_a_gain(self):
        doc = deepcopy(DOC)
        doc["face"]["maximum_K"] = ["301.75", "302.25"]
        doc["face"]["margin_K"] = ["0.25", "1.75"]
        r = report(doc)
        self.assertEqual(r["ceiling_K"], (300, 302))
        self.assertEqual(r["indicated_cutoff_K"], (299, 303))
        self.assertEqual(r["observables"]["initial_by_limit"], (0, 1))
        self.assertEqual(r["observables"]["after_rest_by_limit"], (0, F("0.8")))
        self.assertEqual(r["common_reference"]["cutoff_K"], F("301.5"))

    def test_binding_axes_and_calibration(self):
        for patch in [dict(origin="instrument"), dict(specimen="elsewhere"), dict(capsule_state="free core"),
                      dict(reference_scan="return", remelt_scan="full"), dict(conditioning="unknown"),
                      dict(scans_blake3=w["b3"](RAW + b"\n")), dict(matched_by=" ")]:
            with self.subTest(patch=patch), self.assertRaises(Refused):
                report(dict(DOC, **patch))
        for section, key, value in [("face", "location", "probe"), ("face", "margin_K", ["-1", "2"]),
                                    ("duty", "initial_foam_K", "295"), ("cooling", "scan_id", "return"),
                                    ("cooling", "rate_K_min", "0"), ("thermometry", "basis", "separate")]:
            doc = deepcopy(DOC)
            doc[section][key] = value
            with self.subTest(field=key), self.assertRaises(Refused):
                report(doc)

    def test_all_inside_equal_and_impossible_cooling(self):
        doc = deepcopy(DOC)
        doc["cooling"]["onset_K"] = ["299", "300"]
        doc["face"]["margin_K"] = ["0", "0"]
        self.assertEqual(report(doc, (F(".7"), F(".75"), F(".19")))["joint_trial"], "inside")
        self.assertEqual(report(doc, (F(".7"), F(".8"), F(".19")))["joint_trial"], "unresolved")
        doc["cooling"]["onset_K"] = ["294", "295.99"]
        r = report(doc, (0, 0, 0))
        self.assertIsNone(r["common_reference"]["feasible_mJ"])
        self.assertEqual(r["joint_trial"], "excluded")
        doc["cooling"]["onset_K"] = ["294", "296"]
        self.assertEqual(report(doc, (0, 0, 0))["joint_trial"], "unresolved")

    def test_bad_native_bindings_do_not_change_the_result_silently(self):
        for which, key, value in [
            (0, "admitted", True), (0, "grants", ["manufacture"]), (0, "product_verdict", "Satisfied"),
            (0, "gain_mode", "mixed"), (0, "scan_rate_K_min", "3"), (0, "cycle_kind", "mechanical"),
            (1, "through_K", "302"), (1, "elapsed_s", "19"),
            (2, "window_correction_mJ", pair(1)), (2, "tail_method", "unknown"), (2, "total_mJ", pair(100)),
            (2, "correction_gain", pair(1)), (2, "cycle_index", False), (3, "retention", pair(1)),
            (4, "fraction_of_scan", pair(1)), (4, "in_window_mJ", "101"), (4, "indicated_mJ", pair(40)),
            (5, "fraction_of_initial_full", pair(".6")), (5, "total_mJ", pair(5)), (5, "cycle_index", True),
        ]:
            series, ramp = example(F(301))
            (series, ramp, *series["cycles"], *ramp["cycles"])[which][key] = value
            with self.subTest(field=key), self.assertRaises(Refused):
                w["reading"](DOC, series, ramp, F(301))


def eliminate(inequalities):
    """Fourier–Motzkin on four omitted areas, without a ratio or chosen tail allocation."""
    while len(inequalities[0]) > 1:
        pos, neg, reduced = [], [], []
        for a, *rest in inequalities:
            if not a:
                reduced.append(rest)
            else:
                (pos if a > 0 else neg).append([F(v, abs(a)) for v in rest])
        reduced.extend([x + y for x, y in zip(p, n, strict=True)] for p, n in product(pos, neg))
        inequalities = reduced
    return all(rhs >= 0 for rhs, in inequalities)


def compatible(a, b, d, e, ref, after, split, gain, trial):
    """The unknowns are reference head and tail, return head and tail, in mJ."""
    initial, remelt, by = trial
    constraints = [
        (-1, 0, 0, 0, 0), (0, -1, 0, 0, 0), (0, 0, -1, 0, 0), (0, 0, 0, -1, 0),
        (1, 1, 0, 0, ref[1]), (-1, -1, 0, 0, -ref[0]),
        (0, 0, 1, 1, after[1]), (0, 0, -1, -1, -after[0]),
        (initial - 1, initial, 0, 0, b - initial * a),
        (remelt, remelt, -gain, -gain, gain * d - remelt * a),
        (by, by, -gain, 0, gain * e - by * a),
    ]
    if not split[0]:
        constraints.append((1, 0, 0, 0, 0))
    if not split[1]:
        constraints.append((0, 0, 1, 0, 0))
    return eliminate(constraints)


class SharedOriginal(unittest.TestCase):
    def test_more_missing_reference_area_helps_one_ratio_and_hurts_another(self):
        # Reference 50 of 100, with up to another 100 missed. Getting 70%
        # in the prefix needs at least 500/3 total. An 80 mJ remelt at 60%
        # or more needs at most 400/3. Each comparison alone can clear.
        row = Reading((F(100), F(200)), F(100), F(50), True,
                      (F(".25"), F(".75")), (F(".4"), F(".8")), (F(".2"), F(".4")))
        test = w["common_reference"]
        result = test(row, (F(".7"), F(".6"), F(".1")))
        self.assertEqual(result["lower_mJ"], F(500, 3))
        self.assertEqual(result["upper_mJ"], F(400, 3))
        self.assertIsNone(result["feasible_mJ"])
        self.assertEqual(test(row, (F(".7"), F(".48"), F(".1")))["feasible_mJ"], (F(500, 3),) * 2)
        self.assertIsNone(test(row, (1, 0, 0))["feasible_mJ"])
        self.assertIsNone(test(row._replace(split=False), (F(".51"), 0, 0))["feasible_mJ"])

    def test_common_reference_against_four_omitted_areas(self):
        rng = Random(380201)
        compatible_count = 0
        for i in range(224):
            a, d = rng.randint(1, 40), rng.randint(0, 50)
            b, e = rng.randint(0, a), rng.randint(0, d)
            tails = [tuple(sorted(rng.choices(range(13), k=2))) for _ in range(2)]
            split = (bool(i & 1), bool(i & 2))
            gain = F(1) if i & 4 else F(6, 5)
            trial = tuple(F(rng.randint(0, n), 10) for n in (10, 13, 10))
            samples = []
            for t, u in product(*tails):
                for x, y in product((0, t) if split[0] else (0,), (0, u) if split[1] else (0,)):
                    samples.append((F(b + x, a + t), gain * (d + u) / (a + t), gain * (e + y) / (a + t)))
            bands = [(min(col), max(col)) for col in zip(*samples)]
            r = Reading(tuple(F(a + t) for t in tails[0]), F(a), F(b), split[0], *bands)
            expected = compatible(a, b, d, e, *tails, split, gain, trial)
            compatible_count += expected
            with self.subTest(index=i):
                self.assertEqual(w["common_reference"](r, trial)["feasible_mJ"] is not None, expected)
        self.assertGreater(compatible_count, 30)
        self.assertLess(compatible_count, 194)


def warm_pair():
    """Independent areas for 300..301 K, sliding across the triangular peaks.

    For correction -x in [-1, 0], integrate the two outside triangles
    with widths 1-x and x. At nonnegative correction the first peak
    fills the band most at 1/2. See OPERATING_WINDOW.md.
    """
    series, _ = example(F(301))
    scans = tomllib.loads(RAW.decode())["scans"]
    band = dict(start_K="300", end_K="301", duration_s="10", offset_K=pair(-1, 1), cycles=[])
    for i, (low, high, z_low, z_high) in enumerate([("9.375", "56.25", "-.75", ".5"), ("7.5", "30", "-.25", "-1")]):
        scan = scans[str(i)]
        series["cycles"][i].update(samples=len(scan["samples"]), sign_convention=scan["sign_convention"])
        band["cycles"].append(dict(cycle_index=i, min_heat_offset_K=z_low, max_heat_offset_K=z_high,
                                   indicated_mJ=pair(low, high), total_mJ=pair(F(low)*F(".99"), F(high)*F("1.01"))))
    return series, band, scans


def band_report(data, trial, doc=DOC):
    spec = w["settings"](doc, digest)
    offsets = w["bounds"](doc["thermometry"]["correction_K"])
    floors = w["floor_values"](trial)
    start, end = F(300), F(301)
    point = w["band_reading"](doc, *data, start, end, offsets, spec.favorable_offset, floors)
    return w["band_comparison"](spec, start, offsets, {end: point}, floors)


class WarmBand(unittest.TestCase):
    def test_both_marginals_can_clear_yet_no_common_thermometer_exists(self):
        for onset in ("296.5", "298"):
            d = deepcopy(DOC)
            d["cooling"]["onset_K"] = [onset, onset]
            r = band_report(warm_pair(), (".30", ".70", ".20"), d)
            self.assertEqual(r["joint_trial"], "excluded")
            self.assertFalse(any(s["status"] == "outside" for s in r["trial"].values()))
            self.assertIsNone(r["common_correction"]["correction_K"])
            self.assertEqual(r["observables"]["initial_in_band"], (F(3, 32), F(9, 16)))
            self.assertEqual(r["observables"]["after_rest_in_band"], (F(3, 40), F(3, 10)))
            self.assertEqual(r["observables"]["full_after_rest"], (F(4, 5),)*2)
            self.assertEqual(r["indicated_start_K"], (299, 301))
        self.assertNotIn("joint_trial", band_report(warm_pair(), None))

    def test_interior_tie_and_separation(self):
        r = band_report(warm_pair(), (".56", ".7", ".15"))
        self.assertEqual(r["joint_trial"], "unresolved")
        self.assertEqual(r["common_correction"]["correction_K"], F(1, 2))
        for trial in [(".56", ".7", ".150000000001"), (".1", ".800000000001", "0")]:
            self.assertEqual(band_report(warm_pair(), trial)["joint_trial"], "excluded")
        d = deepcopy(DOC)
        d["cooling"]["onset_K"] = ["295", "295.99"]
        self.assertEqual(band_report(warm_pair(), ("0",)*3, d)["joint_trial"], "excluded")
        d["cooling"]["onset_K"] = ["299", "299"]
        self.assertEqual(band_report(warm_pair(), (".09", ".79", ".07"), d)["joint_trial"], "inside")

    def test_omitted_heat_only_in_full_totals_and_per_scan_gain(self):
        data = warm_pair()
        series, band, _ = data
        first, last = series["cycles"]
        first.update(full_indicated_mJ=pair(100, 120), total_mJ=pair(99, "121.2"))
        last.update(full_indicated_mJ=pair(80, 90), total_mJ=pair("79.2", "90.9"),
                    retention=pair(F(2, 3), ".9"), retention_percent=pair(F(200, 3), 90))
        r = band_report(data, (".56", ".90", ".15"))
        self.assertEqual(r["observables"]["initial_in_band"], (F(5, 64), F(9, 16)))
        self.assertEqual(r["observables"]["after_rest_in_band"], (F(1, 16), F(3, 10)))
        self.assertEqual(r["common_correction"]["correction_K"], F(".5"))
        series.update(gain_mode="per_scan")
        for i, gain in enumerate((1, 2)):
            series["cycles"][i].update(correction_gain=pair(gain), gain_source=str(i))
            part = band["cycles"][i]
            part.update(total_mJ=pair(*(F(x)*gain for x in part["indicated_mJ"].values())))
        first.update(total_mJ=pair(100, 120))
        last.update(total_mJ=pair(160, 180), retention=pair(F(4, 3), "1.8"), retention_percent=pair(F(400, 3), 180))
        r = band_report(data, (".56", "1.8", ".30"))
        self.assertEqual(r["common_correction"]["correction_K"], F(".5"))
        self.assertEqual(r["observables"]["after_rest_in_band"], (F(1, 8), F(3, 5)))

    def test_calibration_extrema_and_raw_knot_controls(self):
        for idx, key, wrong in [
            (0, "start_K", "301"), (0, "offset_K", pair(0)), (0, "duration_s", "9"),
            (1, "min_heat_offset_K", "-.5"), (1, "cycle_index", False), (1, "total_mJ", pair(0)),
            (2, "max_heat_offset_K", "1"), (2, "indicated_mJ", pair(0)),
            (3, "samples", 4), (3, "window_correction_mJ", pair(1)), (4, "tail_method", "unknown"),
            (4, "sign_convention", "exotherm-positive"), (5, "scan_id", "swapped"),
        ]:
            data = warm_pair()
            series, band, scans = data
            (band, *band["cycles"], *series["cycles"], scans["1"])[idx][key] = wrong
            with self.subTest(key=key), self.assertRaises(Refused):
                band_report(data, (".1", ".5", ".1"))

    def test_single_setting_opposite_sign_and_extra_knots(self):
        scans = warm_pair()[2]
        other = scans["1"]
        other["sign_convention"] = "exotherm-positive"
        for row in other["samples"]:
            row[1], row[2] = row[2], row[1]
        other["samples"].insert(1, ["5", "2", "3"])
        curves = [w["remelt"]["Trace"](scan, F(299), F(6)) for scan in scans.values()]
        for n in range(-40, 41):
            z = F(n, 40)
            vals, _ = w["remelt"]["sweep"](curves, F(300), F(301), (z, z))
            areas = [b-a for a, b in zip(*(tuple(F(row["in_window_mJ"]) for row in example(t-z)[1]["cycles"])
                                            for t in (300, 301)), strict=True)]
            self.assertEqual(vals, [(area, area) for area in areas])
        with self.assertRaises(ValueError):
            w["remelt"]["sweep"](curves, F(300), F(301), (F(-1), F("1.01")))

    def test_exact_one_point_intersections_including_irrational_corrections(self):
        feasible = w["remelt"]["feasible"]
        p = (F(1), F(0), F(-2))
        q = tuple(-x for x in p)
        for sign in (-1, 1):
            left, right = sorted([F(0), F(2*sign)])
            z = feasible(left, right, p, q)
            self.assertEqual(z.exact(), dict(base_K=0, sign=sign, radicand_K2=2))
            self.assertTrue(z.meets(p) and z.meets(q))
            self.assertTrue(z.meets((0, sign, F("-1.4142135623730950488"))))
            self.assertFalse(z.meets((0, sign, F("-1.4142135623730950489"))))
            self.assertIsNone(feasible(left, right, p, (F(-1), F(0), F(2) - F(1, 10**50))))
        flat = (F(0),)*3
        self.assertEqual(feasible(F(0), F(1), flat, (F(-9), F(6), F(-1))).exact(), F(1, 3))
        self.assertEqual(feasible(F(0), F(1), (F(0), F(5), F(-3)), flat).exact(), F(3, 5))


class Refusals(unittest.TestCase):
    def reject(self, data, *args, expected=None):
        run = subprocess.run([sys.executable, "-IB", "-Werror", CMD, HERE / "return-scan.toml", "-",
                              "--fchem", str(HERE / "not-an-executable"), *args, "--json"],
                             capture_output=True, input=data, check=False, timeout=20)
        self.assertEqual((run.returncode, run.stderr), (2, b""))
        payload = json.loads(run.stdout)
        self.assertFalse(payload["admitted"])
        self.assertEqual(payload["grants"], [])
        self.assertTrue(payload["next_actions"][0])
        self.assertEqual(payload["claim_class"], "Refused")
        if expected:
            self.assertEqual(payload["code"], expected)
        return payload["code"]

    def test_bad_input_stops_before_native_evaluation(self):
        for bad in (WINDOW.replace(b"296.5", b"NaN"), WINDOW.replace(b'"rest_K": "297",', b""),
                    WINDOW.replace(b'"rate_K_min": "2"', b'"rate_K_min": 2'),
                    WINDOW.replace(b'"date":', b'"date":"bad","date":'), b"\xff"):
            self.reject(bad, expected=w["SCHEMA"])
        self.reject(WINDOW.replace(digest.encode(), b"other"), expected=w["POOLED"])
        self.reject(WINDOW, "--floors", "1", "0.2", "1.3", "--floors", "0", "0", "0", expected=w["SCHEMA"])
        self.reject(WINDOW, "--floors", "1.001", "0", "0", expected=w["SCHEMA"])
        self.reject(WINDOW, expected=w["bridge"]["BRIDGE"])

    def test_impossible_band_before_calling_native(self):
        for start in ("296.99", "301", "305"):
            self.reject(WINDOW, "--from-k", start, expected=w["DOMAIN"])
        self.reject(WINDOW, "--from-k", "NaN", expected=w["SCHEMA"])
        self.reject(WINDOW, "--from-k", "300", "--from-k", "299", expected=w["SCHEMA"])

    def test_no_operational_claim(self):
        self.reject(WINDOW, "--request", "product", expected="FCHEM-GYM-THRESHOLD-UNSET")
        for name in ("crystal-fraction", "contact-heat"):
            self.reject(WINDOW, "--request", name, expected=w["DOMAIN"])


def native_cases(program):
    class Native(unittest.TestCase):
        def query(self, *args, window=WINDOW, code=0):
            ran = subprocess.run([sys.executable, "-IB", "-Werror", CMD, HERE / "return-scan.toml", "-",
                                  "--fchem", program, *args, "--json"],
                                 capture_output=True, input=window, check=False, timeout=210)
            self.assertEqual(ran.returncode, code, ran.stderr or ran.stdout[:512])
            self.assertEqual(ran.stderr, b"")
            result = json.loads(ran.stdout)
            self.assertFalse(result["admitted"])
            self.assertEqual(result["grants"], [])
            if code == 0:
                self.assertFalse(result["writes_to_chemdb"])
                self.assertEqual(result["claim_class"], "Estimated")
                self.assertEqual(result["product_verdict"], "Indeterminate")
                self.assertEqual(result["window_blake3"], w["b3"](window))
                self.assertEqual(result["window"]["scans_blake3"], digest)
            return result

        def test_native_cumulative_still_counts_the_prefix(self):
            r = self.query("--floors", ".6", ".7", ".4")
            self.assertNotIn("from_K", r)
            self.assertEqual(r["joint_trial"], "excluded")
            self.assertEqual(r["common_reference"]["after_rest_upper"], "7/40")
            self.assertEqual(len(r["integrations"]), 3)

        def test_native_band_margins_conflict_and_single_offset(self):
            r = self.query("--from-k", "300", "--floors", ".3", ".7", ".2")
            self.assertEqual(r["joint_trial"], "excluded")
            self.assertEqual(r["observables"]["initial_in_band"], ["3/32", "9/16"])
            self.assertEqual(r["observables"]["after_rest_in_band"], ["3/40", "3/10"])
            self.assertEqual(len(r["integrations"]), 1)
            tied = self.query("--from-k", "300", "--floors", ".56", ".7", ".15")
            self.assertEqual(tied["common_correction"]["correction_K"], "1/2")
            self.assertEqual(tied["joint_trial"], "unresolved")
            self.assertIn("1/2 K", w["summary"](tied))

        def test_native_two_ceilings_and_incomplete_support(self):
            window = WINDOW.replace(b'["302", "302"]', b'["302", "303"]')
            r = self.query("--from-k", "300", window=window)
            self.assertEqual(r["ceiling_K"], ["301", "302"])
            self.assertEqual(r["observables"]["after_rest_in_band"], ["3/40", "3/5"])
            self.assertEqual(len(r["integrations"]), 2)
            self.assertNotIn("joint_trial", r)
            short = self.query("--from-k", "299.99", code=2)
            self.assertEqual(short["code"], "FCHEM-PROT-EXTRACT-UNDEFINED")
            self.assertTrue(short["next_actions"][0])

        def test_native_per_scan_gains_and_missing_tails(self):
            raw = RAW.replace(b'"shared"', b'"per_scan"').replace(
                b'indicated_mj = ["0", "0"]', b'indicated_mj = ["0", "20"]')
            d = dict(DOC, scans_blake3=w["b3"](raw))
            spec = w["settings"](d, d["scans_blake3"])
            result = w["from_scans"](d, spec, raw, program, (F(".56"), F(1), F(".15")), F(300))
            self.assertEqual(result["gain_mode"], "per_scan")
            gain = F(101, 99)
            self.assertEqual(result["observables"]["initial_in_band"], (F(5, 64), F(9, 16)))
            self.assertEqual(result["observables"]["after_rest_in_band"], (F(1, 16)/gain, F(3, 10)*gain))
            self.assertEqual(result["common_correction"]["return_gain_ratio"], gain)
            self.assertEqual(result["joint_trial"], "unresolved")

    return Native


if __name__ == "__main__":
    cli = argparse.ArgumentParser(add_help=False, allow_abbrev=False)
    cli.add_argument("--fchem", help="run additional checks through this native executable")
    options, remaining = cli.parse_known_args()
    if options.fchem is not None:
        Native = native_cases(options.fchem)
    unittest.main(argv=[__file__, *remaining])

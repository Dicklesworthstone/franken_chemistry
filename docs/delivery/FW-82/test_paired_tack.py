"""Calibrated PROT-TACK-01 contrast. Only synthetic inputs."""
import argparse
import hashlib
import json
import runpy
import subprocess
import sys
import unittest
from fractions import Fraction as F
from itertools import pairwise, product
from pathlib import Path
from random import Random

HERE = Path(__file__).resolve().parent
CMD = HERE / "paired_tack.py"
REFERENCE, RETURN = [HERE / f"paired-{name}.tack" for name in ("reference", "return")]
FIRST, SECOND = REFERENCE.read_text(), RETURN.read_text()
WHY = "matched dry pulls with one instrument zero and punch"
study = runpy.run_path(str(CMD))
compare = study["compare"]
dry = study["dry_contrast"]
HUMID = tuple(HERE / f"humid-{name}.tack" for name in ("reference", "return"))
FOUR = (*(p.read_text() for p in HUMID), FIRST, SECOND)
PLAN = "Damp film B and dry film A. Both get one more hour dry at 306.15 K."


def trace(template, points):
    start = template.index("sample=")
    end = template.index("calibration_source=")
    samples = "".join(f"sample={x},{y}\n" for x, y in points)
    return template[:start] + samples + template[end:]


def direct(points, zero):
    """Clip each segment in position and integrate the remaining trapezoid."""
    vertices = [(x, y - zero) for x, y in points]
    total = F(0)
    for (x, y), (u, v) in pairwise(vertices):
        if y * v < 0:
            root = x - y * (u - x) / (v - y)
            if y < 0:
                x, y = root, F(0)
            else:
                u, v = root, F(0)
        if max(y, v) > 0:
            total += (u - x) * (v + y) / 2
    return total, max(F(0), max(y for _, y in vertices))


def delta(curves, z):
    a, b, *controls = (direct(points, z) for points in curves)
    if controls:
        c, d = controls
        return tuple((b[j] - a[j]) - (d[j] - c[j]) for j in (0, 1))
    return b[0] - a[0], b[1] - a[1]


def oracle(a, b, interval, *controls):
    """Reconstruct each quadratic at its two ends and centre without a coefficient sweep."""
    lo, hi = interval
    curves = (a, b, *controls)
    grid = sorted({lo, hi, *(f for points in curves for _, f in points if lo < f < hi)})
    readings = {z: delta(curves, z) for z in grid}
    for x, y in pairwise(grid):
        mid = (x + y) / 2
        left, right = readings[x][0], readings[y][0]
        curvature = left + right - 2 * delta(curves, mid)[0]
        if curvature:
            turn = mid + (y - x) * (left - right) / (4 * curvature)
            if x < turn < y:
                readings[turn] = delta(curves, turn)
    return readings


def command(*args, data=None):
    return subprocess.run([sys.executable, "-IB", "-Werror", CMD, *args], capture_output=True, text=True,
                          input=data, timeout=45, check=False)


class Contrast(unittest.TestCase):
    def test_offset_endpoints_miss_a_loss_while_the_peak_gain_survives(self):
        result = compare(FIRST, SECOND, WHY)
        self.assertEqual(result["reference"]["sha256"], hashlib.sha256(FIRST.encode()).hexdigest())
        self.assertEqual(result["second"]["sha256"], hashlib.sha256(SECOND.encode()).hexdigest())
        work = result["work_j_m2"]
        self.assertEqual(work["nominal_change"], F(-69, 100))
        self.assertEqual(work["minimum"]["baseline_offset_n"], F(-1, 33))
        self.assertEqual(work["maximum"]["baseline_offset_n"], 1)
        self.assertEqual(work["shared_change"], [F(-133, 165), F(21, 50)])
        self.assertEqual(work["direction"], "both signs")
        a = study["read"](FIRST, "first").points
        b = study["read"](SECOND, "second").points
        for z in [F(-1), F(0), F(-1, 33), F(1)]:
            self.assertEqual((direct(b, z)[0] - direct(a, z)[0]) * 10000,
                             (99*z*z + 6*z - 69)/100)
        peak = result["max_stress_pa"]
        self.assertLess(peak["separate_intervals"][0], 0)
        self.assertEqual(peak["shared_change"], [F(1_800_000, 101), F(200_000, 9)])
        self.assertEqual(peak["direction"], "increased")
        self.assertFalse(result["admitted"] or result["grants"] or result["source_documents_verified"])
        self.assertEqual(result["product_verdict"], "Indeterminate")

    def test_common_calibration_finds_a_work_increase_that_marginals_lose(self):
        points = study["read"](FIRST, "first").points
        wider = trace(SECOND, [(x * F(11, 10), f) for x, f in points])
        both = compare(FIRST, wider, WHY)
        work = both["work_j_m2"]
        self.assertLess(work["separate_intervals"][0], 0)
        self.assertEqual(work["direction"], "increased")
        self.assertEqual(work["shared_change"], [work["reference"][key] / 10 for key in ("lo", "hi")])
        self.assertEqual(both["max_stress_pa"]["direction"], "unchanged")
        flip = compare(wider, FIRST, WHY)
        self.assertEqual(flip["work_j_m2"]["direction"], "decreased")
        self.assertEqual(flip["work_j_m2"]["shared_change"], [-x for x in reversed(work["shared_change"])])

    def test_same_path_with_extra_vertices_and_flat_or_touching_force(self):
        a = trace(FIRST, [(0,-2), (".001",2), (".002",2), (".003",-2)])
        b = trace(SECOND, [(0,-2), (".0005",0), (".001",2), (".0015",2), (".002",2),
                           (".00225",1), (".00275",-1), (".003",-2)])
        both = compare(a, b, WHY)
        for key in ("work_j_m2", "max_stress_pa"):
            self.assertEqual(both[key]["shared_change"], [0, 0])
        flat = trace(FIRST, [(0,-1), (".003",-1)])
        touches = trace(SECOND, [(0,-1), (".001",0), (".002",0), (".003",-1)])
        for key in ("work_j_m2", "max_stress_pa"):
            self.assertEqual(compare(flat, touches, WHY)[key]["direction"], "unchanged or increased")
            self.assertEqual(compare(touches, flat, WHY)[key]["direction"], "unchanged or decreased")

    def check_corners(self, i, curves, interval, result):
        raw = oracle(*curves[:2], interval, *curves[2:])
        count = 0
        for j, name in enumerate(("work_j_m2", "max_stress_pa")):
            row = result[name]
            values = [v[j]*g*(h if j == 0 else 1)/area for v,g,h,area in product(
                raw.values(), (F(9,10), F(11,10)), (F(19,20), F(21,20)), (F(99,10**6), F(101,10**6)))]
            count += len(values)
            self.assertEqual(row["shared_change"], [min(values),max(values)], i)
            self.assertEqual(row["nominal_change"], delta(curves, F(0))[j] * 10000)
            for extremum, expected in zip(("minimum","maximum"),row["shared_change"],strict=True):
                witness = row[extremum]
                z = witness["baseline_offset_n"]
                self.assertLessEqual(interval[0], z)
                self.assertLessEqual(z, interval[1])
                self.assertIn(witness["force_gain"], (F(9,10), F(11,10)))
                self.assertIn(witness["separation_gain"], (F(19,20), F(21,20)) if j == 0 else (1,))
                self.assertIn(witness["original_area_m2"], (F(99,10**6), F(101,10**6)))
                measured = delta(curves, z)[j]
                self.assertEqual(measured * witness["force_gain"] * witness["separation_gain"]
                                 / witness["original_area_m2"], expected, i)
        return count

    def random_contrasts(self, controlled):
        rng = Random(77415 if controlled else 52901)
        count = interior_turns = 0
        for i in range(96):
            def curve():
                interior = sorted(rng.sample(range(1, 40), rng.randrange(1, 10)))
                return [(F(0), F(-2)), *[(F(x,10000), F(rng.randrange(-6,16), 4)) for x in interior],
                        (F(1,250), F(-2))]
            span = (F(-(i % 5), 2), F(i % 7, 4))
            templates = FOUR if controlled else (FIRST, SECOND)
            curves = [curve() for _ in templates]
            docs = [trace(text, pts).replace("offset_n=-1,1", f"offset_n={span[0]},{span[1]}")
                    for text, pts in zip(templates, curves, strict=True)]
            result = dry(*docs, WHY, PLAN)["adjusted"] if controlled else compare(*docs, WHY)
            count += self.check_corners(i, curves, span, result)
            knots = {*span, *(f for points in curves for _, f in points)}
            for key in ("minimum", "maximum"):
                interior_turns += result["work_j_m2"][key]["baseline_offset_n"] not in knots
        self.assertGreater(count, 5000)
        self.assertGreater(interior_turns, 0)

    def test_independent_segment_clipping_stationary_points_and_every_corner(self):
        self.random_contrasts(False)

    def test_four_pulls_clipped_independently_with_interior_extrema_and_every_corner(self):
        self.random_contrasts(True)


    def test_different_nominal_area_or_any_support_breaks_the_match(self):
        for old, new in [
                ("original_area_m2=0.0001", "original_area_m2=0.000099"),
                ("offset_n=-1,1", "offset_n=-1,0"),
                ("0.9,1.1", "0.9,1"), ("0.95,1.05", "1,1.05"),
                ("0.000099,", "0.000098,")]:
            with self.subTest(old=old), self.assertRaisesRegex(study["Refused"], "calibration") as raised:
                compare(FIRST, SECOND.replace(old, new), WHY)
            self.assertEqual(raised.exception.code, study["MISMATCH"])
        equal = SECOND.replace("2\ncontact_pressure", "2.0\ncontact_pressure").replace("0.000099,", "99e-6,")
        self.assertEqual(compare(FIRST, equal, WHY)["work_j_m2"], compare(FIRST, SECOND, WHY)["work_j_m2"])

    def test_pairing_demands_a_common_method_origin_and_provenance_and_fresh_sites(self):
        for key, replacement in (
                ("probe_material", "rubber"), ("probe_surface_finish", "rough"),
                ("origin", "declared-measurement"), ("exposure_protocol", "another run"),
                ("baseline_source", "different zero"), ("calibration_source", "two instruments"),
                ("area_source", "different punch"), ("relative_humidity", "0.50"),
                ("substrate", "paper"), ("probe_geometry", "circle"), ("contact_time_s", "1"),
                ("temperature_k", "302"), ("contamination", "wet"), ("film_thickness_m", ".002"),
                ("debond_rate_m_s", ".0005"), ("contact_pressure_pa", "9990"),
                ("trace_source", "synthetic-run/reference"), ("probe_site", "fresh-reference")):
            altered = "\n".join(key + "=" + replacement if row.startswith(key + "=") else row
                                for row in SECOND.split("\n"))
            with self.subTest(key=key), self.assertRaises(study["Refused"]) as raised:
                compare(FIRST, altered, WHY)
            self.assertEqual(raised.exception.code, study["MISMATCH"])
        new_film = SECOND.replace("film-A", "film-B").replace("fresh-return", "fresh-reference")
        self.assertEqual(compare(FIRST, new_film, WHY)["second"]["specimen"], "film-B")
        for key in [*study["LOCATION"], *study["CALIBRATION"], "calibration_source", "original_area_m2"]:
            incomplete = "\n".join(row for row in SECOND.split("\n") if not row.startswith(key + "="))
            with self.subTest(key=key), self.assertRaises(KeyError):
                compare(FIRST, incomplete, WHY)
        for blank in ("", " ", "two\nlines", "m" * 1025):
            with self.assertRaises(ValueError):
                compare(FIRST, SECOND, blank)

    def test_bad_ranges_trace_shape_units_and_sign(self):
        for old, new in [
                ("offset_n=-1,1", "offset_n=-1,-1/2"),
                ("0.9,1.1", "0,1"), ("0.9,1.1", "0.01,0.2"), ("0.95,1.05", "-1,1"),
                ("0.000099,", "0,"), ("0.000099,", "0.0001001,"),
                ("0.000101", "0.02"), ("temperature_k=306.15", "temperature_k=22"),
                ("temperature_k=306.15", "temperature_k=801"), ("humidity=0.25", "humidity=25"),
                ("debond_rate_m_s=0.001", "debond_rate_m_s=1"), ("sample=0,-1", "sample=-1,-1"),
                ("0.0009,5", "0.00072,5"), ("0.00108,-1", "0.00108,0"),
                ("sample=0,-1", "sample=0,0.1"), ("sample=0,-1", "sample=0,-1e31"),
                ("0.00108,-1", "0.1,-1"), ("0.9,1.1", "0.9,200"),
                ("thickness_m=0.001", "thickness_m=0.0000009"), ("0.0009,5", "0.0009,501")]:
            with self.subTest(old=old, new=new), self.assertRaises(ValueError):
                compare(FIRST, SECOND.replace(old, new), WHY)
        for bad in ["sample=0,-1\n", "temperature_k=306.15\n", "sensor=mV\n", "x=\x1b[2J\n"]:
            with self.assertRaises(ValueError):
                compare(FIRST, SECOND + bad, WHY)
        for forces in ((-1, -20, -1), (-1, -30, 1, -1)):
            bad = trace(SECOND, [(F(i, 1000), f) for i, f in enumerate(forces)])
            with self.assertRaises(study["PANEL"]["ForceSignError"]):
                compare(FIRST, bad, WHY)

    def test_budget_is_a_refusal_even_when_every_input_is_short(self):
        points = [(F(i, 100000), F(1, 10**24 + i) if i % 2 else -1) for i in range(461)]
        bad = trace(SECOND, points)
        with self.assertRaises(study["Refused"]) as raised:
            compare(FIRST, bad, WHY)
        self.assertEqual(raised.exception.code, "FCHEM-WK-BUDGET")
        over = [(F(i, 100000), -1) for i in range(4097)]
        with self.assertRaisesRegex(ValueError, "4096"):
            compare(FIRST, trace(SECOND, over), WHY)

    def test_command_retains_exact_fractions_raw_bytes_and_outward_display(self):
        raw = SECOND.replace("\n", "\r\n")
        output = command(REFERENCE, "-", "--shared-calibration", WHY, "--json", data=raw)
        self.assertEqual(output.returncode, 0, output.stdout + output.stderr)
        result = json.loads(output.stdout)
        self.assertEqual(result["second"]["sha256"], hashlib.sha256(raw.encode()).hexdigest())
        self.assertEqual(result["work_j_m2"]["shared_change"], ["-133/165", "21/50"])
        self.assertEqual(result["work_j_m2"]["minimum"]["baseline_offset_n"], "-1/33")
        self.assertEqual(result["claim_class"], "NoClaim")
        self.assertEqual(result["method"]["calibration_source"], "synthetic common zero, force and travel gains and face measurement")
        output = command(REFERENCE, RETURN, "--shared-calibration", WHY)
        self.assertEqual(output.returncode, 0)
        for expected in ["Peak stress (Pa)", "Work per original area (J/m²)", "shared [-0.80606061, 0.42]",
                         "[17821.782, 22222.223]", "Indeterminate", "synthetic-control"]:
            self.assertIn(expected, output.stdout)

    def test_command_refusals_are_actionable_and_issue_no_result(self):
        shared = ("--shared-calibration", WHY)
        invalid = "FCHEM-IO-SCHEMA-INVALID"
        for args, data, code in (
                ((REFERENCE, RETURN), "", invalid),
                ((REFERENCE, RETURN, *shared, *shared), "", invalid),
                (("-", "-", *shared), "", invalid),
                ((REFERENCE, HERE, *shared), "", invalid),
                ((REFERENCE, "-", *shared), " " * 2**20, invalid),
                ((REFERENCE, "-", *shared), SECOND.replace("0.00108,-1", "0.00108,0.1"), study["UNDEFINED"]),
                ((REFERENCE, "-", *shared), SECOND.replace("fresh-return", "fresh-reference"), study["MISMATCH"]),
                ((REFERENCE, "-", *shared), SECOND.replace("force_gain=0.9,1.1\n", ""), study["MISSING"])):
            with self.subTest(args=args, code=code):
                output = command(*args, data=data)
                self.assertEqual(output.returncode, 2, output.stderr)
                refusal = json.loads(output.stdout)
                self.assertEqual(refusal["refusal"], code)
                self.assertTrue(refusal["next_measurement"] and refusal["reason"])
                self.assertFalse(refusal["admitted"] or refusal["grants"])
                self.assertNotIn("work_j_m2", refusal)


class DryControl(unittest.TestCase):
    def test_subtract_the_changes_at_one_setting_before_taking_any_bounds(self):
        result = dry(*FOUR, WHY, PLAN)
        self.assertEqual(result["schema"], "fchem.dry-control-tack.v1")
        self.assertEqual(result["drying_plan"], PLAN)
        self.assertEqual(result["shared_calibration"], WHY)
        self.assertEqual(result["claim_class"], "NoClaim")
        self.assertFalse(result["admitted"] or result["grants"] or result["source_documents_verified"])
        self.assertEqual(result["product_verdict"], "Indeterminate")
        for key, records, expected in (("exposed", FOUR[:2], F(-61, 150)), ("dry_control", FOUR[2:], F(-69, 100))):
            pair = result[key]
            separate = compare(*records, WHY)
            for field in ("reference", "second", "work_j_m2", "max_stress_pa"):
                self.assertEqual(pair[field], separate[field])
            self.assertEqual(pair["work_j_m2"]["nominal_change"], expected)
            self.assertEqual(pair["work_j_m2"]["direction"], "both signs")
            self.assertEqual(pair["max_stress_pa"]["direction"], "increased")
        work = result["adjusted"]["work_j_m2"]
        self.assertEqual(work["nominal_change"], F(17, 60))
        self.assertEqual(work["separate_pairs"], [F(-1573, 1725), F(3101, 1650)])
        self.assertEqual(work["shared_change"], [F(114, 2525), F(119, 150)])
        self.assertEqual(work["direction"], "positive")
        stress = result["adjusted"]["max_stress_pa"]
        self.assertEqual(stress["shared_change"], [0, 0])
        self.assertEqual(stress["direction"], "zero")
        curves = [study["read"](text, "pull").points for text in FOUR]
        for z in [F(-1), F(-1, 33), F(0), F(3, 7), F(1)]:
            self.assertEqual(delta(curves, z)[0] * 10000, (25*z*z - 94*z + 85) / 300)

    def test_swapping_arms_or_reversing_both_visits_negates_the_contrast(self):
        expected = dry(*FOUR, WHY, PLAN)["adjusted"]
        a, b, c, d = FOUR
        for records in ((c, d, a, b), (b, a, d, c)):
            actual = dry(*records, WHY, PLAN)["adjusted"]
            for name, row in expected.items():
                self.assertEqual(actual[name]["nominal_change"], -row["nominal_change"])
                for span in ("shared_change", "separate_pairs"):
                    self.assertEqual(actual[name][span], [-n for n in reversed(row[span])])
            self.assertEqual(actual["work_j_m2"]["direction"], "negative")

    def test_arms_require_matched_visits_distinct_histories_and_four_fresh_acquisitions(self):
        a, b, c, d = FOUR
        for docs in (
                (a, b, d, c),
                (a, b.replace("checkpoint=return", "checkpoint=reference"), c, d),
                (a, b.replace("film-B", "film-C"), c, d),
                (a, b, c.replace("film-A", "film-B"), d.replace("film-A", "film-B")),
                (a, b, c, d.replace("fresh-return", "fresh-reference")),
                (a, b, c, d.replace("synthetic-run/return", "synthetic-humid-run/reference")),
                (a, b, c.replace("checkpoint=reference", "checkpoint=before"), d)):
            with self.assertRaises(study["Refused"]) as error:
                dry(*docs, WHY, PLAN)
            self.assertEqual(error.exception.code, study["MISMATCH"])
            self.assertTrue(error.exception.fix)
        # Each pair alone is valid. Joining them would break the contrast.
        changes = {
            "exposure_protocol": study["read"](c, "control").identity["exposure_protocol"],
            "origin": "declared-measurement", "probe_material": "brass", "relative_humidity": "0.35",
            "baseline_source": "a later zero", "calibration_source": "a different bench",
            "area_source": "other punch", "area_support_m2": "0.000099,0.000102",
            "force_gain": "0.95,1.05", "separation_gain": "1,1", "baseline_offset_n": "0,0",
            "original_area_m2": "0.000101"}
        for key, new in changes.items():
            altered = ["\n".join(key + "=" + new if s.startswith(key + "=") else s
                                 for s in doc.split("\n")) for doc in (a, b)]
            compare(*altered, WHY)
            with self.subTest(field=key), self.assertRaises(study["Refused"]) as error:
                dry(*altered, c, d, WHY, PLAN)
            self.assertEqual(error.exception.code, study["MISMATCH"])

    def test_dry_command_sources_exact_extremes_outward_display_and_refusals(self):
        common = ("--shared-calibration", WHY)
        control = ("--dry-control", REFERENCE, RETURN)
        plan = ("--drying-plan", PLAN)
        args = (*HUMID, *common, *control, *plan)
        shown = command(*args)
        self.assertEqual(shown.returncode, 0, shown.stdout)
        for term in ("Dry control", "film-B", "[0.045148514, 0.79333334] (positive)", "[0, 0] (zero)",
                     "After minus before", "Indeterminate", PLAN):
            self.assertIn(term, shown.stdout)
        data = SECOND.replace("\n", "\r\n")
        raw = command(*HUMID, *common, "--dry-control", REFERENCE, "-", *plan, "--json", data=data)
        self.assertEqual(raw.returncode, 0, raw.stdout)
        result = json.loads(raw.stdout)
        self.assertEqual(result["adjusted"]["work_j_m2"]["shared_change"], ["114/2525", "119/150"])
        documents = [result[key][visit] for key in ("exposed", "dry_control") for visit in ("reference", "second")]
        self.assertEqual([doc["sha256"] for doc in documents],
                         [hashlib.sha256(doc.encode()).hexdigest() for doc in (*FOUR[:3], data)])
        for broken in ((*HUMID, *common, *plan), (*HUMID, *common, *control), (*args, *plan), (*args, *control),
                       (*HUMID, *common, "--dry-control", "-", "-", *plan),
                       (*HUMID, *common, "--dry-control", HUMID[0], RETURN, *plan)):
            refused = command(*broken, data="")
            self.assertEqual(refused.returncode, 2)
            result = json.loads(refused.stdout)
            self.assertTrue(result["reason"] and result["next_measurement"])
            self.assertFalse(result["admitted"] or result["grants"])
            self.assertNotIn("adjusted", result)


def native_cases(program):
    class Native(unittest.TestCase):
        def test_single_withdrawals_agree_with_native_tack_trace(self):
            report = dry(*FOUR, WHY, PLAN)
            for i, file in enumerate((*HUMID, REFERENCE, RETURN)):
                result = report["exposed" if i < 2 else "dry_control"]
                role = ("reference", "second")[i % 2]
                output = subprocess.run([program, "--format", "json", "tack", "trace", file],
                                        capture_output=True, text=True, timeout=60, check=False)
                self.assertEqual(output.returncode, 0, output.stdout + output.stderr)
                record = json.loads(output.stdout)
                self.assertEqual(record["command"], ["tack", "trace"])
                self.assertFalse(record["admitted"] or record["grants"])
                exact = record["payload"]["exact"]
                for name in ("work_j_m2", "max_stress_pa"):
                    arm = result[name][role]
                    self.assertEqual(F(exact[name]), arm["nominal"])
                    self.assertEqual(list(map(F, exact["with_calibration"][name])), [arm["lo"], arm["hi"]])

    return Native


if __name__ == "__main__":
    parser = argparse.ArgumentParser(allow_abbrev=False, add_help=False)
    parser.add_argument("--fchem", help="also compare against this native executable")
    options, remaining = parser.parse_known_args()
    if options.fchem:
        Native = native_cases(options.fchem)
    unittest.main(argv=[__file__, *remaining])

"""Compression-set arithmetic from heights, including the ambiguous reporting basis in OPEN-ID-02."""
from decimal import Decimal, localcontext
from fractions import Fraction as F
import hashlib
from itertools import combinations, product
import json
import math
import os
from pathlib import Path
from random import Random
import runpy
import subprocess
import sys
import unittest

HERE = Path(__file__).resolve().parent
PROGRAM = HERE / "recovery.py"
SAMPLE = HERE / "foam-recovery.csv"
RAW = SAMPLE.read_bytes()
HEAD, ONE, THREE, TEN = RAW.decode().splitlines()
reader = runpy.run_path(str(PROGRAM))
analyze, Refused = reader["analyze"], reader["Refused"]


def record(base=ONE, **changes):
    fields = dict(zip(HEAD.split(","), base.split(","), strict=True))
    for name, value in changes.items():
        assert name in fields
        fields[name] = str(value)
    return ",".join(fields.values())


def file(*rows):
    return ("\n".join((HEAD, *rows))+"\n").encode()


class FirstReach(unittest.TestCase):
    raw = (HERE / "foam-return.csv").read_bytes()
    window = ["3.9", "4.5", "0.25"]

    def measured(self, raw, limits=None, target="0.95"):
        return analyze(raw, height_fraction=target, crossing_window=limits or self.window)["crossing"]

    def test_sample_and_continuous_reach_are_distinct(self):
        result = analyze(self.raw, height_fraction="0.95", crossing_window=self.window)
        sampled = result["sampled_recovery"]
        self.assertEqual([p["recovery_s"] for p in sampled["possible_first_samples"]], ["5"])
        active = result["crossing"]
        registry = reader["REGISTRY"].read_bytes()
        meta, initial, _, samples, _, _ = reader["series"](self.raw, reader["methods"](registry))
        self.assertEqual(reader["crossing"](registry, meta, initial, samples, F(19, 20), self.window), active)
        self.assertEqual(active["property"], "recovery_time_to_fraction")
        self.assertEqual(active["decision"], "inside")
        self.assertFalse(active["can_miss_during_record"])
        self.assertEqual(active["possible_first_s"],
                         [dict(low="4", high="22/5", low_included=True, high_included=True)])
        self.assertEqual(self.measured(self.raw, ["4", "5", "0.25"])["decision"], "unresolved")
        self.assertEqual(self.measured(self.raw, ["4.6", "5", "0.25"])["decision"], "outside")
        spread = self.raw.replace(b",5,5,3.75,", b",4.98,5.02,3.75,")
        self.assertEqual(self.measured(spread)["possible_first_s"],
                         [dict(low="981/250", high="1119/250", low_included=True, high_included=True)])

    def test_early_excursion_gap_and_right_censoring(self):
        def heights(*readings):
            base = self.raw.decode().splitlines()[1]
            return file(*(record(base, height_min_mm=h, height_max_mm=h, recovery_s=t) for t, h in readings))
        gap = heights((0, 3.75), (3, 4.5), (7, 4.5), (10, 5))
        report = self.measured(gap, ["6.25", "7.75", "0.25"])
        self.assertEqual(report["decision"], "outside")
        self.assertEqual(report["possible_first_s"],
                         [dict(low="4", high="6", low_included=True, high_included=True),
                          dict(low="8", high="9", low_included=True, high_included=True)])
        self.assertEqual(self.measured(gap, ["6", "8", "0.25"])["decision"], "unresolved")
        # A hit exactly halfway between two subthreshold readings is attainable, as is no hit.
        spike = self.measured(heights((0, 4.5), (2, 4.5)), ["0.5", "1.5", "0.25"])
        self.assertEqual(spike["possible_first_s"],
                         [dict(low="1", high="1", low_included=True, high_included=True)])
        self.assertTrue(spike["can_miss_during_record"])
        self.assertEqual(spike["decision"], "unresolved")
        absent = self.measured(heights((0, 4.5), (1, 4.5)), ["0", "1", "0.25"])
        self.assertEqual((absent["possible_first_s"], absent["decision"]), ([], "outside"))
        unseen = self.measured(heights((1, 4.5), (2, 4.5)), ["0", "2", "0.25"])
        self.assertEqual(unseen["possible_first_s"], [dict(low="0", high="0", low_included=True, high_included=True)])
        instant = self.measured(heights((0, 5.5), (10, 5)))
        self.assertEqual(instant["possible_first_s"], unseen["possible_first_s"])
        self.assertFalse(instant["can_miss_during_record"])

    def test_window_requires_a_possible_motion_and_explicit_protocol(self):
        for limits in (["1", "3", "0.2499"], ["1", "3", "0"], ["2", "2", "1"],
                       ["3", "2", "1"], ["1", "5.1", "1"], ["1", "2", "nan"]):
            with self.assertRaises(Refused) as caught:
                self.measured(self.raw, limits)
            self.assertTrue(caught.exception.action)
        for old, new in ((b"original_thickness", b"unknown"), (b"306.15,306.15", b"305,306.15")):
            with self.assertRaises(Refused):
                self.measured(self.raw.replace(old, new))
        with self.assertRaises(Refused):
            analyze(self.raw, crossing_window=self.window)
        registry = reader["REGISTRY"].read_bytes()
        for bad in (b"[]", registry.replace(b'"height_fraction"', b'"future_axis"')):
            with self.assertRaises(Refused) as caught:
                reader["crossing"](bad, {}, (), [], F(1), self.window)
            self.assertEqual(caught.exception.code, "FCHEM-DATA-AXES-MISSING")

    def test_exact_first_reach_against_discrete_path_enumeration(self):
        # Unit speed and integer data. At integral or half-integral times all
        # constraints sit on the half-unit lattice. Walk every allowed height
        # from the preceding tick, keeping the first reach on each path.
        engine = reader["crossing_model"]()
        rng = Random(11814)
        feasible = impossible = 0
        for _ in range(200):
            times = sorted(rng.sample(range(6), 3))
            points = {2*t: sorted(rng.choices(range(1, 8), k=2)) for t in times}
            heights = sorted(rng.choices(range(2, 7), k=2))
            hits = set()
            for target in range(2*heights[0], 2*heights[1]+1):
                states = {(h, None) for h in range(2, 15)}
                for tick in range(2*times[-1]+1):
                    a, b = points.get(tick, (1, 7))
                    states = {(new, hit if hit is not None or new < target else F(tick, 2))
                              for h, hit in states for new in range(h-1, h+2) if 2*a <= new <= 2*b}
                hits.update(hit for _, hit in states)
            samples = [(F(t), tuple(map(F, points[2*t]))) for t in times]
            if not hits:
                impossible += 1
                with self.assertRaises(ValueError):
                    engine["tighten"](samples, F(1))
                continue
            feasible += 1
            result = engine["assess"](tuple(map(F, heights)), samples, F(1), (F(0), F(times[-1])), F(1))
            self.assertEqual(result["can_miss_during_record"], None in hits)
            for tick in range(2*times[-1]+1):
                t = F(tick, 2)
                def includes(row):
                    a, b = F(row["low"]), F(row["high"])
                    return ((t > a or (t == a and row["low_included"])) and
                            (t < b or (t == b and row["high_included"])))
                self.assertEqual(sum(map(includes, result["possible_first_s"])), int(t in hits),
                                 (samples, heights, t, hits, result))
        self.assertGreater(feasible, 70)
        self.assertGreater(impossible, 20)

    def test_window_command_reports_same_measurement_and_refuses_missing_bound(self):
        def run(*args):
            return subprocess.run([sys.executable, "-IB", "-Werror", PROGRAM, "-", *args],
                                  input=self.raw, capture_output=True, timeout=30)
        opts = ("--height-fraction", "0.95", "--crossing-window", *self.window)
        result = run(*opts, "--json")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(json.loads(result.stdout)["crossing"], self.measured(self.raw))
        self.assertIn(b"[4, 4.4] s", run(*opts).stdout)
        for extra in (opts[2:], (*opts, *opts[2:]), opts[:-1], (*opts, "--compare-humid", "other.csv")):
            failed = run(*extra, "--json")
            self.assertEqual(failed.returncode, 2, failed.stderr)
            self.assertTrue(json.loads(failed.stdout)["next_actions"])


class Recovery(unittest.TestCase):
    def test_small_deflection_can_change_the_answer_fourfold(self):
        a = analyze(RAW, height_fraction="0.95", max_set_percent="5")
        b = analyze(RAW.replace(b"original_thickness", b"deflection"), max_set_percent="5")
        self.assertEqual(a["basis_known"], [1, 1])
        self.assertFalse(a["admitted"])
        self.assertFalse(a["grants"])
        self.assertEqual((a["claim_class"], a["product_verdict"]), ("Estimated", "Indeterminate"))
        self.assertEqual(a["strain_fraction"], ["1/4"]*2)
        self.assertEqual(a["sampled_recovery"]["possible_first_samples"],
                         [dict(recovery_s=t, initial_mm="20") for t in ("3", "10")])
        self.assertFalse(a["sampled_recovery"]["can_miss_every_sample"])
        self.assertEqual([r["against_height"] for r in a["observations"]], ["below", "unresolved", "above"])
        self.assertEqual([r["against_maximum"] for r in a["observations"]], ["above", "unresolved", "below"])
        self.assertEqual([r["against_maximum"] for r in b["observations"]], ["above"]*3)
        for i, row in enumerate(a["observations"]):
            low = [F("14.5"), F("4.5"), F("1.5")][i]
            self.assertEqual(list(map(F, row["original_thickness"]["percent"])), [low, low+1])
            self.assertEqual(list(map(F, row["deflection"]["percent"])), [4*low, 4*(low+1)])
            for basis in ("deflection", "original_thickness"):
                self.assertEqual(row[basis], b["observations"][i][basis])

    def test_gf03_verification_ratio_and_reporting_identity_only(self):
        # Linear small-strain fixture. The other rows are an arithmetic conversion check only.
        gf03 = 0.5 * (-math.expm1(-22)) * math.exp(-0.5/2)
        self.assertAlmostEqual(gf03, 0.3894, places=6)
        for stop, height, direct in [("19.98", "19.992212", "0.0003894"),
                                     ("15", "18.053", "0.09735"), ("10", "16.106", "0.1947"),
                                     ("2", "12.9908", "0.35046")]:
            result = analyze(file(record(dwell_s=79200, recovery_s=1800, stop_min_mm=stop, stop_max_mm=stop,
                                         height_min_mm=height, height_max_mm=height)))
            row = result["observations"][0]
            self.assertEqual(list(map(F, row["original_thickness"]["fraction"])), [F(direct)]*2)
            self.assertEqual(list(map(F, row["deflection"]["fraction"])), [F("0.3894")]*2)
            self.assertEqual(F(result["strain_fraction"][0])*F("0.3894"), F(direct))
            self.assertFalse(result["admitted"])

    def test_shared_uncertain_original_restricts_first_sample(self):
        def reading(t, lo, hi):
            return record(recovery_s=t, initial_min_mm=18, initial_max_mm=22, stop_min_mm=8, stop_max_mm=8,
                          height_min_mm=lo, height_max_mm=hi)
        raw = file(reading(3, 11, 11), reading(2, 9, 10), reading(1, 10, 10))
        r = analyze(raw, height_fraction="0.5")
        self.assertEqual([row["against_height"] for row in r["observations"]], ["unresolved"]*3)
        # If the second reading qualifies, the first necessarily qualified too.
        self.assertEqual(r["sampled_recovery"]["possible_first_samples"],
                         [dict(recovery_s="1", initial_mm="20"), dict(recovery_s="3", initial_mm="22")])
        self.assertFalse(r["sampled_recovery"]["can_miss_every_sample"])

    def test_equality_is_a_sampled_hit_and_an_unresolved_comparison(self):
        exact = record(recovery_s=0, height_min_mm=19, height_max_mm=19)
        r = analyze(file(exact, ONE), height_fraction="0.95", max_set_percent="5.0")
        self.assertEqual(r["sampled_recovery"]["possible_first_samples"], [dict(recovery_s="0", initial_mm="20")])
        self.assertFalse(r["sampled_recovery"]["can_miss_every_sample"])
        self.assertEqual(r["observations"][0]["against_maximum"], "unresolved")
        self.assertEqual(r["observations"][0]["against_height"], "unresolved")
        missed = analyze(file(exact), height_fraction="1")["sampled_recovery"]
        self.assertTrue(missed["can_miss_every_sample"])
        self.assertEqual(missed["possible_first_samples"], [])
        both = analyze(file(THREE), height_fraction="0.95")["sampled_recovery"]
        self.assertTrue(both["can_miss_every_sample"])
        self.assertEqual(both["possible_first_samples"], [dict(recovery_s="3", initial_mm="20")])

    def test_no_clipping_past_either_reference_height(self):
        for lo, hi, flags, percents in [
                (21, 22, ["above_initial"], ["-40", "-20"]), (10, 14, ["below_stop"], ["120", "200"]),
                (14, 21, ["possibly_above_initial", "possibly_below_stop"], ["-20", "120"]),
                (15, 20, [], ["0", "100"])]:
            row = analyze(file(record(height_min_mm=lo, height_max_mm=hi)))["observations"][0]
            self.assertEqual(row.get("height_flags", []), flags)
            self.assertEqual(row["deflection"]["percent"], percents)
        self.assertEqual(reader["bounds"](["-1/3", "1/3"]), "-0.3334 to 0.3334")
        self.assertEqual(reader["bounds"](["-1/9", "-1/9"]), "-0.1112 to -0.1111")

    def test_repetition_at_one_instant_is_one_height(self):
        duplicate = record(recovery_s="1.00", height_min_mm="17", height_max_mm="17.3")
        report = analyze(file(TEN, duplicate, ONE))
        self.assertEqual(report["input_rows"], 3)
        first, last = report["observations"]
        self.assertEqual(last["recovery_s"], "10")
        self.assertEqual(first["height_mm"], ["17", "171/10"])
        self.assertEqual(first["source_readings"], [{"row": 3, "height_mm": ["17", "173/10"]},
                                                     {"row": 4, "height_mm": ["169/10", "171/10"]}])
        with self.assertRaises(Refused) as ctx:
            analyze(file(duplicate, record(height_min_mm="17.300001", height_max_mm="18")))
        self.assertEqual(ctx.exception.code, "FCHEM-PROT-EXTRACT-UNDEFINED")

    def test_independent_box_extrema_and_thresholds(self):
        rng = Random(685)
        for i in range(320):
            low = rng.randint(5, 40)
            h = low, low+rng.randint(0, 7)
            s = tuple(sorted(rng.choices(range(1, low), k=2)))
            r = tuple(sorted(rng.choices(range(1, 50), k=2)))
            basis = ("deflection", "original_thickness")[i%2]
            threshold = rng.randint(0, 130)
            row = record(initial_min_mm=h[0], initial_max_mm=h[1], stop_min_mm=s[0], stop_max_mm=s[1],
                         height_min_mm=r[0], height_max_mm=r[1], basis=basis)
            report = analyze(file(row), max_set_percent=str(threshold))
            result = report["observations"][0]
            def grid(pair):
                return (F(pair[0]), F(sum(pair), 2), F(pair[1]))
            points = list(product(grid(h), grid(s), grid(r)))
            raw = [1-c/a for a, b, c in points]
            normalized = [1-(c-b)/(a-b) for a, b, c in points]
            for key, expected in [("deflection", normalized), ("original_thickness", raw)]:
                ends = [min(expected), max(expected)]
                self.assertEqual(list(map(F, result[key]["fraction"])), ends)
                self.assertEqual(list(map(F, result[key]["percent"])), [100*v for v in ends])
                if key == basis:
                    signs = {(100*x > threshold)-(100*x < threshold) for x in expected}
                    want = "above" if signs == {1} else "below" if signs == {-1} else "unresolved"
                    self.assertEqual(result["against_maximum"], want)

    def test_first_sample_against_exhaustive_threshold_cells(self):
        rng = Random(2954)
        for _ in range(256):
            # At half height all changes are at even integral initial heights.
            # Every breakpoint plus every open cell is represented by 10, 11, ..., 20.
            intervals = [tuple(sorted(rng.choices(range(3, 13), k=2))) for _ in range(4)]
            feasible = set()
            for initial in range(10, 21):
                for picked in product(*intervals):
                    feasible.add(next((n for n, y in enumerate(picked) if 2*y >= initial), None))
            readings = [(F(t), tuple(map(F, bounds))) for t, bounds in enumerate(intervals)]
            actual = reader["first_sample"]((F(10), F(20)), readings, F(1, 2))
            self.assertEqual(actual["can_miss_every_sample"], None in feasible)
            self.assertEqual([int(x["recovery_s"]) for x in actual["possible_first_samples"]],
                             sorted(feasible-{None}))
            for w in actual["possible_first_samples"]:
                t, initial = int(w["recovery_s"]), F(w["initial_mm"])
                self.assertTrue(10 <= initial <= 20)
                self.assertTrue(all(2*lo < initial for lo, _ in intervals[:t]))
                self.assertLessEqual(initial, 2*intervals[t][1])

    def test_registry_keys_and_unknown_basis(self):
        registry = reader["REGISTRY"].read_bytes()
        for key in ("compression_set_iso815_1", "compression_set_iso7214",
                    "compression_set_iso1856", "compression_set_astm_d3574_d"):
            raw = file(record(property=key, basis="unknown"))
            result = analyze(raw, height_fraction="0.9")
            self.assertEqual(result["property_keys_sha256"], hashlib.sha256(registry).hexdigest())
            self.assertEqual(result["protocol"]["property"], key)
            self.assertEqual(result["basis_known"], [0, 0])
            self.assertNotIn("against_maximum", result["observations"][0])
            with self.assertRaises(Refused) as ctx:
                analyze(raw, max_set_percent="100")
            self.assertEqual(ctx.exception.code, "FCHEM-ID-MISSING-AXIS")
        extra_axis = registry.replace(b'"recovery_time",', b'"future_axis", "recovery_time",')
        self.assertNotIn("compression_set_iso1856", reader["methods"](extra_axis))
        with self.assertRaises(Refused):
            reader["methods"](b"[]")

    def test_no_pooling_and_full_protocol_required(self):
        for key, value in dict(specimen="pad-B", state="after-drying", condition="humid",
                               property="compression_set_astm_d3574_d", method_variant="A",
                               basis="deflection", indentor_geometry="cylinder", dwell_s="20", dwell_K="307",
                               recovery_K="307", initial_min_mm="19", initial_max_mm="21", stop_min_mm="14",
                               stop_max_mm="16").items():
            with self.subTest(key=key), self.assertRaises(Refused) as ctx:
                analyze(file(ONE, record(TEN, **{key: value})))
            self.assertEqual(ctx.exception.code, "FCHEM-ID-POOLED-METHOD")
        for name in HEAD.split(","):
            with self.subTest(name=name), self.assertRaises(Refused):
                analyze(file(record(**{name: ""})))
        for key, value in (("basis", "height"), ("property", "recovery_time_to_fraction"),
                           ("recovery_s", "-1"), ("height_min_mm", "nan"), ("height_max_mm", "0"),
                           ("dwell_K", "70"), ("recovery_K", "30"), ("dwell_s", "0"),
                           ("initial_min_mm", "21"), ("stop_max_mm", "21"), ("stop_min_mm", "18"),
                           ("height_min_mm", "21"), ("height_min_mm", "2e1"), ("stop_max_mm", "20"),
                           ("recovery_s", "1.0000000000001"), ("state", "=A42")):
            with self.subTest(key=key, value=value), self.assertRaises(Refused):
                analyze(file(record(**{key: value})))
        for data in (b"", RAW+b"\xff", b"x"*(65536+1), RAW.replace(b"_mm", b"_cm"),
                     file(), file('"unterminated'), file(ONE+",1")):
            with self.assertRaises(Refused):
                analyze(data)

    def test_real_process_file_pipe_failures_and_digests(self):
        def run(*args, data=b"", code=0):
            p = subprocess.run([sys.executable, "-IB", "-Werror", str(PROGRAM), *args],
                               input=data, capture_output=True, timeout=30)
            self.assertEqual(p.returncode, code, (p.stderr, p.stdout))
            self.assertEqual(p.stderr, b"")
            return json.loads(p.stdout) if "--json" in args else p.stdout.decode()
        demo = run(str(SAMPLE), "--height-fraction", "0.95", "--max-set-percent", "5")
        self.assertIn("4.5000 to 5.5000% · unresolved", demo)
        self.assertIn("18.0000 to 22.0000%", demo)
        self.assertIn("3 s or 10 s", demo)
        crlf = RAW.replace(b"\n", b"\r\n")
        report = run("-", "--json", data=crlf)
        self.assertEqual(report, analyze(crlf))
        self.assertEqual(report["input_sha256"], hashlib.sha256(crlf).hexdigest())
        for args in [("--max-set-percent", "5", "--max-set-percent", "8"), ("--height-fr", "0.5"),
                     ("--height-fraction", "0"), ("--height-fraction", "1.01"), ("--max-set-percent", "-4")]:
            e = run("-", "--json", *args, data=RAW, code=2)
            self.assertTrue(e["next_actions"])
            self.assertEqual(e["claim_class"], "Refused")
            self.assertFalse(e["admitted"])
        self.assertIsNone(run(str(HERE), "--json", code=2)["input_sha256"])
        self.assertIsNone(run("-", "--json", data=b"1"*65537, code=2)["input_sha256"])
        bad = run("-", "--json", data=b"?", code=2)
        self.assertEqual(bad["input_sha256"], hashlib.sha256(b"?").hexdigest())


HUMID = HERE / "foam-humid.csv"
WET = HUMID.read_bytes()
CONDITIONS = dict(hold=("86400", "306.15"), rh_percent=("20", "80"))


def inverse_vertices(hd, sd, hw, sw, pairs, deflection):
    """Independent coordinates u and v, reciprocals of the two reporting denominators.

    Original basis fixes h*u = 1. Deflection basis has h*u = 1 + s*u. In
    either case s*u has to be the same for both coupons. Eliminate it from
    the four (or eight) given bounds and intersect the resulting halfplanes.
    """
    lower = [(sd[0], 0, 0), (0, sw[0], 0)]
    upper = [(sd[1], 0, 0), (0, sw[1], 0)]
    edges = []
    if deflection:
        lower.extend([(hd[0], 0, -1), (0, hw[0], -1)])
        upper.extend([(hd[1], 0, -1), (0, hw[1], -1)])
    else:
        edges.extend([(hd[0], 0, 1), (-hd[1], 0, -1), (0, hw[0], 1), (0, -hw[1], -1)])
    edges.extend((a-x, b-y, z-c) for a, b, c in lower for x, y, z in upper)
    errors = [(0, 0)]
    for d, w in pairs:
        errors.extend([(d[0], -w[1]), (-d[1], w[0])])
    # The objective is homogeneous, piecewise linear and nonnegative.
    # A minimum occurs on the boundary, at a corner or where two errors tie.
    rays = [(a-x, b-y, 0) for (a, b), (x, y) in combinations(errors, 2)]
    corners = set()
    for (a, b, c), (d, e, f) in product(edges, edges+rays):
        det = a*e-b*d
        if not det:
            continue
        x, y = c*e-b*f, a*f-c*d
        if all((i*x + j*y - k*det)*det <= 0 for i, j, k in edges):
            corners.add((F(x, det), F(y, det)))
    if not corners:
        return None
    best = min(max(i*x + j*y for i, j in errors) for x, y in corners)
    extrema = []
    for d, w in pairs:
        gaps = [100*(i*x-j*y) for i, j, (x, y) in product(d, w, corners)]
        extrema.append([min(gaps), max(gaps)])
    return 100*best, extrema


class Humidity(unittest.TestCase):
    def test_equal_at_every_sample_in_isolation_but_not_jointly(self):
        for basis, multiplier in (("original_thickness", 1), ("deflection", 4)):
            a, b = (data.replace(b"original_thickness", basis.encode()) for data in (RAW, WET))
            result = reader["paired"](a, b, **CONDITIONS)
            self.assertFalse(result["admitted"] or result["grants"] or result["can_agree_at_all_samples"])
            self.assertEqual((result["claim_class"], result["product_verdict"]), ("Estimated", "Indeterminate"))
            self.assertEqual(result["basis"], basis)
            self.assertEqual(result["ratio_humid_over_dry"], ["49/50", "51/50"])
            self.assertEqual(result["example"]["strain_fraction"], "1/4")
            self.assertEqual(result["example"]["ratio_humid_over_dry"], "1911/1930")
            self.assertEqual(F(result["minimum_max_abs_difference_pp"]), F(37, 78)*multiplier)
            for row in result["observations"]:
                lo, hi = map(F, row["humid_minus_dry_pp"])
                self.assertTrue(lo < 0 < hi)
                self.assertEqual(row["example"]["at_maximum"], row["recovery_s"] in ("3", "10"))
            same = reader["paired"](a, b.replace(b"18.62", b"19"), **CONDITIONS)
            self.assertTrue(same["can_agree_at_all_samples"])
            self.assertEqual(same["minimum_max_abs_difference_pp"], "0")

    def test_normalized_polygon_and_simultaneous_witness(self):
        rng = Random(380304)

        def reference(n):
            return n-rng.randrange(3), n+rng.randrange(3)

        def series(h, s, values):
            return dict(protocol=dict(initial_min_mm=str(h[0]), initial_max_mm=str(h[1]),
                                      stop_min_mm=str(s[0]), stop_max_mm=str(s[1])),
                        observations=[dict(recovery_s=str(i), height_mm=list(map(str, v)))
                                      for i, v in enumerate(values)])

        run = runpy.run_path(str(HERE / "recovery_pair.py"))["paired"]
        for i in range(256):
            h, s, scale = rng.randint(18, 27), rng.randint(7, 13), rng.choice((1, 2))
            hd, sd, hw, sw = reference(h), reference(s), reference(h*scale), reference(s*scale)
            pairs = []
            for _ in range(2+i%4):
                d = rng.randint(4, h+4)
                w = d*scale + (rng.randint(-5, 5) if i%4 else 0)
                pairs.append((reference(d), reference(max(3, w))))
            dry, wet = zip(*pairs)
            for deflection in (True, False):
                report = run(series(hd, sd, dry), series(hw, sw, wet), deflection)
                gap, ranges = inverse_vertices(hd, sd, hw, sw, pairs, deflection)
                self.assertEqual(F(report["minimum_max_abs_difference_pp"]), gap, (i, deflection))
                self.assertEqual(report["can_agree_at_all_samples"], gap == 0)
                sample = report["example"]
                a, b, x, y = (F(sample[k+"_mm"]) for k in ("dry_initial", "dry_stop", "humid_initial", "humid_stop"))
                for (low, high), chosen in zip((hd, sd, hw, sw), (a, b, x, y), strict=True):
                    self.assertTrue(low <= chosen <= high)
                self.assertEqual(b/a, y/x)
                self.assertEqual(1-b/a, F(sample["strain_fraction"]))
                achieved = []
                for result, (d, w), actual in zip(report["observations"], pairs, ranges, strict=True):
                    self.assertEqual(list(map(F, result["humid_minus_dry_pp"])), actual)
                    row = result["example"]
                    dry_mm, wet_mm = F(row["dry_mm"]), F(row["humid_mm"])
                    self.assertTrue(d[0] <= dry_mm <= d[1] and w[0] <= wet_mm <= w[1])
                    dry_set = (a-dry_mm) / (a-b if deflection else a)
                    wet_set = (x-wet_mm) / (x-y if deflection else x)
                    diff = 100*(wet_set-dry_set)
                    self.assertEqual(diff, F(row["humid_minus_dry_pp"]))
                    self.assertEqual(row["at_maximum"], abs(diff) == gap)
                    achieved.append(abs(diff))
                self.assertEqual(max(achieved), gap)

    def test_common_strain_on_a_boundary_and_repeated_heights(self):
        pair = reader["paired"]
        narrow = WET.replace(b"19.6,20.4,14.7,15.3", b"19,20,15,16")
        result = pair(RAW, narrow, **CONDITIONS)
        self.assertEqual(result["ratio_humid_over_dry"], ["1", "1"])
        self.assertEqual(F(result["minimum_max_abs_difference_pp"]), F("1.4"))
        extra = WET.splitlines()[1].replace(b",17,17", b",16,18")
        duplicate = pair(RAW, WET + extra + b"\n", **CONDITIONS)
        self.assertEqual(duplicate["observations"], pair(RAW, WET, **CONDITIONS)["observations"])
        self.assertEqual(duplicate["humid"]["input_rows"], 4)
        with self.assertRaises(Refused):
            pair(RAW, WET + extra.replace(b",16,18", b",15,16") + b"\n", **CONDITIONS)

    def test_no_causal_or_humidity_inference_on_mismatched_axes(self):
        for left, right in ((b"pad-H", b"pad-R"), (b"humid", b"dry"), (b"synthetic", b"aged"),
                            (b"example-C", b"C2"), (b"parallel-plates", b"ball"), (b",60,", b",61,"),
                            (b"_iso1856", b"_astm_d3574_d"), (b"original_thickness", b"deflection"),
                            (b"original_thickness", b"unknown"), (b",3,18.62", b",4,18.62"),
                            (b",60,306.15", b",60,307"), (b",306.15,19.6", b",307,19.6"),
                            (b"14.7,15.3", b"12,13")):
            self.assertIn(left, WET)
            with self.assertRaises(Refused, msg=left):
                reader["paired"](RAW, WET.replace(left, right), **CONDITIONS)
        for rh, hold in [(None, ("1", "300")), (("0", "100"), None), (("20", "20"), ("1", "300")),
                         (("80", "20"), ("1", "300")), (("0", "101"), ("1", "300")),
                         (("0", "10"), ("0", "300")), (("0", "10"), ("10", "33"))]:
            with self.assertRaises(Refused):
                reader["paired"](RAW, WET, rh_percent=rh, hold=hold)
        with self.assertRaises(Refused):
            reader["paired"](file(ONE), b"\n".join(WET.splitlines()[:2]), **CONDITIONS)

    def test_invalid_options_or_companion_do_not_consume_stdin(self):
        pair = ("--compare-humid", str(HUMID))
        hold = ("--hold", "86400", "306.15")
        for args in (
            ("--height-fraction", "1.1"),
            ("--max-set-percent", "-1"),
            ("--linear-solid", "1", "1", "0"),
            ("--crossing-window", "1", "2", "1"),
            ("--height-fraction", "0.95", "--crossing-window", "2", "1", "1"),
            pair,
            (*pair, "--rh-percent", "80", "20", *hold),
            ("--compare-humid", str(HERE), "--rh-percent", "20", "80", *hold),
            ("--compare-humid", str(PROGRAM), "--rh-percent", "20", "80", *hold),
        ):
            # Keep the read end so we can inspect exactly what the child consumed.
            # Closing the writer makes a regression fail without a process timeout.
            read, write = os.pipe()
            with self.subTest(args=args), os.fdopen(read, "rb") as stream:
                with os.fdopen(write, "wb") as writer:
                    writer.write(b"pending measurement")
                run = subprocess.run([sys.executable, "-IB", str(PROGRAM), "-", *args, "--json"],
                                     stdin=stream, capture_output=True, timeout=30)
                self.assertEqual((run.returncode, run.stderr), (2, b""))
                self.assertEqual(stream.read(), b"pending measurement")
                refusal = json.loads(run.stdout)
                self.assertIsNone(refusal["input_sha256"])
                self.assertEqual(refusal["claim_class"], "Refused")
                self.assertTrue(refusal["next_actions"])

    def test_cli_file_reverse_pipe_and_typed_refusals(self):
        def call(dry, humid, *flags, data=b"", code=0):
            run = subprocess.run([sys.executable, "-IB", str(PROGRAM), str(dry), "--compare-humid", str(humid),
                                  *flags, "--json"], capture_output=True, input=data, timeout=20)
            self.assertEqual((run.returncode, run.stderr), (code, b""))
            return json.loads(run.stdout)

        wet = HERE / "foam-humid.csv"
        options = ("--rh-percent", "20", "80", "--hold", "86400", "306.15")
        direct = call(SAMPLE, wet, *options)
        self.assertEqual(direct, call("-", wet, *options, data=RAW))
        self.assertEqual(direct, call(SAMPLE, "-", *options, data=WET))
        self.assertEqual(direct["dry"]["input_sha256"], hashlib.sha256(RAW).hexdigest())
        self.assertEqual(direct["humid"]["input_sha256"], hashlib.sha256(WET).hexdigest())
        self.assertEqual(direct["conditioning"]["humid_RH_percent"], "80")
        self.assertEqual(direct["minimum_max_abs_difference_pp"], "37/78")
        for flags in ((), options[:3], (*options, "--height-fraction", "0.95"), (*options, "--max-set-percent", "1"),
                      (*options, "--hold", "1", "300"), (*options, "--compare-humid", str(wet))):
            refusal = call(SAMPLE, wet, *flags, code=2)
            self.assertTrue(refusal["code"].startswith("FCHEM-") and refusal["next_actions"])
            self.assertNotIn("observations", refusal)
        self.assertEqual(call("-", "-", *options, code=2)["claim_class"], "Refused")
        bad = call(SAMPLE, "-", *options, data=b"?", code=2)
        self.assertEqual(bad["humid_sha256"], hashlib.sha256(b"?").hexdigest())
        self.assertEqual(bad["input_sha256"], direct["dry"]["input_sha256"])
        unreadable = call(SAMPLE, HERE, *options, code=2)
        self.assertEqual(unreadable["input_sha256"], direct["dry"]["input_sha256"])
        printed = subprocess.run([sys.executable, "-IB", str(PROGRAM), str(SAMPLE), "--compare-humid", str(wet),
                                  *options], capture_output=True, timeout=20, check=True)
        self.assertIn(b"37/78", printed.stdout)
        self.assertIn(b"3 s, 10 s", printed.stdout)
        self.assertIn(b"Indeterminate", printed.stdout)


SOLID_FILE = HERE / "linear-recovery.csv"
CONTROL = SOLID_FILE.read_bytes()
START = CONTROL.decode().splitlines()[1]
PARAMS = ("1000000", "1000000", "3600")
law = runpy.run_path(str(HERE / "linear_recovery.py"))


def vertex_error(initial, stop, samples, sufficient):
    """Independent LP in initial height, stop and extra error, enumerating all vertices."""
    planes = [(1, 0, 0, initial[1]), (-1, 0, 0, -initial[0]), (0, 1, 0, stop[1]),
              (0, -1, 0, -stop[0]), (0, 0, -1, F(0))]
    for (lo, hi), (a, b) in samples:
        q_lo, q_hi = (b, a) if sufficient else (a, b)
        planes.extend([(q_lo-1, -q_lo, -1, -lo), (1-q_hi, q_hi, -1, hi)])

    def det(a, b, c):
        return (a[0]*(b[1]*c[2]-b[2]*c[1]) + a[1]*(b[2]*c[0]-b[0]*c[2])
                + a[2]*(b[0]*c[1]-b[1]*c[0]))

    answer = None
    for triple in combinations(planes, 3):
        x, y, z, rhs = zip(*triple, strict=True)
        denom = det(x, y, z)
        if not denom:
            continue
        h, s, e = F(det(rhs, y, z), denom), F(det(x, rhs, z), denom), F(det(x, y, rhs), denom)
        if (answer is None or e < answer) and all(i*h+j*s+k*e <= m for i, j, k, m in planes):
            answer = e
    return answer


class LinearRecovery(unittest.TestCase):
    def contains(self, pair, value, width=F(1, 10**30)):
        a, b = map(F, pair)
        self.assertLessEqual(a, F(value))
        self.assertLessEqual(F(value), b)
        self.assertLessEqual(b-a, width)

    def test_step_hold_and_stress_free_release(self):
        options = dict(height_fraction="0.99975", max_set_percent="1")
        report = analyze(CONTROL, solid=PARAMS, **options)
        model = report.pop("linear_solid")
        self.assertEqual(report, analyze(CONTROL, **options))
        self.assertEqual(report["sampled_recovery"]["possible_first_samples"],
                         [{"recovery_s": "7200", "initial_mm": "20"}])
        self.assertEqual((model["claim_class"], model["admitted"], model["grants"],
                          model["mechanism_incomplete"], model["product_verdict"]),
                         ("Estimated", False, [], True, "Indeterminate"))
        self.assertEqual(model["recovery_clock_s"], "7200")
        self.assertEqual(model["joint"], "compatible")
        self.assertEqual(model["minimum_extra_mm"], ["0", "0"])
        self.assertTrue(model["next_actions"])
        with localcontext() as ctx:
            ctx.prec = 110
            c = (1-Decimal(-22).exp())/2
            self.contains(model["initial_deflection_fraction"], c)
            for row in model["visits"]:
                q = c*(-Decimal(row["recovery_s"])/7200).exp()
                self.contains(row["deflection_fraction"], q)
                self.contains(row["original_thickness_fraction"], q/1000)
                self.contains(row["height_mm"], 20-q/50)
                self.assertEqual(row["example_height_mm"], row["height_mm"])
                self.assertFalse(row["separated"])
            crossing = model["continuous_recovery"]
            self.assertEqual(crossing["status"], "finite")
            self.contains(crossing["time_s"], (4*c).ln()*7200)
        # An independent trajectory in units of relaxation time. Integrate
        # dashpot strain v. During the hold strain is one, then zero net
        # stress demands epsilon + (epsilon-v) = 0.
        v = 0.0
        for n in range(26*512+1):
            if n >= 22*512:
                for row in model["visits"]:
                    if n == 22*512 + 512*int(row["recovery_s"])//3600:
                        self.assertAlmostEqual(float(F(row["deflection_fraction"][0])), v/2, places=12)
            def slope(u):
                return ((1 if n < 22*512 else u/2)-u)/512
            a = slope(v)
            b = slope(v+a/2)
            c = slope(v+b/2)
            d = slope(v+c)
            v += (a+2*b+2*c+d)/6

    def test_joint_conflict_and_witness(self):
        def visit(t, lo, hi):
            return record(START, initial_min_mm="19.998", stop_min_mm="19.982", stop_max_mm="19.982",
                          recovery_s=t, height_min_mm=lo, height_max_mm=hi)
        rows = [visit(0, "19.990000", "19.990001"), visit(7200, "19.996689", "19.996690")]
        for row in rows:
            self.assertEqual(analyze(file(row), solid=PARAMS)["linear_solid"]["joint"], "compatible")
        actual = analyze(file(*reversed(rows)), solid=PARAMS)
        model = actual["linear_solid"]
        self.assertEqual(model["joint"], "incompatible")
        lo, hi = map(F, model["minimum_extra_mm"])
        self.assertTrue(F("0.00060") <= lo <= hi <= F("0.00064"))
        self.assertLess(hi-lo, F(1, 10**33))
        h, s = F(model["example_initial_mm"]), F(model["example_stop_mm"])
        self.assertTrue(F("19.998") <= h <= 20)
        self.assertEqual(s, F("19.982"))
        for row, reading in zip(model["visits"], actual["observations"], strict=True):
            self.assertFalse(row["separated"])
            a, b = map(F, reading["height_mm"])
            u, v = map(F, row["deflection_fraction"])
            self.assertEqual(list(map(F, row["example_height_mm"])), [h-v*(h-s), h-u*(h-s)])
            self.assertTrue(a-hi <= h-v*(h-s) <= h-u*(h-s) <= b+hi)

    def test_joint_distance_against_three_plane_intersections(self):
        rng = Random(55404)
        for i in range(60):
            h = F(20000-rng.randrange(6)), F(20000)
            s = F(19980), F(19980+rng.randrange(6))
            samples = []
            for _ in range(1+i%5):
                a = F(rng.randrange(10), 10)
                b = a+F(rng.choice([0, 0, 1]), 10)
                c = F(rng.randrange(19976, 20004))
                samples.append(((c, c+rng.randrange(5)), (a, b)))
            for sufficient in [False, True]:
                expected = vertex_error(h, s, samples, sufficient)
                error, x, y = law["reconcile"](h, s, samples, sufficient=sufficient)
                self.assertEqual(error, expected)
                self.assertTrue(h[0] <= x <= h[1] and s[0] <= y <= s[1])
                for (lo, hi), (a, b) in samples:
                    left, right = x-b*(x-y), x-a*(x-y)
                    if sufficient:
                        self.assertTrue(lo-error <= left <= right <= hi+error)
                    else:
                        self.assertTrue(left <= hi+error and right >= lo-error)


    def test_spring_limit_observed_instant_and_asymptote(self):
        def check(target, params=PARAMS):
            return analyze(CONTROL, solid=params, height_fraction=target)["linear_solid"]
        ordinary = check("1")
        self.assertEqual(ordinary["continuous_recovery"],
                         dict(height_fraction="1", status="asymptotic", time_s=None))
        self.assertEqual(check("0.9995")["continuous_recovery"]["time_s"], ["0", "0"])
        elastic = check("1", ("1", "0", "0.1"))
        self.assertEqual(elastic["continuous_recovery"]["time_s"], ["0", "0"])
        self.assertEqual(ordinary["visits"], check("1", ("1", "1", "3600"))["visits"])
        for v in elastic["visits"]:
            self.assertEqual(v["height_mm"], ["20", "20"])
            self.assertEqual(v["deflection_fraction"], ["0", "0"])
            self.assertTrue(v["separated"])
        # Wrong recovery clock or modulus ratio changes what the fixture can explain.
        for params in [("1", "1", "1800"), ("2", "1", "3600")]:
            self.assertEqual(check("1", params)["joint"], "incompatible")

    def test_width_on_short_and_long_histories(self):
        short, long = "0.000000000001", "9999999999999"
        raw = file(record(START, dwell_s=long, recovery_s=long, height_min_mm=20, height_max_mm=20))
        model = analyze(raw, solid=("1", "1", short), height_fraction="1")["linear_solid"]
        self.assertEqual(model["joint"], "unresolved")
        self.assertEqual(model["minimum_extra_mm"][0], "0")
        self.assertGreater(F(model["minimum_extra_mm"][1]), 0)
        self.assertEqual(model["continuous_recovery"]["status"], "asymptotic")
        rng = Random(304)
        with localcontext() as ctx:
            ctx.prec = 125
            for i in range(120):
                a, b, tau, dwell, t = [F(rng.randrange(1, 2001), 10**rng.randrange(10)) for _ in range(5)]
                if i == 0:
                    a, b, tau, dwell, t = F(short), F(long), F(long), F(short), F(long)
                def number(x):
                    return Decimal(x.numerator)/Decimal(x.denominator)
                _, clock, (q,) = law["loss_curve"](dwell, [t], b/(a+b), tau)
                self.assertEqual(clock, tau*(a+b)/a)
                exact = (1-number(-dwell/tau).exp())*number(-t*a/(tau*(a+b))).exp()*number(b/(a+b))
                self.contains(q, exact)

    def test_strain_boundary_and_failed_domains(self):
        just_over = file(record(START, stop_min_mm="19.979999999999"))
        cold = file(record(START, recovery_K="298.149999999999"))
        missing = file(record(START, basis="unknown"))
        for raw, code in [(RAW, "FCHEM-PROT-STRAIN-DOMAIN"), (just_over, "FCHEM-PROT-STRAIN-DOMAIN"),
                          (cold, "FCHEM-PROT-TTS-INVALID"), (missing, "FCHEM-ID-MISSING-AXIS")]:
            self.assertNotIn("linear_solid", analyze(raw))
            with self.assertRaises(Refused) as ctx:
                analyze(raw, solid=PARAMS)
            self.assertEqual(ctx.exception.code, code)
            self.assertTrue(ctx.exception.action)
        for params in [("0", "1", "3"), ("1", "-1", "1"), ("1", "1", "0"), ("1", "3"), ("1", "NaN", "1")]:
            with self.assertRaises(Refused):
                analyze(CONTROL, solid=params)
        raw = file(record(START, basis="original_thickness", initial_min_mm="19.999", stop_max_mm="19.99"))
        model = analyze(raw, solid=PARAMS, height_fraction="0.99975")["linear_solid"]
        self.assertEqual(model["continuous_recovery"]["time_s"][0], "0")
        self.assertGreater(F(model["continuous_recovery"]["time_s"][1]), 4990)

    def test_linear_cli_file_pipe_and_refusals(self):
        options = ["--linear-solid", *PARAMS, "--height-fraction", "0.99975"]
        def invoke(path, *flags, data=None, status=0):
            proc = subprocess.run([sys.executable, "-IB", str(PROGRAM), str(path), *flags],
                                  capture_output=True, input=data, timeout=24, check=False)
            self.assertEqual(proc.returncode, status, proc.stderr)
            self.assertFalse(proc.stderr)
            return proc.stdout
        body = invoke(SOLID_FILE, *options, "--json")
        self.assertEqual(body, invoke("-", *options, "--json", data=CONTROL))
        self.assertEqual(json.loads(body), analyze(CONTROL, solid=PARAMS, height_fraction="0.99975"))
        table = invoke(SOLID_FILE, *options).decode()
        for text in ["4990.659698 to 4990.659699 s", "7200 s", "mechanism-incomplete", "· compatible ·",
                     "initial mm 20.000000000000", "stop mm 19.980000000000"]:
            self.assertIn(text, table)
        for params in [options[:-3], options+options, options+["--compare-humid", str(SAMPLE)]]:
            failed = json.loads(invoke(SOLID_FILE, *params, "--json", status=2))
            self.assertTrue(failed["code"].startswith("FCHEM-") and failed["next_actions"])
            self.assertFalse(failed["grants"] or failed["admitted"])
            self.assertNotIn("linear_solid", failed)


if __name__ == "__main__":
    unittest.main()

"""Check continuous contact fits by clipping the two-dimensional calibration polygons."""
import json
import runpy
import subprocess
import sys
import unittest
from fractions import Fraction
from itertools import pairwise, product
from pathlib import Path

HERE = Path(__file__).resolve().parent
replay = runpy.run_path(str(HERE / "probe_replay.py"))
module = runpy.run_path(str(HERE / "probe_segments.py"))
FIRST = (1, "probe_center", 60)
REST = (1, "rest_face", 300)
SECOND = (2, "probe_center", 300)
KEYS = [FIRST, REST, SECOND]


def reading(key, a, b=300):
    return {"use": key[0], "channel": key[1], "time_s": key[2], "candidate_K": a, "uniform_K": b}


def two_cases(signals, gains=(1, -1), other=None, error=.01):
    run = {"study": {"face_grid_m2K_W": [.01, .02], "error_K": error},
           "cases": [{"face_resistance_m2K_W": r, "uniform_index": 0, "interface_m2K_W": 0} for r in (.01, .02)],
           "uniform": [{"mixing": "series", "freeze_s": 60}]}
    return module["Segments"](run, [(gains, signals), other or (gains, signals)])


def polygon(points, allowed):
    """Clip a convex polygon by one linear constraint. Keep vertices on the boundary."""
    result = []
    for a, b in pairwise(points + points[:1]):
        x, y = allowed(*a), allowed(*b)
        if x >= 0:
            result.append(a)
        if (x < 0) != (y < 0):
            result.append(tuple(u+(v-u)*x/(x-y) for u, v in zip(a, b, strict=True)))
    return result


def polygon_span(readings, bound, residual):
    # In (fraction, offset) space cut the rectangle with two half-planes per observation.
    corners = [(0, -bound), (1, -bound), (1, bound), (0, bound)]
    region = [(Fraction(t), Fraction(c)) for t, c in corners]
    for a, b in readings:
        for s in (-1, 1):
            region = polygon(region, lambda t, c, s=s, a=a, b=b: residual-s*(a*(1-t)+b*t-c))
    if region:
        xs = [t for t, _ in region]
        return min(xs), max(xs)
    return None


class SegmentTests(unittest.TestCase):
    def test_centre_screen_keeps_closed_endpoints_and_checks_common_fraction(self):
        # Both ends of the expanded band, a constant segment, and one step
        # outside it. Compare against the single-request path without screening.
        for a, b in [(300, 300), (300, 300.04), (300.04, 300)]:
            x = {FIRST: [(a, 300), (b, 300)]}
            for value in (299.989, 299.99, 300, 300.02, 300.05, 300.051):
                y = {FIRST: [(value, 300)] * 2}
                model = two_cases(x, other=([1, -2], y))
                for offset in (0, .008, .01):
                    row = model.centres([FIRST], offset)[0]
                    try:
                        spans = model.fit([reading(FIRST, value)], offset)
                    except model.NoFit as exc:
                        self.assertEqual(row["between"]["reason"], str(exc))
                    else:
                        lo, hi = model.limits(spans)
                        self.assertEqual(row["between"], module["outcome"](lo[0], hi[0]))
        # Each reading fits separately but the two sides need opposite ends.
        base = {FIRST: [(300, 300), (301, 301)]}
        fine = {FIRST: [(300, 301)] * 2}
        model = two_cases(base, other=([1, -1], fine))
        self.assertIn("grid 0", model.centres([FIRST], 0)[0]["between"]["reason"])

    def test_identical_centres_retain_both_heats_and_independent_reports(self):
        # The two fine cases have identical first readings but opposite gains.
        # The base grid fits only near the middle, so no sampled solution exists.
        base = {FIRST: [(299, 300), (301, 300)], REST: [(299, 300), (301, 300)]}
        fine = {FIRST: [[300, 300], [300, 300]], REST: [[300, 300], [302, 300]]}
        model = two_cases(base, gains=[-10, 10], other=([-2, 3], fine))
        first, second = model.centres([FIRST], .008)
        self.assertEqual((first["index"], second["index"]), (0, 1))
        self.assertEqual(first["between"]["gain_range_J_m2"], [-10, 10])
        self.assertIn("refusal", first["points"])
        self.assertEqual(first["points"], second["points"])
        self.assertEqual(first["between"], second["between"])
        second["between"]["gain_range_J_m2"][0] = 100
        second["points"]["reason"] = "changed"
        self.assertEqual(first["between"]["gain_range_J_m2"][0], -10)
        self.assertIn("grid 0", first["points"]["reason"])
        # A later observation splits the two cases. Never reuse a previous schedule.
        left, right = model.centres([FIRST, REST], .008)
        self.assertNotIn("refusal", left["between"])
        self.assertIn("refusal", right["between"])

    def test_centre_bounds_keep_interior_cuts_alongside_matching_knots(self):
        base = {FIRST: [(300, 300), (300.04, 300)]}
        fine = {FIRST: [(300, 300), (300.02, 300)]}
        model = two_cases(base, gains=[1, -7], other=([2, -2], fine))
        for offset in (0, .008):
            for i, row in enumerate(model.centres([FIRST], offset)):
                spans = model.fit([reading(FIRST, fine[FIRST][i][0])], offset)
                lo, hi = model.limits(spans)
                self.assertEqual(row["between"], module["outcome"](lo[0], hi[0]))
            row = model.centres([FIRST], offset)[0]
            self.assertEqual(row["points"]["gain_range_J_m2"], [1, 2])
            self.assertEqual(row["between"]["gain_range_J_m2"], [-3, 2])

    def test_centre_scores_keep_interior_only_fits_and_refuse_incompatible_grids(self):
        x = {FIRST: [(300, 300), (301, 300)]}
        y = {FIRST: [(300.5, 300), (303, 300)]}
        model = two_cases(x, gains=[1, 2], other=([-2, 3], y))
        inside, outside = model.centres([FIRST], .008)
        self.assertIn("refusal", inside["points"])
        self.assertEqual(inside["between"]["last_use"], "ambiguous")
        for method in ("points", "between"):
            self.assertIn("grid 0", outside[method]["reason"])
            self.assertEqual(outside[method]["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
        for invalid in ([], [FIRST, FIRST], [REST]):
            with self.assertRaises(ValueError):
                model.centres(invalid, 0)

    def test_proposal_uses_an_interior_point_and_the_correct_open_side(self):
        x = {FIRST: [(300, 300)]*2}
        model = two_cases(x)
        spans = model.fit([reading(FIRST, 300)], .008)
        for sign, expected in (("positive", .0175), ("nonpositive", .0125)):
            point = model.opposing_point(spans, sign)
            self.assertEqual(point["face_resistance_m2K_W"], expected)
            self.assertEqual(point["fit_grid"], point["gain_grid"])
            self.assertNotEqual(point["gain_J_m2"] > 0, sign == "positive")
        # If the only nonpositive location is an existing knot, no new
        # solve is available. A constant zero never qualifies as positive.
        self.assertIsNone(two_cases(x, [1, 0]).opposing_point(spans, "positive"))
        self.assertIsNone(two_cases(x, [0, 0]).opposing_point(spans, "nonpositive"))
        # A sign reversal that depends on resolution remains visible.
        model = two_cases(x, [1, 1], other=([-1, 0], x))
        split = model.opposing_point([spans[0]], "positive")
        self.assertEqual([split["fit_grid"], split["gain_grid"]], [0, 1])

    def test_clip_keeps_closed_ends_and_exact_interior_boundaries(self):
        # Independent oracle. A clipped endpoint is either an old endpoint
        # or a crossing of one of the two signed bounds, in either direction.
        zero, half, one = Fraction(0), Fraction(1, 2), Fraction(1)
        intervals = [(zero, one), (zero, half), (half, one), (half, half),
                     (Fraction(1, 3), Fraction(3, 4))]
        big = 10**35
        for a, b in product((-big, -3, -1, 0, 1, 3, big+1), repeat=2):
            for bound in (0, 1, 2, big):
                for lo, hi in intervals:
                    candidates = [lo, hi]
                    if a != b:
                        candidates.extend(Fraction(c-a, b-a) for c in (-bound, bound))
                    allowed = [t for t in candidates if lo <= t <= hi and abs((1-t)*a+t*b) <= bound]
                    expected = (min(allowed), max(allowed)) if allowed else None
                    self.assertEqual(module["clip"]((lo, hi), a, b, bound), expected, (lo, hi, a, b, bound))

    def test_intersection_matches_direct_polygon_projection(self):
        keys = [FIRST, SECOND]
        observed = dict.fromkeys(keys, (0, 0))
        units = {i: i for i in range(-20, 21)}
        for a, b, c, d in product((-18, -4, 0, 6, 20), repeat=4):
            columns = {FIRST: [(-a, 0), (-b, 0)], SECOND: [(-c, 0), (-d, 0)]}
            for bound in (0, 8, 10):
                projected = polygon_span([(a, b), (c, d)], bound, 10-bound)
                fit = module["feasible"](columns, 0, 1, observed, units, 10, 10-bound)
                self.assertEqual(fit, projected, (a, b, c, d, bound))

    def test_one_fraction_per_history_and_distinct_instruments(self):
        points = [(299.9, 300), (300.1, 300)]
        model = two_cases(dict.fromkeys(KEYS, points))
        samples = [reading(FIRST, 300.01, 299.99), reading(REST, 299.99, 300.01)]
        result = model.describe(samples, .008)
        self.assertEqual(result["last_use"], "nonpositive")
        self.assertEqual(result["minimum"]["fraction"], "1/2")
        self.assertEqual(result["maximum"]["gain_J_m2"], 0)
        self.assertEqual(result["minimum"]["offset_K"]["probe_center.uniform"], [-.008, -.008])
        with self.assertRaisesRegex(ValueError, "grid 0"):
            model.fit([*samples, reading(SECOND, 299.99, 299.99)], .008)
        with self.assertRaisesRegex(ValueError, "grid 0"):
            model.fit([*samples, reading(SECOND, 300.01, 300.01)], .008)
        with self.assertRaises(ValueError):
            model.fit([reading(FIRST, 300.12)], 0)
        with self.assertRaises(ValueError):
            model.fit([reading(FIRST, 299.95), reading(REST, 300.05)], 0)
        with self.assertRaises(ValueError):
            model.fit([reading((3, "probe_center", 60), 300)], 0)
        self.assertEqual(model.describe([reading(FIRST, 300)], 0)["last_use"], "ambiguous")

    def test_both_gains_at_identical_resistance_and_no_switching(self):
        x = {FIRST: [(300, 300), (301, 300)]}
        y = {FIRST: [(301, 300), (300, 300)]}
        model = two_cases(x, gains=[1, 2], other=([-2, 3], y))
        result = model.describe([reading(FIRST, 300)], .008)
        self.assertEqual(result["last_use"], "ambiguous")
        self.assertEqual(result["minimum"]["gain_J_m2"], -2)
        self.assertEqual((result["minimum"]["fit_grid"], result["minimum"]["gain_grid"]), (0, 1))
        with self.assertRaisesRegex(ValueError, "grid 1"):
            two_cases(x, other=([1, -1], {FIRST: [(301, 300)]*2})).fit([reading(FIRST, 300)], 0)
        x[REST] = [(301, 300)]*2
        y[REST] = [(300, 300)]*2
        y[FIRST] = [(301, 300)]*2
        with self.assertRaises(ValueError):
            two_cases(x, other=([1, -1], y)).fit([reading(FIRST, 300), reading(REST, 300)], 0)

    def test_alignment_uses_physics_instead_of_array_stride(self):
        base, grids = replay["archived"]()
        ids = list(range(0, 132, 2)) + list(range(1, 132, 2))[::-1]
        shuffled = [(list(map(g.__getitem__, ids)), {k: list(map(v.__getitem__, ids)) for k, v in x.items()})
                    for g, x in grids]
        model = module["Segments"]({**base, "cases": [base["cases"][i] for i in ids]}, shuffled)
        self.assertEqual(len(model.pairs), 120)
        self.assertEqual({(ids[i], ids[j]) for i, j in model.pairs}, {(i, i+12) for i in range(120)})
        for k, v in (("interface_m2K_W", .333), ("uniform_index", -1), ("face_resistance_m2K_W", .031)):
            cases = [{**base["cases"][0], k: v}, *base["cases"][1:]]
            with self.assertRaises(ValueError):
                module["Segments"]({**base, "cases": cases}, grids)


class CommandTests(unittest.TestCase):
    def invoke(self, *args, stdin="", status=0):
        proc = subprocess.run([sys.executable, "-IB", "-Werror", str(HERE/"probe_replay.py"), *args],
                              input=stdin, text=True, capture_output=True, timeout=90, check=False)
        self.assertEqual(proc.returncode, status, proc.stderr or proc.stdout[:250])
        self.assertEqual(proc.stderr, "")
        data = json.loads(proc.stdout)
        self.assertFalse(data["admitted"] or data["grants"])
        if status:
            self.assertEqual(data["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
        else:
            self.assertEqual(data["colour"], "Estimated")
        return data

    def test_39_is_ambiguous_even_with_the_actual_heat_solve(self):
        out = self.invoke("--case", "39", "--offset-K", ".008", "--both", "--centres", "--between",
                          "--check-resistance", ".0335")
        self.assertEqual(out["fixed_sensors"]["last_use"], "positive")
        self.assertEqual(out["between"]["last_use"], "ambiguous")
        self.assertEqual(out["between_free_error"]["last_use"], "ambiguous")
        self.assertLess(out["between"]["minimum"]["gain_J_m2"], -6)
        direct = out["direct"]
        self.assertEqual(direct["combined"]["last_use"], "ambiguous")
        self.assertTrue(set(out["fixed_sensors"]["case_indices"]) <= set(direct["combined"]["case_indices"]))
        self.assertEqual(len(direct["extra_cases"]), 12)
        counter, = [row for row in direct["extra_cases"] if row["mixing"] == "series"
                    and row["freeze_s"] == 600 and row["interface_m2K_W"] == .01]
        self.assertEqual(counter["matching_grids"], [0, 1])
        self.assertAlmostEqual(counter["gain_J_m2_by_grid"][0], -2.83335155, places=6)
        self.assertAlmostEqual(counter["gain_J_m2_by_grid"][1], -2.00020793, places=6)
        # Independently intersect offsets for every variant including the controls.
        for row in direct["extra_cases"]:
            for grid, predictions in enumerate(row["predictions_by_grid"]):
                intervals = {}
                for actual, expected in zip(out["readings"]["samples"], predictions, strict=True):
                    self.assertEqual([actual[k] for k in ("use", "channel", "time_s")],
                                     [expected[k] for k in ("use", "channel", "time_s")])
                    for side in ("candidate", "uniform"):
                        difference = actual[side+"_K"] - expected[side+"_K"]
                        sensor = actual["channel"]+"."+side
                        lo, hi = intervals.get(sensor, (-.008, .008))
                        intervals[sensor] = max(lo, difference-.002), min(hi, difference+.002)
                fits = all(a <= b for a, b in intervals.values())
                self.assertEqual(grid in row["matching_grids"], fits)
                if fits:
                    match, = [r for r in direct["combined"]["matches_by_grid"][grid] if r["case"] == row["case"]]
                    for sensor, bounds in intervals.items():
                        for x, y in zip(match["offset_K"][sensor], bounds, strict=True):
                            self.assertAlmostEqual(x, y, places=12)

    def test_failing_stability_does_not_discard_the_free_comparison(self):
        doc = replay["replay"](.008, case=39, take=["1:probe_center:60", "1:rest_face:300",
                                                  "2:probe_center:300"])["readings"]
        doc["source"] = "Illustrative case 39 with opposite 0.006 K uniform probe errors"
        doc["samples"][0]["uniform_K"] += .006
        doc["samples"][2]["uniform_K"] -= .006
        raw = json.dumps(doc)
        baseline = self.invoke("--readings", "-", "--between", stdin=raw)
        args = "--readings", "-", "--offset-K", ".008"
        self.invoke(*args, "--between", stdin=raw, status=2)
        for flags in ((), ("--between",), ("--check-resistance", ".0335")):
            out = self.invoke(*args, "--both", *flags, stdin=raw, status=2)
            fixed = out["fixed_sensors"]
            self.assertEqual(fixed["refusal"], out["refusal"])
            self.assertNotIn("last_use", fixed)
            self.assertNotIn("schedule", fixed)
            self.assertEqual(fixed["free_error_plan"], baseline["fixed_sensors"]["plan"])
            for key in ("last_use", "case_indices", "minimum_gain_J_m2", "maximum_gain_J_m2"):
                self.assertEqual(fixed["free_error"][key], baseline["fixed_sensors"][key])
            if "between" in out:
                self.assertEqual(out["between"]["refusal"], out["refusal"])
                self.assertEqual(out["between_free_error"], baseline["between"])
            if "direct" in out:
                combined = out["direct"]["combined"]
                self.assertEqual(combined["refusal"], out["refusal"])
                self.assertIn(39, combined["free_error"]["case_indices"])
        doc["samples"][0]["uniform_K"] = 350
        out = self.invoke(*args, "--both", "--between", stdin=json.dumps(doc), status=2)
        self.assertEqual(out["fixed_sensors"]["free_error"]["refusal"], out["refusal"])
        self.assertEqual(out["between_free_error"]["refusal"], out["refusal"])
        doc["samples"][0]["use"] = 3
        invalid = self.invoke(*args, "--both", "--between", stdin=json.dumps(doc), status=2)
        self.assertNotIn("fixed_sensors", invalid)
        self.assertNotIn("between_free_error", invalid)

    def test_only_an_interior_fit_survives(self):
        doc = replay["replay"](.0095, case=39, take=["1:probe_center:60"])["readings"]
        doc["source"] = "Illustrative midpoint between cases 39 and 51, rounded to eight places"
        doc["samples"] = [reading(FIRST, 302.45111224, 302.41601275), reading(REST, 293.44955268, 293.36541643),
                          reading(SECOND, 301.96495969, 301.96460859)]
        args = "--readings", "-", "--offset-K", ".0095"
        self.invoke(*args, stdin=json.dumps(doc), status=2)
        out = self.invoke(*args, "--between", stdin=json.dumps(doc))
        self.assertEqual(out["fixed_sensors"]["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
        paired = self.invoke(*args, "--between", "--both", stdin=json.dumps(doc))
        self.assertEqual(paired["between"], out["between"])
        self.assertIn("last_use", paired["fixed_sensors"]["free_error"])
        self.assertEqual({s["fit_grid"] for s in out["between"]["intervals"]}, {0, 1})
        for interval in out["between"]["intervals"]:
            if interval["fit_grid"] == 1 and interval["cases"] == [39, 51]:
                lo, hi = map(Fraction, interval["fraction"])
                self.assertTrue(0 < lo < Fraction(1, 2) < hi < 1)
                break
        else:
            self.fail("missing interior interval for cases 39 and 51")
        doc["samples"][1]["uniform_K"] = 350
        self.invoke(*args, "--between", stdin=json.dumps(doc), status=2)

    def test_bad_resistances_and_no_observations(self):
        for value in ("nan", ".03", ".04", ".034", ".045", "-3", "nonnumeric"):
            self.invoke("--case", "0", "--take", "1:probe_center:60", "--check-resistance", value, status=2)
        self.invoke("--between", status=2)
        self.invoke("--check-resistance", ".0335", status=2)
        self.invoke("--between", "--score", "--check-opposite", status=2)
        self.invoke("--between", "--score", "--take", "3:probe_center:60", status=2)
        self.invoke("--between", "--score", "--take", "1:probe_center:60", "1:probe_center:60", status=2)
        self.invoke("--check-opposite", status=2)

    def test_request_a_direct_opposing_solve_or_identify_its_absence(self):
        args = "--offset-K", ".008", "--check-opposite", "--take", "1:probe_center:60", "1:rest_face:300", "2:probe_center:300"
        report = self.invoke("--case", "39", *args)
        proposed = report["between"]["opposing_point"]
        self.assertEqual(report["direct"]["face_resistance_m2K_W"], proposed["face_resistance_m2K_W"])
        self.assertTrue(report["direct"]["opposing_case"]["opposite_reproduced"])
        self.assertTrue(report["direct"]["opposing_case"]["opposite_on_fitting_grids"])
        self.assertEqual(report["direct"]["combined"]["last_use"], "ambiguous")
        split = self.invoke("--case", "29", "--check-opposite", "--take", *args[-3:])
        self.assertTrue(split["direct"]["opposing_case"]["opposite_reproduced"])
        self.assertEqual(split["direct"]["opposing_case"]["opposite_on_fitting_grids"], [])
        self.assertEqual(split["direct"]["combined"]["last_use"], "ambiguous")
        refusal = self.invoke("--case", "0", *args)
        self.assertEqual(refusal["direct"]["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
        self.assertEqual(refusal["between"]["last_use"], "positive")


if __name__ == "__main__":
    unittest.main(verbosity=2)

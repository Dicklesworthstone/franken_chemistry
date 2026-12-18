"""Compare all foam decisions with direct geometry on the public probe traces."""
import json
import runpy
import subprocess
import sys
import unittest
from fractions import Fraction
from pathlib import Path

HERE = Path(__file__).resolve().parent
bench = runpy.run_path(str(HERE / "probe_challenge.py"))
polygon = runpy.run_path(str(HERE / "test_probe_segments.py"))["polygon_span"]
UNIT = 10**14


def exact(t):
    value = Fraction(str(t))*UNIT
    if value.denominator != 1:
        raise AssertionError("unexpected temperature resolution")
    return int(value)


def raw(run, full=False):
    """Recover both thermometers and heat directly by contact and timestamp."""
    rows = []
    for c in run["cases"]:
        pair = c["contacts"], run["uniform"][c["uniform_index"]]["contacts"]
        delta = pair[0][2]["front_J_m2"] - pair[1][2]["front_J_m2"]
        readings = []
        for article in pair:
            for index, contact in enumerate(article[:2]):
                times = (10, 60, 300) if full else ((60,), (300,))[index]
                for t in times:
                    row, = [r for r in contact["trace"] if r["time_s"] == t]
                    readings.append(exact(row["probe_center_K"]))
                if full or index == 0:
                    readings.append(exact(contact["after_rest_face_K"]))
        rows.append((readings, Fraction(str(delta))))
    return rows


def oracle(grids, samples, offset, groups=((0, 2), (1,), (3, 5), (4,))):
    # The 12 variants repeat in exactly the same order on each archived face.
    # Project each instrument's joint polygon, intersect the projections and
    # use the endpoints for heat. Uniform thermometers never vary with face.
    bound, residual = exact(offset), exact(.01)-exact(offset)
    knots, ends = set(), []
    total = exact(.01)
    active = [k for group in groups for k in group]
    for grid in grids:
        fits = False
        for i in range(120):
            j = i+12
            left, right = grid[i][0], grid[j][0]
            if any(not min(left[k], right[k])-total <= samples[k] <= max(left[k], right[k])+total
                   for k in active):
                continue
            lo, hi = 0, 1
            for group in groups:
                span = polygon([(samples[k]-left[k], samples[k]-right[k]) for k in group], bound, residual)
                if span is None:
                    break
                lo, hi = max(lo, span[0]), min(hi, span[1])
                if lo > hi:
                    break
            else:
                fits = True
                if lo == 0:
                    knots.add(i)
                if hi == 1:
                    knots.add(j)
                for g in grids:
                    ends.extend((1-t)*g[i][1]+t*g[j][1] for t in (lo, hi))
        if not fits:
            raise AssertionError("no joint temperature fit on a required grid")
    discrete = [g[i][1] for i in knots for g in grids]
    return {"points": [float(min(discrete)), float(max(discrete))] if discrete else None,
            "between": [float(min(ends)), float(max(ends))]}


class Challenge(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.runs = [json.loads(r) for r in bench["replay"]["ARCHIVE"].read_bytes().splitlines()[3:6]]
        cls.grids = [raw(run) for run in cls.runs[:2]]
        proc = subprocess.run([sys.executable, "-IB", "-Werror", str(HERE/"probe_challenge.py"),
                               "--midpoints", "--extend"],
                              timeout=300, capture_output=True, text=True, check=False)
        if proc.returncode or proc.stderr:
            raise AssertionError(proc.stderr or proc.stdout[:400])
        cls.report = json.loads(proc.stdout)

    def test_check_scope_and_countermetrics(self):
        base, fine, _ = self.runs
        faces = base["study"]["face_grid_m2K_W"]
        bench["check_target"](base, base, faces, None)
        for change in ({"cases": fine["cases"][:-1]}, {"grants": ["other"]}, {"admitted": True},
                       {"base_test": base["base_test"]}, {"inventory": {}},
                       {"study": {**fine["study"], "error_K": .1}}):
            with self.assertRaises(ValueError):
                bench["check_target"](base, {**fine, **change}, faces, 2)
        bad = {**fine["cases"][0], "gain_J_m2": [100]*3}
        with self.assertRaisesRegex(ValueError, "third contact"):
            bench["check_target"](base, {**fine, "cases": [bad, *fine["cases"][1:]]}, faces, 2)
        # Even a right sign can miss the heat, and zero belongs on the nonpositive side.
        result = bench["decision"](1, 2, 5, False)
        self.assertTrue(result["outside"])
        self.assertEqual(result["outcome"], "correct")
        self.assertEqual(bench["decision"](-2, 0, 1, True)["outcome"], "wrong")
        self.assertEqual(bench["decision"](0, 1, 0, False)["outcome"], "ambiguous")
        rows = [{"case": 0, "points": result}, {"case": 1, "points": {"outcome": "no_fit"}}]
        counts = bench["summary"](rows, "points")
        self.assertEqual(counts["counts"]["no_fit"], 1)
        self.assertEqual(counts["outside_given_fit"], [0])

    def test_all_temperature_pairs_and_decisions(self):
        self.assertEqual(self.report["colour"], "Estimated")
        self.assertFalse(self.report["admitted"] or self.report["grants"])
        self.assertEqual(self.report["samples"], [[1, "probe_center", 60], [1, "rest_face", 300], [2, "probe_center", 300]])
        finer = raw(self.runs[2])
        for name, n, before, after in (("centres", 132, [82, 96], [70, 90]),
                                      ("finer", 36, [4, 8], [2, 8]),
                                      ("midpoints", 120, [68, 90], [54, 78])):
            for index, result in enumerate(self.report["sets"][name]):
                self.assertEqual(result["fixed_offset_K"], (0, .008)[index])
                self.assertEqual(result["total"], n)
                self.assertEqual([r["case"] for r in result["cases"]], list(range(n)))
                self.assertEqual("expanded" in result["summary"], name == "centres")
                for method, number in (("points", before[index]), ("between", after[index])):
                    summary = result["summary"][method]
                    self.assertEqual(summary["counts"], {"correct": number, "wrong": 0,
                                                         "ambiguous": n-number, "no_fit": 0})
                    self.assertEqual(summary["outside_given_fit"], [])
                    self.assertEqual(summary["true_variant_fits"], 0 if name == "midpoints" and method == "points" else n)
                for row in result["cases"]:
                    paired = row["readings"]["samples"]
                    observations = [exact(r[k]) for k in ("candidate_K", "uniform_K") for r in paired]
                    if name != "midpoints":
                        expected = finer if name == "finer" else self.grids[1]
                        temperatures, gain = expected[row["case"]]
                        self.assertEqual(observations, temperatures)
                        self.assertEqual(row["target_gain_J_m2"], float(gain))
                    values = oracle(self.grids, observations, result["fixed_offset_K"])
                    for method, bounds in values.items():
                        self.assertEqual(row[method]["gain_range_J_m2"], bounds)
                        lo, hi = bounds
                        decision = "positive" if lo > 0 else "nonpositive" if hi <= 0 else "ambiguous"
                        self.assertEqual(row[method]["last_use"], decision)

    def test_fewest_additions_to_match_all_eight(self):
        plan = self.report["extension"]
        grids = [raw(run, full=True) for run in self.runs[:2]]
        keys = [[u, channel, t] for u in (1, 2) for channel, t in
                (("probe_center", 10), ("probe_center", 60), ("probe_center", 300), ("rest_face", 300))]
        optional = (0, 2, 4, 5, 7)
        self.assertEqual(plan["optional"], [keys[k] for k in optional])
        self.assertEqual(plan["added"], [keys[0], keys[5]])
        self.assertEqual(plan["samples"], [keys[k] for k in (0, 1, 3, 5, 6)])
        expected = {("centres", 0): (72, [48, 54]), ("centres", .008): (92, [97, 103]),
                    ("midpoints", 0): (56, [36, 42]), ("midpoints", .008): (80, [85, 91]),
                    ("finer", 0): (2, []), ("finer", .008): (8, [])}
        passing = set(range(32))
        for group in plan["comparisons"]:
            name, offset = group["set"], group["fixed_offset_K"]
            count, cases = expected.pop((name, offset))
            original = self.report["sets"][name][int(offset > 0)]
            self.assertEqual(group["original"], original["summary"]["between"])
            self.assertEqual(group["selected"], group["full"])
            total = original["total"]
            self.assertEqual(group["selected"]["counts"],
                             {"correct": count, "ambiguous": total-count, "wrong": 0, "no_fit": 0})
            self.assertEqual(group["selected"]["true_variant_fits"], total)
            self.assertEqual(group["selected"]["outside_given_fit"], [])
            self.assertEqual([c["case"] for c in group["changed"]], cases)
            misses = [[] for _ in range(32)]
            for change in group["changed"]:
                i = change["case"]
                samples = change["samples"]
                self.assertEqual([[s["use"], s["channel"], s["time_s"]] for s in samples], keys)
                obs = [exact(r[k]) for k in ("candidate_K", "uniform_K") for r in samples]
                if name == "centres":
                    self.assertEqual(obs, grids[1][i][0])
                self.assertEqual([samples[j] for j in (1, 3, 6)], original["cases"][i]["readings"]["samples"])
                for mask in range(32):
                    take = {1, 3, 6} | {k for bit, k in enumerate(optional) if mask & (1 << bit)}
                    groups = [[side+k for k in channel if k in take] for side in (0, 8)
                              for channel in ((0, 1, 2, 4, 5, 6), (3, 7))]
                    a, b = oracle(grids, obs, offset, groups)["between"]
                    if mask == 31:
                        self.assertEqual([a, b], change["full"]["gain_range_J_m2"])
                    if a <= 0 < b:
                        misses[mask].append(i)
                        passing.discard(mask)
                    else:
                        self.assertEqual(a > 0, original["cases"][i]["target_gain_J_m2"] > 0)
            self.assertEqual(group["misses_by_mask"], misses)
        self.assertFalse(expected)
        self.assertEqual(plan["preserving_masks"], sorted(passing))
        self.assertEqual(sorted(m for m in passing if m.bit_count() <= 2), [9, 12])
        self.assertEqual(plan["selected_mask"], 9)

    def test_extension_requires_a_fit_on_each_grid(self):
        base, grids = bench["replay"]["archived"]()
        # Change just the first optional reading on the coarse grid.
        gains, columns = grids[0]
        shifted = {**columns, (1, "probe_center", 10): [(200, 200)]*len(gains)}
        reports = {"centres": self.report["sets"]["centres"]}
        with self.assertRaisesRegex(ValueError, "fit on both grids"):
            bench["extension"](base, [(gains, shifted), grids[1]], {"centres": self.runs[1]}, reports)

    def test_cli_scores_against_raw_traces_for_three_five_and_eight_pairs(self):
        grids = [raw(run, full=True) for run in self.runs[:2]]
        keys = [f"{use}:{channel}:{t}" for use in (1, 2) for channel, t in
                (("probe_center", 10), ("probe_center", 60), ("probe_center", 300), ("rest_face", 300))]
        for take in ([1, 3, 6], [0, 1, 3, 5, 6], list(range(8))):
            args = ["--centres"] if len(take) == 3 else ["--take", *(keys[i] for i in take)]
            proc = subprocess.run([sys.executable, "-IB", "-Werror", str(HERE/"probe_replay.py"),
                                   "--score", "--between", "--both", "--offset-K", ".008", *args],
                                  capture_output=True, text=True, timeout=60, check=False)
            self.assertEqual(proc.returncode, 0, proc.stderr or proc.stdout[:400])
            report = json.loads(proc.stdout)
            self.assertFalse(report["admitted"] or report["grants"])
            groups = [[side+k for k in channel if k in take] for side in (0, 8)
                      for channel in ((0, 1, 2, 4, 5, 6), (3, 7))]
            for prefix, offset in (("free_error_", 0), ("", .008)):
                result = report[prefix+"comparison"]
                self.assertEqual(result["samples"], report["samples"])
                self.assertEqual(result["fixed_offset_K"], offset)
                self.assertEqual(result["points"], report[prefix+"score"])
                self.assertEqual([r["index"] for r in result["cases"]], list(range(132)))
                lost = []
                for i, (obs, gain) in enumerate(grids[1]):
                    limits = oracle(grids, obs, offset, groups)
                    for method, (lo, hi) in limits.items():
                        sign = "positive" if lo > 0 else "nonpositive" if hi <= 0 else "ambiguous"
                        row = result["cases"][i][method]
                        self.assertEqual(row["gain_range_J_m2"], [lo, hi])
                        self.assertEqual(row["last_use"], sign)
                        label = sign if sign == "ambiguous" else "correct_"+sign
                        self.assertIn(i, result[method]["cases"][label])
                        self.assertTrue(lo <= float(gain) <= hi)
                    if not (limits["points"][0] <= 0 < limits["points"][1]) and sign == "ambiguous":
                        lost.append(i)
                self.assertEqual(result["lost"], lost)
                for method in ("points", "between"):
                    self.assertEqual(sum(result[method]["counts"].values()), 132)
                    self.assertEqual(result[method]["counts"]["no_fit"], 0)
                    self.assertEqual(result[method]["counts"]["incorrect"], 0)

    def test_case_readings_pipe_back_to_the_matcher(self):
        middle = self.report["sets"]["midpoints"][1]
        self.assertAlmostEqual(middle["peak_abs_gain_error_J_m2"], .02677711734, places=6)
        self.assertAlmostEqual(middle["peak_abs_temperature_error_K"], .00000928149719, places=10)
        row = middle["cases"][39]
        self.assertEqual(row["face_resistance_m2K_W"], .0335)
        self.assertAlmostEqual(row["target_gain_J_m2"], -2.00020793, places=6)
        run = subprocess.run([sys.executable, "-IB", "-Werror", str(HERE/"probe_replay.py"),
                              "--readings", "-", "--between", "--offset-K", ".008"],
                             input=json.dumps(row["readings"]), capture_output=True, text=True, timeout=45, check=False)
        self.assertEqual(run.returncode, 0, run.stderr)
        output = json.loads(run.stdout)
        self.assertEqual(output["fixed_sensors"]["last_use"], row["points"]["last_use"])
        self.assertEqual([output["between"][k]["gain_J_m2"] for k in ("minimum", "maximum")],
                         row["between"]["gain_range_J_m2"])

    def test_more_resistances_can_reverse_an_apparently_unique_answer(self):
        for result, lost in zip(self.report["sets"]["centres"],
                                ([26, 27, 32, 33, 60, 66, 75, 81], [39, 45]), strict=True):
            self.assertEqual([r["case"] for r in result["cases"]
                              if r["expanded"]["last_use"] != r["points"]["last_use"]], lost)
            for row in result["cases"]:
                if row["case"] in lost:
                    self.assertEqual(row["expanded"]["outcome"], "ambiguous")
                a, b = row["expanded"]["gain_range_J_m2"]
                x, y = row["points"]["gain_range_J_m2"]
                self.assertTrue(a <= x <= y <= b)
            counts = result["summary"]["expanded"]
            self.assertEqual(counts["counts"]["wrong"] + counts["counts"]["no_fit"], 0)
            self.assertEqual(counts["outside_given_fit"], [])


if __name__ == "__main__":
    unittest.main(verbosity=2)

"""Closed calibration intervals, conditioning and actual probe simulations."""
import json
import runpy
import subprocess
import sys
import unittest
from fractions import Fraction
from itertools import product
from pathlib import Path

HERE = Path(__file__).resolve().parent
model = runpy.run_path(str(HERE / "probe_offsets.py"))
compare = model["compare"]
legacy = runpy.run_path(str(HERE / "test_probe_study.py"))
reading = legacy["reading"]
first = (1, "probe_center", 60)
rest = (1, "rest_face", 300)
second = (2, "probe_center", 300)


def sample(key, a, b=300):
    return reading(key[1], key[0], key[2], a, b)


def chosen(plan):
    return [(s["use"], s["channel"], s["time_s"]) for s in plan["samples"]]


class Offsets(unittest.TestCase):
    def test_zero_offset_agrees_on_closed_decimal_endpoints(self):
        study = legacy["study"]
        for t, expected in ((300.11, 1), (300.11000000000007, 0), (300.10999999999996, 1)):
            columns = {first: [(300.09, 300), (t, 300)]}
            grids = [([1, 0], columns)]
            plan = study["minimum_samples"](grids, .01)
            prefix, = study["discrimination"](*grids[0], .01)["prefixes"]
            fixed = compare(grids, .01, 0, plan=True)["plan"]
            for analysis in (plan, prefix, fixed):
                self.assertEqual(analysis["indistinguishable_pairs"], expected)
            self.assertEqual(chosen(plan), chosen(fixed))
            fits = study["compatible"](*grids[0], .01, [sample(first, 300.10)])
            self.assertEqual(fits["case_indices"], [0, 1] if expected else [0])

    def test_joint_only_separator_and_closed_difference_at_contact(self):
        # Each individual reading can overlap. With a persistent offset,
        # changing in opposite directions makes the pair informative.
        for d, overlap in ((300.004, 1), (300.004001, 0)):
            x = {first: [(300, 300), (d, 300)], second: [(300, 300), (299.996, 300)]}
            out = compare([([1, 0], x)], .01, .008, plan=True)["plan"]
            self.assertEqual(out["indistinguishable_pairs"], overlap)
            self.assertEqual(chosen(out), [] if overlap else [first, second])
            self.assertAlmostEqual(out["smallest_positive_residual_limit_K"], (d-299.996)/4)
            self.assertEqual(out["overlap_at_zero_residual"], 0)
        # Different channels and articles do not share a zero point.
        for key, pair, overlap in ((rest, (299.996, 300), 1), (second, (300.007, 299.996), 1),
                                   (second, (300, 299.996), 0)):
            x = {first: [(300, 300), (300.007, 299.996)], key: [(300, 300), pair]}
            self.assertEqual(compare([([1, 0], x)], .01, .01, plan=True)["plan"]["overlap_at_zero_residual"], overlap)

    def test_each_sensor_keeps_one_offset_across_uses(self):
        g = [([1], {k: [(300.09, 300)] for k in (first, rest, second)})]
        a, b = sample(first, 300.1, 299.99), sample(second, 300.096, 299.994)
        c = sample(rest, 300.08, 300.01)
        self.assertEqual(legacy["study"]["compatible"](*g[0], .01, [a, b, c])["case_indices"], [0])
        out = compare(g, .01, .008, [b, c, a], plan=True)
        self.assertEqual(out["matches_by_grid"][0][0]["offset_K"],
                         {"probe_center.candidate": [.008, .008], "probe_center.uniform": [-.008, -.008],
                          "rest_face.candidate": [-.008, -.008], "rest_face.uniform": [.008, .008]})
        self.assertEqual(out["plan"]["eligible"], 0)
        bad = sample(second, 300.095999, 299.994)
        with self.assertRaises(model["NoFit"]):
            compare(g, .01, .008, [a, bad])
        self.assertEqual(compare(g, .01, 0, [a, bad])["last_use"], "positive")

    def test_past_bounds_change_the_value_of_identical_future_predictions(self):
        x = {first: [(300, 300), (300.015, 300)], second: [(300, 300)]*2}
        obs = [sample(first, 300.0075)]
        out = compare([([1, -1], x)], .01, .008, obs, both=True)
        self.assertEqual(out["last_use"], "ambiguous")
        self.assertEqual(chosen(out["plan"]), [second])
        self.assertEqual(chosen(out["free_error_plan"]), [])
        self.assertEqual(chosen(out["schedule"]), [second])
        self.assertEqual(out["plan"]["smallest_positive_residual_limit_K"], .0055)
        for t, decision in [(300.007, "positive"), (299.993, "nonpositive")]:
            row = compare([([1, -1], x)], .01, .008, [*obs, sample(second, t)])
            self.assertEqual(row["last_use"], decision)
            self.assertTrue(row["depends_on_fixed_offset"])
            self.assertEqual(row["free_error"]["last_use"], "ambiguous")
            self.assertNotEqual(row["opposing_history"]["gain_J_m2"] > 0, decision == "positive")

    def test_opposing_history_names_both_grids_when_only_the_gain_changes(self):
        x = {first: [(300, 300), (300.006, 300)], second: [(300, 300), (299.994, 300)]}
        y = {first: [(300, 300), (310, 300)], second: [(300, 300), (310, 300)]}
        out = compare([([1, 1], x), ([1, -1], y)], .01, .008, [sample(k, 300) for k in (first, second)])
        self.assertEqual(out["last_use"], "positive")
        self.assertEqual(out["free_error"]["case_indices"], [0, 1])
        witness = out["opposing_history"]
        self.assertEqual((witness["fit_grid"], witness["gain_grid"], witness["case"]), (0, 1, 1))
        self.assertEqual(witness["maximum_error_K"], .006)

    def test_keep_one_grid_per_history_and_both_heat_signs(self):
        x = {first: [(300, 300), (310, 300)], second: [(310, 300), (300, 300)]}
        y = {first: x[second], second: x[first]}
        grids = [([1, -1], x), ([-1, 0], y)]
        with self.assertRaises(model["NoFit"]):
            compare(grids, .01, .008, [sample(first, 300), sample(second, 300)])
        out = compare(grids, .01, .008, [sample(first, 300)], plan=True)
        self.assertEqual([[m["case"] for m in fit] for fit in out["matches_by_grid"]], [[0], [1]])
        self.assertEqual(out["sign_changes"], [0])
        self.assertEqual(out["maximum_gain_J_m2"], 1)
        self.assertEqual(out["plan"]["indistinguishable_pairs"], 2)
        self.assertEqual(out["plan"]["overlap_at_zero_residual"], 2)
        self.assertEqual(chosen(out["plan"]), [])

    def test_minimum_schedule_for_all_small_sensor_error_extremes(self):
        # Independently intersect the offset-difference intervals in millikelvin.
        keys = [first, rest, second, (2, "rest_face", 300)]
        for deltas in product((-22, -6, 0, 6, 22), repeat=4):
            x = {k: [(300, 300), (300 + d/1000, 300)] for k, d in zip(keys, deltas, strict=True)}
            plan = compare([([1, 0], x)], .01, .008, plan=True)["plan"]

            def separated(mask, deltas=deltas):
                for indices in ((0, 2), (1, 3)):
                    low, high = -16, 16
                    for j in indices:
                        if mask & (1 << j):
                            low, high = max(low, deltas[j]-4), min(high, deltas[j]+4)
                    if low > high:
                        return True
                return False

            best = min((m for m in range(16) if separated(m) == separated(15)), key=int.bit_count)
            self.assertEqual(chosen(plan), [k for j, k in enumerate(keys) if best & (1 << j)])

    def test_centre_plan_preserves_opponents_and_both_grids(self):
        # Two times on one probe, in millikelvin. The same temperatures can
        # belong to a different case on the other grid, even one of opposite sign.
        keys = (first, second)
        fine = [(0, 0), (9, -9), (22, 9), (8, 10)]
        coarse = [fine[j] for j in (2, 1, 3, 0)]
        traces = (coarse, fine)
        columns = [{k: [(300 + row[t]/1000, 300) for row in grid] for t, k in enumerate(keys)}
                   for grid in traces]
        for gains in (([1, 0, -1, 1], [1, -1, -1, 1]), ([0, 0, 1, 1], [1, 0, 1, 1])):
            wins = {i for i, pair in enumerate(zip(*gains)) if max(pair) > 0}
            losses = {i for i, pair in enumerate(zip(*gains)) if min(pair) <= 0}
            for bound in (0, 8, 10):
                def fits(a, b, copies, mask):
                    # A fixed fine observation has no measurement error. Two
                    # moving histories instead use the difference of two offsets.
                    lo, hi = -copies*bound, copies*bound
                    noise = copies*(10-bound)
                    for t in range(2):
                        if mask & (1 << t):
                            lo, hi = max(lo, a[t]-b[t]-noise), min(hi, a[t]-b[t]+noise)
                    return lo <= hi

                def decisions(mask):
                    pairs = {(i, j) for i, j in product(wins, losses)
                             if any(fits(a[i], b[j], 2, mask) for a, b in product(traces, repeat=2))}
                    signs = []
                    for reading in fine:
                        keep = {j for j in range(len(fine))
                                if any(fits(reading, grid[j], 1, mask) for grid in traces)}
                        signs.append((bool(keep & wins), bool(keep & losses)))
                    return pairs, signs

                full = decisions(3)
                best = min((m for m in range(4) if decisions(m) == full), key=int.bit_count)
                out = compare(list(zip(gains, columns)), .01, bound/1000, centres=True)
                self.assertEqual(chosen(out["schedule"]), [k for t, k in enumerate(keys) if best & (1 << t)])

        # Even an already ambiguous case needs a fit on the coarse grid.
        with self.assertRaisesRegex(ValueError, "fit on each grid"):
            compare([([1], {first: [(301, 300)]}), ([0], {first: [(300, 300)]})], .01, .008, centres=True)

    def test_reuse_the_grid_scale_only_within_the_same_observation_set(self):
        grids = [([1, -2], {first: [(300, 300), (300.02, 300)]}),
                 ([2, -1], {first: [(300, 300), (300.02, 300)]})]
        batch = model["_prepare_many"]
        cases = [[sample(first, x)] for x in (300.01, 300.01000000000005, 300, 300.02, 300.01)]
        for offset in (0, .008, .01):
            prepared = batch(grids, .01, offset, cases)
            for samples, params, indices in zip(cases, prepared, ([0, 1], [1], [0], [1], [0, 1]), strict=True):
                shared, _, _ = model["_evaluate"](grids, .01, offset, False, False, *params)
                self.assertEqual(shared["case_indices"], indices)
                single = compare(grids, .01, offset, samples)
                for key, value in shared.items():
                    self.assertEqual(value, single[key])
        # Later comparisons must see changes to the forecast, including lost fits.
        grids[1][1][first][0] = (299, 300)
        with self.assertRaisesRegex(model["NoFit"], "grid 1"):
            model["_evaluate"](grids, .01, 0, False, False, *batch(grids, .01, 0, cases)[2])

    def test_malformed_later_observation_is_not_hidden_by_a_valid_first_fit(self):
        grids = [([1], {first: [(300, 300)]})]
        batch = model["_prepare_many"]
        good = [sample(first, 300)]
        for bad in ([], good * 2, [sample(rest, 300)], [sample(first, 0)], [sample(first, float("nan"))]):
            with self.assertRaises(ValueError):
                batch(grids, .01, 0, [good, bad])
        for invalid in ([], [good] * 513):
            with self.assertRaisesRegex(ValueError, "observation sets"):
                batch(grids, .01, 0, invalid)

    def test_sensor_units_are_exact_for_mixed_decimal_scales(self):
        values = (300, 300.00000000000006, 3e-7, 2.9e15, 100.125)
        grids = [([0] * len(values), {first: [(v, 300) for v in values]})]
        _, _, scale, units = model["_prepare"](grids, .01, .008, [sample(first, 300.00999)])
        for value in (*values, 0, .01, .008, 300.00999):
            self.assertEqual(Fraction(units[value], scale), Fraction(str(value)))

    def test_no_fit_invalid_input_and_bounded_work(self):
        g = [([1], {first: [(300, 300)]})]
        for offset in [-.001, .011, True, float("nan"), float("inf")]:
            with self.assertRaises(ValueError):
                compare(g, .01, offset)
        row = sample(first, 300)
        for bad in ([], [row, row], [sample(second, 300)], [dict(row, uniform_K=True)], [dict(row, gain=1)]):
            with self.assertRaises(ValueError):
                compare(g, .01, .008, bad)
        with self.assertRaises(model["NoFit"]):
            compare([*g, ([1], {first: [(301, 300)]})], .01, .008, [row])
        with self.assertRaises(ValueError):
            compare([([1], {(1, "probe_center", t): [(300, 300)] for t in range(1, 18)})], .01, .008)
        with self.assertRaises(ValueError):
            compare(g, .01, .008, centres=True)


class LiveStudy(unittest.TestCase):
    def test_single_and_refined_thermal_history_with_real_readings_file_format(self):
        real = legacy["FiniteProbe"]
        real.setUpClass()
        fixture = real()
        fixture.setUp()
        args = (fixture.pack, "PUF-PCM5.0", fixture.test, fixture.layout, fixture.options, fixture.compression)
        solver = legacy["study"]
        trial = solver["run"](*args)
        key = (1, "probe_center", 10)
        pair = solver["signals"](trial["cases"], trial["uniform"])[key][0]
        doc = {"source": "Illustrative probe trial", "pressure_Pa": 50000, "profile": "loaded-front",
               "specimen": "PUF-PCM5.0", "contact_s": 40, "rest_s": 20, "samples": [sample(key, *pair)]}
        # The candidate midpoint differs by 0.0178 K across these grids. The
        # base-grid centre alone cannot meet the 0.010 K allowance on both.
        with self.assertRaisesRegex(ValueError, "no single modeled history"):
            solver["run"](*args, doc, refine=True, plan_next=True, offset_K=.008)
        doc["samples"] = [sample(key, 302.860, 302.906)]
        for refined in [False, True]:
            result = solver["run"](*args, doc, refine=refined, plan_next=True, plan_readings=True, offset_K=.008)
            fixed = result.pop("fixed_sensors")
            self.assertEqual(result, solver["run"](*args, doc, refine=refined, plan_next=True, plan_readings=True))
            self.assertEqual(len(fixed["matches_by_grid"]), 1+int(refined))
            self.assertEqual(fixed["reading_plan"]["eligible"], 6)
            self.assertEqual(fixed["next_plan"]["eligible"], 5)
            self.assertIn(0, fixed["case_indices"])
            self.assertFalse(result["admitted"] or result["grants"])

    def test_cli_rejects_bad_offset_before_integrating(self):
        for value in [".011", "nan", "invalid"]:
            result = subprocess.run([sys.executable, "-IB", "-Werror", str(HERE/"probe_study.py"), "PUF-PCM5.0",
                                     str(HERE/"foam_pu.json"), str(HERE/"foam_layout.json"),
                                     str(HERE/"foam_probe.json"), "--offset-K", value],
                                    capture_output=True, text=True, timeout=30, check=False)
            self.assertEqual(result.returncode, 2, result.stderr)
            self.assertEqual(json.loads(result.stdout)["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")


if __name__ == "__main__":
    unittest.main(verbosity=2)

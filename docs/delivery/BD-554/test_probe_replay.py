"""Independently intersect the raw simulation readings on every pre-final schedule."""
import json
import runpy
import subprocess
import sys
import unittest
from decimal import Decimal
from itertools import product
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
replay = runpy.run_path(str(HERE / "probe_replay.py"))
TIMES = [(use, channel, second) for use in (1, 2)
         for channel, second in (("probe_center", 10), ("probe_center", 60), ("probe_center", 300), ("rest_face", 300))]
SCALE = 10**14


def raw_histories():
    # Read the archived contact traces independently of probe_study.signals.
    grids, gains = [], []
    for line in replay["ARCHIVE"].read_bytes().splitlines()[3:5]:
        r = json.loads(line)
        grid, heat = [], []
        for case in r["cases"]:
            pair = [case["contacts"], r["uniform"][case["uniform_index"]]["contacts"]]
            heat.append(pair[0][2]["front_J_m2"] - pair[1][2]["front_J_m2"])
            row = []
            for use, channel, t in TIMES:
                values = []
                for article in pair:
                    contact = article[use-1]
                    if channel == "rest_face":
                        x = contact["after_rest_face_K"]
                    else:
                        x, = [s["probe_center_K"] for s in contact["trace"] if s["time_s"] == t]
                    exact = Decimal(str(x)) * SCALE
                    if int(exact) != exact:
                        raise AssertionError("increase precision for these inputs")
                    values.append(int(exact))
                row.append(values)
            grid.append(row)
        grids.append(grid)
        gains.append(heat)
    return np.array(grids, dtype=np.int64), np.array(gains)


def intersections(delta, bound, residual):
    # For each fixed pair of histories, intersect [difference ± error]
    # across time separately for each instrument. A missing channel imposes no bound.
    channels = []
    for channel in ("probe_center", "rest_face"):
        bits = [i for i, k in enumerate(TIMES) if k[1] == channel]
        schedules = {}
        for mask in range(1 << len(bits)):
            times = [v for j, v in enumerate(bits) if mask & (1 << j)]
            low, high = -bound, bound
            for t in times:
                low = np.maximum(low, delta[..., t, :] - residual)
                high = np.minimum(high, delta[..., t, :] + residual)
            schedules[sum(1 << t for t in times)] = np.all(low <= high, axis=-1) if times else True
        channels.append(schedules)
    for a, probe in channels[0].items():
        for b, rest in channels[1].items():
            yield a | b, np.broadcast_to(probe & rest, delta.shape[:-2])


def enumerate_plans(raw, gains, milli):
    bound, residual = milli * SCALE // 1000, (10-milli) * SCALE // 1000
    win, loss = np.any(gains > 0, axis=0), np.any(gains <= 0, axis=0)
    pairs = raw[:, None, win, None] - raw[None, :, None, loss]
    full = (1 << len(TIMES))-1
    ambiguous = {mask: fits.any(axis=(0, 1)) for mask, fits in intersections(pairs, 2*bound, 2*residual)}
    # Centre observations have zero measurement perturbation. The competing
    # model still has the assumed offset and residual error on each reading.
    centres = raw[1, :, None, None] - raw[None]
    decisions = {}
    for mask, fits in intersections(centres, bound, residual):
        if not fits.any(axis=2).all():
            raise AssertionError("some finer readings lack a fit on a required grid")
        keep = fits.any(axis=1)
        decisions[mask] = keep[:, win].any(axis=1).astype(int) - keep[:, loss].any(axis=1).astype(int)
    equal_pairs = {m for m in ambiguous if np.array_equal(ambiguous[m], ambiguous[full])}
    equal_centres = {m for m in decisions if np.array_equal(decisions[m], decisions[full])}
    return ambiguous[full], equal_pairs, equal_centres, decisions


def mask_of(samples):
    return sum(1 << TIMES.index((s["use"], s["channel"], s["time_s"])) for s in samples)


def best(masks):
    return min(masks, key=lambda m: (m.bit_count(), m))


class Replay(unittest.TestCase):
    def invoke(self, *args, stdin="", status=0):
        result = subprocess.run([sys.executable, "-IB", "-Werror", str(HERE/"probe_replay.py"), *args],
                                input=stdin, capture_output=True, text=True, timeout=60, check=False)
        self.assertEqual(result.returncode, status, result.stderr or result.stdout[:240])
        self.assertEqual(result.stderr, "")
        report = json.loads(result.stdout)
        self.assertFalse(report["admitted"] or report["grants"])
        if status:
            self.assertEqual(report["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
        else:
            self.assertEqual(report["colour"], "Estimated")
            self.assertEqual(report["simulation"]["records"], [4, 5])
        return report

    def test_every_pair_and_finer_centre_over_256_schedules(self):
        raw, gains = raw_histories()
        baseline, free, prior, before = enumerate_plans(raw, gains, 0)
        tighter, fixed, after, scores = enumerate_plans(raw, gains, 8)
        self.assertEqual((baseline.size, tighter.size), (4608, 4608))
        self.assertEqual((baseline.sum(), tighter.sum()), (384, 164))
        self.assertEqual(len(scores), 256)
        result = replay["replay"](.008, both=True)["fixed_sensors"]
        self.assertEqual(mask_of(result["plan"]["samples"]), best(fixed))
        self.assertEqual(mask_of(result["free_error_plan"]["samples"]), best(free))
        self.assertEqual(mask_of(result["schedule"]["samples"]), best(free & fixed))
        self.assertEqual((best(free), best(fixed), best(free & fixed)), (10, 66, 66))
        self.assertEqual(np.flatnonzero((before[10] != 0) & (scores[66] == 0)).tolist(), [48, 54, 60, 66])
        joint = self.invoke("--offset-K", ".008", "--both", "--centres", "--score")
        selected = mask_of(joint["samples"])
        self.assertEqual(selected, best(free & prior & fixed & after))
        self.assertEqual(selected, 74)
        for key, predictions in (("score", scores), ("free_error_score", before)):
            groups = joint[key]["cases"]
            self.assertEqual(joint[key]["total"], 132)
            self.assertEqual(groups["incorrect"], [])
            self.assertEqual(groups["no_fit"], [])
            for label, value in (("correct_positive", 1), ("correct_nonpositive", -1), ("ambiguous", 0)):
                self.assertEqual(groups[label], np.flatnonzero(predictions[255] == value).tolist())

    def test_synthetic_case_and_piped_readings_are_the_same_history(self):
        row = self.invoke("--offset-K", ".008", "--case", "49", "--take", "1:probe_center:60")
        fixed = row["fixed_sensors"]
        self.assertEqual(list(map(len, fixed["matches_by_grid"])), [42, 36])
        self.assertEqual((len(fixed["case_indices"]), fixed["last_use"]), (42, "ambiguous"))
        self.assertEqual((fixed["plan"]["opposite_pairs"], fixed["plan"]["indistinguishable_pairs"]), (448, 84))
        self.assertEqual(mask_of(fixed["plan"]["samples"]), 64)
        piped = self.invoke("--offset-K", ".008", "--readings", "-", stdin=json.dumps(row["readings"]))
        self.assertEqual(piped["fixed_sensors"], fixed)
        self.assertNotIn("case", piped)
        doc = row["readings"]
        for change in ({"pressure_Pa": 1000}, {"specimen": "PW1"}):
            self.invoke("--readings", "-", stdin=json.dumps({**doc, **change}), status=2)
        doc["samples"][0]["candidate_K"] = 350
        refusal = self.invoke("--readings", "-", stdin=json.dumps(doc), status=2)
        self.assertIn("no single history", refusal["reason"])

    def test_extreme_calibration_errors_can_remove_every_coarse_fit(self):
        # Generate all endpoint choices for four thermometer offsets and
        # six independent read errors. Intersect directly in integer units.
        raw, gains = raw_histories()
        temperatures = raw[:, :, [1, 3, 6], :]
        delta = temperatures[1, :, None, None] - temperatures[None]
        positive, nonpositive = (gains > 0).any(axis=0), (gains <= 0).any(axis=0)
        unit = SCALE // 1000
        for offset, assumed, expected in ((0, 0, [7950, 158, 340, 0]),
                                          (8, 8, [101346, 6936, 26886, 0]),
                                          (0, 8, [8156, 50, 242, 0])):
            zeroes = list(product((-offset, offset), repeat=4)) if offset else [(0,)*4]
            noise = np.array(list(product((-1, 1), repeat=6))).reshape(-1, 3, 2) * (10-offset)
            totals = np.zeros(4, dtype=int)
            always = np.ones(132, dtype=bool)
            cache = {}
            for zero in zeroes:
                # Probe, rest, then the same probe on contact two.
                for errors in noise + np.array(zero).reshape(2, 2)[[0, 1, 0]]:
                    fits = np.ones(delta.shape[:3], dtype=bool)
                    for indices in ([0, 2], [1]):
                        for side in (0, 1):
                            key = side, tuple(errors[indices, side])
                            if key not in cache:
                                lo, hi = -assumed*unit, assumed*unit
                                for i in indices:
                                    d = delta[..., i, side] + errors[i, side]*unit
                                    lo = np.maximum(lo, d - (10-assumed)*unit)
                                    hi = np.minimum(hi, d + (10-assumed)*unit)
                                cache[key] = lo <= hi
                            fits &= cache[key]
                    missing = ~fits.any(axis=2).all(axis=1)
                    keep = fits.any(axis=1)
                    win, loss = keep[:, positive].any(axis=1), keep[:, nonpositive].any(axis=1)
                    correct = win == (gains[1] > 0)
                    outcome = np.where(missing, 0, np.where(win & loss, 1, np.where(correct, 2, 3)))
                    totals += np.bincount(outcome, minlength=4)
                    always &= outcome == 2
            self.assertEqual(totals.tolist(), expected)
            self.assertFalse(always.any())

    def test_calibration_sensitive_forecast_names_a_real_counterexample(self):
        row = self.invoke("--offset-K", ".008", "--both", "--centres", "--case", "39")
        fixed = row["fixed_sensors"]
        self.assertTrue(fixed["depends_on_fixed_offset"])
        self.assertEqual((fixed["last_use"], fixed["free_error"]["last_use"]), ("positive", "ambiguous"))
        witness = fixed["opposing_history"]
        self.assertEqual((witness["case"], witness["fit_grid"], witness["gain_grid"]), (51, 1, 1))
        raw, heat = raw_histories()
        self.assertEqual(witness["gain_J_m2"], heat[1, 51])
        self.assertLess(heat[1, 51], 0)
        errors = witness["observed_minus_predicted"]
        self.assertEqual(mask_of(errors), 74)
        for k, observed in zip([1, 3, 6], errors, strict=True):
            expected = (raw[1, 39, k] - raw[1, 51, k])/SCALE
            self.assertEqual([observed["candidate_K"], observed["uniform_K"]], expected.tolist())
        self.assertLess(witness["maximum_error_K"], .01)
        self.assertGreater(abs(errors[0]["candidate_K"] - errors[2]["candidate_K"]), .004)

    def test_wrong_bytes_unresolved_final_and_duplicate_readings(self):
        with self.assertRaisesRegex(ValueError, "published"):
            replay["archived"](HERE/"foam_pu.json")
        for arg in ("1:probe_center:1", "3:probe_center:60", "1:rest_face:60"):
            self.invoke("--case", "0", "--take", arg, status=2)
        self.invoke("--case", "0", "--take", "1:probe_center:60", "1:probe_center:60", status=2)
        self.invoke("--take", "1:probe_center:60", status=2)
        self.invoke("--case", "132", status=2)
        self.invoke("--readings", "-", stdin='{"source":"a","source":"b"}', status=2)
        self.invoke("--offset-K", ".012", status=2)


if __name__ == "__main__":
    unittest.main(verbosity=2)

"""Independent block controls, attribution and score arithmetic for the angular sensitivity."""

import copy
import math
import statistics
import subprocess
import sys
import unittest
from pathlib import Path

import numpy as np
from scipy.integrate import quad
from scipy.interpolate import PchipInterpolator

sys.path.insert(0, str(Path(__file__).resolve().parent))
import exterior_gas as gas
import score
import window_orient as orient
import window_paths as paths
from study import read_json


class Switch(unittest.TestCase):
    def test_hard_core_and_every_boundary(self):
        x = np.array([[0.4, 1.8, 2.39999, 2.4, 2.7, 4.55, 5.1, 6.6999, 6.7, 19, 20]])
        knots = np.asarray([1.8, 2.4, 5.1, 6.7, 19])
        inputs = np.arange(9.0)[:, None] + knots
        splines = {"model": PchipInterpolator(knots, inputs, axis=1, extrapolate=False)}
        grid = np.arange(9.0)[:, None] + gas.R
        indices = {"C": 1, "I": 4, "P": 7}
        mats = {k: np.repeat(np.eye(9)[[i]], x.size, axis=0) for k, i in indices.items()}
        band, actions, deltas = orient.evaluate_slices(x, mats, 100, knots, splines, grid)
        np.testing.assert_array_equal(band, [[4, 4, 4, 0, 1, 2, 3, 3, 4, 4, 4]])
        for k, i in indices.items():
            expected = np.where(x < 1.8, np.inf, np.where(x >= 19, 0, (x + i) / 100))
            np.testing.assert_allclose(actions["model"][k], expected, atol=1e-14)
            np.testing.assert_allclose(deltas["linear"][k], np.where(band < 4, (x + i) / 100, 0))
            self.assertTrue(np.all(deltas["scaled"][k][band == 4] == 0))
        with self.assertRaises(ValueError):
            orient.evaluate_slices(-x, mats, 100, knots, splines, grid)

    def test_three_resolutions_and_signed_cancellation(self):
        g = np.random.default_rng(14)
        u = g.random((4, 64)) - 0.5
        u[0, 0] = u[2, 1] = np.inf
        band = g.integers(0, 5, size=u.shape)
        d = np.where(band == 4, 0, g.normal(size=u.shape) * 0.1)
        d[1] = 0
        d[1, [0, 16]] = (0.5, -0.5)
        band[1, [0, 16]] = (0, 2)
        w = np.array([-0.75, 1.2, 0.03, -0.07])
        actual, error = orient.measure(u, d, band, w)
        self.assertLess(error, 1e-13)
        slow = np.zeros_like(actual)
        for n, stride in enumerate((4, 2, 1)):
            for a, shift, label, weight in zip(u, d, band, w, strict=True):
                size = len(a[::stride])
                average, _ = quad(
                    lambda q, x, y: math.exp(-sum(x + q * y) / len(x)),
                    0,
                    1,
                    args=(a[::stride], shift[::stride]),
                )
                for i in range(0, len(a), stride):
                    if label[i] == 4:
                        continue
                    b = label[i]
                    path = weight * average * shift[i] / size
                    single = weight * (math.exp(-a[i]) - math.exp(-a[i] - shift[i])) / size
                    slow[0, n, b] += path
                    slow[1, n, b] += path - single
        np.testing.assert_allclose(actual, slow, rtol=0, atol=1e-14)
        for bad in (np.full_like(u, np.nan), np.full_like(u, -101), u[:, :-1]):
            with self.assertRaises(ValueError):
                orient.measure(bad, d, band, w)
        with self.assertRaises(ValueError):
            orient.measure(u, d + 1, band, w)

    def test_threshold_boundaries_and_exclusions(self):
        limits = {"SE": 3, "slices": 0.001}
        boundary = {"mean": -0.75, "SE": 0.25, "last": {"within": True}}
        stats = dict.fromkeys(("total", "outer_minus_inner"), boundary)
        shift = {"outer_minus_inner": {"mean": orient.SHIFT_LIMIT, "SE": 0}}
        for pair in ("CC", "PP"):
            self.assertEqual(orient.screens(100, "native", pair, stats, shift, limits), {})
        self.assertEqual(
            orient.screens(300, "native", "II", stats, shift, limits),
            {"negative_total": False, "ordering": False, "small_shift": True},
        )
        boundary["mean"] = -1
        self.assertTrue(orient.screens(300, "native", "IC", stats, shift, limits)["ordering"])
        self.assertFalse(orient.screens(300, "transfer", "IC", stats, shift, limits)["ordering"])
        boundary["last"]["within"] = False
        self.assertFalse(orient.screens(100, "transfer", "CI", stats, shift, limits)["ordering"])
        shift["outer_minus_inner"]["SE"] = 1e-15
        self.assertFalse(orient.screens(400, "native", "II", stats, shift, limits)["small_shift"])
        with self.assertRaises(ValueError):
            orient.totals([])

    def test_cli_requires_a_known_budget(self):
        for args in ([], ["--spent-s", "3600"]):
            p = subprocess.run(
                [sys.executable, "-IB", "-Werror", orient.__file__, *args],
                timeout=30,
                capture_output=True,
                check=False,
            )
            self.assertEqual((p.returncode, p.stdout), (2, b""))
            self.assertEqual(read_json(p.stderr)["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")


class Archive(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.record = score.load_diagnostic(orient.ARCHIVE)
        cls.raw = score.load_diagnostic(paths.RAW)
        cls.cases = [
            (r["T_K"], m, k, r[m][k], old["blocks"][m][k])
            for r, old in zip(cls.record["rows"], cls.raw["rows"], strict=True)
            for m in ("native", "transfer")
            for k in ("scaled", "linear")
        ]

    def test_presentation_detects_lost_controls(self):
        self.assertIs(orient.verify(self.record, self.raw), self.record)
        for problem in ("grant", "original", "replay", "imprecise", "control", "failed"):
            changed = copy.deepcopy(self.record)
            variants = changed["rows"][0]["native"]["scaled"]["variants"]
            if problem == "grant":
                changed["admitted"] = True
            if problem == "original":
                changed["original_quadrature_passed"] = True
            if problem == "replay":
                variants["II"]["blocks"][0][1][2][0] += 0.0001
            if problem == "imprecise":
                variants["CI"]["classical"]["independent_step"][0] = 0.01
            if problem == "control":
                variants["CC"]["blocks"][0][1][0][1] += 0.01
            if problem == "failed":
                changed["cosine_failures"]["CI"] = 0
            with self.subTest(problem=problem), self.assertRaises(ValueError):
                orient.verify(changed, self.raw)

    def test_quadrature_history_and_controls(self):
        self.assertEqual(len(self.cases), 24)
        self.assertFalse(self.record["passed"])
        self.assertFalse(self.record["original_quadrature_passed"])
        self.assertEqual(self.record["quadrature"], "polar")
        failures = dict.fromkeys(("CC", "CI", "IC", "II", "PP"), 0)
        for _, _, _, case, reference in self.cases:
            self.assertEqual(case["variants"].keys(), failures.keys())
            for key, row in case["variants"].items():
                study = row["classical"]
                for name in ("angle_step", "independent_step", "radial_step"):
                    for prefix in ("", "cosine_"):
                        if prefix and name == "independent_step":
                            continue
                        values = study[prefix + name]
                        if name == "radial_step" and key != "II":
                            self.assertIsNone(values)
                        else:
                            self.assertEqual(len(values), 4)
                            if not prefix:
                                self.assertLessEqual(max(map(abs, values)), 1e-8)
                steps = study["cosine_angle_step"] + (study["cosine_radial_step"] or [])
                self.assertEqual(study["cosine_passed"], max(map(abs, steps)) <= 1e-8)
                failures[key] += int(not study["cosine_passed"])
            for (direct, gap), old in zip(case["variants"]["CC"]["blocks"], reference, strict=True):
                np.testing.assert_allclose(direct[-1], old["direct"], rtol=0, atol=1e-10)
                np.testing.assert_allclose(gap, old["parts"][1], rtol=0, atol=1e-10)
        self.assertEqual(failures, self.record["cosine_failures"])
        self.assertTrue(sum(failures.values()))
        self.assertEqual(
            self.record["predicted_failure_pattern"], {k for k, n in failures.items() if n} == {"CI", "IC"}
        )

    def assert_paired(self, values, result):
        self.assertEqual(values.shape, (8, 3))
        final = values[:, 2].tolist()
        step = (values[:, 2] - values[:, 1]).tolist()
        for vector, key in ((final, result), (step, result["last"])):
            self.assertAlmostEqual(key["mean"], statistics.mean(vector), delta=1e-13)
            self.assertAlmostEqual(key["SE"], statistics.stdev(vector) / math.sqrt(8), delta=1e-13)
        return (
            statistics.mean(final),
            statistics.stdev(final) / math.sqrt(8),
            (abs(statistics.mean(step)) + 3 * statistics.stdev(step) / math.sqrt(8) <= 0.001),
        )

    def test_all_paired_contrasts_and_declared_screens(self):
        counts = {k: [0, 0] for k in ("negative_total", "ordering", "small_shift")}
        for t, model, _, case, _old in self.cases:
            variants = case["variants"]
            for kind, signs in (("total", [1, 1, 1, 1]), ("outer_minus_inner", [-1, 0, 1, 1])):
                estimates = {}
                direct = {}
                for k, v in variants.items():
                    x = np.asarray(v["blocks"])
                    estimates[k] = (x[:, 1] + v["classical"]["bands"]) @ signs
                    direct[k] = x[:, 0] @ signs
                interaction = estimates["II"] + estimates["CC"] - estimates["CI"] - estimates["IC"]
                self.assert_paired(interaction, case["interaction"][kind])
                for k, v in variants.items():
                    mu, se, stable = self.assert_paired(estimates[k], v["estimate"][kind])
                    diff, err, _ = self.assert_paired(estimates[k] - estimates["CC"], v["shift"][kind])
                    other = estimates["CC"] + (direct[k] - direct["CC"])
                    self.assert_paired(other, v["common_control"][kind])
                    offset, spread, _ = self.assert_paired(estimates[k] - other, v["difference"][kind])
                    self.assertEqual(kind in v["discrepancies"], abs(offset) > 3 * spread)
                    if k in ("CC", "PP"):
                        self.assertEqual(v["tests"], {})
                        continue
                    evaluate = {}
                    if kind == "total":
                        evaluate["negative_total"] = mu + 3 * se < 0 and stable
                    else:
                        if t in (100, 300, 400):
                            tail = t == 100 or (t == 300 and model == "native")
                            evaluate["ordering"] = (mu + 3 * se < 0 if tail else mu - 3 * se > 0) and stable
                        if k == "II":
                            evaluate["small_shift"] = abs(diff) + 3 * err <= 0.00025
                    for name, ok in evaluate.items():
                        self.assertEqual(v["tests"][name], ok)
                        counts[name][0] += int(ok)
                        counts[name][1] += 1
        self.assertEqual([v[1] for v in counts.values()], [72, 36, 24])
        self.assertEqual(
            self.record["tests"], {k: {"passed": p, "tested": n} for k, (p, n) in counts.items()}
        )
        self.assertEqual(self.record["screens_passed"], all(p == n for p, n in counts.values()))


if __name__ == "__main__":
    unittest.main()

"""Independent checks on compact radial mean shifts and paired hydrogen path errors."""

import copy
import math
import sys
import unittest
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import radial_mean as study
import score
from study import DomainError


class Radial(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.context = study.stretch_angles.inputs()
        cls.lock = study.protocol(cls.context)

    def test_geometry_and_area(self):
        for a, c, b in self.lock["shells_A"]:
            for fraction in (0.5, 1):
                shell = (a, c, b)
                x, w = np.polynomial.legendre.leggauss(4)
                lo, hi = c + fraction * (a - c), c + fraction * (b - c)
                y = study.profile([a - 1, lo, (lo + c) / 2, c, (c + hi) / 2, hi, b + 1], shell, fraction)
                np.testing.assert_allclose(y, [0, 0, 0.5, 1, 0.5, 0, 0], atol=1e-13)
                area = 0
                for l, h in ((lo, c), (c, hi)):
                    mid = (l + h) / 2
                    area += (h - l) / 2 * w @ study.profile(mid + x * (h - l) / 2, shell, fraction)
                self.assertAlmostEqual(area, (hi - lo) / 2, places=13)
        for fraction in (-1, 0, 2, float("nan")):
            self.assertRaises(DomainError, study.profile, 3.15, (2.7, 3.15, 3.32), fraction)

    def test_scalar_shift_for_every_cell_and_no_change_elsewhere(self):
        pot = study.Paired(self.context, self.lock, 5)
        r = np.tile([1.0, 2.53, 2.70, 2.90, 3.15, 3.32, 3.48, 3.74, 4.12, 4.65, 19.0], (9, 1))
        a, b, phi, _ = np.asarray(self.context.design["orientations"]).T
        u = np.column_stack((np.sqrt(1 - a**2), np.zeros(9), a))
        v = np.column_stack((np.sqrt(1 - b**2) * np.cos(phi), np.sqrt(1 - b**2) * np.sin(phi), b))
        axis = np.tile([0.0, 0.0, 1.0], (*r.shape, 1))
        axes = [np.broadcast_to(x[:, None, :], axis.shape) for x in (u, v)]
        field = pot.evaluate(r, pot.intervals(r), *axes, axis)
        for i, (name, surface) in enumerate(pot.surfaces.items()):
            if not isinstance(surface, study.Shifted):
                continue
            col = 2 if name.endswith("_rotating") else 1
            self.assertTrue(np.isposinf(field[:, 0, i]).all())
            np.testing.assert_array_equal(
                field[:, [1, 2, 5, 8, 9, 10], i], field[:, [1, 2, 5, 8, 9, 10], col]
            )
            np.testing.assert_allclose(
                field[:, 1:, i] - field[:, 1:, col], surface.delta(r[:, 1:]), rtol=0, atol=1e-12
            )
            np.testing.assert_allclose(surface.delta([3.15, 3.48]), surface.peaks, rtol=0, atol=1e-14)

    def test_zero_and_independent_classical_trace(self):
        pot = study.Paired(self.context, self.lock, 0)
        base = pot.surfaces["corrected"]
        zero = study.Shifted(base, [0, 0], 0.5)
        self.assertAlmostEqual(zero.classical(100), base.classical(100), places=10)
        self.assertEqual(zero.independent_delta(100), 0)
        for name in ("full_ground", "inner_rotating", "narrow_ground"):
            item = pot.surfaces[name]
            self.assertAlmostEqual(
                item.classical(100) - item.base.classical(100), item.independent_delta(100), places=10
            )


class Results(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.lock = score.load_diagnostic(study.LOCK)
        cls.archive = score.load_diagnostic(study.ARCHIVE)
        cls.rows = cls.archive["rows"]
        cls.prior = score.hydrogen_response()[2]

    def test_controls_and_every_pair(self):
        for row, old in zip(self.rows, self.prior["rows"], strict=True):
            self.assertEqual(row["seeds"], old["seeds"])
            values = {key: np.asarray(entries) for key, entries in row["blocks"].items()}
            for key in ("rotating", "corrected"):
                np.testing.assert_allclose(values[key], old["blocks"][key], rtol=0, atol=1e-10)
                self.assertAlmostEqual(row["classical"][key], old["classical"][key], delta=1e-10)
            self.assertEqual(len(row["quadrature_errors"]), 12)
            self.assertLessEqual(max(map(abs, row["quadrature_errors"].values())), 1e-9)
            for key, result in row["changes"].items():
                if key in self.lock["variants"]:
                    a, b = key, ""
                else:
                    a, b = {
                        "width": ("narrow", "full"),
                        "sparse_error": ("sparse", "full"),
                        "narrow_error": ("narrow_sparse", "narrow"),
                        "cross": ("full", "inner"),
                    }[key]

                def difference(variant, k, samples=values):
                    x = samples[variant + "_rotating"] if variant else samples["rotating"]
                    if k == "B2":
                        return x
                    return x - (samples[variant + "_ground"] if variant else samples["corrected"])

                for k, stat in result.items():
                    x = difference(a, k)
                    if k != "effect":
                        x = x - difference(b, k)
                    if key == "cross":
                        x -= difference("outer", k) - difference("", k)
                    mean = math.fsum(x[:, 2]) / 8
                    se = math.sqrt(math.fsum((z - mean) ** 2 for z in x[:, 2]) / 56)
                    self.assertAlmostEqual(stat["mean"], mean, places=13)
                    self.assertAlmostEqual(stat["SE"], se, places=13)
                    np.testing.assert_allclose(stat["slice_means"], x.mean(axis=0), rtol=0, atol=1e-13)
                    self.assertAlmostEqual(stat["last_step"]["mean"], mean - x[:, 1].mean(), places=13)

    def test_reject_changed_baseline_and_missing_channels(self):
        context = study.stretch_angles.inputs()
        pot = study.Paired(context, self.lock, 0)
        original = self.rows[0]
        prior = self.prior["rows"][0]
        classical = original["classical"].copy()
        blocks = {key: np.asarray(entries) for key, entries in original["blocks"].items()}
        for key in ("corrected", "rotating"):
            blocks[key][4, 1] += 0.01
            self.assertRaises(DomainError, study.summarize, self.lock, prior, pot, classical, blocks)
            blocks[key] = np.asarray(original["blocks"][key])
        for key in ("rotating", "sparse_ground"):
            changed = classical | {key: classical[key] + 0.01}
            self.assertRaises(DomainError, study.summarize, self.lock, prior, pot, changed, blocks)
        blocks["full_rotating"] = blocks["full_rotating"][:-1]
        self.assertRaises(DomainError, study.summarize, self.lock, prior, pot, classical, blocks)
        self.assertRaises(DomainError, study.summarize, self.lock, prior, pot, classical, {})

    def test_every_gate_can_fail(self):
        actual = study.assess(self.lock, self.rows)
        self.assertEqual(actual, self.archive["checks"])
        for key in self.lock["variants"]:
            rows = copy.deepcopy(self.rows)
            rows[0]["quantum"][key + "_rotating"]["mean"] = 0
            self.assertFalse(study.assess(self.lock, rows)["positive_100"][key])
            rows[-1]["changes"][key]["effect"]["mean"] = 0
            self.assertFalse(study.assess(self.lock, rows)["negative_400"][key])
        for key in actual["limits"]:
            for term in ("rotation", "B2"):
                rows = copy.deepcopy(self.rows)
                rows[2]["changes"][key][term]["SE"] = 1
                self.assertFalse(study.assess(self.lock, rows)["limits"][key][term][2])
                rows[3]["classical_changes"][key][term] = 10
                self.assertFalse(study.assess(self.lock, rows)["limits"][key][term][3])
        rows = copy.deepcopy(self.rows)
        rows[1]["quantum"]["full_ground"]["last_step"]["SE"] = 0.1
        self.assertFalse(study.assess(self.lock, rows)["slices"])
        rows[2]["seeds"].reverse()
        self.assertRaises(DomainError, study.assess, self.lock, rows)
        self.assertRaises(DomainError, study.assess, self.lock, self.rows[:-1])


if __name__ == "__main__":
    unittest.main()

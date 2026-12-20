"""Tests for held-out MP2 predictions, including cancellation and calibration isolation."""

import copy
import hashlib
import json
import math
import subprocess
import sys
import unittest
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import five_zeta
import five_zeta_check as study
import quintet_lock as plan
import score
import spin_range as spin
from study import DomainError


class Prediction(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.lock = five_zeta.protocol()
        _, _, _, _, cls.three, cls.four, cls.correction = plan.inputs()

    def test_known_series(self):
        r = np.arange(1, 27, dtype=float)
        limit = -np.arange(1, 10)[:, None] / r
        shift = np.arange(1, 10)[:, None] * np.sqrt(r)
        levels = [limit + shift / n**3 for n in (3, 4, 5)]
        np.testing.assert_allclose(plan.predict(*levels[:2]), levels[2], atol=1e-14)
        at = plan.cc.R.index(plan.ANCHOR)
        np.testing.assert_allclose(plan.predict(*levels[:2], levels[2][:, at]), levels[2], atol=1e-14)
        self.assertRaises(DomainError, plan.predict, limit, limit, np.ones(9))
        self.assertRaises(DomainError, plan.predict, *levels[:2], np.ones(8))
        self.assertRaises(DomainError, plan.predict, levels[0], levels[1][:, :25])
        self.assertRaises(DomainError, plan.predict, *levels[:2], np.full(9, np.nan))

    def test_no_held_out_input(self):
        # The withheld energies can be changed arbitrarily without moving the predictor.
        at = plan.cc.R.index(plan.ANCHOR)
        ratios = np.arange(1, 10)[:, None] / 15
        fifth = self.four + ratios * (self.four - self.three)
        before, stats = study.grid_comparison(self.three, self.four, fifth, self.correction, self.lock)
        np.testing.assert_allclose(before["nine"][1], before["five"][1], atol=1e-10)
        self.assertEqual(stats["nine"]["reserved"]["within"], 225)
        fifth[:, np.arange(26) != at] += 1e5
        after, stats = study.grid_comparison(self.three, self.four, fifth, self.correction, self.lock)
        for key in study.MODELS[:-1]:
            np.testing.assert_array_equal(before[key][1], after[key][1])
            self.assertEqual(stats[key]["reserved"]["within"], 0)
        self.assertEqual(stats["nine"]["all"]["within"], 9)

    def test_uncertainty_and_sign_boundary(self):
        self.assertTrue(study.assess(1.0, 1.0, 0.0625, 0.1875)["within"])
        self.assertFalse(study.assess(1.0, 1.0, 0.0625, 0.1874)["within"])
        self.assertFalse(study.assess(-0.01, 0.01, 0.0, 0.2)["within"])
        self.assertRaises(DomainError, study.assess, 1.0, 1.0, math.nan, 0.2)
        x = np.arange(8, dtype=float)
        row = study.contrasts({"positive": x + 0.125, "negative": x[::-1], "five": x}, True, self.lock)
        self.assertEqual(row["positive"]["paired_SE"], 0)
        self.assertTrue(row["positive"]["within"])
        self.assertEqual(row["negative"]["error"], 0)
        self.assertFalse(row["negative"]["within"])

    def test_numerical_lock(self):
        self.assertEqual(len(self.lock["orientations"]), 9)
        self.assertAlmostEqual(sum(r[3] for r in self.lock["orientations"]), 1)
        self.assertEqual(self.lock["r_A"], list(plan.cc.R))
        self.assertEqual(self.lock["MP2_forecast_K"], plan.predict(self.three, self.four).tolist())
        self.assertFalse(self.lock["admitted"] or self.lock["grants"] or self.lock["writes_to_chemdb"])


class Archive(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.lock = five_zeta.protocol()
        cls.full, cls.spin = score.hydrogen_extension()
        cls.raw, cls.anchors, cls.reduced = (
            score.load_diagnostic("H2." + key + ".json") for key in ("5z", "anchors", "reduced")
        )

    def test_metadata_and_order(self):
        for raw, small in [(self.raw, False), (self.anchors, True)]:
            for key, bad in [
                ("schema", "other"),
                ("basis", "aug-cc-pvqz"),
                ("workers", True),
                ("frozen_core_per_H", False),
                ("pyscf", "different"),
                ("r_A", [3.321]),
                ("methods", ["MP2"]),
                ("bond_A", 0.78),
                ("admitted", True),
                ("post_reveal", False),
                ("writes_to_chemdb", True),
                ("curves", raw["curves"][::-1]),
                ("lock_sha256", "0" * 64),
                ("peak_worker_MiB", float("inf")),
                ("elapsed_s", 0),
            ]:
                with self.subTest(anchors=small, key=key):
                    self.assertRaises(
                        DomainError, study.validate, {**raw, key: bad}, self.lock, anchors=small
                    )
            for v in [True, math.nan, -math.inf]:
                altered = copy.deepcopy(raw)
                altered["curves"][0]["energies_K"][0][1] = v
                self.assertRaises(DomainError, study.validate, altered, self.lock, anchors=small)
            for key in ["orientation", "energies_K"]:
                altered = copy.deepcopy(raw)
                altered["curves"][3][key].pop()
                self.assertRaises(DomainError, study.validate, altered, self.lock, anchors=small)
            altered = copy.deepcopy(raw)
            altered["curves"][5]["orientation"][3] *= 1.1
            self.assertRaises(DomainError, study.validate, altered, self.lock, anchors=small)
            self.assertRaises(DomainError, study.validate, raw, self.lock, anchors=not small)

    def test_cli_refuses_full_grid_for_sparse_run(self):
        result = subprocess.run(
            [
                sys.executable,
                "-IB",
                "-Werror",
                str(HERE / "five_zeta_check.py"),
                "--anchors",
                str(HERE / "diagnostics/H2.5z.json"),
            ],
            capture_output=True,
            check=False,
            timeout=30,
        )
        self.assertEqual(result.returncode, 2)
        self.assertEqual(result.stdout, b"")
        self.assertEqual(json.loads(result.stderr)["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")

    def test_isolated_prediction(self):
        direct = study.validate(self.raw, self.lock)
        anchors = study.validate(self.anchors, self.lock, anchors=True)[:, 0]
        np.testing.assert_array_equal(anchors, direct[:, self.lock["r_A"].index(plan.ANCHOR)])
        self.assertEqual(
            self.reduced["input_sha256"],
            hashlib.sha256((HERE / "diagnostics/H2.anchors.json").read_bytes()).hexdigest(),
        )
        _, _, _, _, three, four, _ = plan.inputs()
        estimate = plan.predict(three, four, anchors)
        np.testing.assert_array_equal(estimate, self.reduced["MP2_estimate_K"])
        np.testing.assert_array_equal(estimate - direct, self.full["energy"]["nine"]["signed_K"])
        for a, b in zip(self.reduced["rows"], self.full["rows"], strict=True):
            self.assertEqual(a["T_K"], b["T_K"])
            for key in ("quantum", "classical", "blocks"):
                self.assertEqual(a[key], b[key]["nine"])

    def test_unseen_energies(self):
        direct = study.validate(self.raw, self.lock)
        for key, count in [("QZ_dTZ", 218), ("inverse_cube", 221), ("nine", 225)]:
            record = self.full["energy"][key]
            reserved = np.array(self.lock["r_A"]) != 3.32
            errors = abs(np.asarray(record["signed_K"])[:, reserved])
            self.assertEqual(errors.size, 225)
            self.assertEqual((errors <= np.maximum(0.2, 0.1 * abs(direct[:, reserved]))).sum(), count)
            self.assertEqual(record["reserved"]["within"], count)
            self.assertEqual(sum(row["count"] for row in record["bands_reserved"]), 225)
            self.assertAlmostEqual(record["reserved"]["MAE_K"], errors.mean())

    def test_all_paired_changes(self):
        old = score.load_diagnostic("H2.correlation.json")
        for row, ref in zip(self.full["rows"], old["paired"], strict=True):
            blocks = {k: np.array(v) for k, v in row["blocks"].items()}
            np.testing.assert_array_equal(blocks["QZ_dTZ"], ref["blocks"]["QZ_dTZ"])
            q = blocks["QZ_dTZ"]
            blocks["scalar"] = q + plan.RATIO * (q - np.array(ref["blocks"]["TZ_direct"]))
            for key, change in row["quantum_error"].items():
                d = (blocks[key] - blocks["five"])[:, -1]
                self.assertAlmostEqual(change["error"], d.mean())
                self.assertAlmostEqual(change["paired_SE"], d.std(ddof=1) / math.sqrt(8))
                flip = blocks[key][:, -1].mean() * blocks["five"][:, -1].mean() < 0
                self.assertEqual(change["opposite_sign"], flip)
                self.assertEqual(
                    change["within"], not flip and abs(d.mean()) + 3 * change["paired_SE"] <= 0.2
                )
            for k, parts in row["classical_error_bands"].items():
                self.assertAlmostEqual(sum(parts["signed"]), row["classical_error"][k]["error"], places=8)
                self.assertTrue(
                    all(abs(a) <= b + 1e-10 for a, b in zip(parts["signed"], parts["absolute"], strict=True))
                )

    def test_extrema(self):
        self.assertEqual(spin.extrema([0, 2, 0]), {"min": 0, "max": 1, "at_min": 0, "at_max": 0.5})
        self.assertEqual(spin.extrema([1, -1, 1])["at_min"], 0.5)
        self.assertEqual(spin.extrema([0, 1, 2])["max"], 2)
        self.assertEqual(spin.extrema([-1, -1, -1])["min"], -1)
        self.assertRaises(DomainError, spin.extrema, [1, math.inf, 3])
        for v in [-0.1, 1.01, False, math.nan]:
            self.assertRaises(DomainError, spin.composition, v)

    def test_mixture_sensitivity(self):
        for row, ref in zip(self.spin["rows"], self.full["rows"], strict=True):
            pairs = np.array(row["blocks"])
            control = np.array(ref["blocks"]["five"])
            normal = (pairs[:, 0, :] + 6 * pairs[:, 1, :] + 9 * pairs[:, 2, :]) / 16
            np.testing.assert_allclose(normal, control, atol=1e-10, rtol=0)
            self.assertRaises(DomainError, spin.summarize, pairs[:-1], control)
            self.assertRaises(DomainError, spin.summarize, pairs, control + 0.01)
            x = np.linspace(0, 1, 101)
            curves = np.stack([(1 - x) ** 2, 2 * x * (1 - x), x * x], axis=1) @ pairs[:, :, -1].T
            self.assertLessEqual(curves.std(axis=1, ddof=1).max() / math.sqrt(8), row["max_SE"] + 1e-12)
            step = np.max(abs(pairs[:, :, -1].mean(0) - pairs[:, :, -2].mean(0)))
            padding = 3 * row["max_SE"] + step
            self.assertAlmostEqual(curves.mean(1).min() - padding, row["sensitivity"][0])
            self.assertAlmostEqual(curves.mean(1).max() + padding, row["sensitivity"][1])

    def test_partial_reference_and_boundary(self):
        low = self.spin["rows"][0]["sensitivity"][0]
        data = {"species": "H2", "B2_cm3_mol": [[100, low], [200, 0]]}
        result = score.spin_comparison(data)
        self.assertEqual(result["coverage"], [3, 6])
        self.assertTrue(result["rows"]["100"]["overlaps"])
        self.assertTrue(result["rows"]["150"]["interpolated"])
        self.assertFalse(result["rows"]["200"]["overlaps"])
        self.assertRaises(DomainError, score.spin_comparison, {**data, "species": "N2"})
        result = score.diagnostics(data)
        for key, val in self.full["rows"][2]["quantum"].items():
            self.assertEqual(result["5Z/rigid/" + key]["rows"]["200"]["error"], val["mean"])


if __name__ == "__main__":
    unittest.main()

"""Exercise the finite gas normalization and uncertainty with and without the archived simulations."""

import copy
import math
import sys
import unittest
from pathlib import Path

import numpy as np
from scipy.constants import Boltzmann, R

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import anchor
import crossing_check
import dilute
import explore
import score
from study import DomainError


class Normalization(unittest.TestCase):
    def test_partition_inverse(self):
        for length in (18.5, 21.5):
            for d in (0.0, 3.0, 5.7):
                control = dilute.partition_check(length, d)
                q = anchor.partition(length**3, control["exact_B2"], control["exact_B3"])
                np.testing.assert_allclose(q, control["Q_over_Vn"], atol=1e-14)
        for bad in ((1, 4, 0), (1, 0, 2), (0, 1, 2), (1, True, 1), (1, math.inf, 1)):
            self.assertRaises(DomainError, anchor.partition, *bad)

    def test_full_gas(self):
        # At zV=2 the first four weights are [1,2,3,2], followed by
        # vapor weight 4 and liquid weights 5 and 7. Corrupt the vacuum
        # and singleton, keeping the total over the first four constant.
        q = [1, 1, 0.75, 0.25]
        length, t = 10.0, 112.0
        for factor in (1.0, 0.25, 1.5):
            h = np.array([factor, 2 * factor, 6.0 - 3 * factor, 2, 4, 5, 7])
            for scale, tilt in ((1.0, 0.0), (40.0, -0.13), (0.1, 0.21)):
                x = scale * h * np.exp(tilt * np.arange(7))
                old = anchor.baseline(np.stack([x, np.zeros(7)]), 2 * math.exp(tilt) / 1000, t, length, 4)
                new = old["old"] + anchor.shift(old, q)
                g = h[:5] @ np.arange(5) / 12
                l = (5 * 5 + 6 * 7) / 12
                self.assertAlmostEqual(old["zV"], 2.0)
                self.assertAlmostEqual(new[0] / (Boltzmann * t * 1e27), math.log(12))
                self.assertAlmostEqual(new[1] / (R * t), math.log(12) * (1 / g - 1 / l))
                self.assertAlmostEqual(old["old"][0] / (Boltzmann * t * 1e27), math.log(12 / factor))

    def test_unobserved_count(self):
        for i in range(4):
            x = np.ones((2, 8))
            x[0, i] = 0
            self.assertRaises(DomainError, anchor.baseline, x, 0.01, 100, 10, 4)
        self.assertRaises(DomainError, anchor.baseline, np.ones((2, 8)), 0.01, 100, 10, 2)


class Archives(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.ref = score.load_diagnostic("crossing.json")
        cls.result = score.load_diagnostic("dilute.json")
        cls.data = score.load_diagnostic("anchor.json")

    def test_identity(self):
        for key, value in (
            ("crossing_sha256", "other"),
            ("numerical_agreement", False),
            ("interaction", {}),
            ("T_K", 100),
            ("cutoff_A", 10),
            ("B3_unit", "A6"),
        ):
            self.assertRaises(DomainError, anchor.clusters, {**self.result, key: value}, self.ref)
        for key, value in (("resolved", False), ("length_A", 21.5), ("split_after", 30)):
            self.assertRaises(DomainError, anchor.clusters, self.result, {**self.ref, key: value})
        bad = copy.deepcopy(self.result)
        bad["boxes"][0]["shells"][0]["replicate_B3"] = [0] * 16
        self.assertRaises(DomainError, anchor.clusters, bad, self.ref)
        bad = copy.deepcopy(self.result)
        bad["direct"]["replicates"][0][2] = 0
        self.assertRaises(DomainError, anchor.clusters, bad, self.ref)

    def test_pressure_from_log_partition(self):
        # Recompute ln Xi_g directly from probability mass, without an old pressure.
        x = self.data["activity_A3_inv"] * 18.5**3
        p = np.array(self.ref["unbiased_probability"])
        p *= (self.data["activity_A3_inv"] / self.ref["activity_A3_inv"]) ** np.arange(len(p))
        for m in self.data["methods"].values():
            known = sum(a * x**i for i, a in enumerate(m["Q_over_Vn"]))
            expected = math.log(known * p[:38].sum() / p[:4].sum())
            self.assertAlmostEqual(
                m["pressure_Pa"]["new"] / (Boltzmann * self.ref["T_K"] * 1e30 / 18.5**3), expected
            )
            for key in anchor.FIELDS:
                field = m[key]
                self.assertAlmostEqual(field["old"], self.ref["secondary"][key]["prediction"])
                self.assertAlmostEqual(field["new"] - field["old"], field["paired_shift"])
                self.assertAlmostEqual(
                    field["se"],
                    math.hypot(max(field["stream_se"], field["batch_se"]), field["integration_se"]),
                )

    def test_independent_paired_se(self):
        _, samples, _ = crossing_check.sample_blocks((HERE / "diagnostics" / "N2.crossing.json").read_bytes())
        total = samples.sum(axis=(0, 1))
        for method in self.data["methods"].values():
            errors = []
            for width in (32, 4):
                changes = []
                for stream in samples:
                    for start in range(0, len(stream), width):
                        keep = total - stream[start : start + width].sum(axis=0)
                        row = anchor.baseline(keep, self.ref["activity_A3_inv"], self.ref["T_K"], 18.5, 37)
                        changes.append(anchor.shift(row, method["Q_over_Vn"]))
                errors.append(np.std(changes, axis=0) * math.sqrt(len(changes) - 1))
            for i, key in enumerate(anchor.FIELDS):
                field = method[key]
                se = math.hypot(max(e[i] for e in errors), field["integration_se"])
                self.assertAlmostEqual(field["paired_se"], se)
                self.assertNotAlmostEqual(field["paired_se"], math.hypot(field["old_se"], field["se"]))

    def test_explorer_mapping(self):
        data = explore.dilute_series()
        self.assertEqual(data["pressure"], [self.data["methods"][k]["pressure_Pa"] for k in ("A", "B")])
        self.assertEqual([box["L"] for box in data["boxes"]], [18.5, 21.5])
        for box, source in zip(data["boxes"], self.result["boxes"], strict=True):
            self.assertEqual(box["values"], [source["periodic_A"], source["periodic_B"]])
            self.assertEqual(box["shifts"], [source["shift_A"], source["shift_B"]])

    def test_replay(self):
        self.assertEqual(anchor.diagnose(), self.data)
        self.assertEqual(self.data["colour"], "Estimated")
        self.assertTrue(self.data["precision_gain"])
        self.assertTrue(
            self.data["finite_boxes_only"] and self.data["numerical_only"] and self.data["post_reveal"]
        )
        self.assertFalse(self.data["admitted"] or self.data["grants"] or self.data["writes_to_chemdb"])
        for m in self.data["methods"].values():
            self.assertLess(m["pressure_Pa"]["se_ratio"], 0.8)
            self.assertTrue(m["pressure_Pa"]["consistent"])


if __name__ == "__main__":
    unittest.main()

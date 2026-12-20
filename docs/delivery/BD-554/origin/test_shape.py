"""Distinguish translation from reshaping without depending on nitrogen values."""

import math
import sys
import unittest
from pathlib import Path

import numpy as np
from scipy.constants import R

sys.path.insert(0, str(Path(__file__).resolve().parent))
import score
import shape
from study import DomainError


class Sensitivity(unittest.TestCase):
    def test_rigid_shift_vs_shape(self):
        # A pure exponential tilt translates every inverse by exactly -RTs.
        h = np.zeros(18)
        h[[1, 2, 12, 17]] = [1, 4, 2, 1]
        ref = shape.endpoints(h, 7, 100)
        shifted = shape.endpoints(h * np.exp(0.012 * np.arange(len(h))), 7, 100)
        np.testing.assert_allclose(shifted[:3] - ref[:3], -R * 100 * 0.012, atol=1e-8)
        self.assertAlmostEqual(ref[3], shifted[3])
        h[17] *= 2
        self.assertNotAlmostEqual(ref[3], shape.endpoints(h, 7, 100)[3])

    def test_fixed_phase_offset(self):
        # In a two-count law, changing only the odds cannot change the span.
        for factor in (0.8, 3.2):
            h = np.zeros(20)
            h[0], h[19] = 1, factor
            row = shape.endpoints(h, 10, 100)
            self.assertAlmostEqual(row[1], -R * 100 * math.log(factor) / 19)
            self.assertAlmostEqual(row[3], R * 100 * math.log(81) / 19)

    def test_archive_replay_and_pairing(self):
        study = shape.diagnose()
        self.assertEqual(study, score.load_diagnostic("shape.json"))
        self.assertTrue(study["post_reveal"] and study["exploratory"])
        self.assertFalse(study["relaxation_resolved"] or study["admitted"] or study["grants"])
        for key, n in (("bridge", 6), ("drift", 12)):
            case = study[key]
            self.assertEqual(len(case["by_stream"]), n)
            self.assertEqual(case["seed_parity_by_pair"], [[1, 0]] * (n // 2))
            self.assertEqual(case["late_minus_early"]["units"], n)
            pairs = np.array(case["start_width_by_half_J_mol"])
            full = np.array([r["width_J_mol"] for r in case["by_stream"]])
            np.testing.assert_allclose(case["width_by_start_pair_J_mol"], full[1::2] - full[::2])
            self.assertAlmostEqual(
                case["start_interaction_late_minus_early"]["mean"]["width_J_mol"],
                np.mean(pairs[:, 1] - pairs[:, 0]),
            )
            a, b = case["se"]["lower_J_mol"], case["se"]["upper_J_mol"]
            expected = a * a + b * b - 2 * a * b * case["endpoint_correlation"]
            self.assertAlmostEqual(expected, case["se"]["width_J_mol"] ** 2)
        self.assertAlmostEqual(
            study["bridge"]["estimate"]["width_J_mol"],
            score.load_diagnostic("rounding.json")["boxes"][1]["width_J_mol"],
        )

    def test_missing_or_odd_pairs(self):
        for n, b in ((3, 4), (6, 3), (6, 4)):
            hist = np.zeros((n, b, 20))
            hist[:, :, 0] = 1
            hist[1:, :, 19] = 2
            self.assertRaises(DomainError, shape.sensitivity, hist, 8, 100)


if __name__ == "__main__":
    unittest.main()

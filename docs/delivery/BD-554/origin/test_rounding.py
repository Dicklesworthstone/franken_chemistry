"""Analytic, numerical and archival checks for finite-size rounding."""

import json
import math
import subprocess
import sys
import unittest
from pathlib import Path

import numpy as np
from scipy.constants import R

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import rounding
import score
from study import DomainError


class Rounding(unittest.TestCase):
    def test_exact_width_and_volume_scaling(self):
        # Two masses with an arbitrary offset. Doubling their separation halves the width.
        rows = []
        for gap in (5, 10):
            h = np.zeros(gap + 3)
            h[2], h[-1] = 2, 1
            r = rounding.summarize(h, 2, 1, 102, [1.0, 1.02])
            self.assertAlmostEqual(r["z50"], 2 ** (1 / gap))
            self.assertAlmostEqual(r["width_J_mol"], R * 102 * math.log(81) / gap)
            self.assertAlmostEqual(r["width_minus_tangent_J_mol"], 0)
            self.assertAlmostEqual(r["gap_molecules"], gap)
            self.assertAlmostEqual(r["liquid"][1], 1.02**gap / (2 + 1.02**gap))
            rows.append(r)
        self.assertAlmostEqual(rounding.ratio(*rows, 2), 1)

    def test_finite_width_curve(self):
        # Counts 2 and 3 put the 10% endpoint outside the solver's local log bracket.
        self.assertRaises(DomainError, rounding.summarize, np.array([1.0, 0, 1, 1]), 1, 1, 91, [1.0])
        # Double the count scale and check z⁴ + z⁶ = odds independently.
        row = rounding.summarize(np.array([1.0, 0, 0, 0, 1, 0, 1]), 1, 1, 91, [1.0])
        for key, odds in (("z10", 1 / 9), ("z50", 1), ("z90", 9)):
            z = row[key]
            self.assertAlmostEqual(z**4 + z**6, odds)
        self.assertAlmostEqual(row["gap_molecules"], 4 + 2 * row["z50"] ** 2 / (1 + row["z50"] ** 2))
        self.assertGreater(abs(row["width_minus_tangent_J_mol"]), 0.01)

    def test_covariance_of_endpoints(self):
        # Changing the relative two-state amplitude moves both endpoints but leaves their log span fixed.
        hist = np.zeros((6, 32, 6))
        hist[:, :, 0] = 1
        hist[:, :, 5] = np.arange(1, 7)[:, None]
        row, _ = rounding.series(hist, 0, 1, 100, [1.0])
        self.assertGreater(row["se"]["z10"], 0)
        self.assertGreater(row["se"]["z90"], 0)
        self.assertLess(row["se"]["width_J_mol"], 1e-8)

    def test_replay_shares_and_targets(self):
        out = rounding.compare()
        self.assertEqual(out, score.load_diagnostic("rounding.json"))
        self.assertEqual(out["colour"], "Estimated")
        self.assertTrue(out["post_reveal"] and out["finite_boxes_only"] and out["numerical_only"])
        self.assertFalse(out["grants"] or out["admitted"] or out["writes_to_chemdb"])
        for i, name in enumerate(("crossing.json", "bridge-score.json")):
            old = score.load_diagnostic(name)
            targets = (
                score.load_diagnostic("crossing-response.json")["targets"]
                if i == 0
                else old["exploratory_targets"]
            )
            box = out["boxes"][i]
            for key, ref in zip(("z10", "z50", "z90"), targets, strict=True):
                self.assertAlmostEqual(box[key], ref["activity_A3_inv"], places=14)
                self.assertAlmostEqual(box["se"][key], ref["SE"]["activity_A3_inv"], places=14)
            for j, a in enumerate(out["activity_A3_inv"]):
                weights = [
                    v * (a / old["activity_A3_inv"]) ** n for n, v in enumerate(old["unbiased_probability"])
                ]
                expected = math.fsum(weights[old["split_after"] + 1 :]) / math.fsum(weights)
                self.assertAlmostEqual(box["liquid"][j], expected, places=12)
                self.assertGreater(box["se"]["liquid"][j], 0)
        self.assertLess(out["large_minus_small"][0], 0)
        self.assertGreater(out["large_minus_small"][-1], 0)
        self.assertGreater(out["scaled_width_ratio_se"], 0)

    def test_refuse_invalid_domains(self):
        for target in ([], [True], [math.inf], [0.000692], [0.000718]):
            self.assertRaises(DomainError, rounding.compare, target)
        for h in ([0, 1], [1, -1], [1, math.nan], [1, 0]):
            self.assertRaises(DomainError, rounding.at_activity, np.array(h), 0, 1.0, 1.0)

    def test_cli(self):
        def run(a):
            return subprocess.run(
                [sys.executable, "-IB", "-Werror", HERE / "rounding.py", "--activity", a],
                capture_output=True,
                check=False,
                timeout=60,
            )

        valid = run("0.0007051")
        self.assertEqual(valid.returncode, 0, valid.stderr)
        self.assertEqual(json.loads(valid.stdout)["activity_A3_inv"], [0.0007051])
        invalid = run("0.001")
        self.assertEqual(invalid.returncode, 2)
        self.assertEqual(invalid.stdout, b"")
        self.assertIn("FCHEM-RUNG-OUT-OF-DOMAIN", invalid.stderr.decode())


if __name__ == "__main__":
    unittest.main()

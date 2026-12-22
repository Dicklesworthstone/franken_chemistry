"""Check the conditional input study and replay a proposal without running electronic jobs."""

import copy
import json
import math
import random
import subprocess
import sys
import unittest
from itertools import product
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import explore
import exterior
import exterior_angles
import exterior_gas as gas
import exterior_inputs
import exterior_precision as proposal
import score
from study import DomainError


class Precision(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.design = score.load_diagnostic(proposal.ARCHIVE)
        cls.plan = exterior.protocol()
        cls.raw = score.load_diagnostic(exterior.RAW)
        cls.gas = score.load_diagnostic(gas.ARCHIVE)

    def test_exclusive_inputs_and_all_32768_numerical_corners(self):
        radii = self.gas["radii_A"]
        field = np.asarray(self.gas["D_K"])
        corners = np.asarray(list(product((-1, 1), repeat=12)))
        weights = np.asarray(self.plan["orientations"])[:, 3]
        pivots = np.array([1, 4, 7])
        held = field[:, radii.index(6.7)]
        twists = field[:, radii.index(3.32)] + 0.001 * corners[:, 3:]
        differences = twists - np.repeat(twists[:, pivots], 3, axis=1)
        rows = self.design["leverage"]["scenarios"]
        angles = score.load_diagnostic(exterior_angles.ARCHIVE)
        rules = np.asarray(angles["weights"][1:]).T
        joint = proposal.angular_leverage(self.plan, self.design["leverage"], angles)
        self.assertEqual(len(rows), 8)
        sets = {tuple(row["repeat_poses"]) for row in rows}
        self.assertEqual(
            sets,
            {
                tuple(i for i, keep in zip((2, 5, 8), bits, strict=True) if keep)
                for bits in product((0, 1), repeat=3)
            },
        )
        high = {}
        robust = []
        for row, mixed in zip(rows, joint, strict=True):
            repeat = row["repeat_poses"]
            widths = [0.00002 if i in repeat else 0.001 for i in (2, 5, 8)]
            anchors = field[pivots, radii.index(4.55)] + corners[:, :3] * widths
            predicted = np.repeat(anchors, 3, axis=1) * (4.55 / 6.7) ** 6 + differences * (3.32 / 6.7) ** 6
            low = float(np.min((predicted - (held + 0.00002)) @ weights) * 6.7**6)
            upper = float(np.max((predicted - (held - 0.00002)) @ weights) * 6.7**6)
            self.assertAlmostEqual(low, row["low"], delta=1e-10)
            self.assertAlmostEqual(upper, row["high"], delta=1e-10)
            self.assertIs(row["below_limit"], upper < -30)
            self.assertAlmostEqual(-30 - upper, row["margin_to_cutoff"], delta=1e-10)
            high[tuple(repeat)] = upper
            # The same corner must apply to every pose that shares an input.
            # Exhaust the 4096 corners independently on all 15 angular vertices.
            extrema = (predicted - held) @ rules * 6.7**6
            lower = float(np.min(extrema)) - 0.00002 * 6.7**6
            higher = float(np.max(extrema)) + 0.00002 * 6.7**6
            self.assertAlmostEqual(mixed["low"], lower, delta=1e-10)
            self.assertAlmostEqual(mixed["high"], higher, delta=1e-10)
            self.assertIs(mixed["below_limit"], higher < -30)
            if higher < -30:
                robust.append(repeat)
                shift = np.repeat([mixed["contact_K"] if p in repeat else 0 for p in (2, 5, 8)], 3)
                moved = (predicted + shift * (4.55 / 6.7) ** 6 - (held - 0.00002)) @ rules
                self.assertAlmostEqual(float(moved.max()) * 6.7**6, -30, delta=1e-10)
            else:
                self.assertIsNone(mixed["contact_K"])
        self.assertEqual(robust, [[2, 5], [2, 5, 8]])
        tests = self.design["leverage"]["tests"]
        self.assertIs(tests["pose_5_most_leverage"], high[5,] < min(high[2,], high[8,]))
        self.assertIs(tests["single_insufficient"], min(high[p,] for p in (2, 5, 8)) >= -30)
        self.assertIs(tests["poses_2_and_5_sufficient"], high[2, 5] < -30)

    def test_all_proposals_without_target_values(self):
        plan = self.design["proposed"]
        seen = self.gas["radii_A"]
        self.assertEqual(plan["previously_exposed"], {"r_A": 4.55, "poses": [2, 5, 8]})
        self.assertTrue({3.64, 7.7}.isdisjoint(seen))
        self.assertEqual([plan["well_A"], plan["tail_A"]], [3.64, 7.7])
        self.assertEqual(plan["limits"], self.plan["limits"])
        self.assertEqual([r["pose"] for r in plan["predictions"]], list(range(1, 10)))
        altered = copy.deepcopy(self.gas)
        for row, values in zip(plan["predictions"], altered["D_K"], strict=True):
            # 3.64 is the arithmetic midpoint, so the two raw weights are both one half.
            left, right = (values[seen.index(r)] for r in (3.32, 3.96))
            expected = (left * (3.32 / 3.64) ** 7 + right * (3.96 / 3.64) ** 7) / 2
            self.assertAlmostEqual(row["linear_well_K"], (left + right) / 2, delta=1e-14)
            self.assertAlmostEqual(row["well_K"], expected, delta=1e-14)
            self.assertAlmostEqual(row["tail_K"] * 7.70**6, values[-1] * 6.70**6, delta=1e-10)
            for i, r in enumerate(seen):
                if r not in (3.32, 3.96, 6.7):
                    values[i] = 123.0
        self.assertEqual(plan["predictions"], proposal.predictions(altered))
        altered["radii_A"][-1] = 7.7
        self.assertRaises(DomainError, proposal.predictions, altered)

    def test_recompute_time_distribution_and_stress(self):
        totals = {}
        for row in self.raw["rows"]:
            mode, pose, radius = row["job"]
            key = (mode in ("tight", "dz_tight"), pose, radius)
            totals[key] = totals.get(key, 0) + row["wall_s"]
        normal = [v for k, v in totals.items() if not k[0]]
        tighter = [v for k, v in totals.items() if k[0]]
        self.assertEqual((len(normal), len(tighter)), (39, 7))
        costs = self.design["budget"]
        fixed = 120 + self.raw["elapsed_s"] - math.fsum(totals.values())
        rng = random.Random(554670)
        runs = []
        for _ in range(10000):
            main = sum(normal[rng.randrange(39)] for _ in range(21))
            repeats = sum(tighter[rng.randrange(7)] for _ in range(9))
            runs.append(main + repeats + fixed)
        percentiles = np.percentile(runs, [10, 50, 90], method="inverted_cdf")
        np.testing.assert_allclose(
            percentiles, [costs["quantiles_s"][k] for k in ("p10", "p50", "p90")], atol=1e-10, rtol=0
        )
        stress = fixed + 21 * max(normal) + 9 * max(tighter)
        self.assertAlmostEqual(stress, costs["observed_max_stress_s"], delta=1e-10)
        self.assertEqual((costs["jobs"], costs["fragments"]), (60, 180))
        self.assertIs(
            costs["fits_observed_stress"],
            stress < 1600 and max(r["peak_MiB"] for r in self.raw["rows"]) < 13000,
        )
        bad = copy.deepcopy(self.raw)
        bad["rows"][0]["wall_s"] = -1
        self.assertRaises(DomainError, proposal.estimate, bad, self.plan)
        bad["rows"].pop()
        self.assertRaises(DomainError, proposal.estimate, bad, self.plan)

    def test_explorer_refuses_rescoring_changed_sources_and_substituted_intervals(self):
        study = score.load_diagnostic(exterior.SCORE)
        inputs = score.load_diagnostic(exterior_inputs.ARCHIVE)
        args = self.plan, study, inputs
        self.assertEqual(explore.precision_series(self.design, *args), self.design["leverage"])
        for key, value in (
            ("dry_only", False),
            ("executed", True),
            ("grants", ["predict"]),
            ("original_forecast_passed", True),
            ("sources", inputs["sources"]),
        ):
            with self.subTest(field=key):
                self.assertRaises(DomainError, explore.precision_series, {**self.design, key: value}, *args)
        changed = copy.deepcopy(self.design)
        changed["leverage"]["scenarios"][1]["high"] = -31
        self.assertRaises(DomainError, explore.precision_series, changed, *args)
        self.assertRaises(DomainError, explore.precision_series, self.design, *args[:2], {"groups": []})
        angles = score.load_diagnostic(exterior_angles.ARCHIVE)
        design = self.design["leverage"]
        self.assertRaises(DomainError, proposal.angular_leverage, self.plan, changed["leverage"], angles)
        missing = {**design, "scenarios": design["scenarios"][:-1]}
        self.assertRaises(DomainError, proposal.angular_leverage, self.plan, missing, angles)
        bad = copy.deepcopy(angles)
        # Still normalized and nonnegative, but weight moved between tilt groups.
        bad["weights"][1] = bad["weights"][0].copy()
        bad["weights"][1][0] -= 0.01
        bad["weights"][1][3] += 0.01
        self.assertRaises(DomainError, proposal.angular_leverage, self.plan, design, bad)

    def test_only_a_dry_estimate_and_no_solver_arguments(self):
        self.assertEqual(self.design, proposal.evaluate())
        self.assertTrue(self.design["post_reveal"] and self.design["dry_only"])
        self.assertFalse(
            self.design["executed"] or self.design["admitted"] or self.design["writes_to_chemdb"]
        )
        self.assertFalse(self.design["original_forecast_passed"])
        self.assertEqual(self.design["grants"], [])
        result = subprocess.run(
            [sys.executable, "-IB", "-Werror", HERE / "exterior_precision.py", "--output"],
            check=False,
            capture_output=True,
            timeout=30,
        )
        self.assertEqual(result.returncode, 2)
        self.assertEqual(result.stdout, b"")
        detail = json.loads(result.stderr)
        self.assertEqual(detail["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
        self.assertIn("without a solver", detail["fix"])


if __name__ == "__main__":
    unittest.main()

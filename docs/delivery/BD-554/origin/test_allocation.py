"""Balanced assignment, randomization and power checks without drawing nitrogen trajectories."""

import hashlib
import json
import math
import sys
import unittest
from pathlib import Path

import numpy as np
from scipy.constants import R

sys.path.insert(0, str(Path(__file__).resolve().parent))
import allocation as plan
import score
from study import DomainError


class Balanced(unittest.TestCase):
    def test_exfat_metadata_and_hidden_diagnostics(self):
        metadata = bytes.fromhex("00051607 00020000") + b"Mac OS X        " + bytes(4072)
        self.assertEqual(plan.archived_seeds("._run.json", metadata), set())
        for filename in ("._run.json", ".pilot.json", "run.json"):
            self.assertEqual(plan.archived_seeds(filename, b'[{"seed":17},{"run":{"seed":23}}]'), {17, 23})
            for malformed in (b"{", b'{"seed":1,"seed":2}', b'{"seed":NaN}', metadata[:6]):
                self.assertRaises((ValueError, DomainError), plan.archived_seeds, filename, malformed)
        self.assertRaises(ValueError, plan.archived_seeds, "run.json", metadata)

    def test_original_inventory_stays_fixed_and_later_seeds_remain_visible(self):
        original, current = plan.scan_exposures()
        data = json.dumps(sorted(original), separators=(",", ":")).encode()
        self.assertEqual(
            hashlib.sha256(data).hexdigest(),
            "b22c387195771d1ec5ccfb23f59d4e529e336ce4ec04543a8c463c99eecad67a",
        )
        self.assertEqual(len(original), 4119)
        self.assertTrue(original <= current)
        self.assertIn(554670, current - original)
        self.assertTrue(current.isdisjoint(plan.SEEDS))

    def test_later_reuse_and_equal_count_substitutions_are_refused(self):
        folder = Path(__file__).resolve().parent / "diagnostics"
        records = {name: (folder / name).read_bytes() for name in plan.ORIGINAL}
        original, baseline = plan.exposure_sets(records.items())
        self.assertEqual(original, baseline)
        extra = {**records, ".later.json": b'[{"seed":554670}]'}
        self.assertEqual(plan.exposure_sets(extra.items()), (original, original | {554670}))
        for seed in (*plan.SEEDS, True, 1.0, None, "17", [], {}):
            blob = json.dumps({"jobs": [{"seed": seed}]}).encode()
            with self.subTest(seed=seed):
                self.assertRaises(DomainError, plan.exposure_sets, [("later.json", blob), *records.items()])
        self.assertRaises(DomainError, plan.exposure_sets, [*records.items(), ("allocation.json", b"{}")])
        # A duplicate source can disappear without changing the set of seeds.
        removed = records.pop("bridge-score.json")
        kept = set().union(*(plan.archived_seeds(k, v) for k, v in records.items()))
        self.assertEqual(kept, original)
        self.assertRaises(DomainError, plan.exposure_sets, records.items())
        changed = {**records, "bridge-score.json": removed + b" "}
        self.assertRaises(DomainError, plan.exposure_sets, changed.items())

    def test_design_excludes_exposures_and_never_extends_the_run(self):
        row = plan.design()
        self.assertEqual(row, score.load_diagnostic("allocation.json"))
        self.assertTrue(row["design_only"] and row["insufficient_power"])
        self.assertFalse(row["sampling_authorized"] or row["admitted"] or row["grants"])
        self.assertEqual(row["budget"], score.load_diagnostic("drift-lock.json")["budget"])
        jobs = row["jobs"]
        self.assertTrue(plan.exposed().isdisjoint(j["seed"] for j in jobs))
        for k in (0, 1):
            for start in (10, 140):
                self.assertEqual(sum(j["initial"] == start and j["seed"] % 2 == k for j in jobs), 3)
        for f in row["forecasts"]:
            self.assertAlmostEqual(plan.power_bound(f["margin"] / f["sd_ceiling_before_precision"]), 0.8)
            self.assertLess(f["power_before_precision"], 0.8)

    def test_sharp_null_exact_size(self):
        labels = plan.allocations(plan.SEEDS)
        self.assertEqual(len(set(map(tuple, labels))), 400)
        for k in (0, 1):
            self.assertTrue(np.all(labels[:, k::2].sum(axis=1) == 0))
        # Distinct fixed outcomes, no modeled distribution. Enumerate all possible
        # observed assignments under the sharp null including the precision check.
        y = np.repeat((np.arange(12)[:, None] * 0.001), 6, axis=1)
        count = sum(plan.contrast(y, i)[0]["outcome"] == "shift" for i in range(400))
        self.assertEqual(count, 2)
        self.assertAlmostEqual(count / 400, plan.power_bound(0))
        self.assertGreater(plan.power_bound(8), 0.99999)
        self.assertRaises(DomainError, plan.allocations, (1,) * 12)
        self.assertRaises(DomainError, plan.contrast, y, 400)
        self.assertRaises(DomainError, plan.power_bound, math.inf)

    def test_seed_and_initial_effects(self):
        parity = np.array(plan.SEEDS) % 2
        sign = plan.allocations(plan.SEEDS)[plan.DRAW]
        seed_only = np.repeat(parity[:, None], 6, axis=1).astype(float)
        for result in plan.contrast(seed_only):
            self.assertEqual(result["effect"], 0)
            self.assertEqual(result["as_extreme"], 400)
            self.assertEqual(result["outcome"], "inconclusive")
        y = seed_only + 0.15 * sign[:, None] + 0.001 * np.arange(12)[:, None]
        for row in plan.contrast(y):
            self.assertEqual(row["outcome"], "shift")
            self.assertEqual(row["as_extreme"], 2)
            self.assertAlmostEqual(row["effect"], y[sign == 1, 0].mean() - y[sign == -1, 0].mean())
        # An extreme rank alone must not override the uncertainty limit.
        self.assertEqual(plan.contrast(y * 1000)[0]["outcome"], "inconclusive")

    def test_half_interaction_and_fixed_width(self):
        hist = np.zeros((12, 28, 21))
        signs = plan.allocations(plan.SEEDS)[plan.DRAW]
        hist[:, :, 0] = hist[:, :, 20] = 1
        hist[:, 14:, 20] *= np.exp(0.15 * signs[:, None])
        rows = plan.measures(hist, 9, 100)
        np.testing.assert_allclose(rows[:, 2], R * 100 * math.log(81) / 20)
        np.testing.assert_allclose(rows[:, 3], 0.15 * signs)
        np.testing.assert_allclose(rows[:, 4], -0.15 * signs * R * 100 / 20)
        np.testing.assert_allclose(rows[:, 5], 0, atol=1e-8)
        self.assertAlmostEqual(plan.contrast(rows)[3]["effect"], 0.30)
        hist[5, :14, 0] = 0
        self.assertRaises(DomainError, plan.measures, hist, 9, 100)


if __name__ == "__main__":
    unittest.main()

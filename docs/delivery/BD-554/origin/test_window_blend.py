"""Verify the mixed interpolation controls and decisions without using the plotting code."""

import copy
import math
import statistics
import subprocess
import sys
import unittest
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import exterior_gas as gas
import window_blend as blend
import window_panels as panels
from study import DomainError, read_json

LIMITS = {"SE": 3, "slices": 0.001}


def evaluate(z):
    return blend.bounds(z, np.zeros((8, 2)), np.zeros((8, 2, 8, 72)), np.zeros((8, 2)), LIMITS)


class Rules(unittest.TestCase):
    def test_masks_including_core_and_outside(self):
        rng = np.random.default_rng(2141)
        r = rng.uniform(1.2, 9, (25, 64))
        r[0, :8] = gas.R
        cells = rng.integers(0, 9, r.shape)
        w = rng.normal(size=25)
        u = rng.uniform(-0.4, 2, r.shape)
        u[r < 1.8] = np.inf
        grid = rng.uniform(-2, 1, (9, 8))
        err = rng.uniform(0, 0.01, (9, 8))
        trace = panels.path(panels.Panels(r, cells, 100, grid, err), u, w)
        oracle = blend.independent(u, w, blend.probes(r, cells, 100, grid, err))
        np.testing.assert_allclose(oracle, trace.probes, rtol=0, atol=1e-13)
        trace.verify()

    def test_separation_needs_margin_and_step(self):
        z = np.full((8, 3, 128), 0.002)
        self.assertEqual(evaluate(z)["fixed"]["status"], "inner")
        z[:, 1, 91] += 0.0012
        self.assertEqual(evaluate(z)["fixed"]["status"], "unresolved")
        z[:, :, 91] = -0.002
        b = evaluate(z)
        self.assertEqual(b["fixed"]["status"], "opposite_vertices")
        self.assertEqual(b["fixed"]["tail"], 1)
        z[:, :, 91] = 0
        self.assertEqual(evaluate(z)["fixed"]["unresolved"], 1)
        self.assertRaises(DomainError, evaluate, z[:7])

    def test_shared_slope_and_conservative_error(self):
        g = np.zeros((8, 2, 8, 72))
        g[:, :, 1, 0] = 0.0011
        g[:, :, 2, 0] = -0.0011
        z = np.full((8, 3, 128), -0.001)
        b = blend.bounds(z, np.zeros((8, 2)), g, np.zeros((8, 2)), LIMITS)
        self.assertEqual(b["fixed"]["status"], "tail")
        self.assertEqual(b["joint"]["status"], "unresolved")
        self.assertLess(b["joint"]["step"], 1e-10)
        self.assertEqual(b["node_cost"][3], 0)
        self.assertGreater(b["node_cost"][2], 0.001)
        self.assertEqual(b["joint"]["unresolved"], 64)
        # Uncertainty that differs by seed must also affect the possible SE.
        g[::2, :, :, :] *= -1
        a = blend.bounds(z, np.zeros((8, 2)), g, np.zeros((8, 2)), LIMITS)
        self.assertAlmostEqual(a["node_cost"][2], 3 * 0.0011 / np.sqrt(7))
        self.assertRaises(DomainError, blend.bounds, z, -np.ones((8, 2)), g, np.zeros((8, 2)), LIMITS)

    def test_two_sided_dominance(self):
        for sign in (-1, 1):
            z = np.full((8, 3, 128), 0.1)
            z[:, :, 64] = -0.1
            z[:, :, 8] = 0.1 + sign * 0.2
            tests = blend.tests(300, "transfer", z, evaluate(z), LIMITS)
            self.assertTrue(tests["last_gap"]["passed"])
            self.assertEqual([v["passed"] for v in tests["dominates"]], [True] * 3 + [False, True, True])


class Archive(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.record = blend.archived()

    def test_all_registered_contrasts_from_blocks(self):
        def step(z):
            x = z[:, 2] - z[:, 1]
            return abs(statistics.mean(x)) + 3 * statistics.stdev(x) / math.sqrt(8)

        def negative(z):
            x = z[:, 2]
            return statistics.mean(x) + 3 * statistics.stdev(x) / math.sqrt(8) < 0 and step(z) <= 0.001

        counts = {"uniform": [], "last_gap": [], "dominates": []}
        for r in self.record["rows"]:
            for model in ("native", "transfer"):
                data = r[model]
                z = np.array(data["raw"]["blocks"])
                env = data["envelope"]
                tests = data["tests"]
                t = r["T_K"]
                last = z[:, :, 64] - z[:, :, 0]
                for i, d in enumerate(tests["dominates"]):
                    other = z[:, :, 2**i] - z[:, :, 0]
                    result = negative(last + other) and negative(last - other)
                    self.assertEqual(d["passed"], result)
                    counts["dominates"].append(result)
                if t == 300 and model == "transfer":
                    counts["last_gap"].append(negative(z[:, :, 64]))
                    self.assertEqual(tests["last_gap"]["passed"], counts["last_gap"][-1])
                elif t != 250:
                    sign = 1 if t == 400 else -1
                    margins = []
                    steps = []
                    for v in range(128):
                        x = z[:, 2, v]
                        margins.append(sign * statistics.mean(x) - 3 * statistics.stdev(x) / math.sqrt(8))
                        steps.append(step(z[:, :, v]))
                    ok = min(margins) > env["chord_cost"] and max(steps) + env["chord_step_cost"] <= 0.001
                    counts["uniform"].append(ok)
                    self.assertEqual(tests["uniform"], ok)
                else:
                    self.assertEqual(set(tests), {"dominates"})
        self.assertEqual([len(v) for v in counts.values()], [9, 1, 72])
        for k, outcomes in counts.items():
            self.assertEqual(self.record["tests"][k], {"tested": len(outcomes), "passed": sum(outcomes)})
        self.assertFalse(self.record["passed"])
        self.assertEqual(counts["last_gap"], [False])

    def test_uncertainty_charges_and_rank_witnesses(self):
        def penalty(e):
            return statistics.mean(e) + 3 * math.sqrt(sum(v * v for v in e) / 56)

        for r in self.record["rows"]:
            for model in ("native", "transfer"):
                item = r[model]
                env = item["envelope"]
                raw = item["raw"]
                blocks = np.array(raw["blocks"])
                raw_chord = np.array(raw["chord"])
                g = np.array(raw["gradient"])
                rem = np.array(raw["remainder"])
                self.assertAlmostEqual(env["chord_cost"], penalty(raw_chord[:, 1]) + 1e-12, places=15)
                self.assertAlmostEqual(
                    env["chord_step_cost"], penalty(raw_chord.sum(axis=1)) + 1e-12, places=15
                )
                for index, k in enumerate(("node_cost", "node_step_cost")):
                    matrix = g[:, 1] if index == 0 else g[:, 1] - g[:, 0]
                    residual = penalty(rem[:, 1] if index == 0 else rem.sum(axis=1))
                    for mask in range(128):
                        # Sum the active increments before computing the spread *per node*.
                        active = [0] + [j + 1 for j in range(7) if mask & (1 << j)]
                        combined = matrix[:, active].sum(axis=1)
                        loss = np.sum(
                            abs(combined.mean(axis=0)) + 3 * combined.std(axis=0, ddof=1) / math.sqrt(8)
                        )
                        self.assertAlmostEqual(env[k][mask], loss + residual, places=13)
                counts = []
                for mask in range(128):
                    x = blocks[:, 2, mask]
                    mean = statistics.mean(x)
                    se = statistics.stdev(x) / math.sqrt(8)
                    self.assertAlmostEqual(mean, env["mean"][mask], places=13)
                    self.assertAlmostEqual(se, env["SE"][mask], places=13)
                    if env["step"][mask] + env["node_step_cost"][mask] + 1e-12 > 0.001:
                        counts.append(0)
                        continue
                    threshold = 3 * se + env["node_cost"][mask] + 1e-12
                    counts.append(1 if mean > threshold else -1 if mean < -threshold else 0)
                joint = env["joint"]
                self.assertEqual(
                    [joint[key] for key in ("inner", "tail", "unresolved")],
                    [counts.count(i) for i in (1, -1, 0)],
                )
                if model == "transfer" and r["T_K"] == 250:
                    self.assertEqual((counts[1], counts[64], joint["status"]), (1, -1, "opposite_vertices"))
                if model == "transfer" and r["T_K"] == 300:
                    self.assertEqual((counts[64], counts[96], joint["status"]), (0, 0, "unresolved"))

    def test_reject_changed_probes_and_decisions(self):
        copy_record = copy.deepcopy(self.record)
        row = copy_record["rows"][4]["transfer"]
        raw = row["raw"]
        for obj, k, val in [
            (copy_record, "passed", True),
            (row["tests"]["last_gap"], "passed", True),
            (raw["blocks"][1][2], 127, 0.01),
            (raw["probes"][4][1], 3, -0.1),
            (raw["gradient"][2][1][0], 3, 0.002),
            (raw["chord"][7], 1, -0.1),
            (raw, "probe_error", 0.002),
        ]:
            old = obj[k]
            obj[k] = val
            self.assertRaises(DomainError, blend.verify, copy_record)
            obj[k] = old

    def test_valid_budget_is_required(self):
        for args in ([], ["--spent-s", "3600"], ["--spent-s", "-1"]):
            command = [sys.executable, "-IB", "-Werror", blend.__file__, *args]
            reply = subprocess.run(command, capture_output=True, timeout=25, check=False)
            self.assertEqual(reply.returncode, 2)
            self.assertEqual(reply.stdout, b"")
            self.assertEqual(read_json(reply.stderr)["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")


if __name__ == "__main__":
    unittest.main()

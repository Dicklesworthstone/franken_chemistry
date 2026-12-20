"""Independent finite sums, a deliberately wrong phase weight and trajectory replay."""

import copy
import hashlib
import json
import math
import subprocess
import sys
import unittest
from pathlib import Path

import numpy as np
from scipy.constants import Boltzmann, R

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import crossing
import crossing_check as test
import crossing_response
import dense
import explore
import grand
import isobar
import repeat_grand
import score
import size_windows
from study import DomainError, read_json

DATA = HERE / "diagnostics"


class FiniteLaws(unittest.TestCase):
    def test_exact_inverse_and_slope(self):
        # Two supported counts, with weights 2 and 1. The odds scale as z^5.
        p = np.array([0.0, 2.0, 0.0, 0.0, 0.0, 0.0, 1.0])
        for target in (0.1, 0.35, 0.5, 0.9):
            row = crossing_response.response(p, target, 0.002, 95.0, 3)
            s = math.log(2 * target / (1 - target)) / 5
            self.assertAlmostEqual(row["activity_A3_inv"], 0.002 * math.exp(s))
            self.assertAlmostEqual(row["delta_mu_J_mol"], 95 * R * s)
            self.assertAlmostEqual(row["d_probability_d_log_activity"], 5 * target * (1 - target))
        for bad in (0, 0.099, 0.901, 1, True, np.nan, None):
            self.assertRaises(DomainError, crossing_response.response, p, bad, 0.002, 95.0, 3)

    def test_known_partition(self):
        # At z*=2/V, Z(N)=[1,2,3,1,5] and both restricted sums equal 6.
        p = np.array([1.0, 2.0, 3.0, 1.0, 5.0])
        n = np.arange(len(p))
        u = np.array([0.0, 0.0, -45.0, -70.0, -125.0])
        t, L = 111.0, 5.0
        zstar = 2 / L**3
        for shift in (-0.48, 0.0, 0.39):
            z = zstar * math.exp(-shift)
            samples = []
            for bias in (np.zeros(5), np.array([1.0, -3.0, 2.0, -2.0, 0.5])):
                h = p * np.exp(bias - n * shift)
                samples.append(test.undo(h / h.sum(), u * h / h.sum(), bias))
            out = test.coexistence(sum(samples), z, t, L, 2)
            self.assertAlmostEqual(out["activity_A3_inv"], zstar, places=13)
            self.assertAlmostEqual(out["pressure_Pa"] / (Boltzmann * t * 1e30 / L**3), math.log(6), places=12)
            self.assertAlmostEqual(out["low_mol_L"] * L**3 / (1000 * test.fluid.MOLAR), 8 / 6)
            self.assertAlmostEqual(out["high_mol_L"] * L**3 / (1000 * test.fluid.MOLAR), 23 / 6)
            expected = R * (-135 / 8 + 695 / 23 + t * math.log(6) * (6 / 8 - 6 / 23))
            self.assertAlmostEqual(out["enthalpy_gap_J_mol"], expected, places=8)

    def test_relative_offset_invisible_within_each_phase(self):
        p = np.array([1.0, 2.0, 3.0, 1.0, 5.0])
        for change in (-1.2, 0.0, 0.9):
            shifted = p.copy()
            shifted[3:] *= math.exp(change)
            for sel in (slice(0, 3), slice(3, None)):
                np.testing.assert_allclose(p[sel] / p[sel].sum(), shifted[sel] / shifted[sel].sum())
            self.assertAlmostEqual(test.log_ratio(shifted, 2), change)
            self.assertEqual(abs(test.log_ratio(shifted, 2)) > test.LIMIT, change != 0)

    def test_cannot_normalize_without_support(self):
        self.assertRaises(DomainError, test.log_ratio, np.array([1.0, 1.0, 0.0]), 1)
        data = np.array([[0.0, 0.0, 1.0, 2.0], [0.0, 0.0, 0.0, 0.0]])
        self.assertRaises(DomainError, test.coexistence, data, 0.001, 100, 5, 2)

    def test_biased_grand_poisson(self):
        header, grid = crossing.protocol()
        grid = {**grid, "knots": [0, 2.2], "polynomials": [[[0, 0, 0, 0]]] * 24}
        job = {
            **header["jobs"][0],
            "upper": 5,
            "initial": 1,
            "length": 5,
            "activity": 2 / 125,
            "warmup": 100,
            "steps": 2000,
            "proposals": 12,
            "blocks": 8,
            "seed": 831,
        }
        bias = [0, 0, 0, math.log(4), math.log(4), math.log(4)]
        (row,) = grand.simulate(grid, [job], crossing={"bias": bias, "vapor": 1, "liquid": 4})
        counts = np.sum([b["counts"] for b in row["records"]], axis=0)
        self.assertTrue(all(b["hits"] and not any(b["energySums"]) for b in row["records"]))
        corrected = test.undo(counts, np.zeros(len(counts)), bias)[0]
        p = np.array([2**n / math.factorial(n) for n in range(6)])
        np.testing.assert_allclose(corrected / corrected.sum(), p / p.sum(), atol=0.02, rtol=0)
        self.assertAlmostEqual(test.log_ratio(counts, 2) - test.log_ratio(corrected, 2), math.log(4))

    def test_coverage_requires_both_motion_and_visits(self):
        rows = [{"round_trips": 20, "min_core_visits": 100} for _ in range(6)]
        self.assertTrue(all(test.coverage(rows).values()))
        for key, value in (("round_trips", 4), ("min_core_visits", 99)):
            bad = copy.deepcopy(rows)
            bad[0][key] = value
            self.assertFalse(all(test.coverage(bad).values()))
        self.assertFalse(test.coverage(rows[:4])["trips_total"])

    def test_schedule(self):
        header, _ = crossing.protocol()
        plan = list(size_windows.cases())
        extended, canonical = dense.protocol(plan)
        previous = [j["seed"] for _, jobs, _, _ in plan for j in jobs]
        previous.extend(
            j["seed"]
            for header in (grand.protocol(plan), repeat_grand.protocol(plan), extended)
            for j in header["jobs"]
        )
        previous.extend(j["seed"] for batch in canonical for j in batch)
        new = {j["seed"] for j in header["jobs"]}
        self.assertEqual(len(new), 6)
        self.assertFalse(new.intersection(previous))
        self.assertEqual(
            [(j["tilt"], j["initial"]) for j in header["jobs"]],
            [(a, n) for a in (0.5, 1.5, 2.5) for n in (6, 89)],
        )
        ref, se, box = test.reference(header["jobs"][0]["activity"])
        self.assertLess(abs(ref), 1e-9)
        self.assertGreater(se, 0)
        self.assertEqual(box["primary"]["split_after"], 37)


class Crossings(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.blob = (DATA / "N2.crossing.json").read_bytes()
        cls.raw = read_json(cls.blob)
        cls.header, cls.grid = crossing.protocol()

    def test_archive(self):
        r = test.compare(self.blob)
        self.assertEqual(r, score.load_diagnostic("crossing.json"))
        self.assertEqual(r["input_sha256"], hashlib.sha256(self.blob).hexdigest())
        self.assertTrue(r["post_reveal"] and r["finite_boxes_only"] and r["numerical_only"])
        self.assertFalse(r["admitted"] or r["grants"] or r["writes_to_chemdb"])
        self.assertEqual(r["production_sweeps"], 3840000)
        self.assertEqual(r["resolved"], all(r["gates"].values()))
        self.assertEqual(r["round_trips"], sum(s["round_trips"] for s in r["streams"]))
        self.assertEqual(len(r["streams"]), 6)
        for s in r["streams"]:
            self.assertEqual(s["round_trips"], min(s["vapor_to_liquid"], s["liquid_to_vapor"]))
            self.assertEqual(sum(s["visits"]), 640000)
        if not r["resolved"]:
            self.assertIn("refusal", r)
            self.assertNotIn("within", r)
            return
        self.assertLessEqual(r["SE"], 0.2)
        self.assertEqual(r["SE"], max(r["SE_batch"], r["SE_stream"]))
        self.assertEqual(r["within"], abs(r["difference"]) <= 0.5)
        self.assertAlmostEqual(r["log_ratio"], test.log_ratio(np.array(r["unbiased_probability"])))
        self.assertEqual(set(r["secondary"]), set(isobar.LIMITS))
        for k, comparison in r["secondary"].items():
            self.assertAlmostEqual(comparison["relative_limit"], isobar.LIMITS[k])
            self.assertGreater(comparison["SE_difference"], comparison["exchange_SE"])

    def test_mutations(self):
        for key in ("tilt", "activity", "initial", "seed"):
            bad = copy.deepcopy(self.raw)
            bad["jobs"][0][key] += 1
            self.assertRaises(DomainError, test.compare, json.dumps(bad).encode())
        bad = copy.deepcopy(self.raw)
        bad["bias_designs"][1]["bias"][37] += 0.001
        self.assertRaises(DomainError, test.compare, json.dumps(bad).encode())
        job = self.header["jobs"][0]
        for key, v in (
            ("hits", "VV"),
            ("hits", "X"),
            ("energySums", []),
            ("mean_U_K", 0.0),
            ("added", 10**8),
        ):
            row = copy.deepcopy(self.raw["rows"][0])
            row["records"][0][key] = v
            self.assertRaises(DomainError, test.validate, row, job)
        self.assertRaises(DomainError, test.compare, b'{"rows":[],"rows":[]}')

    def test_immobile_stream_cannot_be_hidden_by_other_runs(self):
        # A consistent count ledger with one trapped stream must fail the
        # movement and overlap gates, even though the pooled trip count passes.
        stuck = copy.deepcopy(self.raw)
        for b in stuck["rows"][0]["records"]:
            counts = [0] * 128
            counts[1] = 20000
            b.update(
                start=1,
                end=1,
                added=0,
                removed=0,
                moved=0,
                counts=counts,
                mean_U_K=0,
                drift_K=0,
                hits="V",
                energySums=[0] * 128,
            )
        r = test.compare(json.dumps(stuck).encode())
        self.assertTrue(r["gates"]["trips_total"])
        self.assertFalse(r["gates"]["trips_each"] or r["gates"]["count_overlap"] or r["resolved"])
        self.assertEqual(r["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
        self.assertTrue(r["fix"])
        for key in ("within", "unbiased_probability", "secondary"):
            self.assertNotIn(key, r)

    def test_probability_targets(self):
        result = crossing_response.query(crossing_response.TARGETS)
        self.assertEqual(result, score.load_diagnostic("crossing-response.json"))
        self.assertTrue(result["exploratory"] and result["finite_boxes_only"] and result["numerical_only"])
        self.assertFalse(result["admitted"] or result["grants"] or result["writes_to_chemdb"])
        graph = explore.crossing_series()
        self.assertEqual(graph["targets"], result["targets"])
        p = np.array(graph["probability"])

        def mass(s):
            x = p * np.exp(s * np.arange(len(p)))
            return x[38:].sum() / x.sum()

        for row in result["targets"]:
            s = math.log(row["activity_A3_inv"] / result["reference_activity_A3_inv"])
            self.assertAlmostEqual(mass(s), row["probability"], places=10)
            eps = 1e-6
            slope = (mass(s + eps) - mass(s - eps)) / (2 * eps)
            self.assertAlmostEqual(slope, row["d_probability_d_log_activity"], places=6)
            self.assertTrue(all(sigma > 0 for sigma in row["SE"].values()))
        half = score.load_diagnostic("crossing.json")["secondary"]["activity_A3_inv"]
        self.assertAlmostEqual(result["targets"][1]["activity_A3_inv"], half["prediction"], places=13)
        self.assertAlmostEqual(result["targets"][1]["SE"]["activity_A3_inv"], half["exchange_SE"], places=13)

    def test_analysis_cli_refuses_unrelated_data(self):
        result = subprocess.run(
            [sys.executable, "-IB", "-Werror", HERE / "crossing_check.py", DATA / "N2.grand.json"],
            capture_output=True,
            timeout=20,
            check=False,
        )
        self.assertEqual(result.returncode, 2)
        self.assertFalse(result.stdout)
        self.assertEqual(read_json(result.stderr)["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")

    def test_fresh_crossing(self):
        job = {**self.header["jobs"][0], "blocks": 2}
        (sample,) = grand.simulate(self.grid, [job], crossing=crossing.design(job["tilt"]))
        for actual, old in zip(sample["records"], self.raw["rows"][0]["records"][:2], strict=True):
            for key in ("start", "end", "added", "removed", "moved", "hits", "counts"):
                self.assertEqual(actual[key], old[key])
            np.testing.assert_allclose(actual["energySums"], old["energySums"], rtol=1e-11, atol=1e-8)


if __name__ == "__main__":
    unittest.main()

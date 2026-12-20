"""Finite-law controls, counterexamples and replay for the larger interphase test."""

import copy
import hashlib
import math
import sys
import unittest
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import bridge
import bridge_check as analysis
import bridge_lock as plan
import crossing_check as exchange
import explore
import score
import windows
from study import DomainError


class Finite(unittest.TestCase):
    def test_nonzero_fixed_activity_odds(self):
        # Fixed-N transition probabilities giving a finite ideal gas, N=0..199.
        n = np.arange(200)
        a = windows.PARAMS["activity"] * plan.L**3
        means = np.zeros((200, 2))
        means[:-1, 0] = np.minimum(1, a / n[1:])
        means[1:, 1] = np.minimum(1, n[1:] / a)
        for x in (40, 60, 100):
            ratio, logw = plan.fixed(means, x / plan.L**3)
            law = [math.exp(i * math.log(x) - math.lgamma(i + 1)) for i in range(200)]
            self.assertAlmostEqual(ratio, math.log(math.fsum(law[60:]) / math.fsum(law[:60])), places=11)
            np.testing.assert_allclose(logw, np.log(law), rtol=0, atol=2e-12)
        self.assertRaises(DomainError, plan.fixed, means[:199], 0.01)

    def test_weight_error_survives_flattening(self):
        # A biased simulator sampling the wrong liquid weight cannot recover the
        # forecast merely by undoing the exact bias built from that forecast.
        spec = score.load_diagnostic("bridge-lock.json")
        bias = np.array(spec["crossing"]["bias"])
        p = np.array(spec["reference_probability"])
        for delta in (-1.0, 0, 1.1):
            law = p.copy()
            law[60:] *= math.exp(delta)
            raw = law * np.exp(bias)
            energy = np.arange(len(raw)) ** 2
            y = exchange.undo(raw, raw * energy, bias)
            np.testing.assert_allclose(y[0], law)
            np.testing.assert_allclose(y[1], law * energy)
            self.assertAlmostEqual(exchange.log_ratio(y[0], 59), spec["reference_log_ratio"] + delta)

    def test_absolute_pressure_ignores_liquid(self):
        # Truncated ideal vapor with zV=2 and arbitrary liquid mass.
        lock = copy.deepcopy(score.load_diagnostic("bridge-lock.json"))
        volume = plan.L**3
        lock["activity_A3_inv"] = 2 / volume
        scale = analysis.fluid.PA_PER_K_A3 * lock["T_K"] / volume
        gas = [2**n / math.factorial(n) for n in range(60)]
        expected = math.log(sum(gas)) * scale
        lock["pressure_Pa"] = expected
        for liquid in (0.1, 1e8):
            hist = np.array(gas + [liquid] * 140)
            offsets = np.zeros_like(hist)
            offsets[7] = 1e-4
            groups = [[hist - offsets, hist + offsets]] * 2
            draws = {key: np.zeros((4, 2)) for key in ("A", "B")}
            r = analysis.pressure(lock, hist, groups, draws)
            self.assertTrue(r["resolved"] and r["within"])
            for row in r["methods"].values():
                self.assertAlmostEqual(row["pressure_Pa"], expected)
            # Identical deletion estimates cannot certify precision.
            bad = analysis.pressure(lock, hist, [[hist, hist]] * 2, draws)
            self.assertFalse(bad["resolved"])
            self.assertNotIn("methods", bad)

    def test_group_deletions(self):
        x = np.arange(6 * 32, dtype=float).reshape(6, 32, 1)
        groups = exchange.omissions(x)
        self.assertEqual(list(map(len, groups)), [6, 48])
        errors = analysis.estimate(lambda h: float(h[0]), groups)
        a = x.sum(axis=1).ravel()
        b = x.reshape(48, 4).sum(axis=1)
        for key, totals in (("stream_se", a), ("batch_se", b)):
            expected = math.sqrt(sum((totals - totals.mean()) ** 2) * (len(totals) - 1) / len(totals))
            self.assertAlmostEqual(errors[key], expected)
        self.assertEqual(errors["se"], max(errors["stream_se"], errors["batch_se"]))

    def test_frozen_design(self):
        header, _, lock = bridge.protocol()
        self.assertEqual(lock, score.load_diagnostic("bridge-lock.json"))
        self.assertEqual(len({j["seed"] for j in header["jobs"]}), 6)
        self.assertEqual([j["initial"] for j in header["jobs"]], [10, 140] * 3)
        self.assertEqual(lock["cost"]["proposals"], 570240000)
        self.assertEqual(lock["split_after"], 59)
        p = lock["reference_probability"]
        self.assertAlmostEqual(sum(p), 1)
        self.assertAlmostEqual(math.log(sum(p[60:]) / sum(p[:60])), lock["reference_log_ratio"])
        self.assertGreater(lock["reference_se"], 0)
        self.assertGreater(abs(lock["reference_log_ratio"]), 0.1)
        self.assertEqual(lock["pressure_Pa"], score.load_diagnostic("vapor-lock.json")["pressure_Pa"])
        self.assertEqual(
            lock["equal_mass"],
            {
                key: score.load_diagnostic("size.json")["cases"][-1]["large"]["primary"][key]
                for key in lock["limits"]["equal_mass_relative"]
            },
        )


class Archive(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.header, _, cls.lock = bridge.protocol()
        cls.raw = score.load_diagnostic("N2.bridge.json")
        cls.result = score.load_diagnostic("bridge-score.json")

    def test_replay(self):
        result = analysis.diagnose()
        self.assertEqual(result, self.result)
        blob = (HERE / "diagnostics/N2.bridge.json").read_bytes()
        self.assertEqual(hashlib.sha256(blob).hexdigest(), result["input_sha256"])
        self.assertFalse(result["grants"] or result["admitted"] or result["writes_to_chemdb"])
        self.assertTrue(result["numerical_only"] and result["finite_boxes_only"] and result["post_reveal"])
        self.assertEqual(result["colour"], "Estimated")
        self.assertEqual(result["resolved"], all(result["gates"].values()))
        self.assertEqual(result["production_sweeps"], 3840000)
        self.assertEqual(result["round_trips"], sum(s["round_trips"] for s in result["streams"]))
        for stream in result["streams"]:
            self.assertEqual(sum(stream["visits"]), 640000)
            self.assertEqual(stream["round_trips"], min(stream["vapor_to_liquid"], stream["liquid_to_vapor"]))

    def test_altered_ledger(self):
        for field, value in (("hits", "VV"), ("energySums", []), ("added", 10**9), ("drift_K", 0.01)):
            bad = copy.deepcopy(self.raw)
            bad["rows"][0]["records"][0][field] = value
            self.assertRaises(DomainError, analysis.compare, bad, self.header, self.lock)

    def test_wrong_protocol(self):
        for key in ("lower", "upper", "activity", "temperature", "seed"):
            bad = copy.deepcopy(self.raw)
            bad["jobs"][0][key] += 1
            self.assertRaises(DomainError, analysis.compare, bad, self.header, self.lock)
        bad = copy.deepcopy(self.raw)
        bad["crossing"]["bias"][59] += 0.01
        self.assertRaises(DomainError, analysis.compare, bad, self.header, self.lock)
        self.assertRaises(
            DomainError, analysis.compare, {**self.raw, "rows": self.raw["rows"][:-1]}, self.header, self.lock
        )

    def test_one_stuck_seed(self):
        bad = copy.deepcopy(self.raw)
        for b in bad["rows"][0]["records"]:
            b.update(
                start=0,
                end=0,
                added=0,
                removed=0,
                moved=0,
                counts=[20000] + [0] * 199,
                energySums=[0] * 200,
                hits="V",
                mean_U_K=0,
                drift_K=0,
            )
        result = analysis.compare(bad, self.header, self.lock)
        self.assertFalse(result["resolved"] or result["gates"]["trips_each"])
        self.assertEqual(result["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
        for key in ("within", "pressure", "unbiased_probability", "equal_mass"):
            self.assertNotIn(key, result)

    def test_pressure_requires_low_counts_independently(self):
        # Move observed vacuum visits to singletons (also zero energy) in
        # one stream. Do not change the number of sweeps or phase visits.
        bad = copy.deepcopy(self.raw)
        for b in bad["rows"][0]["records"]:
            if b["end"] == 0:
                continue
            b["counts"][1] += b["counts"][0]
            b["counts"][0] = 0
            b["energySums"][1] += b["energySums"][0]
            b["energySums"][0] = 0
        result = analysis.compare(bad, self.header, self.lock)
        self.assertTrue(result["resolved"])
        self.assertEqual(result["pressure"]["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
        self.assertNotIn("methods", result["pressure"])
        self.assertNotIn("equal_mass", result)

    def test_missed_prediction_is_distinct_from_inadequate_sampling(self):
        scenario = copy.deepcopy(self.lock)
        scenario["reference_log_ratio"] += 1.0
        result = analysis.compare(self.raw, self.header, scenario)
        self.assertTrue(result["resolved"])
        self.assertFalse(result["within"])
        self.assertNotIn("refusal", result)

    def test_direct_sum(self):
        r = self.result
        view = explore.bridge_series()
        self.assertEqual(view["resolved"], r["resolved"])
        if not r["resolved"]:
            self.assertNotIn("probability", view)
            self.assertIn("refusal", r)
            return
        b = self.lock["crossing"]["bias"]
        h = [sum(s["visits"][n] for s in r["streams"]) * math.exp(-v) for n, v in enumerate(b)]
        self.assertAlmostEqual(r["log_ratio"], math.log(math.fsum(h[60:]) / math.fsum(h[:60])))
        self.assertAlmostEqual(r["liquid_probability"], math.fsum(h[60:]) / math.fsum(h))
        self.assertAlmostEqual(r["liquid_probability"] + r["vapor_probability"], 1)
        self.assertEqual(view["probability"], r["unbiased_probability"])
        self.assertEqual(view["reference"], self.lock["reference_probability"])
        self.assertEqual(r["within"], abs(r["difference"]) <= min(0.5, 3 * r["difference_se"]))
        for target in view["targets"]:
            z = target["activity_A3_inv"] / self.lock["activity_A3_inv"]
            shifted = [v * z**n for n, v in enumerate(h)]
            self.assertAlmostEqual(target["probability"], sum(shifted[60:]) / sum(shifted))
        if r["pressure"]["resolved"]:
            methods = r["pressure"]["methods"]
            scale = analysis.fluid.PA_PER_K_A3 * r["T_K"] / plan.L**3
            x = self.lock["activity_A3_inv"] * plan.L**3
            self.assertAlmostEqual(
                methods["S01"]["pressure_Pa"], scale * math.log(sum(h[:60]) * (1 + x) / sum(h[:2]))
            )
            for key in ("S03_A", "S03_B"):
                self.assertAlmostEqual(
                    methods[key]["pressure_Pa"] - methods["S01"]["pressure_Pa"],
                    methods[key]["paired_shift_Pa"],
                )
            self.assertAlmostEqual(
                view["targets"][1]["activity_A3_inv"],
                r["equal_mass"]["activity_A3_inv"]["prediction"],
                places=13,
            )


if __name__ == "__main__":
    unittest.main()

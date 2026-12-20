"""Exact and adversarial controls for the paired time test."""

import copy
import math
import sys
import unittest
from pathlib import Path

import numpy as np
from scipy.integrate import quad
from scipy.stats import norm, t

sys.path.insert(0, str(Path(__file__).resolve().parent))
import drift
import drift_check as dc
import drift_lock as plan
import score
from study import DomainError


class Design(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.header, _, cls.lock = drift.protocol()
        cls.goal = cls.lock["goal"]

    def test_exposure_schedule_and_cost(self):
        jobs = self.header["jobs"]
        self.assertEqual(len({j["seed"] for j in jobs}), 12)
        self.assertEqual(self.lock["budget"]["production"], 6720000)
        self.assertEqual(self.lock["budget"]["proposals"], 1140480000)
        self.assertEqual([j["initial"] for j in jobs], [10, 140] * 6)
        self.assertTrue(all((j["warmup"], j["blocks"], j["steps"]) == (100000, 28, 20000) for j in jobs))
        self.assertEqual(self.lock["crossing"], score.load_diagnostic("bridge-lock.json")["crossing"])
        self.assertEqual(self.goal["forecast_late_minus_early"], 0)

    def test_chain_variance_from_innovations(self):
        # Generate the coefficients of independent unit innovations, including
        # a stationary random initial condition. No covariance matrix here.
        for phi in (0, 0.6, math.exp(-1 / 14)):
            control = plan.chain(phi, 0.8)
            coeff = np.zeros(28)
            coeff[0] = 1
            contrast = np.zeros_like(coeff)
            effect = 0
            for i in range(28):
                if i:
                    coeff *= phi
                    coeff[i] = math.sqrt(1 - phi**2)
                sign = (-1 if i < 14 else 1) / 14
                effect -= sign * control["start_offset"] * phi**i
                contrast += sign * coeff
            self.assertAlmostEqual(effect, 0.30)
            self.assertAlmostEqual(control["contrast_sd"], 0.8 * np.linalg.norm(contrast))
            self.assertAlmostEqual(control["false_alarm"], 0.05)
            self.assertGreater(control["flag_null"], 0)
            self.assertLess(control["flag_null"], control["false_alarm"])
            self.assertLess(control["flag_margin"], control["power"])
        for bad in (-1, 1, math.nan):
            self.assertRaises(DomainError, plan.chain, bad, 1)

    def test_full_rule_by_independent_integral(self):
        # Integrate over the normal variate instead of the chi-squared variate.
        from scipy.special import gammainc

        critical = t.ppf(0.975, 11)
        for row in self.lock["controls"]:
            for effect, key in ((0, "flag_null"), (0.30, "flag_margin")):

                def conditional(z, effect=effect, se=row["se"]):
                    est = abs(effect + z * se)
                    cap = min(est / critical, 0.10)
                    return norm.pdf(z) * gammainc(5.5, 5.5 * (cap / se) ** 2)

                edges = [(-effect + i * 0.10 * critical) / row["se"] for i in (-1, 0, 1)]
                self.assertAlmostEqual(quad(conditional, -12, 12, points=edges)[0], row[key], places=9)

    def test_boundary_and_precision(self):
        for mean, se, width, answer in (
            (0, 0, 0, "inconclusive"),
            (0, 0.1, 0.2, "bounded"),
            (0, 0.1, 0.3, "inconclusive"),
            (0.2, 0.09, 0.2, "inconclusive"),
            (-0.25, 0.09, 0.2, "shift"),
            (0.4, 0.101, 0.23, "inconclusive"),
        ):
            self.assertEqual(dc.classify(mean, se, width, self.goal), answer)
        constant = dc.paired([0.4] * 12, self.goal)
        self.assertEqual(constant["outcome"], "inconclusive")
        self.assertEqual(constant["as_extreme"], 2)
        self.assertRaises(DomainError, dc.paired, [math.inf, 1], self.goal)

    def test_known_drift_and_reversal(self):
        x = np.ones((12, 28, 2))
        x[1::2, :, 1] *= math.exp(0.15)
        delta = np.linspace(0.22, 0.38, 12)
        x[:, 14:, 1] *= np.exp(delta[:, None])
        x[:, 14:, :] *= np.arange(1, 13)[:, None, None]
        row = dc.analyze(x, 0, self.goal)
        self.assertEqual(row["time"]["outcome"], "shift")
        self.assertAlmostEqual(row["time"]["mean"], 0.30)
        self.assertAlmostEqual(row["time"]["se"], math.sqrt(sum((delta - 0.30) ** 2) / 132))
        self.assertEqual(row["time"]["as_extreme"], 2)
        self.assertEqual(row["time"]["assignments"], 4096)
        self.assertEqual(row["start"]["assignments"], 64)
        self.assertNotAlmostEqual(row["pooled_by_time"][1] - row["pooled_by_time"][0], 0.30)
        back = dc.analyze(x[:, ::-1], 0, self.goal)
        self.assertAlmostEqual(back["time"]["mean"], -0.30)
        self.assertAlmostEqual(back["start"]["mean"], row["start"]["mean"])
        x[1, :14, 0] = 0
        self.assertIsNone(dc.analyze(x, 0, self.goal))
        self.assertRaises(DomainError, dc.analyze, x[:11], 0, self.goal)

    def test_start_effect_and_null_time(self):
        x = np.ones((12, 28, 2))
        x[1::2, :, 1] *= np.exp(np.linspace(0.3, 0.5, 6))[:, None]
        x[:, 14:, 1] *= np.exp(np.repeat(np.linspace(-0.1, 0.1, 6), 2)[:, None])
        row = dc.analyze(x, 0, self.goal)
        self.assertEqual(row["time"]["outcome"], "bounded")
        self.assertEqual(row["time"]["as_extreme"], 4096)
        self.assertEqual(row["start"]["outcome"], "shift")
        self.assertAlmostEqual(row["start"]["mean"], 0.4)

    def test_malformed_sample(self):
        bad = copy.deepcopy(self.header)
        bad["rows"] = []
        self.assertRaises(DomainError, dc.compare, bad, self.header, self.lock)
        bad["jobs"][0]["warmup"] = 20000
        self.assertRaises(DomainError, dc.compare, bad, self.header, self.lock)


class Archive(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.header, _, cls.lock = drift.protocol()
        cls.raw = score.load_diagnostic("N2.drift.json")

    def test_frozen_decisions_and_complete_replay(self):
        actual = dc.diagnose()
        self.assertEqual(actual, score.load_diagnostic("drift-score.json"))
        self.assertEqual(actual["production_sweeps"], 6720000)
        self.assertTrue(actual["coverage"])
        self.assertFalse(
            actual["resolved"] or actual["admitted"] or actual["grants"] or actual["writes_to_chemdb"]
        )
        self.assertEqual(actual["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")
        for key, count in (("time", 12), ("start", 6)):
            self.assertEqual(len(actual[key]["differences"]), count)
            self.assertGreater(actual[key]["se"], self.lock["goal"]["se_goal"])
            self.assertEqual(actual[key]["outcome"], "inconclusive")

    def test_changed_ledger_protocol_or_seed(self):
        for field in ("seed", "hits", "counts", "steps", "initial"):
            bad = copy.deepcopy(self.raw)
            if field == "seed":
                bad["rows"][1]["seed"] = bad["rows"][0]["seed"]
            elif field == "hits":
                bad["rows"][11]["records"][27]["hits"] = "VV"
            elif field == "counts":
                bad["rows"][0]["records"][0]["counts"][1] += 1
            else:
                bad["jobs"][0][field] += 1
            self.assertRaises(DomainError, dc.compare, bad, self.header, self.lock)

    def test_no_score_with_an_immobile_stream(self):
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
                mean_U_K=0,
                drift_K=0,
                hits="V",
            )
        row = dc.compare(bad, self.header, self.lock)
        self.assertFalse(row["coverage"] or row["resolved"])
        self.assertNotIn("time", row)
        self.assertEqual(row["refusal"], "FCHEM-RUNG-OUT-OF-DOMAIN")


if __name__ == "__main__":
    unittest.main()

#!/usr/bin/env python3
"""FW-78.06 tests: closed-form two-action toy EVPI/EVSI, Blackwell monotonicity, independent-data
EVSI == 0, EVSI <= EVPI, and both planted defects (EVSI > EVPI; cross-decision ranking)."""

from __future__ import annotations

import json
import math
import os
import random
import sys
import tempfile
import unittest
from pathlib import Path

FW78_DIR = Path(__file__).resolve().parent
sys.path.insert(0, str(FW78_DIR))
import voi  # type: ignore  # noqa: E402


class TestFW7806Voi(unittest.TestCase):
    def test_unit_two_action_toy_closed_form_evpi_and_evsi(self) -> None:
        # Honest control: theta ~ N(0, 1), actions {0, theta}. Exact EVPI = 1 / sqrt(2*pi) ~= 0.398942.
        exact_evpi, exact_evsi = voi.toy_closed_form(sigma_0=1.0, sigma_eps=1.0)
        self.assertAlmostEqual(exact_evpi, 1.0 / math.sqrt(2.0 * math.pi), places=12)
        self.assertAlmostEqual(exact_evsi, 1.0 / math.sqrt(4.0 * math.pi), places=12)

        rng = random.Random(12345)
        thetas = [(rng.gauss(0.0, 1.0),) for _ in range(10_000)]
        util = lambda th: (0.0, th[0])

        mc_evpi, _, _ = voi.compute_evpi_mc(thetas, util)
        self.assertAlmostEqual(mc_evpi, exact_evpi, delta=0.015)

        mc_evsi, grid_evpi = voi.compute_evsi_gaussian_obs(
            thetas, util, obs_sigmas=(1.0,), seed=12346, n_outer=10_000, n_grid=250
        )
        self.assertLessEqual(mc_evsi, grid_evpi + 1e-12)
        self.assertAlmostEqual(mc_evsi, exact_evsi, delta=0.025)

    def test_property_evsi_le_evpi_independent_zero_and_noise_monotonicity(self) -> None:
        rng = random.Random(54321)
        thetas = [(rng.gauss(0.0, 1.0),) for _ in range(10_000)]
        util = lambda th: (0.0, th[0])

        # 1. Data independent of theta (obs_sigmas=(None,)) gives EVSI == 0.0 exactly.
        evsi_indep, evpi_g = voi.compute_evsi_gaussian_obs(
            thetas, util, obs_sigmas=(None,), seed=999, n_outer=4_000, n_grid=200
        )
        self.assertEqual(evsi_indep, 0.0)
        self.assertGreater(evpi_g, 0.30)

        # 2. Adding noise never raises EVSI (Blackwell garbling monotonicity) and EVSI <= EVPI always.
        sigmas = [0.25, 0.5, 1.0, 2.0, 5.0, 20.0]
        evsis = []
        for s in sigmas:
            val, evpi_s = voi.compute_evsi_gaussian_obs(
                thetas, util, obs_sigmas=(s,), seed=777, n_outer=6_000, n_grid=200
            )
            self.assertLessEqual(val, evpi_s + 1e-12)
            evsis.append(val)
        for i in range(len(evsis) - 1):
            self.assertGreaterEqual(
                evsis[i] + 0.005,
                evsis[i + 1],
                f"adding noise raised EVSI from sigma={sigmas[i]} ({evsis[i]}) to sigma={sigmas[i+1]} ({evsis[i+1]})",
            )
        self.assertGreater(evsis[0], evsis[-1] + 0.25)

    def test_planted_defect_evsi_above_evpi_fails(self) -> None:
        with self.assertRaises(voi.VoiError) as ctx:
            voi.assert_evsi_le_evpi(evsi=0.45, evpi=0.40)
        self.assertEqual(ctx.exception.code, voi.CODE_EVSI_EXCEEDS_EVPI)

        bad = voi.LeadVoiResult(
            decision_id="J-A-cooling-foam",
            lead_id="bad-lead",
            unit="kJ/m^2",
            stake=10.0,
            evpi=1.0,
            evsi=1.2,
            evpi_pct_of_stake=10.0,
            evsi_pct_of_stake=12.0,
            seed=1,
            draws=100,
            assumptions="planted defect",
        )
        with self.assertRaises(voi.VoiError) as ctx2:
            voi.rank_within_decision([bad])
        self.assertEqual(ctx2.exception.code, voi.CODE_EVSI_EXCEEDS_EVPI)

    def test_planted_defect_comparing_leads_across_decisions_refused(self) -> None:
        r_ja = voi.LeadVoiResult(
            decision_id="J-A-cooling-foam",
            lead_id="serrano-2021",
            unit="kJ/m^2",
            stake=10.0,
            evpi=2.0,
            evsi=1.1,
            evpi_pct_of_stake=20.0,
            evsi_pct_of_stake=11.0,
            seed=1,
            draws=100,
            assumptions="J-A",
        )
        r_jb = voi.LeadVoiResult(
            decision_id="J-B-network-gate",
            lead_id="palle-2023",
            unit="decision_value",
            stake=1.0,
            evpi=0.4,
            evsi=0.2,
            evpi_pct_of_stake=40.0,
            evsi_pct_of_stake=20.0,
            seed=2,
            draws=100,
            assumptions="J-B",
        )
        with self.assertRaises(voi.VoiError) as ctx:
            voi.rank_within_decision([r_ja, r_jb])
        self.assertEqual(ctx.exception.code, voi.CODE_CROSS_DECISION)

    def test_end_to_end_real_leads_and_56_0_log(self) -> None:
        ranked, digests = voi.evaluate_all_leads(seed=voi.DEFAULT_SEED, draws=2_000)
        ja = ranked["J-A-cooling-foam"]
        jb = ranked["J-B-network-gate"]
        self.assertEqual([r.lead_id for r in ja], ["serrano-2021", "vevere-2025"])
        self.assertEqual([r.lead_id for r in jb], ["palle-2023"])
        self.assertGreater(ja[0].evsi or 0.0, ja[1].evsi or 0.0)
        for items in ranked.values():
            for r in items:
                if r.evsi is not None:
                    self.assertLessEqual(r.evsi, r.evpi + 1e-9)

        results = list(voi.result_rows(ranked, digests))
        self.assertEqual(len(results), 3)
        for obj in results:
            self.assertEqual(obj["fw_bead"], "FW-78.06")
            self.assertEqual(obj["stage"], "FW-78.06/voi")
            self.assertEqual(obj["outcome"], "PASS")
            self.assertFalse(obj["admitted"])
            self.assertEqual(obj["grants"], [])
            self.assertEqual(obj["draws"], 2000)
            self.assertEqual(obj["detail"]["estimates"][0]["draws"], 2000)
            self.assertEqual(obj["inputs"]["inventory"], voi.b3_file(FW78_DIR / "inventory.toml"))
        summary = voi.render_voi_md(ranked, digests)
        self.assertIn("2,000", summary)
        self.assertNotIn("10000", summary)

        # Round-trip the real record, including its revision, even in a Git-free export.
        records = voi.read_log(voi.DEFAULT_VOI_LOG)
        log_p = Path(tempfile.mkdtemp(dir=os.getenv("BIG_SCRATCH") or os.getenv("TMPDIR"))) / "voi_log.jsonl"
        self.assertEqual(voi.write_log(records, log_p), 3)
        self.assertEqual(log_p.read_bytes(), voi.DEFAULT_VOI_LOG.read_bytes())
        for obj, result in zip(voi.read_log(log_p), results, strict=True):
            self.assertEqual(obj["lead_id"], result["lead_id"])
            self.assertEqual(obj["decision_id"], result["decision_id"])
            self.assertEqual(obj["draws"], voi.DEFAULT_DRAWS)
            self.assertEqual(len(obj["detail"]["estimates"]), voi.DEFAULT_REPEATS)
            content = json.dumps(obj["detail"], sort_keys=True, allow_nan=False).encode()
            self.assertEqual(obj["inputs"], {**digests, "voi_record": voi.b3_bytes(content)})

    def test_whole_prior_and_analytic_coating_probability(self):
        # Independently generate the original 10,000 draws. The clipped tails do not change
        # threshold membership. The old code returned the answer on states [::40] instead.
        seed = voi.DEFAULT_SEED + 201
        rng = random.Random(seed)
        values = [(rng.gauss(290, 22), rng.gauss(0.11, 0.07)) for _ in range(10_000)]
        meets = [t >= 295 and sol <= 0.10 for t, sol in values]
        probability = sum(meets) / len(meets)
        self.assertNotEqual(probability, sum(meets[::40]) / 250)
        self.assertAlmostEqual(voi.jb_exact_evpi(), 0.1817595244705692, places=12)
        self.assertAlmostEqual(probability, voi.jb_exact_evpi(), delta=0.02)
        ranked, _ = voi.evaluate_all_leads(bins=8)
        jb = ranked["J-B-network-gate"][0]
        self.assertEqual((jb.seed, jb.draws, jb.evpi), (seed, 10_000, probability))
        ja = ranked["J-A-cooling-foam"]
        self.assertEqual(ja[0].evpi, ja[1].evpi)
        self.assertAlmostEqual(ja[0].evpi, 0.7617978232790152, places=10)
        self.assertEqual((ja[0].rejected, ja[0].near_contact, ja[0].near_recharge), (483, 193, 33))

    def test_no_model_outside_shared_support(self):
        contact, recharge, _, _, _ = voi.load_ja_grids()
        for x, y in [(19.99, 100), (28.01, 100), (22, 49), (23, 251), (float("nan"), 100)]:
            with self.subTest(x=x, y=y), self.assertRaisesRegex(ValueError, "outside"):
                recharge.at(x, y)
        draws, skipped = voi.foam_prior(2000, 1, contact, recharge)
        self.assertEqual(len(draws), 2000)
        self.assertGreater(skipped, 0)
        self.assertTrue(all(22 <= t <= 30 and 50 <= h <= 250 for t, h in draws))

    def test_dot_on_older_python_keeps_the_small_difference_between_products(self):
        # A rounded product followed by a sum would give zero for every pair below.
        for exponent in (27, 39, 52):
            delta = 2.0 ** -exponent
            left = [1 + delta, -1.0]
            right = [1 - delta, 1.0]
            actual = voi.split_dot(voi.split_vector(iter(left)), voi.split_vector(right))
            self.assertEqual(actual, -(delta * delta))
            if hasattr(math, "sumprod"):
                self.assertEqual(actual, math.sumprod(left, right))

    def test_binned_reading_and_both_tails_of_the_likelihood(self):
        # Two states at -1 and +1. The optimal action changes at zero. Splitting there
        # captures all the value even with only two bins.
        prior, margins = [(-1.0,), (1.0,)], [-1.0, 1.0]
        expected = math.erf(1 / math.sqrt(2)) / 2
        coarse, fine = voi.binned_information(prior, margins, (1.0,), 2)
        self.assertEqual(coarse, 0.0)
        self.assertAlmostEqual(fine, expected, places=14)
        self.assertEqual(voi.binned_information(prior, margins, (None,)), (0, 0))
        self.assertEqual(voi.binned_information(prior, [1, 2], (0.3,)), (0, 0))
        levels = [voi.binned_information(prior, margins, (sd,))[1] for sd in (.1, .5, 1, 2, 10)]
        self.assertEqual(levels, sorted(levels, reverse=True))
        for row in zip(*voi.observation_masses([-60.0, 0.0, 60.0], .03, 64), strict=True):
            self.assertAlmostEqual(math.fsum(row), 1, places=14)
            self.assertGreaterEqual(min(row), 0)

    def test_empirical_bayes_preserves_rare_states_and_nested_bins(self):
        # The last state alone supplies the option to advance. A stride-two sample misses it.
        prior = [(0.0, 0.0)] * 499 + [(20.0, 0.0)]
        margins = [-1] * 499 + [1]
        for sigma in ((0.1, None), (0.1, 1.0)):
            lo, hi = voi.binned_information(prior, margins, sigma)
            self.assertAlmostEqual(hi, 1 / 500, places=13)
            self.assertLessEqual(lo, hi + 1e-12)
        self.assertEqual(voi.binned_information(prior, margins, (None, 1.0)), (0.0, 0.0))
        rng = random.Random(12345)
        xs = [rng.gauss(0, 1) for _ in range(10_000)]
        lo, hi = voi.binned_information([(x,) for x in xs], xs, (1.0,))
        self.assertAlmostEqual(hi, voi.toy_closed_form(1, 1)[1], delta=.025)
        self.assertLessEqual(lo, hi + 1e-12)

    def test_refuse_invalid_inputs_and_unreported_nonfinite_values(self):
        for x in (math.inf, math.nan, -.1):
            with self.assertRaises(ValueError):
                voi.assert_evsi_le_evpi(x, 1)
            with self.assertRaises(ValueError):
                voi.assert_evsi_le_evpi(0, x)
            with self.assertRaises(ValueError):
                voi.binned_information([(1,)], [1], (x,))
        for prior, values, noise, bins in (([], [], (), 4), ([(0,)], [0], (), 4), ([(1,)], [], (1,), 4),
                                           ([(1,)], [0], (0,), 4), ([(1,)], [math.nan], (1,), 4),
                                           ([(1,)], [0], (1,), 3)):
            with self.assertRaises(ValueError):
                voi.binned_information(prior, values, noise, bins)

    def test_repeat_identity_and_cutoff_display(self):
        ranked, digests = voi.evaluate_all_leads(draws=1, seed=171)
        for items in ranked.values():
            for row in items:
                self.assertEqual(row.evpi, 0)
                self.assertIsNone(row.evsi)
                self.assertIsNone(row.evsi_pct_of_stake)
        text = voi.render_voi_md(ranked, digests)
        self.assertIn("below cutoff", text)
        self.assertNotIn("Start with", text)
        with self.assertRaisesRegex(ValueError, "repeated prior seed"):
            voi.render_voi_md(ranked, digests, [ranked])

    def test_replay_preserves_results_and_rejects_bad_run_metadata(self):
        row = voi.read_log(voi.DEFAULT_VOI_LOG)[0]
        expected = voi.comparable(row)
        self.assertEqual(voi.comparable(dict(row, elapsed_ms=row["elapsed_ms"] + 1)), expected)
        for edits in (dict(elapsed_ms=-1), dict(elapsed_ms=True), dict(elapsed_ms=3_600_001),
                      dict(git_rev="unknown"), dict(run="other"),
                      dict(ts="2026-12-01", run="fw78-06-voi-2026-12-01")):
            with self.subTest(edits=edits), self.assertRaises(ValueError):
                voi.comparable({**row, **edits})
        with self.assertRaises(KeyError):
            voi.comparable({k: v for k, v in row.items() if k != "elapsed_ms"})
        for edits in (dict(admitted=True), dict(grants=["injected"]), dict(evpi=1),
                      dict(inputs={}), dict(draws=250), dict(colour="Verified")):
            with self.subTest(edits=edits):
                self.assertNotEqual(voi.comparable({**row, **edits}), expected)
        row["detail"]["estimates"][0]["evpi"] = 1
        self.assertNotEqual(voi.comparable(row), expected)

    def test_replay_requires_one_complete_run(self):
        rows = voi.read_log(voi.DEFAULT_VOI_LOG)
        expected = voi.comparable_run(iter(rows))
        alternate = "2025-12-22T00:00:00.000000+00:00"
        stamp = dict(ts=alternate, run=f"fw78-06-voi-{alternate}")
        other = ("a" if rows[0]["git_rev"][0] != "a" else "b") + rows[0]["git_rev"][1:]
        for edits in (stamp, dict(git_rev=other)):
            changed = [{**row, **edits} for row in rows]
            self.assertEqual(voi.comparable_run(changed), expected)
            with self.assertRaisesRegex(ValueError, "one run"):
                voi.comparable_run([rows[0], changed[1], rows[2]])
        with self.assertRaisesRegex(ValueError, "one run"):
            voi.comparable_run([])
        self.assertNotEqual(voi.comparable_run(rows[1:]), expected)
        self.assertNotEqual(voi.comparable_run(rows[::-1]), expected)
        self.assertNotEqual(voi.comparable_run([*rows, rows[-1]]), expected)
        self.assertEqual(voi.comparable_run([dict(row, elapsed_ms=1) for row in rows]), expected)


if __name__ == "__main__":
    unittest.main(verbosity=2)

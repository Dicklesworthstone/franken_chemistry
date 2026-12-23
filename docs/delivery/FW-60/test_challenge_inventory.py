#!/usr/bin/env python3
"""Unit, planted-defect, and E2E tests for FW-60.08 (`challenge_inventory.py`).

Exercises:
1. Historical `c2fe160a`: exact 46/47 exact top-level match despite 47 distinct passing null
   strings (including numerical `cg1-02`), exact missing `G-DATA-15`, 0/11 exact arms, both
   distinct numerical `G-DATA-04` (closed-form) and `G-DATA-04::propriety` (Monte Carlo) gap
   audits, exact `2,188 / 432 / 1,680 / 47 / 29` mutation totals, unresolved alternatives,
   incomplete scopes (`fchem-formulation`, `fchem-claim`), and cross-check agreement with the
   real `reconcile_gates.py` CLI.
2. Exact 20% (`1/5`) KILL-VV-04 rational boundary and zero-valid-trials handling.
3. Absent, unknown, mixed (PASS+FAIL+Unavailable), and zero-trial arm/null records.
4. Planted defects:
   - duplicated successful ID (`G-VV-CG0-04` or `cg1-02`) substituted for missing `G-DATA-15`;
   - known incomplete mutation scope (`fchem-formulation`) falsely marked complete without a
     backing `FW-60.03` log row.
5. Genuinely refreshed candidate log containing a passing `FW-60.02/G-DATA-15/null-variants`
   record: `G-DATA-15` moves to `covered_pass` (47/47 exact top-level) while untested named
   arms (0/11) and `G-DATA-04` scopes remain visibly unresolved and prior-rev vs candidate-rev
   provenance stays separated.
6. CLI E2E with distinct output paths on `$BUILD_SSD` and pre/post source digest invariance.
"""

from __future__ import annotations

import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import challenge_inventory as ci

REPO_ROOT = Path(__file__).resolve().parents[3]
HIST_REV = "c2fe160ab97b2c9269f9cd597e2097f9c2371da0"
CLI_PATH = Path(__file__).resolve().parent / "challenge_inventory.py"


class TestFW6008InventoryChallenge(unittest.TestCase):
    def test_historical_c2fe160a_exact_set_distinction_g_data_04_and_mutations(self) -> None:
        rep = ci.evaluate_challenge(rev=HIST_REV, phase="M0")
        self.assertTrue(rep["cross_check_passed"], rep["fw60_07_cross_check"])
        self.assertTrue(rep["source_inputs_unchanged"])
        self.assertTrue(rep["fw60_07_cross_check"]["agreement"])
        self.assertEqual(rep["fw60_07_cross_check"]["reconcile_exit_code"], 1)
        self.assertFalse(rep["fw60_07_cross_check"]["reconcile_complete"])

        counts = rep["null_inventory"]["counts"]
        self.assertEqual(counts["declared_exact_top_level"], 47)
        self.assertEqual(counts["distinct_passing_null_strings"], 47)
        self.assertEqual(counts["exact_top_level_matched"], 46)
        self.assertEqual(counts["exact_top_level_missing"], 1)
        self.assertEqual(counts["declared_exact_arms"], 11)
        self.assertEqual(counts["exact_arms_matched"], 0)
        self.assertEqual(counts["exact_arms_missing"], 11)
        self.assertEqual(counts["declared_numerical_top_level"], 2)
        self.assertEqual(counts["numerical_top_level_matched"], 1)
        self.assertEqual(counts["declared_numerical_arms"], 1)
        self.assertEqual(counts["numerical_arms_matched"], 0)

        # Do not mistake count equality (47 == 47) for set equality!
        eq = rep["null_inventory"]["set_equality_check"]
        self.assertTrue(eq["distinct_passing_strings_equals_exact_top_count"])
        self.assertFalse(eq["distinct_passing_strings_equals_exact_top_set"])
        self.assertEqual(eq["exact_top_missing_ids"], ["G-DATA-15"])
        self.assertEqual(eq["passing_strings_outside_exact_top"], ["cg1-02"])

        # G-DATA-04 closed-form vs G-DATA-04::propriety Monte Carlo kept distinct and gaps surfaced.
        gd4 = rep["g_data_04_audit"]
        self.assertTrue(gd4["distinct_tests_verified"])
        self.assertEqual(gd4["closed_form"]["kind"], "closed_form")
        self.assertEqual(gd4["monte_carlo"]["kind"], "monte_carlo")
        self.assertEqual(gd4["closed_form"]["log_evidence"]["fw60_01_floor_rows"], 0)
        self.assertEqual(gd4["closed_form"]["log_evidence"]["fw60_02_null_rows"], 0)
        self.assertEqual(gd4["monte_carlo"]["log_evidence"]["fw60_01_floor_rows"], 0)
        self.assertEqual(gd4["monte_carlo"]["log_evidence"]["fw60_02_null_rows"], 0)
        self.assertIn(
            "no_logged_fw60_02_honest_residual_distribution_in_log_jsonl",
            gd4["closed_form"]["gaps"],
        )
        self.assertIn(
            "test_floor_sweep_is_synthetic_exceeds_identity_not_score_perturbation",
            gd4["monte_carlo"]["gaps"],
        )
        self.assertTrue(gd4["closed_form"]["test_inspection"]["invokes_score_in_floor_sweep"])
        self.assertFalse(gd4["monte_carlo"]["test_inspection"]["invokes_score_in_floor_sweep"])

        # Independent completed-scope mutation totals: 2,188 / 432 / 1,680 / 47 / 29.
        mt = rep["mutation_audit"]["totals"]
        self.assertEqual(mt["mutants"], 2188)
        self.assertEqual(mt["unviable"], 432)
        self.assertEqual(mt["viable"], 1756)
        self.assertEqual(mt["after_caught"], 1680)
        self.assertEqual(mt["after_timeouts"], 47)
        self.assertEqual(mt["reported_equivalent_misses"], 29)
        self.assertEqual(mt["after_unargued"], 0)
        self.assertTrue(mt["conservation_holds"])

        # Incomplete scopes must remain visible and fail all_scopes_complete.
        self.assertEqual(
            rep["mutation_audit"]["incomplete_crates"],
            ["fchem-claim", "fchem-formulation"],
        )
        self.assertFalse(rep["mutation_audit"]["all_scopes_complete"])
        self.assertEqual(rep["mutation_audit"]["consistency_errors"], [])

        # Unresolved alternatives & before-hardening KILL-VV-04 sensitivity.
        alts = rep["mutation_audit"]["unresolved_alternatives"]
        self.assertEqual(alts["baseline_timeouts_caught_equiv_excluded"]["exact"], "0/1")
        self.assertEqual(alts["timeouts_as_unresolved_equiv_excluded"]["exact"], "47/1727")
        self.assertEqual(alts["equiv_as_unresolved_timeouts_caught"]["exact"], "29/1756")
        self.assertEqual(alts["timeouts_and_equiv_both_unresolved"]["exact"], "19/439")  # 76/1756 = 19/439
        self.assertTrue(
            rep["mutation_audit"]["per_crate"]["fchem-elements"]["before_with_timeouts_unresolved_rate"][
                "exceeds_kill_vv_04"
            ]
        )

    def test_kill_vv_04_exact_20pct_boundary_and_zero_valid_trials(self) -> None:
        exact_20 = ci.exact_rate(20, 100)
        self.assertEqual(exact_20["exact"], "1/5")
        self.assertTrue(exact_20["at_exact_20pct_boundary"])
        self.assertFalse(exact_20["exceeds_kill_vv_04"])

        just_over = ci.exact_rate(20001, 100000)
        self.assertTrue(just_over["exceeds_kill_vv_04"])
        self.assertFalse(just_over["at_exact_20pct_boundary"])

        just_under = ci.exact_rate(19999, 100000)
        self.assertFalse(just_under["exceeds_kill_vv_04"])

        zero_trials = ci.exact_rate(0, 0)
        self.assertEqual(zero_trials["status"], "zero_valid_trials")
        self.assertIsNone(zero_trials["exact"])
        self.assertIsNone(zero_trials["exceeds_kill_vv_04"])

    def test_absent_unknown_mixed_arms_and_zero_trial_null_rows(self) -> None:
        reg_bytes = ci.git_show_bytes(HIST_REV, ci.DEFAULT_REGISTRY_REL)
        reg = ci.parse_registry(reg_bytes)
        synthetic_rows = [
            # Unknown arm not in registry:
            {
                "stage": "FW-60.02/G-FAKE-99::bogus/null-variants",
                "outcome": "PASS",
                "variants": 100,
                "false_alarms": 0,
                "git_rev": HIST_REV,
            },
            # Mixed arm records (FAIL + Unavailable + PASS on a real named arm):
            {
                "stage": "FW-60.02/G-CLM-03::grant-built-by-grant/null-variants",
                "outcome": "FAIL",
                "variants": 100,
                "false_alarms": 2,
                "git_rev": HIST_REV,
            },
            {
                "stage": "FW-60.02/G-CLM-03::grant-built-by-grant/null-variants",
                "outcome": "Unavailable",
                "git_rev": HIST_REV,
            },
            {
                "stage": "FW-60.02/G-CLM-03::grant-built-by-grant/null-variants",
                "outcome": "PASS",
                "variants": 128,
                "false_alarms": 0,
                "git_rev": HIST_REV,
            },
            # Zero valid trials PASS row must NOT qualify as passing coverage:
            {
                "stage": "FW-60.02/G-DATA-15/null-variants",
                "outcome": "PASS",
                "variants": 0,
                "false_alarms": 0,
                "git_rev": HIST_REV,
            },
        ]
        res = ci.analyze_null_and_floor_rows(reg, synthetic_rows, HIST_REV)
        eq = res["set_equality_check"]
        self.assertEqual(eq["unknown_null_ids"], ["G-FAKE-99::bogus"])
        self.assertEqual(eq["zero_trial_pass_ids"], ["G-DATA-15"])
        self.assertIn("G-DATA-15", eq["exact_top_missing_ids"])
        self.assertIn("G-CLM-03::grant-built-by-grant", res["exact_arms_matched_ids"])
        self.assertEqual(
            eq["mixed_or_failed_null_ids"]["G-CLM-03::grant-built-by-grant"],
            {"pass": 1, "fail": 1, "unavailable": 1},
        )
        # All other 10 exact arms stay absent.
        self.assertEqual(res["counts"]["exact_arms_missing"], 10)

    def test_planted_substituted_id_and_falsely_complete_scope_and_refreshed_log(self) -> None:
        reg_bytes = ci.git_show_bytes(HIST_REV, ci.DEFAULT_REGISTRY_REL)
        log_bytes = ci.git_show_bytes(HIST_REV, ci.DEFAULT_LOG_REL)
        mut_bytes = ci.git_show_bytes(HIST_REV, ci.DEFAULT_MUTATION_REL)

        with tempfile.TemporaryDirectory(prefix="fw60_08_test_") as tmp:
            td = Path(tmp)
            reg_p = td / "fchem-gate-tolerances.toml"
            mut_p = td / "MUTATION_AUDIT.md"
            reg_p.write_bytes(reg_bytes)
            mut_p.write_bytes(mut_bytes)

            # Planted 1: Duplicate a passing G-VV-CG0-04 row to try to spoof the missing G-DATA-15 ID.
            log_lines = log_bytes.decode("utf-8").splitlines()
            cg0_04_pass = next(
                line
                for line in log_lines
                if '"FW-60.02/G-VV-CG0-04/null-variants"' in line and '"outcome": "PASS"' in line
            )
            dup_log_p = td / "dup_log.jsonl"
            dup_log_p.write_text("\n".join(log_lines + [cg0_04_pass]) + "\n", encoding="utf-8")
            dup_rep = ci.evaluate_challenge(
                registry_path=reg_p,
                log_path=dup_log_p,
                mutation_path=mut_p,
                candidate_rev=HIST_REV,
            )
            self.assertTrue(dup_rep["fw60_07_cross_check"]["agreement"])
            self.assertEqual(dup_rep["fw60_07_cross_check"]["reconcile_exit_code"], 1)
            self.assertEqual(
                dup_rep["null_inventory"]["set_equality_check"]["exact_top_missing_ids"],
                ["G-DATA-15"],
            )
            self.assertEqual(dup_rep["null_inventory"]["counts"]["exact_top_level_matched"], 46)

            # Planted 2: Falsely mark incomplete scope `fchem-formulation` complete in MUTATION_AUDIT.md
            # without any backing FW-60.03 log record.
            log_p = td / "orig_log.jsonl"
            log_p.write_bytes(log_bytes)
            fake_mut_text = mut_bytes.decode("utf-8").replace(
                "| `fchem-formulation` | `basis/weighed` and `recipe` (17 files, 928 mutants) | — | — | In progress | — | — | — | — |",
                "| `fchem-formulation` | `basis/weighed` and `recipe` (17 files, 928 mutants) | 928 | 100 | 0 of 828 (0.0 %) | Hardened to 0.0 % | 828 + 0 | 0 | 0 |",
            )
            self.assertNotEqual(fake_mut_text, mut_bytes.decode("utf-8"))
            fake_mut_p = td / "MUTATION_AUDIT_FAKE.md"
            fake_mut_p.write_text(fake_mut_text, encoding="utf-8")
            fake_rep = ci.evaluate_challenge(
                registry_path=reg_p,
                log_path=log_p,
                mutation_path=fake_mut_p,
                candidate_rev=HIST_REV,
            )
            self.assertFalse(fake_rep["cross_check_passed"])
            self.assertTrue(
                any("fchem-formulation" in e and "no FW-60.03 log record" in e for e in fake_rep["mutation_audit"]["consistency_errors"]),
                fake_rep["mutation_audit"]["consistency_errors"],
            )

            # Refreshed log: genuinely adding a PASS FW-60.02/G-DATA-15/null-variants record on candidate rev
            # moves exact top-level to 47/47 while leaving 0/11 exact arms and G-DATA-04 scopes visibly open
            # and separating candidate_rev from prior revisions.
            candidate_rev = "1111111111111111111111111111111111111111"
            refreshed_row = json.dumps(
                {
                    "ts": "2026-12-23T06:00:00Z",
                    "run": "fw60-08-synthetic-refresh",
                    "bead": "BD-001",
                    "fw_bead": "FW-60.08",
                    "journey": None,
                    "stage": "FW-60.02/G-DATA-15/null-variants",
                    "crate": "fchem-formulation",
                    "git_rev": candidate_rev,
                    "inputs": {"seed": "seed:600801"},
                    "outcome": "PASS",
                    "refusal": None,
                    "colour": None,
                    "grants": [],
                    "policy": None,
                    "budget": {"wall_s": 60, "rss_mib": 1024, "cores": 1},
                    "elapsed_ms": 120,
                    "variants": 2048,
                    "false_alarms": 0,
                }
            )
            ref_log_p = td / "refreshed_log.jsonl"
            ref_log_p.write_text("\n".join(log_lines + [refreshed_row]) + "\n", encoding="utf-8")
            ref_rep = ci.evaluate_challenge(
                registry_path=reg_p,
                log_path=ref_log_p,
                mutation_path=mut_p,
                candidate_rev=candidate_rev,
            )
            self.assertTrue(ref_rep["cross_check_passed"], ref_rep["fw60_07_cross_check"])
            self.assertEqual(ref_rep["null_inventory"]["counts"]["exact_top_level_matched"], 47)
            self.assertEqual(ref_rep["null_inventory"]["counts"]["exact_top_level_missing"], 0)
            self.assertEqual(ref_rep["null_inventory"]["counts"]["exact_arms_missing"], 11)
            self.assertEqual(
                ref_rep["null_inventory"]["revision_provenance"]["demonstrated_on_candidate_rev"],
                ["G-DATA-15"],
            )
            self.assertEqual(
                len(ref_rep["null_inventory"]["revision_provenance"]["demonstrated_on_prior_rev_only"]),
                47,
            )
            # Named arms & G-DATA-04 remain visibly unresolved so reconcile_gates still exits 1.
            self.assertEqual(ref_rep["fw60_07_cross_check"]["reconcile_exit_code"], 1)

    def test_cli_e2e_distinct_outputs_and_source_digest_invariance(self) -> None:
        base_dir = Path(os.environ.get("BUILD_SSD", tempfile.gettempdir()))
        if not base_dir.exists():
            base_dir = Path(tempfile.gettempdir())
        with tempfile.TemporaryDirectory(prefix="fw60_08_cli_", dir=str(base_dir)) as td:
            out_hist = Path(td) / "hist_c2fe160a.json"
            proc = subprocess.run(
                [sys.executable, "-I", str(CLI_PATH), "--rev", HIST_REV, "--out", str(out_hist)],
                capture_output=True,
                text=True,
                check=False,
                timeout=120,
            )
            self.assertEqual(proc.returncode, 0, proc.stderr)
            try:
                data = json.loads(out_hist.read_text("utf-8"))
            except json.JSONDecodeError as exc:
                self.fail(f"CLI wrote invalid JSON: {exc}")
            self.assertTrue(data["cross_check_passed"])
            self.assertTrue(data["source_inputs_unchanged"])
            self.assertEqual(data["null_inventory"]["counts"]["exact_top_level_matched"], 46)
            self.assertEqual(data["mutation_audit"]["totals"]["mutants"], 2188)


if __name__ == "__main__":
    unittest.main()

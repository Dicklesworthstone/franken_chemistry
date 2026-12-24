#!/usr/bin/env python3
"""Unit tests for BD-078.01 worker-workspace opening-condition checker."""

from __future__ import annotations

import pathlib
import sys
import tempfile
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import verify_bd_078_01_opening as mod


REQUIRED_56_0_FIELDS = {
    "ts",
    "run",
    "bead",
    "journey",
    "stage",
    "crate",
    "git_rev",
    "inputs",
    "outcome",
    "refusal",
    "colour",
    "grants",
    "policy",
    "budget",
    "elapsed_ms",
}


class TestBd07801Opening(unittest.TestCase):
    def test_pass_fixture_allows_close(self) -> None:
        inputs = mod.OpeningInputs(
            receipt_path=mod.FIXTURE_ROOT / "pass/G-WK-00_PROBE_RECEIPT.md",
            manifest_path=mod.FIXTURE_ROOT / "pass/branch_manifest.toml",
            gate_evidence_path=mod.FIXTURE_ROOT / "pass/gate_evidence.json",
            build_path_disposition_path=mod.FIXTURE_ROOT / "pass/build_path_disposition.md",
        )
        line, may_close = mod.evaluate_opening_condition(
            inputs,
            stage="worker-workspace/opening/fixture-pass",
            run_id="test-pass",
            git_rev="0" * 40,
        )
        self.assertTrue(may_close)
        self.assertEqual(line["outcome"], "PASS")
        self.assertEqual(line["branch_held"], "PASS")
        self.assertIsNone(line["journey"])
        self.assertIsNone(line["crate"])
        self.assertIsNone(line["policy"])
        self.assertIn("OPEN-SUB-100", line["no_runner_default_note"])
        self.assertTrue(REQUIRED_56_0_FIELDS.issubset(line.keys()))

    def test_kill_wk_03_fixture_stays_gated_and_cites_manifest(self) -> None:
        inputs = mod.OpeningInputs(
            receipt_path=mod.FIXTURE_ROOT / "kill_wk_03/G-WK-00_PROBE_RECEIPT.md",
            manifest_path=mod.FIXTURE_ROOT / "kill_wk_03/branch_manifest.toml",
            gate_evidence_path=mod.FIXTURE_ROOT / "kill_wk_03/gate_evidence.json",
            build_path_disposition_path=mod.FIXTURE_ROOT / "kill_wk_03/build_path_disposition.md",
        )
        line, may_close = mod.evaluate_opening_condition(
            inputs,
            stage="worker-workspace/opening/fixture-kill-wk-03",
            run_id="test-kill",
            git_rev="0" * 40,
        )
        self.assertFalse(may_close)
        self.assertEqual(line["outcome"], "gated")
        self.assertEqual(line["branch_held"], "KILL-WK-03")
        self.assertIn("BD-078", line["gated_beads"])
        self.assertIn("BD-079", line["gated_beads"])
        self.assertEqual(line["bd_081_released_edge"], "BD-081 -> BD-079")
        self.assertIn("FCHEM-WK-NOT-ADMITTED", line["fail_closed_rule_43_4"])
        self.assertTrue(REQUIRED_56_0_FIELDS.issubset(line.keys()))

    def test_missing_receipt_prints_expected_path_and_blocks_close(self) -> None:
        missing = mod.FIXTURE_ROOT / "pass/NO_SUCH_RECEIPT.md"
        inputs = mod.OpeningInputs(
            receipt_path=missing,
            manifest_path=mod.FIXTURE_ROOT / "pass/branch_manifest.toml",
            gate_evidence_path=mod.FIXTURE_ROOT / "pass/gate_evidence.json",
            build_path_disposition_path=mod.FIXTURE_ROOT / "pass/build_path_disposition.md",
        )
        with self.assertRaises(FileNotFoundError) as ctx:
            mod.evaluate_opening_condition(
                inputs,
                stage="worker-workspace/opening/missing",
                run_id="test-missing",
                git_rev="0" * 40,
            )
        self.assertIn(str(missing), str(ctx.exception))

    def test_tampered_receipt_blake3_rejected(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            tampered = pathlib.Path(td) / "G-WK-00_PROBE_RECEIPT.md"
            tampered.write_bytes(
                (mod.FIXTURE_ROOT / "pass/G-WK-00_PROBE_RECEIPT.md").read_bytes() + b"\n"
            )
            inputs = mod.OpeningInputs(
                receipt_path=tampered,
                manifest_path=mod.FIXTURE_ROOT / "pass/branch_manifest.toml",
                gate_evidence_path=mod.FIXTURE_ROOT / "pass/gate_evidence.json",
                build_path_disposition_path=mod.FIXTURE_ROOT / "pass/build_path_disposition.md",
            )
            with self.assertRaises(ValueError) as ctx:
                mod.evaluate_opening_condition(
                    inputs,
                    stage="worker-workspace/opening/tampered",
                    run_id="test-tamper",
                    git_rev="0" * 40,
                )
            self.assertIn("BLAKE3 mismatch", str(ctx.exception))

    def test_live_repo_records_pass_and_fixtures_precede_live(self) -> None:
        lines, may_close = mod.run_all_checks(run_id="test-live")
        self.assertTrue(may_close)
        self.assertEqual(len(lines), 3)
        self.assertEqual(lines[0]["stage"], "worker-workspace/opening/fixture-pass")
        self.assertEqual(lines[0]["outcome"], "PASS")
        self.assertEqual(lines[1]["stage"], "worker-workspace/opening/fixture-kill-wk-03")
        self.assertEqual(lines[1]["outcome"], "gated")
        self.assertEqual(lines[2]["stage"], "worker-workspace/opening")
        self.assertEqual(lines[2]["outcome"], "PASS")
        self.assertEqual(
            lines[2]["bd_008_receipt_blake3"],
            "b3:8819a5fb3cf2f35c54e6c9db92f59b8bb7084b346ef0903d10f269cc13475331",
        )
        self.assertEqual(lines[2]["bd_008_date"], "2026-12-09")


if __name__ == "__main__":
    unittest.main()

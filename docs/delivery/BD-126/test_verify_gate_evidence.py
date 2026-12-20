#!/usr/bin/env python3
"""Unit tests for docs/delivery/BD-126/verify_gate_evidence.py (BD-126.08 & BD-453.07)."""
from __future__ import annotations

import json
import pathlib
import sys
import tempfile
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import verify_gate_evidence as vge  # noqa: E402


class VerifyGateEvidenceTest(unittest.TestCase):
    def _make_workspace_and_record(self, tmp: pathlib.Path, rev: str) -> tuple[pathlib.Path, dict]:
        test_rel = "crates/fchem-packs/tests/g_id_03.rs"
        test_file = tmp / test_rel
        test_file.parent.mkdir(parents=True, exist_ok=True)
        test_file.write_bytes(b"// synthetic gate test\n")
        test_b3 = vge.blake3_hex(test_file.read_bytes())
        exec_digest = vge.compute_execution_input_digest(tmp, [test_rel])
        record = {
            "schema": "fchem.gate-arm-record.v1",
            "commit": rev,
            "execution_input_files": [test_rel],
            "execution_input_digest": exec_digest,
            "ledger_ingestion": vge.LEDGER_MARKER,
            "g_id_04_scope_arms_owner": "BD-453",
            "gates": [
                {
                    "gate_id": "G-ID-03",
                    "arm": "durability-missing-recovery-time",
                    "child_bead": "BD-126.04",
                    "planted_defect": "missing recovery_time",
                    "planted_test": "tests/g_id_03.rs::planted",
                    "planted_outcome": "FAIL",
                    "honest_test": "tests/g_id_03.rs::honest",
                    "honest_outcome": "PASS",
                    "test": test_rel,
                    "test_file_blake3": test_b3,
                    "commit": rev,
                    "date": "2026-12-20",
                    "value": "FCHEM-DATA-AXES-MISSING vs PASS",
                }
            ],
        }
        return tmp, record

    def test_valid_record_passes_and_stale_commit_or_arm_reads_pending(self) -> None:
        rev = "51ae946101886eb39008aee1fd6ae2a7cb1530b3"
        req = [("G-ID-03", "durability-missing-recovery-time")]
        with tempfile.TemporaryDirectory() as td:
            root, rec = self._make_workspace_and_record(pathlib.Path(td), rev)
            status, errs = vge.check_record(rec, root=root, candidate_rev=rev, required_arms=req)
            self.assertEqual(status, "PASS", errs)

            # Different commit -> PENDING (stale, never counted PASS).
            stale = json.loads(json.dumps(rec))
            stale["commit"] = "a" * 40
            status, _ = vge.check_record(stale, root=root, candidate_rev=rev, required_arms=req)
            self.assertEqual(status, "PENDING")

            # Single arm bound to another commit -> PENDING.
            stale_arm = json.loads(json.dumps(rec))
            stale_arm["gates"][0]["commit"] = "b" * 40
            status, _ = vge.check_record(stale_arm, root=root, candidate_rev=rev, required_arms=req)
            self.assertEqual(status, "PENDING")

            # Mutated test file changes execution input digest -> PENDING.
            (root / "crates/fchem-packs/tests/g_id_03.rs").write_bytes(b"// altered\n")
            status, _ = vge.check_record(rec, root=root, candidate_rev=rev, required_arms=req)
            self.assertEqual(status, "PENDING")

    def test_missing_direction_or_ledger_marker_fails(self) -> None:
        rev = "51ae946101886eb39008aee1fd6ae2a7cb1530b3"
        req = [("G-ID-03", "durability-missing-recovery-time")]
        with tempfile.TemporaryDirectory() as td:
            root, rec = self._make_workspace_and_record(pathlib.Path(td), rev)
            bad = json.loads(json.dumps(rec))
            bad["gates"][0]["planted_outcome"] = "PASS"
            status, errs = vge.check_record(bad, root=root, candidate_rev=rev, required_arms=req)
            self.assertEqual(status, "FAIL")
            self.assertTrue(any("CGR-06" in e for e in errs))

            no_marker = json.loads(json.dumps(rec))
            no_marker["ledger_ingestion"] = "missing"
            status, errs = vge.check_record(no_marker, root=root, candidate_rev=rev, required_arms=req)
            self.assertEqual(status, "FAIL")
            self.assertTrue(any("D1P-025" in e for e in errs))


if __name__ == "__main__":
    unittest.main()

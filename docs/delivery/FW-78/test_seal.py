#!/usr/bin/env python3
"""FW-78.03 tests: digest/root verification, 1-byte sensitivity, and both planted defects."""

from __future__ import annotations

import json
import sys
import tempfile
import tomllib
import unittest
from pathlib import Path

FW78_DIR = Path(__file__).resolve().parent
sys.path.insert(0, str(FW78_DIR))
import seal  # type: ignore  # noqa: E402


def write_fixture_forecasts(fdir: Path) -> None:
    fdir.mkdir(parents=True, exist_ok=True)
    for idx, (lead_id, fam) in enumerate(
        [
            ("palle-2023", "modelA|reg|tg_dma_tan_delta_peak|h"),
            ("serrano-2021", "modelB|reg|latent_heat_fusion_dsc|h"),
            ("vevere-2025", "modelC|reg|thermal_conductivity_iso8301|h"),
        ]
    ):
        body = {
            "arm": "model",
            "entry_id": f"{lead_id}/q{idx}",
            "family": fam,
            "resolution": {"lead_id": lead_id},
            "value": str(idx + 1),
        }
        raw = json.dumps(body, sort_keys=True, separators=(",", ":")).encode("utf-8")
        (fdir / f"{lead_id}__q{idx}__model.json").write_bytes(raw)


def write_fixture_requests(path: Path, palle_replied: str | None = None) -> None:
    palle_extra = f'reply_received_on = "{palle_replied}"\n' if palle_replied else ""
    palle_status = "REPLIED" if palle_replied else "QUEUED"
    path.write_text(
        f'''schema = "fchem.lead-data-requests.v1"
[[request]]
lead_id = "palle-2023"
status = "{palle_status}"
{palle_extra}
[[request]]
lead_id = "serrano-2021"
status = "QUEUED"

[[request]]
lead_id = "vevere-2025"
status = "QUEUED"
''',
        encoding="utf-8",
    )


class TestFW7803Seal(unittest.TestCase):
    def test_unit_recompute_digests_and_root_passes(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            fdir = root / "forecasts"
            req = root / "requests.toml"
            seal_file = root / "SEAL.toml"
            write_fixture_forecasts(fdir)
            write_fixture_requests(req)

            doc = seal.build_seal(fdir, req, seal_ts="2026-12-22T09:00:00Z", commit_id="0" * 40)
            seal_file.write_text(seal.render_seal_toml(doc), encoding="utf-8")
            with seal_file.open("rb") as fh:
                parsed = tomllib.load(fh)
            errs = seal.verify_seal(parsed, fdir, req)
            self.assertEqual(errs, [])
            self.assertEqual(parsed["witness_status"], "unwitnessed")
            self.assertEqual(parsed["post_access_count"], 0)

    def test_property_one_byte_change_changes_only_that_row_and_root(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            fdir = root / "forecasts"
            req = root / "requests.toml"
            write_fixture_forecasts(fdir)
            write_fixture_requests(req)

            doc1 = seal.build_seal(fdir, req, seal_ts="2026-12-22T09:00:00Z", commit_id="0" * 40)
            target = fdir / "serrano-2021__q1__model.json"
            raw = bytearray(target.read_bytes())
            # Flip one byte in value ("2" -> "3")
            idx = raw.index(b'"2"') + 1
            raw[idx] = ord("3")
            target.write_bytes(bytes(raw))

            doc2 = seal.build_seal(fdir, req, seal_ts="2026-12-22T09:00:00Z", commit_id="0" * 40)
            self.assertNotEqual(doc1["root_digest"], doc2["root_digest"])
            changed = [
                r1["file"]
                for r1, r2 in zip(doc1["row"], doc2["row"])
                if r1["blake3"] != r2["blake3"]
            ]
            self.assertEqual(changed, ["serrano-2021__q1__model.json"])

    def test_planted_defect_edited_body_after_sealing_fails_digest_test(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            fdir = root / "forecasts"
            req = root / "requests.toml"
            write_fixture_forecasts(fdir)
            write_fixture_requests(req)

            doc = seal.build_seal(fdir, req, seal_ts="2026-12-22T09:00:00Z", commit_id="0" * 40)
            # Tamper one byte of one sealed body after sealing.
            target = fdir / "palle-2023__q0__model.json"
            target.write_bytes(target.read_bytes() + b" ")

            errs = seal.verify_seal(doc, fdir, req)
            self.assertTrue(
                any("digest mismatch" in e and "palle-2023__q0__model.json" in e for e in errs),
                f"expected digest mismatch failure, got {errs}",
            )

    def test_planted_defect_reply_logged_before_push_marks_post_access(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            fdir = root / "forecasts"
            req = root / "requests.toml"
            write_fixture_forecasts(fdir)
            write_fixture_requests(req, palle_replied="2026-12-22T08:00:00Z")

            doc = seal.build_seal(fdir, req, seal_ts="2026-12-22T09:00:00Z", commit_id="0" * 40)
            self.assertEqual(doc["post_access_count"], 1)
            by_lead = {r["lead_id"]: r for r in doc["row"]}
            self.assertEqual(by_lead["palle-2023"]["status"], "post-access")
            self.assertTrue(by_lead["palle-2023"]["excluded_from_sealed_scoring"])
            self.assertEqual(by_lead["serrano-2021"]["status"], "pre-access")
            self.assertEqual(by_lead["vevere-2025"]["status"], "pre-access")

            # Also verify that claiming pre-access when a reply preceded the seal fails verification.
            tampered = tomllib.loads(seal.render_seal_toml(doc))
            for r in tampered["row"]:
                if r["lead_id"] == "palle-2023":
                    r["status"] = "pre-access"
            errs = seal.verify_seal(tampered, fdir, req)
            self.assertTrue(any("expected 'post-access'" in e for e in errs), f"got {errs}")

    def test_committed_seal_if_present_passes(self) -> None:
        if seal.SEAL_PATH.is_file():
            with seal.SEAL_PATH.open("rb") as fh:
                doc = tomllib.load(fh)
            errs = seal.verify_seal(doc, seal.FORECASTS_DIR, seal.REQUESTS_PATH)
            self.assertEqual(errs, [], f"committed SEAL.toml failed: {errs}")


if __name__ == "__main__":
    unittest.main(verbosity=2)

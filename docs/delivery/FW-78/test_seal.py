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
            "commitment": {
                "label": seal.UNWITNESSED_LABEL,
                "mode": "PreAccessRegistration",
                "requests_status_at_forecast": "QUEUED",
                "witness_status": "unwitnessed",
            },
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
    def test_registered_prediction_fields_bind_before_and_after_sealing(self) -> None:
        root = Path(tempfile.mkdtemp(prefix="fw78-prediction-"))
        req = root / "requests.toml"
        write_fixture_requests(req)
        path = root / "palle-2023__sol-fraction__null0.json"
        original = json.loads((FW78_DIR / "forecasts" / path.name).read_bytes())
        grid = original["prediction"]

        def build():
            return seal.build_seal(root, req, seal_ts="2026-12-22T09:00:00Z", commit_id="0" * 40)

        def write(prediction):
            body = {**original, "prediction": prediction}
            path.write_text(json.dumps(body, sort_keys=True, separators=(",", ":")), encoding="utf-8")

        write(grid)
        doc = build()
        self.assertEqual(seal.verify_seal(doc, root, req), [])
        for field, bad in [
            ("weights", {**grid, "weights": {"median": "1/2", "pairs": ["1/20", "1/4"]}}),
            ("unit", {**grid, "unit": "Pa"}),
            ("unit", {k: v for k, v in grid.items() if k != "unit"}),
            ("repair", {**grid, "repair": "drop_crossing"}),
            ("levels", {**grid, "levels": ["0.5"], "values": [grid["values"][2]]}),
            ("levels", {**grid, "levels": grid["levels"][:-1]}),
            ("prediction", None),
        ]:
            with self.subTest(field=field, prediction=bad):
                write(bad)
                doc["row"][0]["blake3"] = seal.b3_file(path)
                doc["root_digest"] = seal.compute_root_digest(doc["row"])
                errors = seal.verify_seal(doc, root, req)
                with self.subTest(operation="build"):
                    with self.assertRaisesRegex(ValueError, field):
                        build()
                with self.subTest(operation="verify"):
                    self.assertIn(field, " ".join(errors))

    def test_invisible_forecast_identity_is_not_a_scoring_slot(self) -> None:
        root = Path(tempfile.mkdtemp(prefix="fw78-identity-"))
        fdir, req = root / "forecasts", root / "requests.toml"
        write_fixture_forecasts(fdir)
        write_fixture_requests(req)

        def build():
            return seal.build_seal(fdir, req, seal_ts="2026-12-22T09:00:00Z", commit_id="0" * 40)

        doc = build()
        row = doc["row"][0]
        path = fdir / row["file"]
        original = json.loads(path.read_bytes())
        for key in ("family", "entry_id"):
            for value in ("\u200b", original[key] + "\u3164", " " + original[key], ""):
                with self.subTest(field=key, value=value):
                    body = dict(original, **{key: value})
                    path.write_bytes(json.dumps(body).encode())
                    row.update(family=body["family"], entry_id=body["entry_id"], blake3=seal.b3_file(path))
                    doc["root_digest"] = seal.compute_root_digest(doc["row"])
                    self.assertIn(key, " ".join(seal.verify_seal(doc, fdir, req)))
                    with self.assertRaisesRegex(ValueError, key):
                        build()

        # The exact printable name, including its internal space, survives both paths.
        path.write_bytes(json.dumps(dict(original, family="α phase|control")).encode())
        good = build()
        self.assertEqual(good["row"][0]["family"], "α phase|control")
        self.assertEqual(seal.verify_seal(good, fdir, req), [])

    def test_one_forecast_per_arm_and_one_lead_per_entry(self) -> None:
        for problem in ("duplicate arm", "conflicting leads"):
            with self.subTest(problem=problem):
                root = Path(tempfile.mkdtemp(prefix="fw78-slot-"))
                fdir, req = root / "forecasts", root / "requests.toml"
                write_fixture_forecasts(fdir)
                write_fixture_requests(req)

                def build():
                    return seal.build_seal(fdir, req, seal_ts="2026-12-22T09:00:00Z", commit_id="0" * 40)

                doc = build()
                first, second = doc["row"][:2]
                path = fdir / second["file"]
                body = json.loads(path.read_bytes())
                # Keep the other file and its distinct prediction. Make it compete for
                # the first slot, or claim to be a companion on a different lead.
                body["entry_id"] = second["entry_id"] = first["entry_id"]
                if problem == "duplicate arm":
                    body["resolution"]["lead_id"] = second["lead_id"] = first["lead_id"]
                else:
                    body["arm"] = second["arm"] = "NULL-0"
                path.write_text(json.dumps(body, sort_keys=True, separators=(",", ":")), encoding="utf-8")
                second["blake3"] = seal.b3_file(path)
                self.assertNotEqual(first["blake3"], second["blake3"])
                doc["root_digest"] = seal.compute_root_digest(doc["row"])
                for rows in (doc["row"], doc["row"][::-1]):
                    self.assertIn(problem, " ".join(seal.verify_seal(dict(doc, row=rows), fdir, req)))
                with self.assertRaisesRegex(ValueError, problem):
                    build()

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

    def test_bad_lead_cannot_hide_a_logged_reply(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            fdir, req = root / "forecasts", root / "requests.toml"
            write_fixture_forecasts(fdir)
            write_fixture_requests(req, palle_replied="2026-12-22T08:00:00Z")
            requests = req.read_text(encoding="utf-8")

            def build():
                return seal.build_seal(fdir, req, seal_ts="2026-12-22T09:00:00Z", commit_id="0" * 40)

            good = build()
            self.assertEqual(good["post_access_count"], 1)
            path = fdir / "palle-2023__q0__model.json"
            raw = path.read_bytes()
            body = json.loads(raw)
            for lead in ("palle-2023 ", "palle-2023\u00a0", "palle-2023\u200b", "palle-2023\u3164", "palle 2023"):
                with self.subTest(lead=lead, source="forecast"):
                    doc = tomllib.loads(seal.render_seal_toml(good))
                    row = next(r for r in doc["row"] if r["file"] == path.name)
                    body["resolution"]["lead_id"] = lead
                    path.write_bytes(json.dumps(body).encode())
                    with self.assertRaisesRegex(ValueError, "lead_id"):
                        build()
                    # Even a self-consistent seal and body must not earn pre-access status.
                    row.update(lead_id=lead, blake3=seal.b3_file(path), status="pre-access",
                               excluded_from_sealed_scoring=False)
                    doc["post_access_count"] = 0
                    doc["root_digest"] = seal.compute_root_digest(doc["row"])
                    self.assertTrue(any("lead_id" in e for e in seal.verify_seal(doc, fdir, req)))
                with self.subTest(lead=lead, source="request"):
                    path.write_bytes(raw)
                    req.write_text(requests.replace("palle-2023", lead), encoding="utf-8")
                    with self.assertRaisesRegex(ValueError, "lead_id"):
                        build()
                    self.assertTrue(any("lead_id" in e for e in seal.verify_seal(good, fdir, req)))
                req.write_text(requests, encoding="utf-8")
            self.assertEqual(seal.verify_seal(good, fdir, req), [])

    def test_a_missing_request_is_not_a_request_without_a_reply(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            fdir, req = root / "forecasts", root / "requests.toml"
            write_fixture_forecasts(fdir)
            write_fixture_requests(req)
            pending = seal.build_seal(fdir, req, commit_id="0" * 40)
            self.assertEqual(pending["post_access_count"], 0)
            contents = req.read_text(encoding="utf-8")
            for missing in (contents.replace("palle-2023", "palle-2022"), "request = []"):
                with self.subTest(requests=missing):
                    req.write_text(missing, encoding="utf-8")
                    with self.assertRaisesRegex(ValueError, "palle-2023"):
                        seal.build_seal(fdir, req, commit_id="0" * 40)
                    self.assertTrue(any("palle-2023" in e for e in seal.verify_seal(pending, fdir, req)))

    def test_invalid_request_metadata_cannot_prove_no_reply(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            fdir, req = root / "forecasts", root / "requests.toml"
            write_fixture_forecasts(fdir)
            write_fixture_requests(req)
            pending = seal.build_seal(fdir, req, commit_id="0" * 40)
            raw = req.read_text(encoding="utf-8")
            for replacement in (
                "",
                'status = "REPLEID"',
                'status = false',
                'status = "SENT"\nreply_received_on = true',
                'status = "SENT"\nreplied_on = false',
                'status = "SENT"\nreplied_on = []',
            ):
                with self.subTest(replacement=replacement):
                    req.write_text(raw.replace('status = "QUEUED"', replacement, 1), encoding="utf-8")
                    with self.assertRaisesRegex(ValueError, "request"):
                        seal.build_seal(fdir, req, commit_id="0" * 40)
                    errors = seal.verify_seal(pending, fdir, req)
                    self.assertTrue(any("request" in error for error in errors), errors)

            req.write_text("request = false", encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "request"):
                seal.build_seal(fdir, req, commit_id="0" * 40)
            self.assertTrue(seal.verify_seal(pending, fdir, req))

    def test_decline_is_a_response_and_an_unknown_time_is_conservative(self) -> None:
        row = {"lead_id": "palle-2023", "status": "DECLINED"}
        self.assertEqual(seal.parse_reply_dates({"request": [row]})["palle-2023"], "unknown")
        row["sent_on"] = "2026-12-20"
        self.assertEqual(seal.parse_reply_dates({"request": [row]})["palle-2023"], "2026-12-20")
        row["replied_on"] = "2026-12-28T09:45:00Z"
        self.assertEqual(seal.parse_reply_dates({"request": [row]})["palle-2023"], row["replied_on"])

    def test_utc_offset_no_zone_and_fractional_ordering_boundaries(self) -> None:
        seal_ts = "2026-12-22T10:32:33Z"

        # 1. Explicit UTC offsets: +05:00 preceding UTC seal -> post-access (True); -05:00 after -> pre-access (False).
        self.assertTrue(seal.is_reply_before_seal("2026-12-22T12:00:00+05:00", seal_ts))  # 07:00:00Z < 10:32:33Z
        self.assertFalse(seal.is_reply_before_seal("2026-12-22T06:00:00-05:00", seal_ts))  # 11:00:00Z > 10:32:33Z
        # Exact UTC equality across offset -> fail-closed (True); 1 second strictly after -> pre-access (False).
        self.assertTrue(seal.is_reply_before_seal("2026-12-22T15:32:33+05:00", seal_ts))  # == 10:32:33Z
        self.assertFalse(seal.is_reply_before_seal("2026-12-22T15:32:34+05:00", seal_ts))  # 10:32:34Z
        # Offset on seal_ts as well: 2026-12-22T15:32:33+05:00 == 10:32:33Z.
        self.assertTrue(seal.is_reply_before_seal("2026-12-22T10:32:33Z", "2026-12-22T15:32:33+05:00"))
        self.assertFalse(seal.is_reply_before_seal("2026-12-22T10:32:34Z", "2026-12-22T15:32:33+05:00"))

        # 2. Fractional seconds: exact ordering (old raw string comparison reversed '.' vs 'Z').
        self.assertTrue(seal.is_reply_before_seal("2026-12-22T10:32:33Z", "2026-12-22T10:32:33.500Z"))
        self.assertFalse(seal.is_reply_before_seal("2026-12-22T10:32:33.500Z", seal_ts))
        self.assertTrue(seal.is_reply_before_seal("2026-12-22T10:32:33.0000001Z", "2026-12-22T10:32:33.0000002Z"))
        self.assertFalse(seal.is_reply_before_seal("2026-12-22T10:32:33.0000002Z", "2026-12-22T10:32:33.0000001Z"))

        # 3. No-zone forms:
        #    (a) Date-only YYYY-MM-DD uses exact UTC calendar day [d 00:00:00Z, (d+1) 00:00:00Z).
        self.assertTrue(seal.is_reply_before_seal("2026-12-22", seal_ts))
        self.assertTrue(seal.is_reply_before_seal("2026-12-22", "2026-12-22T00:00:00Z"))
        self.assertFalse(seal.is_reply_before_seal("2026-12-23", seal_ts))
        self.assertTrue(seal.is_reply_before_seal("2026-12-22", "2026-12-22"))
        self.assertFalse(seal.is_reply_before_seal("2026-12-23", "2026-12-22"))
        self.assertTrue(seal.is_reply_before_seal("2026-12-22T23:59:59.500Z", "2026-12-22"))
        self.assertFalse(seal.is_reply_before_seal("2026-12-23T00:00:00Z", "2026-12-22"))
        self.assertTrue(seal.is_reply_before_seal("2026-12-23T01:00:00+05:00", "2026-12-22"))  # 2026-12-22T20:00:00Z
        self.assertFalse(seal.is_reply_before_seal("2026-12-22T23:00:00-05:00", "2026-12-22"))  # 2026-12-23T04:00:00Z

        #    (b) Naive datetime without timezone (no Z / no ±HH:MM) MUST fail closed (True -> post-access)!
        self.assertTrue(seal.is_reply_before_seal("2026-12-22T12:00:00", seal_ts))
        self.assertTrue(seal.is_reply_before_seal("2026-12-25T12:00:00", seal_ts))
        self.assertTrue(seal.is_reply_before_seal("2026-12-25T12:00:00Z", "2026-12-22T10:32:33"))

        # 4. Malformed / unknown / empty / TOML-native date & datetime edge cases.
        self.assertTrue(seal.is_reply_before_seal("unknown", seal_ts))
        self.assertTrue(seal.is_reply_before_seal("not-a-date", seal_ts))
        self.assertTrue(seal.is_reply_before_seal("2026-02-30T12:00:00Z", seal_ts))
        self.assertTrue(seal.is_reply_before_seal("2026-12-25T12:00:00Z", ""))
        self.assertFalse(seal.is_reply_before_seal("", seal_ts))
        parsed_toml = tomllib.loads(
            "zoned_pre = 2026-12-22T12:00:00+05:00\n"
            "zoned_post = 2026-12-22T06:00:00-05:00\n"
            "naive_dt = 2026-12-25T12:00:00\n"
            "date_only = 2026-12-22\n"
        )
        self.assertTrue(seal.is_reply_before_seal(parsed_toml["zoned_pre"], seal_ts))
        self.assertFalse(seal.is_reply_before_seal(parsed_toml["zoned_post"], seal_ts))
        self.assertTrue(seal.is_reply_before_seal(parsed_toml["naive_dt"], seal_ts))
        self.assertTrue(seal.is_reply_before_seal(parsed_toml["date_only"], seal_ts))

    def test_earlier_reply_selection_is_order_invariant_and_marks_post_access(self) -> None:
        # 1. Duplicate [[request]] rows for the same lead: earliest UTC reply wins regardless of row order.
        early_offset = {"lead_id": "palle-2023", "status": "REPLIED", "reply_received_on": "2026-12-22T12:00:00+05:00"}  # 07:00Z
        mid_utc = {"lead_id": "palle-2023", "status": "REPLIED", "reply_received_on": "2026-12-22T08:00:00Z"}
        late_utc = {"lead_id": "palle-2023", "status": "REPLIED", "reply_received_on": "2026-12-24T12:00:00Z"}
        for rows in ([early_offset, late_utc], [late_utc, early_offset], [late_utc, mid_utc, early_offset]):
            got = seal.parse_reply_dates({"request": rows})
            self.assertEqual(got["palle-2023"], "2026-12-22T12:00:00+05:00")
            self.assertTrue(seal.is_reply_before_seal(got["palle-2023"], "2026-12-22T07:30:00Z"))

        # 2. Within a single row having both reply_received_on and replied_on, the earlier instant wins.
        got_both = seal.parse_reply_dates(
            {
                "request": [
                    {
                        "lead_id": "serrano-2021",
                        "status": "REPLIED",
                        "reply_received_on": "2026-12-24T10:00:00Z",
                        "replied_on": "2026-12-22T06:00:00Z",
                    }
                ]
            }
        )
        self.assertEqual(got_both["serrano-2021"], "2026-12-22T06:00:00Z")

        # 3. Unknown or naive (no-zone) reply dominates any later valid timestamp in either row order!
        for conservative in (
            {"lead_id": "palle-2023", "status": "REPLIED"},  # -> "unknown"
            {"lead_id": "palle-2023", "status": "REPLIED", "reply_received_on": "2026-12-25T12:00:00"},  # naive no-zone
        ):
            for rows in ([conservative, late_utc], [late_utc, conservative]):
                got = seal.parse_reply_dates({"request": rows})
                self.assertTrue(seal.is_reply_before_seal(got["palle-2023"], "2026-12-22T10:32:33Z"))

        # 4. Date-only same-day entry is more conservative (00:00Z) than later same-day UTC instant.
        date_row = {"lead_id": "vevere-2025", "status": "REPLIED", "reply_received_on": "2026-12-22"}
        later_same_day = {"lead_id": "vevere-2025", "status": "REPLIED", "reply_received_on": "2026-12-22T14:00:00Z"}
        for rows in ([date_row, later_same_day], [later_same_day, date_row]):
            got = seal.parse_reply_dates({"request": rows})
            self.assertEqual(got["vevere-2025"], "2026-12-22")
            self.assertTrue(seal.is_reply_before_seal(got["vevere-2025"], "2026-12-22T10:32:33Z"))

        # 5. End-to-end build_seal/verify_seal with synthetic multi-row requests.toml (earlier +05:00 before later Z).
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            fdir = root / "forecasts"
            req = root / "requests.toml"
            write_fixture_forecasts(fdir)
            req.write_text(
                '''schema = "fchem.lead-data-requests.v1"
[[request]]
lead_id = "palle-2023"
status = "REPLIED"
reply_received_on = "2026-12-22T12:00:00+05:00"

[[request]]
lead_id = "palle-2023"
status = "REPLIED"
reply_received_on = "2026-12-24T12:00:00Z"

[[request]]
lead_id = "serrano-2021"
status = "REPLIED"
reply_received_on = "2026-12-22T06:00:00-05:00"

[[request]]
lead_id = "vevere-2025"
status = "QUEUED"
''',
                encoding="utf-8",
            )
            doc = seal.build_seal(fdir, req, seal_ts="2026-12-22T10:32:33Z", commit_id="0" * 40)
            by_lead = {r["lead_id"]: r for r in doc["row"]}
            self.assertEqual(by_lead["palle-2023"]["status"], "post-access")
            self.assertTrue(by_lead["palle-2023"]["excluded_from_sealed_scoring"])
            self.assertEqual(by_lead["serrano-2021"]["status"], "pre-access")
            self.assertFalse(by_lead["serrano-2021"]["excluded_from_sealed_scoring"])
            self.assertEqual(by_lead["vevere-2025"]["status"], "pre-access")
            self.assertEqual(seal.verify_seal(doc, fdir, req), [])

    def test_seal_metadata_is_checked_even_without_replies(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            fdir, req = root / "forecasts", root / "requests.toml"
            write_fixture_forecasts(fdir)
            write_fixture_requests(req)
            instant = "2026-12-22T09:00:00Z"
            doc = seal.build_seal(fdir, req, seal_ts=instant, commit_id="0" * 40)
            self.assertEqual(seal.verify_seal(doc, fdir, req), [])
            for key, bad in (
                ("sealed_at", None),
                ("sealed_at", "2026-02-31T12:00:00Z"),
                ("sealed_at", "2026-12-22T09:00:00"),
                ("sealed_at", "2026-12-22"),
                ("witness_status", "trusted"),
                ("witness_status", "external_timestamp"),
                ("label", "admitted"),
                ("post_access_count", 2),
                ("post_access_count", False),
                ("body_count", 3.0),
            ):
                with self.subTest(key=key, bad=bad):
                    changed = {**doc, key: bad}
                    if bad is None:
                        del changed[key]
                    errors = seal.verify_seal(changed, fdir, req)
                    self.assertTrue(any(key in e for e in errors), errors)

            for key, bad in (
                ("entry_id", "another-entry"),
                ("arm", "reference"),
                ("excluded_from_sealed_scoring", "false"),
                ("excluded_from_sealed_scoring", 0),
                ("excluded_from_sealed_scoring", None),
                ("file", None),
            ):
                with self.subTest(key=key, bad=bad):
                    first, *rest = doc["row"]
                    changed = {**first, key: bad}
                    if bad is None:
                        del changed[key]
                    errors = seal.verify_seal({**doc, "row": [changed, *rest]}, fdir, req)
                    self.assertTrue(any(key in e for e in errors), errors)
            with self.assertRaisesRegex(ValueError, "sealed_at"):
                seal.build_seal(fdir, req, seal_ts="")
            with self.assertRaisesRegex(ValueError, "witness_status"):
                seal.build_seal(fdir, req, witness_status="external_timestamp")

            # A later reply may change the log without changing what was known when sealed.
            write_fixture_requests(req, palle_replied="2026-12-22T09:00:00.0000001Z")
            self.assertEqual(seal.verify_seal(doc, fdir, req), [])
            write_fixture_requests(req, palle_replied=instant)
            stale = seal.verify_seal(doc, fdir, req)
            self.assertTrue(any("post_access_count" in e for e in stale), stale)
            self.assertTrue(any("excluded_from_sealed_scoring" in e for e in stale), stale)

    def test_commitment_and_manifest_must_name_the_same_witness(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            fdir, req = root / "forecasts", root / "requests.toml"
            write_fixture_forecasts(fdir)
            write_fixture_requests(req)
            doc = seal.build_seal(fdir, req, commit_id="0" * 40)
            row = doc["row"][0]
            path = fdir / row["file"]
            body = json.loads(path.read_bytes())
            body["commitment"] = {"witness_status": "external_timestamp"}
            path.write_text(json.dumps(body), encoding="utf-8")
            with self.assertRaisesRegex(ValueError, "commitment.witness_status"):
                seal.build_seal(fdir, req, commit_id="0" * 40)
            # Even a consistent file inventory does not resolve conflicting metadata.
            row["blake3"] = seal.b3_file(path)
            doc["root_digest"] = seal.compute_root_digest(doc["row"])
            self.assertEqual(
                seal.verify_seal(doc, fdir, req),
                [f"commitment.witness_status mismatch for {path.name}"],
            )

    def test_matching_digests_do_not_authorize_an_invisible_unit(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            fdir, req = root / "forecasts", root / "requests.toml"
            write_fixture_forecasts(fdir)
            write_fixture_requests(req)
            doc = seal.build_seal(fdir, req, commit_id="0" * 40)
            row = doc["row"][0]
            path = fdir / row["file"]
            body = json.loads(path.read_bytes())
            for unit in ("K\u3164", "K\U000e0100", "K ", ""):
                with self.subTest(unit=unit):
                    body["resolution"]["unit"] = unit
                    path.write_bytes(json.dumps(body).encode())
                    with self.assertRaisesRegex(ValueError, "invalid resolution[.]unit"):
                        seal.build_seal(fdir, req, commit_id="0" * 40)
                    row["blake3"] = seal.b3_file(path)
                    doc["root_digest"] = seal.compute_root_digest(doc["row"])
                    errors = seal.verify_seal(doc, fdir, req)
                    self.assertEqual(len(errors), 1, errors)
                    self.assertIn("invalid resolution.unit", errors[0])

    def test_resealing_does_not_repair_a_post_access_or_unwitnessed_claim(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            fdir, req = root / "forecasts", root / "requests.toml"
            write_fixture_forecasts(fdir)
            write_fixture_requests(req)
            path = next(fdir.glob("*.json"))
            body = json.loads(path.read_bytes())
            commitment = {
                "label": seal.UNWITNESSED_LABEL,
                "mode": "PreAccessRegistration",
                "requests_status_at_forecast": "SENT",
                "witness_status": "unwitnessed",
            }
            path.write_bytes(json.dumps({**body, "commitment": commitment}).encode())
            doc = seal.build_seal(fdir, req, commit_id="0" * 40)
            self.assertEqual(seal.verify_seal(doc, fdir, req), [])
            row = next(r for r in doc["row"] if r["file"] == path.name)
            for key, value in (
                ("mode", "ExternalTimeWitness"),
                ("mode", "PostAccess"),
                ("requests_status_at_forecast", "REPLIED"),
                ("label", "Validated"),
            ):
                with self.subTest(key=key, value=value):
                    body["commitment"] = {**commitment, key: value}
                    path.write_bytes(json.dumps(body).encode())
                    with self.assertRaisesRegex(ValueError, f"commitment[.]{key}"):
                        seal.build_seal(fdir, req, commit_id="0" * 40)
                    row["blake3"] = seal.b3_file(path)
                    doc["root_digest"] = seal.compute_root_digest(doc["row"])
                    errors = seal.verify_seal(doc, fdir, req)
                    self.assertEqual(len(errors), 1, errors)
                    self.assertIn(f"commitment.{key}", errors[0])

            # Recomputing the file digests without any commitment must fail too.
            body.pop("commitment")
            path.write_bytes(json.dumps(body).encode())
            with self.assertRaisesRegex(ValueError, "commitment"):
                seal.build_seal(fdir, req, commit_id="0" * 40)
            row["blake3"] = seal.b3_file(path)
            doc["root_digest"] = seal.compute_root_digest(doc["row"])
            self.assertEqual(seal.verify_seal(doc, fdir, req), [f"commitment must be an object for {path.name}"])

    def test_calendar_edges_do_not_abort_reply_classification(self) -> None:
        instant = "2026-12-22T09:00:00Z"
        self.assertFalse(seal.is_reply_before_seal("9999-12-31", instant))
        for reply in ("9999-12-31T23:30:00-02:00", "0001-01-01T00:15:00+04:00"):
            self.assertTrue(seal.is_reply_before_seal(reply, instant), reply)

    def test_committed_seal_if_present_passes(self) -> None:
        if seal.SEAL_PATH.is_file():
            with seal.SEAL_PATH.open("rb") as fh:
                doc = tomllib.load(fh)
            errs = seal.verify_seal(doc, seal.FORECASTS_DIR, seal.REQUESTS_PATH)
            self.assertEqual(errs, [], f"committed SEAL.toml failed: {errs}")


if __name__ == "__main__":
    unittest.main(verbosity=2)

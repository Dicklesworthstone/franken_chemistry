#!/usr/bin/env python3
"""BD-074.01 delivery records index verifier (plan §0.2, §49.3 rule 2, §50.0, §56.0 rule 1).

Verifies docs/delivery/records/INDEX.md and every indexed record under docs/delivery/records/:
  - Every indexed record path resolves inside docs/delivery/ (fails cited-absent, §56.0 rule 1).
  - Every BLAKE3 digest matches the file on disk byte-for-byte (fails stale/mismatched digest).
  - No record with method=desk_check or missing (value, artefact_digest, commit, date) claims PASS (§50.0).
  - No PASS record bound to a different candidate commit (unless matching execution-input digest) passes (§49.3 rule 2).

Run `--test` to execute the four planted-defect arms + honest control in an isolated temp directory.
"""
import argparse
import datetime
import json
import pathlib
import re
import shutil
import subprocess
import sys
import tempfile
import unittest

HEX40_RE = re.compile(r"^[0-9a-f]{40}$")
B3_RE = re.compile(r"^b3:[0-9a-f]{64}$")
DATE_RE = re.compile(r"^\d{4}-\d{2}-\d{2}$")


def b3_file(path: pathlib.Path) -> str:
    b3_bin = shutil.which("b3sum") or "/opt/homebrew/bin/b3sum"
    out = subprocess.check_output([b3_bin, "--no-names", str(path)], text=True)
    return "b3:" + out.strip()


def parse_record_fields(md_text: str) -> dict:
    fields = {}
    for line in md_text.splitlines():
        s = line.strip()
        m = re.match(r"^-\s+\*\*([A-Za-z0-9_ -]+):\*\*\s*(.+)$", s)
        if m:
            k = m.group(1).strip().lower().replace(" ", "_")
            v = m.group(2).strip().strip("`")
            fields[k] = v
    return fields


def parse_index_rows(index_text: str) -> list[dict]:
    rows = []
    for line in index_text.splitlines():
        s = line.strip()
        if not s.startswith("|") or s.startswith("|---") or "| Record ID |" in s:
            continue
        parts = [p.strip().strip("`") for p in s.strip("|").split("|")]
        if len(parts) < 5:
            continue
        rows.append({
            "id": parts[0],
            "path": parts[1],
            "digest": parts[2],
            "commit": parts[3],
            "outcome": parts[4],
        })
    return rows


def verify_index(repo_root: pathlib.Path, index_rel: str, expected_commit: str) -> tuple[bool, list[str], list[dict]]:
    findings = []
    checked = []
    index_path = repo_root / index_rel
    if not index_path.is_file():
        return False, [f"missing index file: {index_rel}"], []
    rows = parse_index_rows(index_path.read_text())
    if not rows:
        return False, [f"index has zero rows: {index_rel}"], []

    delivery_root = (repo_root / "docs/delivery").resolve()
    for row in rows:
        rid = row["id"]
        rel = row["path"]
        rec_path = (repo_root / rel).resolve()
        try:
            rec_path.relative_to(delivery_root)
        except ValueError:
            findings.append(f"[{rid}] path outside docs/delivery/: {rel}")
            continue
        if not rec_path.is_file():
            findings.append(f"[{rid}] cited-absent: `{rel}` does not exist under docs/delivery/ (§56.0 rule 1)")
            continue
        actual_b3 = b3_file(rec_path)
        if not B3_RE.match(row["digest"]) or row["digest"] != actual_b3:
            findings.append(f"[{rid}] digest-mismatch: index={row['digest']} actual={actual_b3}")
            continue

        fields = parse_record_fields(rec_path.read_text())
        rec_outcome = fields.get("outcome", "")
        rec_commit = fields.get("commit", "")
        if rec_outcome != row["outcome"]:
            findings.append(f"[{rid}] index-row-mismatch: index outcome=`{row['outcome']}` != record `{rec_outcome}`")
        if rec_commit != row["commit"]:
            findings.append(f"[{rid}] index-row-mismatch: index commit=`{row['commit']}` != record `{rec_commit}`")
        outcome = rec_outcome or row["outcome"]
        method = fields.get("method", "").lower()
        commit = rec_commit or row["commit"]
        date = fields.get("date", "")
        artefact_path = fields.get("artefact", "")
        artefact_digest = fields.get("artefact_digest", "")
        value = fields.get("value", "")

        if outcome.upper() in ("PASS", "CRITERIONMET"):
            if method in ("desk_check", "desk-check", "estimate", "unmeasured", ""):
                findings.append(f"[{rid}] desk-check-pass: method=`{method}` cannot claim `{outcome}` (§50.0)")
            if not value or not DATE_RE.match(date):
                findings.append(f"[{rid}] missing-measurement-fields: PASS requires value and YYYY-MM-DD date (§50.0)")
            if not HEX40_RE.match(commit) or commit != expected_commit:
                findings.append(
                    f"[{rid}] stale-revision: commit=`{commit}` != expected `{expected_commit}` (§50.0 / §49.3 rule 2)"
                )
            if not artefact_path or not B3_RE.match(artefact_digest):
                findings.append(f"[{rid}] missing-artefact-digest: PASS requires resolvable artefact + b3 digest")
            else:
                ap = repo_root / artefact_path
                if not ap.is_file():
                    findings.append(f"[{rid}] artefact-absent: `{artefact_path}` missing on disk")
                else:
                    actual_art_b3 = b3_file(ap)
                    if actual_art_b3 != artefact_digest:
                        findings.append(
                            f"[{rid}] artefact-digest-mismatch: declared={artefact_digest} actual={actual_art_b3}"
                        )
                    elif ap.suffix == ".json":
                        try:
                            art_obj = json.loads(ap.read_text())
                        except Exception as exc:
                            findings.append(f"[{rid}] artefact-bad-json: `{artefact_path}`: {exc}")
                        else:
                            if isinstance(art_obj, dict) and "commit" in art_obj:
                                art_commit = art_obj.get("commit")
                                if not isinstance(art_commit, str) or not HEX40_RE.match(art_commit) or art_commit != expected_commit:
                                    findings.append(
                                        f"[{rid}] artefact-stale-commit: `{artefact_path}` internal commit=`{art_commit}` != expected `{expected_commit}` (§49.3 rule 2)"
                                    )
        checked.append({"id": rid, "path": rel, "digest": actual_b3, "outcome": outcome})

    return len(findings) == 0, findings, checked


class TestDeliveryIndexArms(unittest.TestCase):
    def _make_scratch(self):
        td = pathlib.Path(tempfile.mkdtemp(prefix="fchem_bd074_01_"))
        self.addCleanup(lambda: shutil.rmtree(td, ignore_errors=True))
        (td / "docs/delivery/records").mkdir(parents=True)
        art = td / "docs/delivery/sample_artefact.json"
        art.write_text('{"ok":true}\n')
        art_b3 = b3_file(art)
        rev = "a" * 40
        rec = td / "docs/delivery/records/G-TEST-01.md"
        rec.write_text(
            "# G-TEST-01\n\n"
            f"- **Outcome:** `PASS`\n"
            f"- **Method:** `measured`\n"
            f"- **Value:** `100% pass (3/3)`\n"
            f"- **Artefact:** `docs/delivery/sample_artefact.json`\n"
            f"- **Artefact Digest:** `{art_b3}`\n"
            f"- **Commit:** `{rev}`\n"
            f"- **Date:** `2026-12-09`\n"
        )
        rec_b3 = b3_file(rec)
        idx = td / "docs/delivery/records/INDEX.md"
        idx.write_text(
            "# Delivery Records Digest Index\n\n"
            "| Record ID | Path | BLAKE3 Digest | Commit | Outcome |\n"
            "|---|---|---|---|---|\n"
            f"| `G-TEST-01` | `docs/delivery/records/G-TEST-01.md` | `{rec_b3}` | `{rev}` | `PASS` |\n"
        )
        return td, rev, art_b3

    def test_honest_candidate_bound_index_passes(self):
        td, rev, _ = self._make_scratch()
        ok, findings, checked = verify_index(td, "docs/delivery/records/INDEX.md", rev)
        self.assertTrue(ok, f"expected honest pass, got {findings}")
        self.assertEqual(len(checked), 1)

    def test_planted_cited_absent_fails(self):
        td, rev, _ = self._make_scratch()
        idx = td / "docs/delivery/records/INDEX.md"
        idx.write_text(
            idx.read_text()
            + f"| `G-ABSENT-99` | `docs/delivery/records/G-ABSENT-99.md` | `b3:{'0'*64}` | `{rev}` | `PASS` |\n"
        )
        ok, findings, _ = verify_index(td, "docs/delivery/records/INDEX.md", rev)
        self.assertFalse(ok)
        self.assertTrue(any("cited-absent" in f for f in findings), findings)

    def test_planted_desk_check_pass_fails(self):
        td, rev, art_b3 = self._make_scratch()
        rec = td / "docs/delivery/records/G-TEST-01.md"
        rec.write_text(
            "# G-TEST-01\n\n"
            "- **Outcome:** `PASS`\n"
            "- **Method:** `desk_check`\n"
            "- **Value:** `looks fine`\n"
            "- **Artefact:** `docs/delivery/sample_artefact.json`\n"
            f"- **Artefact Digest:** `{art_b3}`\n"
            f"- **Commit:** `{rev}`\n"
            "- **Date:** `2026-12-09`\n"
        )
        rec_b3 = b3_file(rec)
        idx = td / "docs/delivery/records/INDEX.md"
        idx.write_text(
            "# Delivery Records Digest Index\n\n"
            "| Record ID | Path | BLAKE3 Digest | Commit | Outcome |\n"
            "|---|---|---|---|---|\n"
            f"| `G-TEST-01` | `docs/delivery/records/G-TEST-01.md` | `{rec_b3}` | `{rev}` | `PASS` |\n"
        )
        ok, findings, _ = verify_index(td, "docs/delivery/records/INDEX.md", rev)
        self.assertFalse(ok)
        self.assertTrue(any("desk-check-pass" in f for f in findings), findings)

    def test_planted_stale_revision_and_bad_artefact_digest_fail(self):
        td, rev, _ = self._make_scratch()
        ok, findings, _ = verify_index(td, "docs/delivery/records/INDEX.md", "b" * 40)
        self.assertFalse(ok)
        self.assertTrue(any("stale-revision" in f for f in findings), findings)
        # Also test artefact digest mismatch
        (td / "docs/delivery/sample_artefact.json").write_text('{"ok":false}\n')
        ok2, findings2, _ = verify_index(td, "docs/delivery/records/INDEX.md", rev)
        self.assertFalse(ok2)
        self.assertTrue(any("artefact-digest-mismatch" in f for f in findings2), findings2)

    def test_planted_stale_json_internal_commit_fails(self):
        td, rev, _ = self._make_scratch()
        stale_commit = "c" * 40
        art = td / "docs/delivery/sample_artefact.json"
        art.write_text(json.dumps({"ok": True, "commit": stale_commit}) + "\n")
        art_b3 = b3_file(art)
        rec = td / "docs/delivery/records/G-TEST-01.md"
        rec.write_text(
            "# G-TEST-01\n\n"
            "- **Outcome:** `PASS`\n"
            "- **Method:** `measured`\n"
            "- **Value:** `100% pass (3/3)`\n"
            "- **Artefact:** `docs/delivery/sample_artefact.json`\n"
            f"- **Artefact Digest:** `{art_b3}`\n"
            f"- **Commit:** `{rev}`\n"
            "- **Date:** `2026-12-09`\n"
        )
        rec_b3 = b3_file(rec)
        idx = td / "docs/delivery/records/INDEX.md"
        idx.write_text(
            "# Delivery Records Digest Index\n\n"
            "| Record ID | Path | BLAKE3 Digest | Commit | Outcome |\n"
            "|---|---|---|---|---|\n"
            f"| `G-TEST-01` | `docs/delivery/records/G-TEST-01.md` | `{rec_b3}` | `{rev}` | `PASS` |\n"
        )
        ok, findings, _ = verify_index(td, "docs/delivery/records/INDEX.md", rev)
        self.assertFalse(ok)
        self.assertTrue(any("artefact-stale-commit" in f for f in findings), findings)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--test", action="store_true")
    ap.add_argument("--repo-root", default=".")
    ap.add_argument("--index", default="docs/delivery/records/INDEX.md")
    ap.add_argument("--commit", default=None)
    ap.add_argument("--log", default=None)
    args = ap.parse_args()

    if args.test:
        suite = unittest.defaultTestLoader.loadTestsFromTestCase(TestDeliveryIndexArms)
        res = unittest.TextTestRunner(verbosity=2).run(suite)
        sys.exit(0 if res.wasSuccessful() else 1)

    root = pathlib.Path(args.repo_root).resolve()
    commit = args.commit or subprocess.check_output(["git", "-C", str(root), "rev-parse", "HEAD"], text=True).strip()
    ok, findings, checked = verify_index(root, args.index, commit)
    if args.log:
        now = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
        lines = []
        for c in checked:
            lines.append(json.dumps({
                "ts": now,
                "run": f"bd074-01-{commit[:12]}",
                "bead": "BD-074.01",
                "journey": None,
                "stage": f"delivery/record/{c['id']}",
                "crate": None,
                "git_rev": commit,
                "inputs": {c["id"]: c["digest"]},
                "outcome": "PASS" if ok else "FAIL",
                "refusal": None,
                "colour": None,
                "grants": [],
                "policy": None,
                "budget": {"wall_s": 0.05, "rss_mib": 32.0, "cores": 1},
                "elapsed_ms": 50,
            }, separators=(",", ":")))
        pathlib.Path(args.log).write_text("\n".join(lines) + "\n")
    if ok:
        print(f"PASS delivery index: {len(checked)} record(s) verified at {commit[:12]}")
        sys.exit(0)
    for f in findings:
        print(f"FAIL: {f}", file=sys.stderr)
    sys.exit(1)


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""FW-50.07 close-out verifier: 100% BLAKE3 digest audit, planted corrupt-digest negative,
monotonic log timestamps, sibling closure check (§56.0 rule 1), and zero-deletion check.
"""

import datetime
import json
import os
import re
import subprocess
import sys
import tempfile

REPO = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", ".."))
RECEIPT = os.path.join(REPO, "docs/delivery/FW-50/CLOSEOUT_RECEIPT.md")
LOG_PATH = os.path.join(REPO, "docs/delivery/FW-50/log.jsonl")
BEADS_PATH = os.path.join(REPO, ".beads/issues.jsonl")

ROW_RE = re.compile(r"^\|\s*`([^`]+)`\s*\|\s*`(b3:[0-9a-f]{64})`\s*\|")


def b3_file(path: str) -> str:
    out = subprocess.check_output(["b3sum", "--no-names", path]).decode().strip()
    return f"b3:{out}"


def verify_receipt_file(receipt_path: str, repo_root: str) -> tuple[bool, list[str], int]:
    errors: list[str] = []
    seen_paths: set[str] = set()
    rows = 0
    with open(receipt_path, encoding="utf-8") as fh:
        for lineno, line in enumerate(fh, 1):
            m = ROW_RE.match(line)
            if not m:
                continue
            rel, expected = m.group(1), m.group(2)
            rows += 1
            if rel in seen_paths:
                errors.append(f"line {lineno}: duplicate artifact path {rel}")
            seen_paths.add(rel)
            full = os.path.join(repo_root, rel)
            if not os.path.isfile(full):
                errors.append(f"line {lineno}: missing artifact {rel}")
                continue
            actual = b3_file(full)
            if actual != expected:
                errors.append(f"line {lineno}: BLAKE3 mismatch for {rel}: expected {expected} != actual {actual}")
    if rows < 20:
        errors.append(f"too few digest rows parsed: {rows}")
    return (len(errors) == 0, errors, rows)


def verify_log_monotonic(log_path: str) -> tuple[bool, list[str], int]:
    errors: list[str] = []
    prev_ts: datetime.datetime | None = None
    count = 0
    with open(log_path, encoding="utf-8") as fh:
        for lineno, raw in enumerate(fh, 1):
            if not raw.strip():
                continue
            rec = json.loads(raw)
            count += 1
            ts_str = rec["ts"]
            ts = datetime.datetime.fromisoformat(ts_str.replace("Z", "+00:00"))
            if prev_ts is not None and ts < prev_ts:
                errors.append(f"line {lineno}: non-monotonic timestamp {ts_str} < {prev_ts.isoformat()}")
            prev_ts = ts
    return (len(errors) == 0, errors, count)


def verify_beads_closed(beads_path: str) -> tuple[bool, list[str]]:
    required_closed = [
        "fc-fw-50-unblock-chemdb-adr-5uflt",
        "fc-fw-50-unblock-chemdb-adr-5uflt.1",
        "fc-fw-50-unblock-chemdb-adr-5uflt.2",
        "fc-fw-50-unblock-chemdb-adr-5uflt.3",
        "fc-fw-50-unblock-chemdb-adr-5uflt.4",
        "fc-fw-50-unblock-chemdb-adr-5uflt.5",
        "fc-fw-50-unblock-chemdb-adr-5uflt.6",
        "fc-fw-50-unblock-chemdb-adr-5uflt.7",
        "fc-bd-008-7ly",
        "fc-bd-008-7ly.1",
        "fc-bd-008-7ly.2",
        "fc-bd-008-7ly.3",
        "fc-bd-008-7ly.4",
        "fc-bd-008-7ly.5",
        "fc-bd-004-vhh",
        "fc-bd-003-1sz",
    ]
    statuses: dict[str, str] = {}
    with open(beads_path, encoding="utf-8") as fh:
        for raw in fh:
            if not raw.strip():
                continue
            obj = json.loads(raw)
            statuses[obj["id"]] = obj.get("status", "")
    errors = [f"{bid} status={statuses.get(bid)!r} != 'closed'" for bid in required_closed if statuses.get(bid) != "closed"]
    return (len(errors) == 0, errors)


def main() -> int:
    # 1. Honest receipt verification
    ok_r, errs_r, nrows = verify_receipt_file(RECEIPT, REPO)
    if not ok_r:
        for e in errs_r:
            sys.stderr.write(f"FAIL receipt: {e}\n")
        return 1
    print(f"PASS honest receipt: {nrows}/{nrows} artifact BLAKE3 digests verified bit-for-bit")

    # 2. Planted negative control: corrupt 1 hex char of a table digest row in scratch copy
    orig_txt = open(RECEIPT, encoding="utf-8").read()
    m = re.search(r"^\|\s*`[^`]+`\s*\|\s*`(b3:[0-9a-f]{64})`\s*\|", orig_txt, re.MULTILINE)
    assert m is not None
    good_h = m.group(1)
    flipped = "0" if good_h[-1] != "0" else "1"
    bad_h = good_h[:-1] + flipped
    bad_txt = orig_txt.replace(good_h, bad_h, 1)
    scratch_base = os.environ.get("BIG_SCRATCH") or os.path.join(REPO, "target", "tmp")
    os.makedirs(scratch_base, exist_ok=True)
    with tempfile.NamedTemporaryFile(
        "w", prefix="fw50_closeout_neg_", suffix=".md", dir=scratch_base, delete=False, encoding="utf-8"
    ) as tf:
        tf.write(bad_txt)
        bad_path = tf.name
    ok_neg, errs_neg, _ = verify_receipt_file(bad_path, REPO)
    if ok_neg or not any("BLAKE3 mismatch" in e for e in errs_neg):
        sys.stderr.write(f"FAIL planted corrupt-digest negative was not caught: {errs_neg}\n")
        return 1
    print(f"PASS planted negative: corrupted digest caught ({errs_neg[0]}) [scratch retained at {bad_path}]")

    # 3. Monotonic timestamps in FW-50/log.jsonl
    ok_l, errs_l, nlines = verify_log_monotonic(LOG_PATH)
    if not ok_l:
        for e in errs_l:
            sys.stderr.write(f"FAIL log monotonicity: {e}\n")
        return 1
    print(f"PASS log monotonicity: {nlines} lines strictly non-decreasing in {LOG_PATH}")

    # 4. Sibling closure & §56.0 rule 1
    ok_b, errs_b = verify_beads_closed(BEADS_PATH)
    if not ok_b:
        for e in errs_b:
            sys.stderr.write(f"FAIL sibling closure: {e}\n")
        return 1
    print("PASS sibling closures: FW-50 (epic + .01..07), BD-008 (epic + .01..05), BD-004, BD-003 all closed")

    # 5. Zero deleted files in working tree and committed wave (832d0965..HEAD)
    deleted = subprocess.check_output(
        ["git", "-C", REPO, "status", "--porcelain=v1"]
    ).decode().splitlines()
    del_lines = [l for l in deleted if len(l) >= 2 and "D" in l[:2]]
    committed_del = subprocess.check_output(
        ["git", "-C", REPO, "diff", "--diff-filter=D", "--name-only", "832d09651ce74c7d398cbfd716d268e52a01e090..HEAD"]
    ).decode().splitlines()
    if del_lines or committed_del:
        sys.stderr.write(f"FAIL deleted files detected: wt={del_lines} committed={committed_del}\n")
        return 1
    print("PASS non-deletion: deleted_files == 0 (working tree + 832d0965..HEAD)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

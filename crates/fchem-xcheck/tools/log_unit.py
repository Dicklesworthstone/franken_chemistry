#!/usr/bin/env python3
"""Run the FW-58.02 fchem-xcheck tests and append one §56.0 JSON-lines row.

Usage (from anywhere): python3 -I crates/fchem-xcheck/tools/log_unit.py [--log PATH] [--dry-run]

The row has the shape of the FW-58.01 row in docs/delivery/FW-58/log.jsonl: bead BD-032, stage
FW-58.02/xcheck-unit, BLAKE3 inputs for the crate's source and data files, and the exit code and test counts.
cargo goes through the rch shim. A refusal ending in "retryable", or RCH-E330, is retried up to 4 times, 90 s
apart. Validate the log with: cargo xtask check-log docs/delivery/FW-58/log.jsonl
"""

import argparse
import datetime
import json
import os
import pathlib
import re
import subprocess
import sys
import time

REPO = pathlib.Path(__file__).resolve().parents[3]
CRATE = REPO / "crates" / "fchem-xcheck"
DEFAULT_LOG = REPO / "docs" / "delivery" / "FW-58" / "log.jsonl"
COMMAND = ["cargo", "test", "--manifest-path", "crates/fchem-xcheck/Cargo.toml", "-j", "1"]
SYNC_TIMEOUT_MS = "900000"
RETRIES, RETRY_WAIT_S = 4, 90
RESULT_RE = re.compile(
    r"^test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored; (\d+) measured; (\d+) filtered out"
)


def input_files():
    files = [CRATE / "Cargo.toml"]
    files += sorted((CRATE / "src").rglob("*.rs"))
    files += sorted((CRATE / "tests").rglob("*.rs"))
    files += [CRATE / "data" / "ciaaw-2024-second.tsv", CRATE / "data" / "codata-2022-mu.tsv"]
    return [str(f.relative_to(REPO)) for f in files]


def blake3_inputs():
    rel = input_files()
    out = subprocess.run(["b3sum", "--", *rel], cwd=REPO, check=True, capture_output=True, text=True).stdout
    digests = {}
    for line in out.splitlines():
        digest, _, path = line.partition("  ")
        digests[path] = "b3:" + digest
    if sorted(digests) != sorted(rel):
        raise SystemExit(f"b3sum returned {sorted(digests)}, expected {sorted(rel)}")
    return dict(sorted(digests.items()))


def run_tests():
    env = dict(os.environ, RCH_SYNC_TIMEOUT_MS=SYNC_TIMEOUT_MS)
    attempts = 0
    while True:
        attempts += 1
        start = time.monotonic()
        proc = subprocess.run(COMMAND, cwd=REPO, env=env, capture_output=True, text=True)
        elapsed_ms = int((time.monotonic() - start) * 1000)
        text = proc.stdout + proc.stderr
        sys.stdout.write(text)
        retryable = proc.returncode != 0 and (
            "RCH-E330" in text or any(line.rstrip().endswith("retryable") for line in text.splitlines())
        )
        if retryable and attempts <= RETRIES:
            print(f"[log_unit] rch refused (attempt {attempts}); retrying in {RETRY_WAIT_S} s", file=sys.stderr)
            time.sleep(RETRY_WAIT_S)
            continue
        return proc.returncode, text, elapsed_ms, attempts


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--log", type=pathlib.Path, default=DEFAULT_LOG)
    ap.add_argument("--dry-run", action="store_true", help="print the row instead of appending it")
    args = ap.parse_args()

    ts = datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    inputs = blake3_inputs()
    code, text, elapsed_ms, attempts = run_tests()
    result_lines = [line.strip() for line in text.splitlines() if RESULT_RE.match(line.strip())]
    totals = [0, 0, 0]
    for line in result_lines:
        m = RESULT_RE.match(line)
        for i, group in enumerate((2, 3, 4)):
            totals[i] += int(m.group(group))
    passed, failed, ignored = totals
    ok = code == 0 and failed == 0 and passed > 0 and result_lines and all(" ok. " in l for l in result_lines)
    git_rev = subprocess.run(
        ["git", "rev-parse", "HEAD"], cwd=REPO, check=True, capture_output=True, text=True
    ).stdout.strip()

    row = {
        "bead": "BD-032",
        "budget": {"cores": 1, "rss_mib": 2048, "wall_s": 900},
        "colour": None,
        "crate": None,
        "detail": {
            "attempts": attempts,
            "command": "RCH_SYNC_TIMEOUT_MS=" + SYNC_TIMEOUT_MS + " " + " ".join(COMMAND),
            "exit_code": code,
            "fw_bead": "FW-58.02",
            "test_binaries": len(result_lines),
            "test_result_lines": result_lines,
            "tests_failed": failed,
            "tests_ignored": ignored,
            "tests_passed": passed,
        },
        "elapsed_ms": elapsed_ms,
        "git_rev": git_rev,
        "grants": [],
        "inputs": inputs,
        "journey": None,
        "outcome": "PASS" if ok else "FAIL",
        "policy": None,
        "refusal": None,
        "run": "xcheck-unit-" + ts,
        "stage": "FW-58.02/xcheck-unit",
        "ts": ts,
    }
    line = json.dumps(row, sort_keys=True, ensure_ascii=False)
    if args.dry_run:
        print(line)
    else:
        with open(args.log, "a", encoding="utf-8") as fh:
            fh.write(line + "\n")
        print(f"[log_unit] appended {row['outcome']} row to {args.log}", file=sys.stderr)
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())

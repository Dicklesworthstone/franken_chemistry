#!/usr/bin/env python3
"""FW-59.04: compare the Lean model of `match_command` with Rust on FW-57.02's records.

Usage: python3 -IB formal/match_vs_rust.py DUMP [--rust-source FILE] [--planted NAME] [--min-records N] [--log FILE]

DUMP is the output of the ignored Rust test `fw59_04_dump_records_and_rust_verdicts`
(`crates/fchem-formulation/tests/weighed_feed/command.rs`), run with `-- --ignored --nocapture`. It can be a whole
build log: only `FW59 ` lines are read. `formal/match/Match.lean` runs `FChem.WeighingElim.matchCommand` on each record
and compares the verdict text exactly: the verdict, the scale interval, the witness offset and readings, and every
cited line with its slot.

Without --planted, the run passes when every record matches and there are at least --min-records (default 10,000).
With --planted NAME, the dump came from a deliberately mutated `match_command`, and the run passes when at least one
record differs: the comparison can see the mutation. --rust-source names the `command.rs` the dump was built from, so
the log row hashes the code that ran. --log appends a §56.0 row.
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
import time
from datetime import datetime, timezone
from pathlib import Path

FORMAL = Path(__file__).resolve().parent
REPO = FORMAL.parent
SCRIPT = FORMAL / "match" / "Match.lean"
MODEL = FORMAL / "FChem" / "WeighingElim.lean"
TEST = REPO / "crates/fchem-formulation/tests/weighed_feed/command.rs"
RUST = REPO / "crates/fchem-formulation/src/basis/weighed/command.rs"
SUMMARY = re.compile(r"^match-vs-rust: (PASS|FAIL) (.*)$", re.M)
TIMEOUT_S = 3600


def b3(path: Path) -> str:
    out = subprocess.run(["b3sum", "--no-names", str(path)], capture_output=True, text=True, check=True).stdout
    return "b3:" + out.strip()


def rel(path: Path) -> str:
    try:
        return path.resolve().relative_to(REPO).as_posix()
    except ValueError:
        return "outside-repo/" + path.name  # a scratch dump: its hash identifies it, not its local path


def main(argv: list[str]) -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("dump", type=Path)
    ap.add_argument("--rust-source", type=Path, default=RUST)
    ap.add_argument("--planted", help="name of the mutation the dump was built with")
    ap.add_argument("--min-records", type=int, default=10_000)
    ap.add_argument("--log", type=Path)
    args = ap.parse_args(argv)
    start = time.monotonic()
    p = subprocess.run(["lake", "env", "lean", "--run", str(SCRIPT.relative_to(FORMAL)), str(args.dump.resolve())],
                       cwd=FORMAL, capture_output=True, text=True, timeout=TIMEOUT_S)
    sys.stdout.write(p.stdout)
    sys.stderr.write(p.stderr)
    m = SUMMARY.search(p.stdout)
    counts = dict(kv.split("=", 1) for kv in m.group(2).split()) if m else {}
    counts = {k: int(v) for k, v in counts.items()}
    records, mismatches = counts.get("records", 0), counts.get("mismatches", 0)
    complete = m is not None and counts.get("expected") == records and records >= args.min_records
    if args.planted:
        ok = complete and mismatches > 0
    else:
        ok = complete and m.group(1) == "PASS"
    verdict = "PASS" if ok else "FAIL"
    what = f"planted {args.planted}: mismatches expected" if args.planted else "honest: zero mismatches expected"
    print(f"match_vs_rust: {verdict} ({what}) records={records} mismatches={mismatches}")
    if args.log:
        ts = datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
        rev = subprocess.run(["git", "rev-parse", "HEAD"], cwd=REPO, capture_output=True, text=True).stdout.strip()
        inputs = {rel(f): b3(f) for f in (args.dump, SCRIPT, MODEL, TEST, args.rust_source, Path(__file__))}
        row = {
            "ts": ts, "run": f"match-vs-rust-{ts}", "bead": "BD-001", "journey": None,
            "stage": "FW-59.04/match-vs-rust" + ("/planted" if args.planted else ""), "crate": None,
            "git_rev": rev or None, "inputs": inputs, "outcome": verdict, "refusal": None, "colour": None,
            "grants": [], "policy": None, "budget": {"wall_s": TIMEOUT_S, "rss_mib": 16384, "cores": 8},
            "elapsed_ms": int((time.monotonic() - start) * 1000),
            "detail": {"command": "python3 -IB formal/match_vs_rust.py " + " ".join(argv), "exit_code": 0 if ok else 1,
                       "planted": args.planted, **counts},
        }
        with args.log.open("a", encoding="utf-8") as f:
            f.write(json.dumps(row, ensure_ascii=False) + "\n")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

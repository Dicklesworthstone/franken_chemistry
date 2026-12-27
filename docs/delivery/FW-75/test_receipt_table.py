#!/usr/bin/env python3
"""Compare each FW-75.10 truth-table entry and retain the first disagreement.

With no arguments run the independent unit checks. The full replay also needs
receipt_table.py's live log and the captured output of the compiled Rust test.
"""
from __future__ import annotations

import argparse
from collections import Counter
import itertools
import json
from pathlib import Path
import re
import subprocess
import sys
import time
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import receipt_table as rt
from receipt_table import CODES, MET, MISS, NA, PENDING, POSITIONS, REV, ROOT, RUNG, TRIP, bc, er, parity, require

RUST_TEST = "fw75_10_exhaustive_rung_and_missing_leaves"
RUST_COMMAND = f"cargo test --locked -j 1 -p xtask --test bd_063_gate_records {RUST_TEST} -- --exact --nocapture --test-threads=1"
STATES = (MET, PENDING, MISS, NA)
SIX_GATES = (*POSITIONS[:-1], RUNG)
TABLES = {
    "dispositions": (1, 63, 4032), "missing": (1, 728, 14896),
    "reuse/absent": (64, 4032, 0), "exact/absent": (1, 4095, 0),
    "reuse/failed": (64, 665, 3367), "exact/failed": (1, 728, 3367),
}


def transcript(raw, vi):
    """Never substitute a Python reconstruction for a missing Rust run."""
    match = re.findall(r"FW-75\.10 dispositions (b3:[0-9a-f]{64}) (b3:[0-9a-f]{64}) (b3:[0-9a-f]{64}) ([MPF]{4096})(?=\s)", raw)
    require(len(match) == 1 and raw.count(RUST_TEST) == 1
            and raw.count("test result:") == 1
            and "test result: ok. 1 passed; 0 failed; 0 ignored;" in raw, "incomplete Rust test")
    source, test, digest, table = match[0]
    require(source == vi.b3_file(ROOT / "xtask/src/check_gates/mod.rs")
            and test == vi.b3_file(ROOT / "xtask/tests/bd_063_gate_records.rs")
            and digest == vi.b3_bytes(table.encode()), "stale source or changed Rust output")
    return dict(zip(itertools.product(STATES, repeat=6), table, strict=True)), source, test, digest


def observations(raw, design):
    """Require all physical cases from one verifier and the current live driver."""
    pending = {(policy, name): changes for name, changes in [*rt.trials(), ("historical", {})]
               for policy in rt.POLICIES}
    observed = {}
    for line in raw.splitlines():
        row = bc.loads_strict(line, "live report")
        prefix, policy, name = row["stage"].split("/")
        require(prefix == "FW-75.10" and (policy, name) in pending, "unexpected or repeated live case")
        expected = rt.forecast(name, pending.pop((policy, name)), policy == "exact")
        require(all(row["inputs"].get(k) == v for k, v in design.items()), "changed verifier or driver")
        require(row["outcome"] == "PASS" and row["first_diff"] is None and row["skipped"] == []
                and row["actual"] == row["expected"] == expected and row["receipt_policy"] == policy,
                "unverified result: " + row["stage"])
        observed[policy, name] = row["actual"]
    require(not pending, f"missing live cases: {sorted(pending)[:3]}")
    return observed


def disposition_cases(missing):
    """Use the exit draft's raw-record path. No Rust decision is injected."""
    alphabet = (*STATES, None) if missing else STATES
    for state in itertools.product(alphabet, repeat=6):
        f = {"candidate": REV, "require_exact_commit": False, "gates": {}}
        for key, value in zip(SIX_GATES, state):
            parity._apply_python_leaf(f, key, value)
        want = parity.independent_oracle(state)
        if missing:
            require(want == parity.independent_oracle(tuple(x or PENDING for x in state)), "missing rule changed")
        yield state, want, er.gate_line(f, RUNG).disposition, tuple(x or PENDING for x in state)


def receipt_cases(policy, defect, observed):
    """Factor the independent positions only after measuring each live substitution.

    The lookup covers receipt->leaf. The verified-leaf path in the draft and
    the compiled Rust table both reduce the resulting word. The independent
    expectation uses only receipt kinds and policy, never either lookup.
    """
    alphabet = ("exact", "carried", "stale", defect)
    seats = {}
    for key in POSITIONS:
        for kind in alphabet:
            name = "control" if kind == "exact" else kind + "-" + key.split("/")[-1]
            disposition, basis = observed[policy, name]["leaves"][key]
            seats[key, kind] = {"disposition": disposition, "receipt": basis, "reason": kind}
    allowed = {"exact", "carried"} if policy == "reuse" else {"exact"}
    for word in itertools.product(alphabet, repeat=6):
        want = MISS if "failed" in word else MET if set(word) <= allowed else PENDING
        leaves = {k: seats[k, v] for k, v in zip(POSITIONS, word)}
        # A valid parent supplies no answer to the Python reducer. Invalid
        # parents, which may only narrow the result, are exercised live.
        f = {"candidate": REV, "require_exact_commit": policy == "exact",
             "verification": {"leaves": leaves, "rung": None},
             "gates": {k: {"date": "2026-12-26", "commit": rt.ANCESTOR if v in ("stale", "carried") else REV}
                       for k, v in zip(SIX_GATES, word)}}
        yield word, want, er.gate_line(f, RUNG).disposition, tuple(leaves[k]["disposition"] for k in POSITIONS)


def run_table(name, table, measured, record, cases, vi):
    started = time.monotonic()
    rows = disposition_cases(name == "missing") if "/" not in name else receipt_cases(*name.split("/"), measured)
    letters = []
    record.update(command=RUST_COMMAND, expected=list(TABLES[name]), exit_code=0, outcome="PASS")
    before = started
    for i, (word, want, actual, state) in enumerate(rows):
        rust = table[state]
        letters.append(rust)
        diff = None if rust == CODES[want] and actual == want else f"{name}[{i}] {word}: {want} vs {rust}, {actual}"
        if diff and record["first_diff"] is None:
            record.update(first_diff=diff, outcome="FAIL", exit_code=1)
        row = record | {"stage": record["stage"] + "/" + str(i), "word": list(word),
                        "expected": want, "actual_python": actual, "actual_rust": rust,
                        "outcome": "FAIL" if diff else "PASS", "first_diff": diff, "exit_code": int(bool(diff)),
                        "elapsed_ms": round(1000 * (time.monotonic() - before))}
        cases.write(rt.encoded(row))
        before = time.monotonic()
    totals = Counter(letters)
    record.update(actual=[totals[s] for s in "MPF"], rows=len(letters),
                  ordered_b3=vi.b3_bytes("".join(letters).encode()),
                  elapsed_ms=round(1000 * (time.monotonic() - started)))
    if record["actual"] != record["expected"] or len(letters) != sum(TABLES[name]):
        record.update(outcome="FAIL", exit_code=1, first_diff=record["first_diff"] or "incorrect census")


def replay():
    parser = argparse.ArgumentParser(description=__doc__)
    for flag in ("xtask-bin", "rust-test-log", "live-log", "case-log", "summary"):
        parser.add_argument("--" + flag, type=Path, required=True)
    args = parser.parse_args()
    vi = bc.load_verify_index()
    binary = args.xtask_bin.resolve(strict=True)
    live = args.live_log.read_bytes()
    measured = observations(live.decode(), rt.design(vi, binary))
    rust = args.rust_test_log.read_bytes()
    table, source, test, digest = transcript(rust.decode(), vi)
    inputs = {"rust_source": source, "rust_test": test, "rust_table": digest, "rust_transcript": vi.b3_bytes(rust),
              "live": vi.b3_bytes(live), "comparison": vi.b3_file(Path(__file__)), "verifier": vi.b3_file(binary)}
    rev = er.revision("HEAD")
    records = []
    with args.case_log.open("xb") as cases:
        for name in TABLES:
            record = rt.event("table/" + name, rev, inputs)
            run_table(name, table, measured, record, cases, vi)
            print(name, record["actual"], record["first_diff"], flush=True)
            records.append(record)
    address = vi.b3_file(args.case_log)
    with args.summary.open("xb") as out:
        out.write(live)
        for record in records:
            record["inputs"]["case_log"] = address
            out.write(rt.encoded(record))
    for path in (args.case_log, args.summary):
        subprocess.run([str(binary), "check-log", str(path)], check=True, timeout=180)
        print(path, vi.b3_file(path))
    return int(any(r["outcome"] != "PASS" for r in records))


class TestReceiptTable(unittest.TestCase):
    def test_oracle_and_positions(self):
        self.assertEqual(POSITIONS, tuple(rt.SIX))
        self.assertEqual(STATES, parity.FOUR_STATES)
        for i in range(6):
            for value, result in [(None, PENDING), (MET, MET), (MISS, MISS), (PENDING, PENDING), (NA, MISS)]:
                word = [MET] * 6
                word[i] = value
                self.assertEqual(parity.independent_oracle(word), result)
                word[(i + 1) % 6] = MISS
                self.assertEqual(parity.independent_oracle(word), MISS)
        for bad in [(MET,) * 5, ("unknown",) * 6]:
            with self.assertRaises(ValueError):
                parity.independent_oracle(bad)

    def test_all_dispositions_and_absences(self):
        for name in ("dispositions", "missing"):
            totals = Counter()
            for word, want, actual, _ in disposition_cases(name == "missing"):
                self.assertEqual(actual, want, word)
                totals[actual] += 1
            self.assertEqual(tuple(totals[k] for k in CODES), TABLES[name])

    def test_receipt_products_on_predicted_singles(self):
        # Test the enumeration separately from the required physical run.
        for policy in rt.POLICIES:
            predicted = {(policy, name): rt.forecast(name, changes, policy == "exact")
                         for name, changes in rt.trials()}
            for defect in ("absent", "failed"):
                totals = Counter()
                for word, want, actual, state in receipt_cases(policy, defect, predicted):
                    self.assertEqual(want, actual, word)
                    self.assertEqual(want, parity.independent_oracle(state), word)
                    totals[actual] += 1
                self.assertEqual(tuple(totals[k] for k in CODES), TABLES[policy + "/" + defect])

    def test_raw_and_effective_are_separate(self):
        for policy in rt.POLICIES:
            bad = rt.forecast("failed-record", {}, policy == "exact")
            self.assertEqual((bad["raw"], bad["counts"], bad["rung"]), ([30, 0], [28, 0, 1], MISS))
            claim = rt.forecast("claim-scope", {}, policy == "exact")
            self.assertEqual((claim["rust_exit"], claim["claims_exit"], claim["rung"]), (0, 1, MET))
            parent = rt.forecast("duplicate", {}, policy == "exact")
            self.assertEqual((parent["counts"], parent["rung"]), ([29, 0, 0], MISS))

    def test_missing_and_duplicate_logs_are_not_evidence(self):
        with self.assertRaises(ValueError):
            observations("", {})
        with self.assertRaises(ValueError):
            transcript("test result: ok. 1 passed; 0 failed; 0 ignored;", None)
        control = rt.forecast("control", {}, False)
        record = rt.event("reuse/control", REV, {}) | {
            "outcome": "PASS", "actual": control, "expected": control, "receipt_policy": "reuse",
        }
        with self.assertRaisesRegex(ValueError, "repeated"):
            observations((rt.encoded(record) * 2).decode(), {})
        record["skipped"] = ["gate"]
        with self.assertRaisesRegex(ValueError, "unverified"):
            observations(rt.encoded(record).decode(), {})


if __name__ == "__main__":
    if "--live-log" in sys.argv or "--help" in sys.argv:
        raise SystemExit(replay())
    unittest.main()

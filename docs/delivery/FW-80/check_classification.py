#!/usr/bin/env python3
"""Check docs/delivery/FW-80/CLASSIFICATION.tsv against the tracker and the plan (FW-80.01).

    check_classification.py            every open M0-exit bead once, every row or gate real, every dependency listed
    check_classification.py --test     the same checks on planted mistakes

What a pass does NOT prove: that a bead's remaining work was judged correctly. A person or agent read each bead.
"""
from __future__ import annotations

import json
import pathlib
import re
import sys

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[2]
EPICS = ("027", "062", "063", "068", "069", "074", "075", "561", "603")
LEFT = {"run", "write", "code", "owner"}
RUNS = set("ABCDEFG")


def tracker(text: str) -> tuple[dict[str, str], dict[str, set[str]]]:
    """The open non-epic beads under the nine epics (id to number), and what each of them still waits on among them."""
    rows = {r["id"]: r for r in map(json.loads, filter(str.strip, text.splitlines()))}
    is_open = lambda r: r["status"] not in ("closed", "tombstone")
    edges = lambda r, kind: {d["depends_on_id"] for d in r.get("dependencies") or [] if d["type"] == kind}
    epics = {i for i, r in rows.items() if r["issue_type"] == "epic" and re.match(rf"BD-(?:{'|'.join(EPICS)})\b(?!\.)", r["title"])}
    beads = {i: r["title"].split()[0] for i, r in rows.items() if is_open(r) and r["issue_type"] != "epic" and edges(r, "parent-child") & epics}
    return beads, {i: edges(rows[i], "blocks") & beads.keys() for i in beads}


def findings(tsv: str, beads: dict[str, str], waits: dict[str, set[str]], plan: str) -> list[str]:
    bad, seen, needed = [], {}, set()
    for line in tsv.splitlines()[1:]:
        number, bead, serves, left, runs, reason = line.split("\t")
        if bead in seen:
            bad.append(f"{number}: listed twice")
        seen[bead] = number
        if beads.get(bead, number) != number:
            bad.append(f"{number}: {bead} is {beads[bead]}")
        if serves != "none":
            needed.add(bead)
            if not (re.fullmatch("row [1-9]", serves) or serves.startswith("G-") and re.search(rf"{re.escape(serves)}(?![\w-])", plan)):
                bad.append(f"{number}: {serves} is not in the plan")
        if left not in LEFT or not (runs == "-" or set(runs.split()) <= RUNS) or not reason:
            bad.append(f"{number}: bad fields")
    bad += [f"{n}: open, but not listed" for i, n in sorted(beads.items(), key=lambda x: x[1]) if i not in seen]
    # A bead that serves no row is still needed while a needed bead waits on it, and its reason has to say so.
    reasons = {l.split("\t")[1]: l.split("\t")[5] for l in tsv.splitlines()[1:]}
    for i in sorted(needed & beads.keys()):
        for d in sorted(waits[i] - needed):
            if d in reasons and "waits on it" not in reasons[d]:
                bad.append(f"{beads[i]}: waits on {beads[d]}, which is marked none without saying so")
    return bad


def self_test() -> int:
    beads = {"a": "BD-075.01", "b": "BD-075.02", "c": "BD-075.03"}
    waits = {"a": set(), "b": {"a"}, "c": {"b"}}
    head = "bead\tid\tserves\tleft\truns\treason\n"
    row = lambda i, serves="row 1", reason="r", left="run", runs="A": f"{beads[i]}\t{i}\t{serves}\t{left}\t{runs}\t{reason}\n"
    good = head + row("a") + row("b", "G-SUB-103") + row("c")
    failures = []

    def check(name, tsv, needle):
        got = findings(tsv, beads, waits, "| G-SUB-103 |")
        if (needle is None) != (not got) or (needle and not any(needle in g for g in got)):
            failures.append(f"{name}: {got}")

    check("honest", good, None)
    check("a missing bead", head + row("a") + row("b"), "not listed")
    for wrong in ("row 0", "row 12", "row "):
        check(f"no such row: {wrong!r}", good.replace("row 1", wrong, 1), "not in the plan")
    check("a gate that does not exist", good.replace("G-SUB-103", "G-SUB-104"), "not in the plan")
    check("a needed bead that waits on none", head + row("a", "none") + row("b") + row("c"), "waits on BD-075.01")
    check("the same, explained", head + row("a", "none", "BD-075.02 waits on it") + row("b") + row("c"), None)
    check("listed twice", good + row("a"), "listed twice")
    check("an unknown run", good.replace("\tA\t", "\tZ\t", 1), "bad fields")
    print("\n".join(failures) or "check_classification: all self-tests pass")
    return 1 if failures else 0


def main() -> int:
    if sys.argv[1:] == ["--test"]:
        return self_test()
    beads, waits = tracker((ROOT / ".beads/issues.jsonl").read_text(encoding="utf-8"))
    tsv = (HERE / "CLASSIFICATION.tsv").read_text(encoding="utf-8")
    bad = findings(tsv, beads, waits, (ROOT / "COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md").read_text(encoding="utf-8"))
    print("\n".join(bad) or f"{len(beads)} open beads, each listed once")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())

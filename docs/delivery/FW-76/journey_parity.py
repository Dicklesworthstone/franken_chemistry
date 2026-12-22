#!/usr/bin/env python3
"""FW-76.05: compare receipts of `fchem journey run` with those of `cargo xtask journey run` at the same revision.

    python3 -I journey_parity.py ENVELOPES.jsonl RECEIPT.json...
    FCHEM_GIT_REV=<commit> python3 -I journey_parity.py --run NEW_FOLDER

The second form builds both programs, runs all four M0 runs with each, and compares them. It needs the repository root as
the working directory, and FCHEM_GIT_REV because both programs record it.

ENVELOPES.jsonl holds one `fchem journey run ... --format json` result per line. Each RECEIPT.json is a file that
`xtask` wrote. The two lists must hold the same runs. Everything in a receipt counts except how long the run took.
"""
import copy
import hashlib
import json
import os
import re
import subprocess
import sys
from pathlib import Path

# What a second run of the same journey does not repeat: times, and the memory peak of the process.
TIMES = [
    ("budget_used", "wall_ms"),
    ("stages", "charged_ms"),
    ("resources", "charges", "elapsed_wall", "value"),
    ("resources", "charges", "cpu_seconds", "value"),
    ("resources", "charges", "cpu_seconds", "estimated"),
    ("resources", "attempts", "interval"),
    ("resources", "attempts", "cpu_ticks"),
    ("resources", "attempts", "overrun_ticks"),
    ("resources", "attempts", "rss_peak_diag"),
]


RUNS = [("J-A-01", "known-answer"), ("J-A-01", "real-anchor"), ("J-B-01", None), ("J-B-02", None)]
FCHEM = ["cargo", "run", "-q", "-j", "2", "--locked", "--manifest-path", "annex/Cargo.toml", "-p", "fchem-cli", "--"]
XTASK = ["cargo", "run", "-q", "-j", "2", "--locked", "-p", "xtask", "--"]


def science(receipt):
    """The receipt without its times."""
    receipt = copy.deepcopy(receipt)
    for *where, field in TIMES:
        part = receipt
        for step in where:
            part = part[step]
        for entry in part if isinstance(part, list) else [part]:
            del entry[field]
    return receipt


def digest(receipt):
    text = json.dumps(science(receipt), sort_keys=True, separators=(",", ":"), ensure_ascii=False)
    return "sha256:" + hashlib.sha256(text.encode()).hexdigest()


def differences(ours, theirs):
    """What differs, by run. `ours` and `theirs` are lists of receipts."""
    found, by_run = [], []
    for receipts in (ours, theirs):
        runs = {(r["journey"], r["profile"]): r for r in receipts}
        if len(runs) != len(receipts):
            found.append("a run is given twice")
        by_run.append(runs)
    ours, theirs = by_run
    for run in sorted(set(ours) | set(theirs), key=str):
        if run not in ours or run not in theirs:
            found.append(f"{run}: only one side has it")
            continue
        try:
            a, b = science(ours[run]), science(theirs[run])
        except (KeyError, TypeError) as e:
            found.append(f"{run}: a receipt has no {e}")
            continue
        found += [f"{run}: {key} differs" for key in sorted(set(a) | set(b)) if a.get(key) != b.get(key)]
    return found


def planted(receipts):
    """Defects that the comparison must find in a true copy."""
    def without_stages(r):
        del r["stages"]

    def fewer_stages(r):
        r["stages"].pop()

    def other_colour(r):
        r["stages"][0]["claim_colour"] = "Validated"

    def other_revision(r):
        r["git_rev"] = "0" * 40

    def without_resources(r):
        del r["resources"]

    def other_memory(r):
        r["resources"]["charges"]["charged_memory"]["value"] += 1

    def more_attempts(r):
        r["resources"]["attempts"].append(r["resources"]["attempts"][0])

    for defect in (without_stages, fewer_stages, other_colour, other_revision, without_resources, other_memory,
                   more_attempts):
        changed = copy.deepcopy(receipts)
        defect(changed[0])
        if not differences(changed, receipts):
            return f"{defect.__name__} was not found"
    if not differences(receipts[1:], receipts):
        return "a missing run was not found"
    longer = copy.deepcopy(receipts)
    longer[0]["budget_used"]["wall_ms"] += 1
    longer[0]["resources"]["charges"]["elapsed_wall"]["value"] += 1
    longer[0]["resources"]["attempts"][0]["interval"][1] += 1
    return "a longer run counted as a difference" if differences(longer, receipts) else None


def run_both(folder):
    """Run every journey with both programs. Returns the arguments for `main`."""
    if not re.fullmatch("[0-9a-f]{40}", os.environ.get("FCHEM_GIT_REV", "")):
        sys.exit("set FCHEM_GIT_REV to the commit being built")
    folder = Path(folder)
    folder.mkdir(parents=True)
    envelopes, files = folder / "fchem.jsonl", []
    for journey, profile in RUNS:
        chosen = ["--profile", profile] if profile else []
        ran = subprocess.run([*FCHEM, "journey", "run", journey, *chosen, "--format", "json"],
                             stdout=subprocess.PIPE, check=True)
        with envelopes.open("ab") as out:
            out.write(ran.stdout)
        # Each run gets its own ledger, so no run becomes the baseline of another.
        ledger = folder / f"xtask-{journey}-{profile}"
        subprocess.run([*XTASK, "journey", "run", journey, *chosen, "--out-root", ledger], check=True)
        written = (ledger / "ledger/journeys" / journey).glob("*.json")
        files += [path for path in written if not path.name.startswith("baseline")]
    return envelopes, *files


def main(envelopes, *files):
    with open(envelopes, encoding="utf-8") as lines:
        ours = [json.loads(line)["payload"]["receipt"] for line in lines if line.strip()]
    theirs = []
    for name in files:
        with open(name, encoding="utf-8") as file:
            theirs.append(json.load(file))
    if not theirs:
        return "no xtask receipt was given"
    problem = planted(theirs)
    if problem:
        return f"the comparison itself is broken: {problem}"
    found = differences(ours, theirs)
    if found:
        return "\n".join(found)
    for receipt in ours:
        print(f"MATCH {receipt['journey']} {receipt['profile']} {receipt['verdict']['colour']} "
              f"{receipt['git_rev']} {digest(receipt)}")
    return None


if __name__ == "__main__":
    if len(sys.argv) < 3:
        sys.exit(__doc__)
    given = run_both(sys.argv[2]) if sys.argv[1] == "--run" else sys.argv[1:]
    sys.exit(main(*given))

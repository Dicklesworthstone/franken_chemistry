#!/usr/bin/env python3
"""FW-76.05: compare receipts of `fchem journey run` with those of `cargo xtask journey run` at the same revision.

    python3 -I journey_parity.py ENVELOPES.jsonl RECEIPT.json...
    FCHEM_GIT_REV=<commit> python3 -I journey_parity.py --run NEW_FOLDER

The second form builds both programs, runs all four M0 runs with each, and compares them. It needs the repository root as
the working directory, and FCHEM_GIT_REV because both programs record it.

ENVELOPES.jsonl holds one `fchem journey run ... --format json` result per line. Each RECEIPT.json is a file that
`xtask` wrote. The two lists must hold the same runs. Check each full, current receipt before
comparing the results. Only elapsed time, per-attempt CPU, diagnostic RSS and their derived timing totals may vary.
The command does not certify archival baselines predating the BD-075.07 contract.
"""
import copy
import hashlib
import json
import os
import re
import runpy
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[2] / "planning/tools"))
from journey_receipt import check_resources, mask_observations

parse_json = runpy.run_path(str(HERE.parent / "fixture_schema.py"))["parse_json"]


RUNS = [("J-A-01", "known-answer"), ("J-A-01", "real-anchor"), ("J-B-01", None), ("J-B-02", None)]
FCHEM = ["cargo", "run", "-q", "-j", "1", "--locked", "--manifest-path", "annex/Cargo.toml", "-p", "fchem-cli", "--"]
XTASK = ["cargo", "run", "-q", "-j", "1", "--locked", "-p", "xtask", "--"]


def science(receipt):
    """Retain all deterministic fields, including which observations were actually available."""
    check_resources(receipt)
    result = copy.deepcopy(receipt)
    mask_observations(result, 0)
    return result


def canonical(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=False, allow_nan=False)


def digest(receipt):
    text = canonical(science(receipt))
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
        except (KeyError, TypeError, AttributeError, ValueError) as e:
            found.append(f"{run}: invalid receipt: {e}")
            continue
        # A missing key differs from a null field, and a boolean differs from its integer conversion.
        for key in sorted(set(a) | set(b)):
            if key not in a or key not in b or canonical(a[key]) != canonical(b[key]):
                found.append(f"{run}: {key} differs")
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

    if not receipts or not receipts[0]["resources"]["attempts"]:
        return "no attempt for the timing control"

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
    changed = copy.deepcopy(receipts)
    changed[0]["budget_used"]["wall_ms"] += 1
    if not differences(changed, changed):
        return "two copies of an incorrect charge were accepted"

    # Move the last end tick out by one. A real slowdown changes the stage,
    # the run total and, for an estimated attempt, the CPU charge as well.
    longer = copy.deepcopy(receipts)
    first = longer[0]
    charges = first["resources"]["charges"]
    attempts = first["resources"]["attempts"]
    last = attempts[-1]
    if charges["elapsed_wall"]["value"] == charges["elapsed_wall"]["cap"]:
        # Keep the full-budget control within its declared limit.
        for item in attempts:
            item["interval"] = [tick + 1 for tick in item["interval"]]
    else:
        last["interval"][1] += 1
        if last["cpu_estimated"]:
            last["cpu_ticks"] += last["cores"]
            charges["cpu_seconds"]["value"] += last["cores"]
            charges["cpu_seconds"]["estimated"] += last["cores"]
        charges["elapsed_wall"]["value"] += 1
        first["budget_used"]["wall_ms"] += 1
        stage = next(s for s in first["stages"] if s["name"] == last["stage"])
        stage["charged_ms"] += 1
    return "a timing change counted as a difference" if differences(longer, receipts) else None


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
        ours = [parse_json(line, str(envelopes))["payload"]["receipt"] for line in lines if line.strip()]
    theirs = []
    for name in files:
        with open(name, encoding="utf-8") as file:
            theirs.append(parse_json(file.read(), str(name)))
    if not theirs:
        return "no xtask receipt was given"
    found = differences(ours, theirs)
    if found:
        return "\n".join(found)
    problem = planted(theirs)
    if problem:
        return f"the comparison itself is broken: {problem}"
    for receipt in ours:
        print(f"MATCH {receipt['journey']} {receipt['profile']} {receipt['verdict']['colour']} "
              f"{receipt['git_rev']} {digest(receipt)}")
    return None


if __name__ == "__main__":
    if len(sys.argv) < 3:
        sys.exit(__doc__)
    given = run_both(sys.argv[2]) if sys.argv[1] == "--run" else sys.argv[1:]
    sys.exit(main(*given))

"""Does the G-DATA-90 record count for a revision? (BD-554.10; plan §49.3 rule 2, §50.0)

    python3 -I docs/delivery/BD-554/check_gate_evidence.py [REVISION]     # default HEAD

Exit 0 when every arm passed in both directions and the record binds REVISION: either it names that commit, or every
file the gate reads is the same there. Any other revision leaves the gate PENDING and exits 1. Two log lines go to
stdout: the record itself, and a copy bound to a revision with other inputs, which must read PENDING.
"""
import copy
import datetime
import json
from pathlib import Path
import subprocess
import sys
import time

ROOT = Path(__file__).resolve().parents[3]
RECORD = ROOT / "docs/delivery/BD-554/gate_evidence.json"
PAGE = ROOT / "docs/delivery/gates/G-DATA-90.md"
ARMS = {"a-joint", "a-balance", "a-command", "b-nonlinear", "c-denominator"}
LEDGER = "ingested into `fchem-ledger` at BD-142 (§50.0; D1P-025, no BD-084 wait)"


def git(*args):
    return subprocess.run(["git", *args], cwd=ROOT, capture_output=True, text=True, check=True).stdout


def b3(data):
    out = subprocess.run(["b3sum", "--no-names"], input=data, capture_output=True, check=True).stdout
    return "b3:" + out.decode().strip()


def input_digest(revision, paths):
    """Names and contents of every file the gate reads, from the Git tree."""
    return b3(git("ls-tree", "-r", revision, "--", *paths).encode())


def problems(record, page, revision):
    found = []
    commit, paths = record["commit"], record["execution_inputs"]
    if record["execution_input_digest"] != input_digest(commit, paths):
        found.append(f"the input digest is not that of {commit}")
    if commit != revision and record["execution_input_digest"] != input_digest(revision, paths):
        found.append(f"stale: bound to {commit}, and the gate's inputs differ at {revision}")
    if {arm["arm"] for arm in record["gates"]} != ARMS:
        found.append("an arm is missing")
    for arm in record["gates"]:
        if (arm["planted_outcome"], arm["honest_outcome"]) != ("FAIL", "PASS"):
            found.append(f"{arm['arm']}: needs a planted FAIL and an honest PASS")
        for test in arm["planted_test"], arm["honest_test"]:
            path, name = test.split("::")
            present = git("ls-tree", "--name-only", commit, "--", path).strip() == path
            source = git("show", f"{commit}:{path}") if present else ""
            if f"fn {name}()" not in source or arm["test_file_blake3"][path] != b3(source.encode()):
                found.append(f"{arm['arm']}: {test} is not in {commit} as recorded")
            elif "#[ignore" in source.split(f"fn {name}()")[0][-200:]:
                found.append(f"{arm['arm']}: {test} is ignored")
    for text in "INV-DATA-90", "ADR-090", commit, record["execution_input_digest"], record["fallback"], LEDGER:
        if text not in page:
            found.append(f"the page does not state {text!r}")
    return found


def line(stage, record, revision, found, started):
    digest = b3(json.dumps(record, sort_keys=True).encode())
    print(json.dumps({
        "ts": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"), "run": "local",
        "bead": "BD-554.10", "journey": None, "stage": stage, "crate": "fchem-formulation", "git_rev": revision,
        "inputs": {"record": digest}, "outcome": "PASS", "refusal": None, "colour": None, "grants": [],
        "policy": None, "budget": {"wall_s": 60, "rss_mib": 512, "cores": 1},
        "elapsed_ms": round(1000 * (time.monotonic() - started)),
        "gate": "PENDING" if found else "PASS", "bound_to": record["commit"], "found": found,
    }))


def main():
    started = time.monotonic()
    revision = git("rev-parse", (sys.argv[1:] or ["HEAD"])[0] + "^{commit}").strip()
    record, page = json.loads(RECORD.read_text(encoding="utf-8")), PAGE.read_text(encoding="utf-8")
    found = problems(record, page, revision)
    if found:
        sys.exit(f"G-DATA-90 is PENDING at {revision}:\n  " + "\n  ".join(found))
    line("gate-record", record, revision, found, started)
    stale = copy.deepcopy(record)
    stale["commit"] = record["before"]
    stale["execution_input_digest"] = input_digest(record["before"], record["execution_inputs"])
    found = problems(stale, page.replace(record["commit"], stale["commit"]), revision)
    if not any(reason.startswith("stale:") for reason in found):
        sys.exit("a record bound to a revision with other inputs was accepted")
    line("gate-record-stale", stale, revision, [r for r in found if r.startswith("stale:")], started)


if __name__ == "__main__":
    main()

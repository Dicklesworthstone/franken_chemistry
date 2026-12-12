"""Check the committed G-DATA-14 receipt against a Git candidate (§49.3, §50.0)."""
import argparse
import datetime
import json
import re
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
RECORD = "docs/delivery/G-DATA-14.toml"
EVENTS = "docs/delivery/G-DATA-14.jsonl"
OUTPUTS = {RECORD, EVENTS, ".beads/issues.jsonl"}
COMMAND = "cargo test -j 1 --locked -p xtask --test g_sub_03_stack_lock --test cgo_01 -p fchem-packs --test measurement_events --test mvc --test contract_readback --no-fail-fast -- --nocapture --test-threads=1"
ARMS = {"unit": "unit", "decimal-shift": "value", "swapped-axes": "axes",
        "missing-uncertainty": "uncertainty", "agreeing-pair": None}


def digest(data):
    return subprocess.check_output(["b3sum"], input=data).split()[0].decode()


def projection(rev):
    # A conservative superset of cargo dep-info. Bind the modes, paths and
    # Git object IDs of the entire exported tree, including all configs, pins,
    # tools, policies and fixtures. Only receipts and the tracker are outputs.
    tree = subprocess.check_output(["git", "ls-tree", "-rz", "--full-tree", rev], cwd=ROOT)
    entries = [e for e in tree.split(b"\0") if e and e.split(b"\t", 1)[1].decode() not in OUTPUTS]
    return digest(b"g-data-14-v1\0" + COMMAND.encode() + b"\0" + b"\0".join(entries))


def require(ok, reason):
    if not ok:
        raise ValueError(reason)


def verify(record, payload, candidate):
    rev = record["commit"]
    require(re.fullmatch("[0-9a-f]{40}", rev), "invalid execution revision")
    require(record["schema"] == "fchem.gate-evidence.v0" and record["gate"] == "G-DATA-14"
            and record["owner"] == "data lead" and record["command"] == COMMAND
            and record["on_failure"] == "KILL-DATA-02" and record["status"] == "PASS", "gate scope")
    require(record["execution_input_digest"] == projection(rev) == projection(candidate), "stale candidate")
    require(record["ledger"] == "ingested into fchem-ledger at BD-142 (§50.0; D1P-025, no BD-084 wait)"
            and record["threshold"] == "all planted errors caught, no honest pair flagged", "gate definition")
    require(record["artefact"] == EVENTS and record["blake3"] == digest(payload), "receipt digest")
    require(record["value"] == {"planted": 12, "caught": 12, "honest": 15, "false_flags": 0}, "counts")
    expected = {f"G-DATA-14/{arm}/{i}/{side}": [flag] if side == "planted" else []
                for arm, flag in ARMS.items() for i in range(3)
                for side in (["honest", "planted"] if flag else ["honest"])}
    pairs = set()
    matched = {}
    for line in payload.splitlines():
        row = json.loads(line)
        stage, cli = row["stage"], row["cli_event"]
        require(stage in expected, f"unexpected or repeated fixture {stage}")
        flags = expected.pop(stage)
        for event, bead, outcome in [(row, "BD-121.06", "PASS"), (cli, "BD-121.05", "FAIL" if flags else "PASS")]:
            require(event["git_rev"] == rev and event["bead"] == bead and event["crate"] == "fchem-packs"
                    and event["outcome"] == outcome and event["flags"] == flags and event["journey"] is None
                    and event["colour"] is None and event["grants"] == [] and event["refusal"] is None
                    and event["policy"] is None and event["run"] and event["elapsed_ms"] >= 0
                    and event["budget"] == {"cores": 8, "rss_mib": 16384, "wall_s": 3600}, stage)
            require(datetime.datetime.fromisoformat(event["ts"]).date().isoformat() == record["date"], stage)
        inputs = row["inputs"]
        require(inputs == cli["inputs"] and set(inputs) == {"first", "second"}, stage)
        a, b = inputs["first"], inputs["second"]
        require(all(re.fullmatch("b3:[0-9a-f]{64}", v) for v in (a, b)) and a != b
                and cli["stage"] == f"diff/{a[3:]}-{b[3:]}", stage)
        fixture, side = stage.rsplit("/", 1)
        matched.setdefault(fixture, {})[side] = (a, b)
        pairs.add((a, b))
    for fixture, sides in matched.items():
        if "planted" in sides:
            require("honest" in sides and sides["planted"][0] == sides["honest"][0]
                    and sides["planted"][1] != sides["honest"][1], fixture)
    require(not expected and len(pairs) == 27, "missing or duplicate pair")


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--candidate", default="HEAD", help="Git revision under review")
    args = p.parse_args()
    try:
        rev = subprocess.check_output(
            ["git", "rev-parse", "--verify", "--end-of-options", args.candidate + "^{commit}"], cwd=ROOT, text=True
        ).strip()
        verify(tomllib.loads((ROOT / RECORD).read_text()), (ROOT / EVENTS).read_bytes(), rev)
    except (ValueError, TypeError, KeyError, OSError, subprocess.CalledProcessError) as error:
        print(f"PENDING G-DATA-14: {error}", file=sys.stderr)
        sys.exit(1)
    print(f"PASS G-DATA-14 {rev}: 12/12 planted caught, 15/15 honest clean")

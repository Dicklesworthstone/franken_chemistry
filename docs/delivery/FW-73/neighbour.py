"""FW-73.02. Compare a melting screen with measured neighbours. No downloads or corpus writes."""
import argparse
import csv
import hashlib
import io
import json
import subprocess
import sys
import time
import tomllib
from contextlib import chdir
from datetime import UTC, datetime
from pathlib import Path
from statistics import fmean

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
BD = HERE.parent / "BD-554"
EXTENSION = ROOT / "docs/lab-notebook/thermal-memory/extension"
sys.path[:0] = [str(HERE), str(BD)]
import thermal
from fw73_offline import RIGHTS, RULE, Denied, b3, workbook
from thermal_estimates import DomainError, check, report

SUFFIXES = {"acid": "(=O)O", "alcohol": "O", "alkane": ""}


def checked(path, expected):
    raw = path.read_bytes()
    check(hashlib.sha256(raw).hexdigest() == expected, f"Changed {path.name}",
          "Reconcile the record with its source and repeat the review before scoring.")
    return raw


def records():
    rule = tomllib.loads(checked(HERE / "neighbour_rule.toml", RULE).decode())
    check((rule["model"]["limit_K"], rule["model"]["offset"]) ==
          (thermal.crystal.LIMIT_K, thermal.crystal.OFFSET), "Calculator constants changed")
    raw = checked(HERE / "exposed_structures.tsv", rule["exposed_sha256"])
    rows = csv.DictReader(io.StringIO(raw.decode()), delimiter="\t")
    exposed = {row["input_smiles"]: row["MoleculeId"] for row in rows}
    check(len(exposed) == len(set(exposed.values())) == 59, "Incomplete exposure register")
    return rule, exposed


def predict(target, references_K, *, exploratory=False):
    """Explicit one or two references. The caller establishes comparability and permission to use them."""
    return thermal.melting(target, references_K, exploratory=exploratory, reference_error_K=0.5)


def select(target, library_K, *, exploratory=False):
    """Select by structure alone, before touching any temperatures. No fallback after a failed pair."""
    n, group = thermal.crystal.chain(target, exploratory=exploratory)
    check(not (n % 2 and group == "(=O)O"), "Odd acids failed the held-out comparison",
          "Measure the actual acid in its intended solid form.")
    check(isinstance(library_K, dict), "Expected a library of chain structures")
    available = {}
    for key in library_K:
        i, family = thermal.crystal.chain(key, exploratory=True)
        if family == group and (n - i) % 2 == 0 and n != i:
            available[i] = key
    pair = thermal.crystal.nearest_pair(n, available)
    check(pair is not None, "No admissible pair after withholding the target",
          "Measure two closer chains of the same parity, or supply one explicit reference.")
    return [available[i] for i in pair]


def compare(target, library_K, *, exploratory=False):
    pair = select(target, library_K, exploratory=exploratory)
    estimate = predict(target, {key: library_K[key] for key in pair}, exploratory=exploratory)
    return dict(estimate, selected=pair, basis="Supplied neighbours", scope_note="Comparable solids at ambient pressure")


def structures(panel, role, exposed):
    keys = ["C" * n + SUFFIXES[family] for family in panel["families"] for n in panel[role]]
    check(all(k in exposed for k in keys), "Scored structure missing from the exposure register")
    check(len({exposed[k] for k in keys}) == len(keys), "Duplicate molecular identity")
    return keys


def replay(workspace, name, inputs):
    """Check the complete provenance chain before opening a workbook. Return only aggregates."""
    rule, exposed = records()
    panel = rule["panels"][name]
    workbook(workspace, name, inputs)
    check(__debug__, "Replay requires the historical parser's source assertions")
    directory = workspace.resolve()
    sys.path.insert(0, str(EXTENSION))
    import crystal_score
    check(crystal_score.transfer.BRADLEY == rule["sources"]["bradley"]["sha256"], "Parser release changed")
    inputs["parser"] = b3((EXTENSION / "crystal_score.py").read_bytes())
    anchors, targets = (structures(panel, role, exposed) for role in ("references", "targets"))
    check({exposed[k] for k in anchors}.isdisjoint(exposed[k] for k in targets), "Leaked target identity")
    # The historical parser rechecks the digest of the very bytes it decodes.
    with chdir(directory):
        refs, n_refs = crystal_score.bradley(anchors)
        predicted = {k: compare(k, refs, exploratory=True)["tm_K"] for k in targets}
        observed, n_obs = crystal_score.bradley(targets)
    check(predicted.keys() == observed.keys() and len(predicted) == panel["count"], "Incomplete comparison")
    errors = [abs(predicted[key] - observed[key]) for key in targets]
    scoring = rule["scoring"]
    mae = fmean(errors)
    within = sum(e <= scoring["within_K"] for e in errors)
    matches = abs(mae - panel["mae_K"]) <= scoring["tolerance_K"] and within == panel["within"]
    return {
        "count": len(errors), "reference_entries": n_refs, "target_entries": n_obs,
        "mae_K": mae, "within": within, "difference_K": mae - panel["mae_K"],
        "expected_mae_K": panel["mae_K"], "expected_within": panel["within"],
        "outcome": "PASS" if matches else "FAIL",
    }


def events(workspace):
    rule, _ = records()
    run = "fw-73.02-" + str(time.time_ns())
    revision = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip()
    common = {path.name: b3(path.read_bytes()) for path in (HERE / "neighbour_rule.toml",
              HERE / "exposed_structures.tsv", HERE / "fw73_offline.py", Path(__file__),
              BD / "thermal.py", BD / "thermal_crystal.py")}
    for name, panel in rule["panels"].items():
        start = time.monotonic()
        inputs = dict(common)
        row = report(ts=datetime.now(UTC).isoformat(timespec="seconds"), run=run, bead=rule["bead"],
                     journey=None, stage="comparator", crate=None, git_rev=revision, inputs=inputs, refusal=None,
                     policy=None, budget={"cores": 1, "rss_mib": 2048, "wall_s": 120}, panel=name,
                     expected_count=panel["count"], attribution="Bradley, Williams and Lang, version 2 (CC0 1.0)",
                     doi=rule["sources"]["bradley"]["doi"], exposure="historical", count=0)
        try:
            row.update(replay(workspace, name, inputs))
        except Denied as exc:
            row.update(outcome="Unavailable", refusal=RIGHTS, cause=str(exc),
                       fix="Supply reviewed rights and a permitted offline copy before scoring.")
        except DomainError as exc:
            # A domain failure inside the registered panel is a failed replay.
            row.update(exc.detail, outcome="FAIL")
        except (AssertionError, OSError, ValueError, KeyError, IndexError) as exc:
            row.update(outcome="FAIL", refusal="FCHEM-RUNG-OUT-OF-DOMAIN",
                       cause=type(exc).__name__, fix="Check the local workbook against the frozen release.")
        row["elapsed_ms"] = round(1000 * (time.monotonic() - start))
        yield row


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--replay", type=Path, help="outside workspace containing quarantine/ and a permitted copy")
    args = parser.parse_args()
    try:
        rows = list(events(args.replay))
    except (OSError, ValueError, subprocess.SubprocessError) as exc:
        detail = exc.detail if isinstance(exc, DomainError) else report(
            refusal="FCHEM-RUNG-OUT-OF-DOMAIN", cause=type(exc).__name__, fix="Check the record, Git and b3sum.")
        print(json.dumps(detail))
        return 2
    for row in rows:
        print(json.dumps(row, allow_nan=False, sort_keys=True))
    if any(row["outcome"] == "FAIL" for row in rows):
        return 1
    return 2 if any(row["outcome"] != "PASS" for row in rows) else 0


if __name__ == "__main__":
    sys.exit(main())

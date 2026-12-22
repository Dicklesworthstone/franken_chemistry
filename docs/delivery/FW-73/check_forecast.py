"""FW-73.02. Check the eleven individual TRANSFER predictions against the archived lock, offline."""
import argparse
import json
import sys
from contextlib import chdir
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import neighbour as study
import test_replay as separate
from fw73_offline import RIGHTS, Denied, b3, workbook
from thermal_estimates import DomainError, check, report

# SERIES_LOCK in docs/lab-notebook/thermal-memory/extension/transfer_score.py.
LOCK = "3b6cfcfe5c3328adbb7fd67406212766b007352213fdcb122a4fa5820ff79635"


def compare_rows(rows, primary, independent, tolerance):
    """Require each prediction and ordered anchor pair to match. Panel means can hide a swap."""
    check(len(primary) == 11 and primary.keys() == independent.keys(), "Incomplete prediction sets")
    errors = []
    for key, result in primary.items():
        check(key in rows, "Missing locked prediction")
        row = rows[key]
        check(row["references"] == list(map(len, result["selected"])), "Changed reference selection")
        frozen = row["estimates_K"]["damped"]
        for value in (result["tm_K"], float(independent[key])):
            error = abs(value - frozen)
            check(error <= tolerance, "Changed locked prediction",
                  "Compare against the original TRANSFER calculation before using this rule.")
            errors.append(error)
    return max(errors)


def audit(workspace, forecast):
    rule, ids = study.records()
    panel = rule["panels"]["alkane_bradley"]
    inputs = {}
    data = workbook(workspace, "alkane_bradley", inputs)
    check(__debug__, "Keep the historical parser's input assertions enabled")
    raw = study.checked(forecast, LOCK)
    inputs["forecast"] = b3(raw)
    for path in (Path(__file__), HERE / "neighbour.py", HERE / "test_replay.py", HERE / "fw73_offline.py",
                 HERE / "neighbour_rule.toml", HERE / "exposed_structures.tsv",
                 study.BD / "thermal.py", study.BD / "thermal_crystal.py", study.EXTENSION / "crystal_score.py"):
        inputs[path.name] = b3(path.read_bytes())
    anchors, targets = (study.structures(panel, role, ids) for role in ("references", "targets"))
    check({ids[k] for k in targets}.isdisjoint(ids[k] for k in anchors), "Target leakage")
    sys.path.insert(0, str(study.EXTENSION))
    import crystal_score
    check(crystal_score.transfer.BRADLEY == rule["sources"]["bradley"]["sha256"], "Parser release changed")
    with chdir(workspace.resolve()):
        refs, count = crystal_score.bradley(anchors)
    primary = {key: study.compare(key, refs, exploratory=True) for key in targets}
    bank, _ = separate.medians(data)
    selected = {("alkane", i): bank["alkane", i] for i in panel["references"]}
    independent = {key: separate.from_bank(("alkane", len(key)), selected) for key in targets}
    tolerance = rule["scoring"]["tolerance_K"]
    worst = compare_rows(json.loads(raw)["rows"], primary, independent, tolerance)
    return report(outcome="PASS", attribution="Bradley, Williams and Lang, version 2 (CC0 1.0)",
                  doi=rule["sources"]["bradley"]["doi"], inputs=inputs, anchor_entries=count,
                  anchors=len(refs), targets=len(targets), comparisons=2 * len(targets),
                  tolerance_K=tolerance, largest_difference_K=worst)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--replay", required=True, type=Path, help="offline workspace containing quarantine/")
    parser.add_argument("--forecast", required=True, type=Path, help="original series-forecast.json")
    args = parser.parse_args()
    try:
        result = audit(args.replay, args.forecast)
    except Denied as exc:
        result = report(outcome="Unavailable", refusal=RIGHTS, cause=str(exc),
                        fix="Supply reviewed rights and a permitted offline copy.")
    except DomainError as exc:
        result = dict(exc.detail, outcome="FAIL")
    except (AssertionError, KeyError, OSError, ValueError) as exc:
        result = report(outcome="FAIL", refusal="FCHEM-RUNG-OUT-OF-DOMAIN", cause=type(exc).__name__,
                        fix="Check the forecast and the pinned offline workbook.")
    print(json.dumps(result, allow_nan=False, sort_keys=True))
    sys.exit({"PASS": 0, "FAIL": 1, "Unavailable": 2}[result["outcome"]])

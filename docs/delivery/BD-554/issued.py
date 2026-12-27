"""Check a staged fchem response before using the enclosed recipe, weighing or recharge."""
import argparse
from functools import cache
import json
from pathlib import Path
import runpy

HERE = Path(__file__).resolve().parent
ENVELOPE = "fchem.cli-envelope.v1"
recharge_matches = runpy.run_path(str(HERE / "receiver.py"))["matches"]
COMMANDS = {"recipe": ["formulate", "recipe"], "weighed": ["formulate", "weighed"],
            "empirical": ["formulate", "weighed"], "recharge": ["meso", "foam-coupled-recharge"]}


@cache
def validator():
    return runpy.run_path(str(HERE.parent / "FW-51" / "validate_envelope_v1.py"))["validate_envelope"]


def verb(argv):
    """Read only the command words. Never execute a replay handle or open a path in it."""
    if not argv or argv[0] != "fchem":
        return []
    words = []
    args = iter(argv[1:])
    for word in args:
        if word == "--":
            return (words + list(args))[:2]
        if word in ("--format", "--seed", "--budget-wall-s", "--out-receipt"):
            next(args, None)
        elif word not in ("--json", "--quiet"):
            words.append(word)
            if len(words) == 2:
                break
    return words


def matches(kind, report):
    if kind == "empirical":
        sample = report.get("sample")
        if report.keys() != {"source", "counts", "sample"} or not isinstance(sample, dict):
            return False
        rows = sample.get("reports")
        return (isinstance(rows, list) and 1 <= len(rows) <= 64
                and all(isinstance(r, dict) and matches("weighed", r) for r in rows))
    if report.get("ok") is not True or report.get("admitted") is not False or report.get("grants", []) != []:
        return False
    if kind == "weighed":
        return report.get("schema") == "fchem.weighed-feed.v1"
    if report.get("authority") != "unadmitted":
        return False
    if kind == "recipe":
        return report.get("schema") == "fchem.recipe.report.v1"
    return recharge_matches(report) and report.get("model_status") == "Estimated" and report.get("grants") == []


def issued(doc, kind):
    """Preserve direct example records and pass every payload on to the usual physical checks."""
    if doc is None or (doc.get("schema") != ENVELOPE and "payload" not in doc and "replay_handle" not in doc):
        return doc
    if kind == "sample":
        raise ValueError("this option needs an unweighted joint sample. Use cycles.py or reversible.py "
                         "with --empirical for counted observations")
    command = COMMANDS[kind]
    claim = "Estimated" if kind == "recharge" else "NoClaim"
    if (doc.get("schema") != ENVELOPE or doc.get("command") != command or doc.get("provenance") != "annex:fchem"
            or doc.get("claim_class") != claim or doc.get("refusal") is not None or doc.get("admitted") is not False
            or doc.get("grants") != [] or doc.get("writes_to_chemdb") is not False):
        raise ValueError(f"expected a successful, unadmitted fchem {' '.join(command)} response")
    # Only success can reach the validator, so no refusal codes are needed.
    errors = validator()(doc, set())
    if errors:
        raise ValueError(f"invalid fchem response ({errors[0][:240]})")
    if verb(doc["replay_handle"]["argv"]) != command or doc["passport"]["provenance"] != doc["inputs_blake3"]:
        raise ValueError("different fchem command or passport input identity")
    if not matches(kind, doc["payload"]):
        raise ValueError(f"expected a {kind} report in the fchem response")
    return doc["payload"]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("kind", choices=COMMANDS)
    parser.add_argument("response", help="CLI JSON file, or - for standard input")
    args = parser.parse_args()
    try:
        doc = runpy.run_path(str(HERE / "melt_window.py"))["read_observations"](args.response)
        if doc.get("schema") != ENVELOPE:
            raise ValueError("expected a complete fchem.cli-envelope.v1 response")
        print(json.dumps(issued(doc, args.kind), allow_nan=False))
    except (OSError, ArithmeticError, KeyError, TypeError, IndexError, AttributeError, ValueError, RuntimeError) as err:
        print(json.dumps(dict(refusal="FCHEM-IO-BRIDGE", admitted=False, grants=[], reason=str(err),
                              repair="Run the matching fchem command with --format json. Supply its complete response.")))
        raise SystemExit(2) from err


if __name__ == "__main__":
    main()

"""Shared offline receipt handling for follow-up studies with fixed input hashes."""
import argparse
import json
from pathlib import Path
import runpy
import sys

HERE = Path(__file__).resolve().parent
replay = runpy.run_path(str(HERE/"replay.py"))
model, sha = replay["model"], replay["sha"]


def report(name, inputs, **studies):
    return replay["canonical"](dict(schema="quiet."+name+".v1", status="Estimated", admitted=False,
                                    grants=[], research="fc-bd-001-w55pw", inputs={k: sha(k) for k in inputs},
                                    **studies))


def cli(description, study, reference):
    parser = argparse.ArgumentParser(description=description)
    group = parser.add_mutually_exclusive_group()
    group.add_argument("--write", type=Path, help="save a new result, refusing to overwrite")
    group.add_argument("--check", action="store_true", help="compare with "+reference+" (default)")
    args = parser.parse_args()
    try:
        result = study()
        if args.write:
            with args.write.open("x", encoding="utf8") as out:
                print(json.dumps(result, allow_nan=False, indent=2), file=out)
        else:
            saved = replay["comparison_reference"](replay["envelope"](reference))
            replay["compare"](result, saved)
        for q, row in result.items():
            if isinstance(row, dict) and "score" in row:
                score = row["score"]
                print(q, f"{sum(score.values())}/{len(score)}", *(k for k, v in score.items() if not v))
        print("Estimated only. No grants.")
    except (ValueError, OSError, KeyError, TypeError, IndexError, ArithmeticError, RuntimeError) as error:
        print(json.dumps(dict(status="Refused", code="FCHEM-RUNG-OUT-OF-DOMAIN", grants=[], admitted=False,
                              reason=str(error), next="Resolve the first input, solver or scoring mismatch.")),
              file=sys.stderr)
        return 2
    return 0

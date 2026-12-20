"""Independent nitrogen isotherms at the two temperatures fixed by #1913."""

import argparse
import json
import os
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import isobar
import matched_fluid
import score
import windows
from study import check, refusal, report

OFFSETS = (3072, 3584)


def cases():
    locked = score.load_diagnostic("isobar.json")
    identity, pair, grid, _ = list(matched_fluid.cases())[1]
    check(
        locked["interaction"] == identity
        and identity["basis"] == "QZ"
        and locked["length_A"] == isobar.L
        and locked["relative_limits"] == isobar.LIMITS,
        "mismatched prediction and held-out conditions",
    )
    for target, offset, row in zip(isobar.TARGETS, OFFSETS, locked["predictions"], strict=True):
        check(row["target_Pa"] == target, "wrong target pressure")
        temp = row["prediction"]["T_K"]
        header = report(
            schema="fchem.n2.isobar-windows.v1",
            post_reveal=True,
            writes_to_chemdb=False,
            parent_sha256=score.FROZEN["N2"],
            prediction_sha256=score.DIAGNOSTICS["isobar.json"],
            interaction=identity,
            offset=offset,
            target_Pa=target,
            length_A=isobar.L,
            parameters={**windows.PARAMS, "temperature": temp},
            columns=windows.COLUMNS,
        )
        jobs = list(windows.schedule(temp, (isobar.L,), offset))
        yield header, jobs, row, pair, grid


def collect():
    planned = list(cases())
    grid = planned[0][-1]
    rows = windows.simulate(grid, (j for _, batch, *_ in planned for j in batch), 2)
    return [{**header, "rows": [rows[j["seed"]] for j in jobs]} for header, jobs, *_ in planned]


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    try:
        check(args.output.parent.is_dir() and not os.path.lexists(args.output), "choose a fresh destination")
        payload = json.dumps(collect(), allow_nan=False, separators=(",", ":"))
        with args.output.open("x") as output:
            print(payload, file=output)
    except (
        OSError,
        TypeError,
        ValueError,
        ArithmeticError,
        IndexError,
        KeyError,
        subprocess.SubprocessError,
    ) as exc:
        refusal(exc, "unresolved isobar sample", "Check the model, frozen pressure targets and time limit.")

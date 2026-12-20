"""Keep the nitrogen interaction and two locked temperatures fixed, enlarge only the box (#1918)."""

import argparse
import json
import os
import subprocess
import sys
import time
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import isobar
import matched_fluid
import score
import windows
from study import check, refusal, report

LARGE = 21.5
OFFSETS = (4096, 4608, 5120)
WORKERS = 7


def cases():
    lock = score.load_diagnostic("isobar.json")
    identity, _, grid, _ = list(matched_fluid.cases())[1]
    check(
        lock["interaction"] == identity
        and identity["basis"] == "QZ"
        and lock["cutoff_A"] == matched_fluid.KNOTS[-1] == 9
        and lock["source_T_K"] == isobar.T0
        and lock["length_A"] == isobar.L
        and lock["relative_limits"] == isobar.LIMITS,
        "wrong nitrogen interaction or pressure lock",
    )
    low, high = lock["predictions"]
    for offset, pred in zip(OFFSETS, (low, None, high), strict=True):
        t = isobar.T0 if pred is None else pred["prediction"]["T_K"]
        header = report(
            schema="fchem.n2.size-windows.v1",
            post_reveal=True,
            writes_to_chemdb=False,
            parent_sha256=score.FROZEN["N2"],
            prediction_sha256=score.DIAGNOSTICS["isobar.json"],
            interaction=identity,
            parameters={**windows.PARAMS, "temperature": t},
            offset=offset,
            length_A=LARGE,
            columns=windows.COLUMNS,
        )
        jobs = list(windows.schedule(t, (LARGE,), offset))
        yield header, jobs, grid, pred


def collect():
    planned = list(cases())
    jobs = [j for _, batch, _, _ in planned for j in batch]
    check(len(jobs) == 1200 and max(j["n"] for j in jobs) == 199, "wrong window coverage")
    rows = windows.simulate(planned[0][2], jobs, WORKERS)
    return [{**header, "rows": [rows[j["seed"]] for j in batch]} for header, batch, _, _ in planned]


def write_samples(description, generate):
    """All volume-study samplers refuse an existing output before starting numerical work."""
    cli = argparse.ArgumentParser(description=description)
    cli.add_argument("output", type=Path)
    args = cli.parse_args()
    try:
        check(args.output.parent.is_dir() and not os.path.lexists(args.output), "choose a fresh destination")
        start = time.monotonic()
        data = json.dumps(generate(), allow_nan=False, separators=(",", ":"))
        with args.output.open("x") as out:
            print(data, file=out)
        print(f"{description} Completed in {time.monotonic() - start:.1f}s", file=sys.stderr, flush=True)
    except (
        OSError,
        TypeError,
        ValueError,
        KeyError,
        IndexError,
        ArithmeticError,
        subprocess.SubprocessError,
    ) as exc:
        refusal(
            exc,
            "unresolved sampling run",
            "Check the interaction, output path, time budget and frozen inputs.",
        )


if __name__ == "__main__":
    write_samples(__doc__, collect)

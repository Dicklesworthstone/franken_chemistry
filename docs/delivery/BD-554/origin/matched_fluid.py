"""Run both fixed-bond nitrogen interactions through the same finite fluid at 100 K."""

import argparse
import hashlib
import json
import os
import subprocess
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import bond_check
import fluid
import pressure
import score
import windows
from study import check, refusal, report

TEMP = 100
LENGTHS = (18.5,)
OFFSETS = {"TZ": 2048, "QZ": 2560}
KNOTS = list(bond_check.R[:-2])


def cases():
    for label, u, weights, _ in bond_check.matched_surfaces():
        energy = u[:, : len(KNOTS)]
        pair = fluid.PairFluid(KNOTS, energy, weights)
        grid = pressure.interaction_grid(KNOTS, energy)
        jobs = list(windows.schedule(TEMP, LENGTHS, OFFSETS[label]))
        encoded = json.dumps(grid, allow_nan=False, sort_keys=True).encode()
        identity = {
            "basis": label,
            "grid_sha256": hashlib.sha256(encoded).hexdigest(),
            "offset": OFFSETS[label],
        }
        yield identity, pair, grid, jobs


def header():
    return report(
        schema="fchem.n2.fixed-windows.v1",
        post_reveal=True,
        writes_to_chemdb=False,
        parent_sha256=score.FROZEN["N2"],
        bond_sha256=score.DIAGNOSTICS["bond.json"],
        parameters={**windows.PARAMS, "temperature": TEMP},
        lengths_A=list(LENGTHS),
        cutoff_A=KNOTS[-1],
        columns=windows.COLUMNS,
    )


def collect():
    start = time.monotonic()
    systems = []
    for identity, _, grid, jobs in cases():
        rows = windows.simulate(grid, jobs, 5)
        systems.append({**identity, "rows": [rows[j["seed"]] for j in jobs]})
        elapsed = time.monotonic() - start
        print(f"{identity['basis']} {len(rows)} windows at {elapsed:.1f}s", file=sys.stderr, flush=True)
        check(elapsed < 600, "window budget exhausted")
    return {**header(), "systems": systems}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    try:
        check(args.output.parent.is_dir() and not os.path.lexists(args.output), "choose a fresh destination")
        data = json.dumps(collect(), allow_nan=False, separators=(",", ":"))
        with args.output.open("x") as output:
            print(data, file=output)
    except (
        OSError,
        ValueError,
        KeyError,
        TypeError,
        ArithmeticError,
        IndexError,
        subprocess.SubprocessError,
    ) as exc:
        refusal(exc, "unresolved matched windows", "Check the two surfaces, time and particle counts.")

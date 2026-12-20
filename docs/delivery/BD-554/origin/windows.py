"""Independent nitrogen canonical windows for a vacuum-normalized grand ensemble."""

import argparse
import json
import math
import os
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import pressure
import score
import virial
from study import check, read_json, refusal, report

LENGTHS = (18.5, 21.5)
PARAMS = {
    "temperature": 135,
    "activity": 0.001,
    "warmup": 1200,
    "blocks": 8,
    "steps": 400,
    "trials": 16,
    "width": 0.002,
}
COLUMNS = ["up", "down", "E_K", "up_double", "down_double", "expand", "shrink", "moved", "E2_K2"]


def tasks(temperature=135):
    check(temperature in (131, 135, 139), "unplanned isotherm")
    offset = {135: 0, 131: 1024, 139: 1536}[temperature]
    lengths = LENGTHS if temperature == 135 else LENGTHS[:1]
    yield from schedule(temperature, lengths, offset)


def schedule(temperature, lengths, offset):
    for box, length in enumerate(lengths):
        for run in range(2):
            for n in range(math.ceil(0.020 * length**3) + 1):
                seed = (0x9E3779B1 * (1 + offset + n + 256 * (run + 2 * box))) % 2**32
                yield {**PARAMS, "n": n, "seed": seed, "length": length, "temperature": temperature}


def run(grid, jobs):
    raw = subprocess.run(
        ["node", "--v8-pool-size=1", HERE / "population.mjs"],
        input=json.dumps({"grid": grid, "windows": jobs}, allow_nan=False).encode(),
        stdout=subprocess.PIPE,
        check=True,
        timeout=2750,
    )
    rows = read_json(raw.stdout)
    for task, row in zip(jobs, rows, strict=True):
        check(
            row["seed"] == task["seed"] and row["n"] == task["n"] and len(row["blocks"]) == task["blocks"],
            "window order or length changed",
        )
    return rows


def collect(temperatures, workers):
    grid = pressure.grid(virial.frozen("N2", "primary"))
    rows = simulate(grid, (job for t in temperatures for job in tasks(t)), workers)
    return [sample(t, rows) for t in temperatures]


def simulate(grid, schedule, workers):
    jobs = sorted(schedule, key=lambda job: -job["n"])
    check(len({job["seed"] for job in jobs}) == len(jobs), "duplicate seed")
    with ThreadPoolExecutor(max_workers=workers) as pool:
        pieces = list(pool.map(lambda jobs: run(grid, jobs), [jobs[i::workers] for i in range(workers)]))
    rows = {row["seed"]: row for part in pieces for row in part}
    check(len(rows) == len(jobs), "duplicate seed")
    return rows


def sample(t, rows):
    return report(
        schema="fchem.n2.windows.v1",
        post_reveal=True,
        writes_to_chemdb=False,
        parent_sha256=score.FROZEN["N2"],
        model="cutoff_9A",
        parameters={**PARAMS, "temperature": t},
        lengths_A=LENGTHS if t == 135 else LENGTHS[:1],
        columns=COLUMNS,
        rows=[rows[j["seed"]] for j in tasks(t)],
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("--neighbors", action="store_true", help="Independent 131 and 139 K samples")
    args = parser.parse_args()
    try:
        check(args.output.parent.is_dir() and not os.path.lexists(args.output), "choose a fresh destination")
        result = collect((131, 139), 5) if args.neighbors else collect((135,), 3)[0]
        data = json.dumps(result, allow_nan=False, separators=(",", ":"))
        with args.output.open("x") as output:
            print(data, file=output)
    except (OSError, ValueError, KeyError, TypeError, ArithmeticError, subprocess.SubprocessError) as exc:
        refusal(exc, "unresolved ensemble", "Check the input mesh, runtime, time and density bounds.")

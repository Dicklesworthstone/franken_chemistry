"""FW-77.02. A table for `fchem decide touch` that is fine enough for its verdicts, with its measured error.

The FW-73.01 grid has one row per kelvin. Heat against melting point has a kink wherever an end of the melting range
passes the room or the skin temperature, and between two rows that grid is up to 6.1 kJ/m2 off. A review found a settled
verdict that the solver contradicts (`contact 23.5 88 --errors 0.1 1`). This table comes from the same unmodified
functions and scenario. It has a row at each of those four kinks and rows at most 0.1 K apart. It must repeat every
published value. Two weaker bends move with the fusion heat, so no row can hold them: where the recharged share reaches
1, and where the last PCM still melts overnight.

`allowance` is the largest difference found between this table and the same solver with half the cell size and half the
time step, over the middle of every cell and seeded points, rounded up. It is a measurement at those points and not a
bound. It covers interpolation and the change from full to half steps. In a review, quarter steps moved single heats by up
to 0.07 kJ/m2, but both foams in nearly the same way: their difference moved less than the allowance of the two together.
The error of the slab model itself is not covered.

    python3 -IB docs/delivery/FW-77/touch_grid.py          # recompute and compare with the committed table
    python3 -IB docs/delivery/FW-77/touch_grid.py --write  # replace it
"""
import argparse
import json
import re
import runpy
import sys
import time
import tomllib
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path
from random import Random

import numpy as np

HERE = Path(__file__).resolve().parent
TABLE = HERE / "touch_grid.json"
FW73 = HERE.parent / "FW-73"
study = runpy.run_path(str(FW73 / "accuracy.py"), run_name="accuracy")
SCENARIO = study["flatten"](tomllib.loads((FW73 / "scenario.toml").read_text(encoding="utf-8")))
CELLS = 100
DWELLS = SCENARIO["contact.dwells_s"]
HALF = SCENARIO["foam.melting_width_K"] / 2
ROOM, SKIN = SCENARIO["recharge.room_C"], SCENARIO["contact.temperature_C"]
KINKS = [round(t + side * HALF, 3) for t in (ROOM, SKIN) for side in (-1, 1)]
SUPERCOOLING_MAX = 8.0
PLACES = {"contact": 4, "recharge": 5}
HEAT = "heat_kJ_m2_by_melting_point_and_fusion_heat"  # the key that decision.py reads


def steps(start, stop, step):
    return [round(start + i * step, 3) for i in range(round((stop - start) / step) + 1)]


def axis(start, stop, step):
    return sorted({*steps(start, stop, step), *(k for k in KINKS if start < k < stop)})


# Overnight, the last of the PCM melts or not within a few tenths of a kelvin below the third kink.
MELTING = sorted({*axis(18.0, 38.0, 0.1), *steps(32.3, 32.7, 0.02)})
FREEZING = axis(20.0, 28.0, 0.05)
FUSION = [50.0 + 12.5 * i for i in range(17)]


def solve(job):
    kind, finer, args = job
    if kind == "contact":
        rows = study["contact"](SCENARIO, *args, CELLS * finer, refine=finer)
        return [row["heat_kJ_m2"] for row in rows]
    return [study["recharge"](SCENARIO, *args, CELLS // 2 * finer)]


def interpolate(rows, across, along, x, y):
    return float(np.interp(x, across, [np.interp(y, along, row) for row in rows]))


def middles(values):
    return [(a + b) / 2 for a, b in zip(values, values[1:])]


def rounded_up(value, places):
    return float(np.ceil(value * 10**places) / 10**places)


def compute(workers):
    random = Random(7702)
    contact = [(t, f) for t in MELTING for f in FUSION]
    recharge = [(t, f, 0.0) for t in FREEZING for f in FUSION]
    touch_checks = [(t, f) for t in middles(MELTING) for f in middles(FUSION)]
    touch_checks += [(random.uniform(18, 38), random.uniform(50, 250)) for _ in range(1000)]
    # Only the freezing temperature should count, so these also vary the supercooling at a fixed freezing temperature.
    rest_checks = [(t, f, 0.0) for t in middles(FREEZING) for f in middles(FUSION)]
    for _ in range(1000):
        cold = random.uniform(0, SUPERCOOLING_MAX)
        rest_checks.append((min(random.uniform(20, 28) + cold, SKIN - HALF), random.uniform(50, 250), cold))
    rest_checks = [row for row in rest_checks if 20 <= row[0] - row[2] <= 28]

    with ProcessPoolExecutor(workers) as pool:
        def run(kind, finer, points):
            began = time.monotonic()
            found = np.array(list(pool.map(solve, [(kind, finer, p) for p in points], chunksize=16)))
            print(f"{kind}, {CELLS * finer} cells: {len(points)} runs, {time.monotonic() - began:.0f} s", file=sys.stderr)
            return found

        heat = run("contact", 1, contact).reshape(len(MELTING), len(FUSION), len(DWELLS)).round(PLACES["contact"])
        back = run("recharge", 1, recharge).reshape(len(FREEZING), len(FUSION)).round(PLACES["recharge"])
        fine_heat, fine_back = run("contact", 2, touch_checks), run("recharge", 2, rest_checks)

    def worst(errors, points, places):
        i = int(np.argmax(np.abs(errors)))
        return {"allowance": rounded_up(abs(errors[i]), places), "checked": len(points), "worst_at": [round(v, 3) for v in points[i]]}

    doc = {
        "bead": "FW-77.02", "colour": "Estimated", "grants": [],
        "inputs": study["b3"]([FW73 / "scenario.toml", FW73 / "accuracy.py", study["SOLVER"], Path(__file__).resolve()]),
        "grid": {"melting_point_C": MELTING, "fusion_heat_J_g": FUSION, "recharge_melting_point_C": FREEZING},
        "contact": {}, "recharge": {},
    }
    for i, dwell in enumerate(DWELLS):
        table = heat[:, :, i]
        errors = np.array([interpolate(table, MELTING, FUSION, *p) - h[i] for p, h in zip(touch_checks, fine_heat)])
        doc["contact"][str(dwell)] = {**worst(errors, touch_checks, 3), HEAT: table.tolist()}
    errors = np.array([interpolate(back, FREEZING, FUSION, t - cold, f) - x[0] for (t, f, cold), x in zip(rest_checks, fine_back)])
    doc["recharge"] = {**worst(errors, rest_checks, 4), "fraction": back.tolist()}
    return doc


def published(doc):
    """Every value of the FW-73.01 grid that this table does not repeat to its three printed places."""
    old = json.loads((FW73 / "result.json").read_text(encoding="utf-8"))
    wrong = []

    def compare(name, rows, across, olds, old_across):
        for t, row in zip(old_across, olds):
            for f, value in zip(old["grid"]["fusion_heat_J_g"], row):
                mine = rows[across.index(t)][FUSION.index(f)]
                if abs(mine - value) > 0.00056:
                    wrong.append(f"{name} at {t} C, {f} J/g: {mine}, published {value}")

    for dwell, part in doc["contact"].items():
        compare(f"{dwell} s", part[HEAT], MELTING, old["contact"][dwell][HEAT], old["grid"]["melting_point_C"])
    compare("recharge", doc["recharge"]["fraction"], FREEZING, old["recharge"]["fraction"], old["grid"]["recharge_melting_point_C"])
    return wrong


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--workers", type=int, default=4, choices=range(1, 9))
    parser.add_argument("--write", action="store_true", help="replace the committed table")
    args = parser.parse_args()
    doc = compute(args.workers)
    if wrong := published(doc):
        print("\n".join(wrong[:20]))
        return 1
    for name, part in [*doc["contact"].items(), ("recharge", doc["recharge"])]:
        print(name, {k: v for k, v in part.items() if k in ("allowance", "checked", "worst_at")})
    text = re.sub(r"\[[^][{}]*\]", lambda m: " ".join(m[0].split()), json.dumps(doc, indent=1)) + "\n"
    if args.write:
        TABLE.write_text(text, encoding="utf-8")
    same = TABLE.is_file() and TABLE.read_text(encoding="utf-8") == text
    print("MATCH" if same else "DIFFERENT", len(text), "bytes")
    return 0 if same else 1


if __name__ == "__main__":
    sys.exit(main())

"""Independent branch samples at activities fixed by the smaller nitrogen box (#1919)."""

import json
import math
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import populations
import score
import size_windows
from study import check, read_json, report


def protocol(planned):
    L = size_windows.LARGE
    k = math.floor(populations.DIVIDER * L**3)
    jobs = []
    anchor = score.load_diagnostic("basis-fluid.json")["systems"]["QZ"]["primary"]
    for header, batch, _, pred in planned:
        old = anchor if pred is None else pred["prediction"]
        top = max(job["n"] for job in batch)
        check((k, top) == (59, 199), "unsupported branch bounds")
        for lo, hi, proposals, starts in ((0, k, 16, (0, 8)), (k + 1, top, 180, (125, 160))):
            for initial in starts:
                jobs.append(
                    {
                        "length": L,
                        "temperature": header["parameters"]["temperature"],
                        "activity": old["activity_A3_inv"],
                        "seed": (0x9E3779B1 * (6001 + len(jobs))) % 2**32,
                        "lower": lo,
                        "upper": hi,
                        "initial": initial,
                        "proposals": proposals,
                        "warmup": 3000,
                        "blocks": 16,
                        "steps": 1000,
                    }
                )
    check(len(jobs) == 12, "wrong grand ensemble design")
    return report(
        schema="fchem.n2.grand.v1",
        post_reveal=True,
        writes_to_chemdb=False,
        parent_sha256=score.FROZEN["N2"],
        prediction_sha256=score.DIAGNOSTICS["isobar.json"],
        anchor_sha256=score.DIAGNOSTICS["basis-fluid.json"],
        interaction=planned[0][0]["interaction"],
        jobs=jobs,
    )


def simulate(grid, jobs, *, crossing=None, timeout=None):
    limit = 1200 if crossing is not None else 1400
    if timeout is not None:
        check(type(timeout) is int and 0 < timeout <= limit, "invalid simulation timeout")
        limit = timeout
    result = subprocess.run(
        ["node", "--v8-pool-size=1", HERE / "grand.mjs"],
        input=json.dumps({"grid": grid, "jobs": jobs, "crossing": crossing}, allow_nan=False).encode(),
        stdout=subprocess.PIPE,
        check=True,
        timeout=limit,
    )
    rows = read_json(result.stdout)
    for job, row in zip(jobs, rows, strict=True):
        check(row["seed"] == job["seed"] and len(row["records"]) == job["blocks"], "incomplete trajectory")
    return rows


def collect():
    plan = list(size_windows.cases())
    record = protocol(plan)
    record["rows"] = simulate(plan[0][2], record["jobs"])
    return record


if __name__ == "__main__":
    size_windows.write_samples(__doc__, collect)

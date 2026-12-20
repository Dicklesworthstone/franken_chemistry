"""Replace both sides of the failed 103.91 K nitrogen check (#1921)."""

import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import grand
import score
import size_windows
import windows
from study import check, report


def protocol(plan):
    header, _, _, _ = plan[-1]
    two = grand.protocol(plan)["jobs"][-2:]
    t = header["parameters"]["temperature"]
    L = size_windows.LARGE
    lo = two[0]["lower"]
    canonical = [[j for j in windows.schedule(t, (L,), offset) if j["n"] >= lo] for offset in (6656, 7168)]
    fluctuating = [{**two[i % 2], "seed": (0x9E3779B1 * (7937 + i)) % 2**32} for i in range(16)]
    check(
        sum(map(len, canonical)) == 560 and lo == 60 and all(j["temperature"] == t for j in fluctuating),
        "inconsistent dense control",
    )
    record = report(
        schema="fchem.n2.dense.v1",
        post_reveal=True,
        post_selection=True,
        writes_to_chemdb=False,
        first_result_sha256=score.DIAGNOSTICS["size.json"],
        repeat_result_sha256=score.DIAGNOSTICS["grand-repeat.json"],
        prediction_sha256=header["prediction_sha256"],
        interaction=header["interaction"],
        parameters=header["parameters"],
        columns=windows.COLUMNS,
        offsets=[6656, 6912, 7168, 7424],
        jobs=fluctuating,
    )
    return record, canonical


def collect():
    plan = list(size_windows.cases())
    grid = plan[-1][2]
    record, canonical = protocol(plan)
    jobs = record["jobs"]
    with ThreadPoolExecutor(max_workers=2) as pool:
        # Four pairs including both starting densities per worker.
        pending = [pool.submit(grand.simulate, grid, batch) for batch in (jobs[:8], jobs[8:])]
        results = windows.simulate(grid, [j for group in canonical for j in group], 5)
        record["rows"] = [r for f in pending for r in f.result()]
        record["fixed"] = [[results[j["seed"]] for j in group] for group in canonical]
    return record


if __name__ == "__main__":
    size_windows.write_samples(__doc__, collect)

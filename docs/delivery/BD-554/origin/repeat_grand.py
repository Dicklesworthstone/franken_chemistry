"""Post-selection replication of the 103.91 K branch response, retaining the first failure (#1920)."""

import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import grand
import score
import size_windows
from study import check, report

REPEATS = 8


def protocol(plan):
    original = grand.protocol(plan)
    source = original["jobs"][-4:]
    jobs = [{**source[i % 4], "seed": (0x9E3779B1 * (6201 + i)) % 2**32} for i in range(4 * REPEATS)]
    initial = score.load_diagnostic("size.json")
    check(
        initial["interaction"] == original["interaction"]
        and initial["cases"][-1]["T_K"] == jobs[0]["temperature"]
        and initial["cases"][-1]["response"]["activity_A3_inv"] == jobs[0]["activity"],
        "replication requires original activity and temperature",
    )
    return report(
        schema="fchem.n2.grand-repeat.v1",
        post_reveal=True,
        post_selection=True,
        writes_to_chemdb=False,
        first_result_sha256=score.DIAGNOSTICS["size.json"],
        interaction=original["interaction"],
        prediction_sha256=original["prediction_sha256"],
        jobs=jobs,
    )


def collect():
    plan = list(size_windows.cases())
    record = protocol(plan)
    jobs = record["jobs"]
    # One complete group per task to keep gas and liquid work balanced.
    with ThreadPoolExecutor(max_workers=4) as pool:
        groups = list(
            pool.map(
                lambda start: grand.simulate(plan[-1][2], jobs[start : start + 4]), range(0, len(jobs), 4)
            )
        )
    record["rows"] = [r for group in groups for r in group]
    return record


if __name__ == "__main__":
    size_windows.write_samples(__doc__, collect)

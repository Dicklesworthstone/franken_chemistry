"""Independent longer equilibration test of the 21.5 Å nitrogen phase weights."""

import json
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import drift_lock
import grand
import score
import size_windows
from study import check, report


def protocol():
    design, grid = drift_lock.design()
    lock = score.load_diagnostic("drift-lock.json")
    check(json.dumps(design, sort_keys=True) == json.dumps(lock, sort_keys=True), "changed drift protocol")
    return (
        report(
            schema="fchem.n2.drift.v1",
            numerical_only=True,
            post_reveal=True,
            finite_boxes_only=True,
            writes_to_chemdb=False,
            lock_sha256=score.DIAGNOSTICS["drift-lock.json"],
            crossing=lock["crossing"],
            jobs=lock["jobs"],
        ),
        grid,
        lock,
    )


def collect():
    header, grid, lock = protocol()

    def run(job):
        (row,) = grand.simulate(
            grid, [job], crossing=lock["crossing"], timeout=lock["budget"]["stream_timeout"]
        )
        return row

    with ThreadPoolExecutor(max_workers=lock["budget"]["workers"]) as pool:
        return {**header, "rows": list(pool.map(run, header["jobs"]))}


if __name__ == "__main__":
    size_windows.write_samples(__doc__, collect)

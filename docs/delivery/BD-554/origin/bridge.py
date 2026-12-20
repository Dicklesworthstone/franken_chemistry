"""One unconfined 21.5 Å nitrogen run with six independent fixed-bias streams."""

import json
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import bridge_lock
import grand
import score
import size_windows
from study import check, report


def protocol():
    lock, grid = bridge_lock.design()
    frozen = score.load_diagnostic("bridge-lock.json")
    check(json.dumps(lock, sort_keys=True) == json.dumps(frozen, sort_keys=True), "changed exchange lock")
    header = report(
        schema="fchem.n2.bridge.v1",
        post_reveal=True,
        numerical_only=True,
        finite_boxes_only=True,
        writes_to_chemdb=False,
        lock_sha256=score.DIAGNOSTICS["bridge-lock.json"],
        jobs=frozen["jobs"],
        crossing=frozen["crossing"],
    )
    return header, grid, frozen


def collect():
    header, grid, lock = protocol()

    def run(job):
        (row,) = grand.simulate(
            grid, [job], crossing=header["crossing"], timeout=lock["cost"]["stream_timeout_s"]
        )
        return row

    with ThreadPoolExecutor(max_workers=bridge_lock.STREAMS) as pool:
        return {**header, "rows": list(pool.map(run, header["jobs"]))}


if __name__ == "__main__":
    size_windows.write_samples(__doc__, collect)

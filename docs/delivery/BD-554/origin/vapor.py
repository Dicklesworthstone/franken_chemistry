"""Fresh confined gas trajectories for the fixed 21.5 Å pressure test (#1937)."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import grand
import score
import size_windows
import vapor_lock
from study import check, report


def protocol():
    lock, grid = vapor_lock.design()
    check(lock == score.load_diagnostic("vapor-lock.json"), "changed vapor prediction or schedule")
    header = report(
        schema="fchem.n2.vapor-exchange.v1",
        post_reveal=True,
        numerical_only=True,
        finite_boxes_only=True,
        writes_to_chemdb=False,
        lock_sha256=score.DIAGNOSTICS["vapor-lock.json"],
        jobs=lock["jobs"],
    )
    return header, grid


def collect():
    header, grid = protocol()
    return {**header, "rows": grand.simulate(grid, header["jobs"], timeout=180)}


if __name__ == "__main__":
    size_windows.write_samples(__doc__, collect)

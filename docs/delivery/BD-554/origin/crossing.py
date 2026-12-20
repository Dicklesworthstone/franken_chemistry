"""Unconfined nitrogen exchange with fixed number bias (#1924)."""

import math
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import grand
import isobar_windows
import score
import size_windows
from study import check, report

L = 18.5
K = 37
LAST = 127
VAPOR = 8
LIQUID = 88
TILTS = (0.5, 1.5, 2.5)


def bias(n, tilt):
    """Broad bridge between wells. Fully specified before any crossing sample."""
    s = min(1, max(0, (n - 5) / 82))
    return 8.3 * math.sin(math.pi * s) ** 2 + tilt * s


def design(tilt):
    return {"bias": [bias(n, tilt) for n in range(LAST + 1)], "vapor": VAPOR, "liquid": LIQUID}


def protocol():
    hdr, jobs, _, _, grid = list(isobar_windows.cases())[-1]
    old = score.load_diagnostic("isobar-test.json")
    case = old["cases"][-1]
    state = case["simulation"]["primary"]
    check(
        old["prediction_sha256"] == hdr["prediction_sha256"]
        and case["resolved"] is True
        and case["T_K"] == hdr["parameters"]["temperature"]
        and hdr["length_A"] == L
        and grid["knots"][-1] == 9
        and (state["split_after"], len(state["probability"]), jobs[-1]["n"]) == (K, LAST + 1, LAST),
        "wrong archived phase comparison",
    )
    streams = []
    for tilt in TILTS:
        for initial in (6, 89):
            streams.append(
                {
                    "length": L,
                    "temperature": case["T_K"],
                    "activity": state["activity_A3_inv"],
                    "lower": 0,
                    "upper": LAST,
                    "initial": initial,
                    "seed": (0x9E3779B1 * (8193 + len(streams))) % 2**32,
                    "warmup": 20000,
                    "blocks": 32,
                    "steps": 20000,
                    "proposals": 100,
                    "tilt": tilt,
                }
            )
    header = report(
        schema="fchem.n2.crossing.v1",
        post_reveal=True,
        writes_to_chemdb=False,
        parent_sha256=score.FROZEN["N2"],
        reference_sha256=score.DIAGNOSTICS["isobar-test.json"],
        interaction=hdr["interaction"],
        cutoff_A=9,
        split_after=K,
        jobs=streams,
        bias_designs=[design(t) for t in TILTS],
    )
    return header, grid


def collect():
    header, grid = protocol()

    def run(job):
        (row,) = grand.simulate(grid, [job], crossing=design(job["tilt"]))
        return row

    with ThreadPoolExecutor(max_workers=6) as pool:
        header["rows"] = list(pool.map(run, header["jobs"]))
    return header


if __name__ == "__main__":
    size_windows.write_samples(__doc__, collect)

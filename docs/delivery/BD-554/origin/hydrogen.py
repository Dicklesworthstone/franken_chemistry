"""Direct H2 dimer energies on matched geometries. Post-reveal diagnostic, no reference input."""

import argparse
import hashlib
import json
import os
import sys
import time
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import correlation
import forecast
import score
import surface
from study import check, refusal, report

RADII = (1.8, 2.1, 2.25, *surface.RADII, 16.0, 19.0)
RESERVED = (2.82, 3.56, 5.75)
ANGLES = {"fine": (3, 4), "coarse": (2, 3)}
METHODS = ["MP2_DZ", "CCSD_DZ", "CCSD(T)_DZ", "MP2_TZ"]


def parent():
    folder = HERE / "frozen/H2"
    blob = (folder / "forecast.json").read_bytes()
    data = (folder / "basis.cp.json").read_bytes()
    check(
        hashlib.sha256(blob).hexdigest() == score.FROZEN["H2"]
        and hashlib.sha256(data).hexdigest() == json.loads(blob)["input_sha256"]["basis"],
        "mismatched parent surface",
        "Restore the frozen H2 study before computing matched corrections.",
    )
    raw = json.loads(data)
    forecast.model(raw)
    return raw


def compute(task):
    grid, i, angle, length = task

    def energies(r):
        dz = correlation.interaction("H", length, angle, r, "aug-cc-pvdz")
        tz = correlation.interaction("H", length, angle, r, "aug-cc-pvtz", surface.electronic)
        return [*dz[1:], tz[1]]

    return {
        "grid": grid,
        "index": i,
        "orientation": angle,
        "energies_K": [energies(r) for r in RADII],
        "reserved_K": [energies(r) for r in RESERVED] if grid == "fine" else [],
    }


def run(workers):
    import pyscf

    start = time.monotonic()
    raw = parent()
    check(raw["pyscf"] == pyscf.__version__, "PySCF mismatch", "Use the version on the frozen surface.")
    tasks = [
        (grid, i, angle, raw["bond_A"])
        for grid, counts in ANGLES.items()
        for i, angle in enumerate(surface.orientations(*counts))
    ]
    rows = []
    with ProcessPoolExecutor(max_workers=workers) as pool:
        for row in pool.map(compute, tasks):
            if row["grid"] == "fine":
                old = np.array(raw["curves"][row["index"]]["energies_K"])[:, 1]
                new = np.array(row["energies_K"])[3:-2, 0]
                check(
                    np.max(abs(old - new)) < 0.01,
                    "MP2 replay mismatch",
                    "Check fragment energies and frozen geometry.",
                )
            rows.append(row)
            print(f"{len(rows)}/{len(tasks)} {time.monotonic() - start:.1f}s", file=sys.stderr, flush=True)
    return report(
        schema="fchem.h2.correlation.v1",
        post_reveal=True,
        writes_to_chemdb=False,
        parent_sha256=score.FROZEN["H2"],
        bond_A=raw["bond_A"],
        pyscf=pyscf.__version__,
        methods=METHODS,
        r_A=RADII,
        reserved_A=RESERVED,
        curves=rows,
    )


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("output", type=Path)
    cli.add_argument("--workers", type=int, choices=range(1, 5), default=1)
    args = cli.parse_args()
    try:
        check(
            os.getenv("PYSCF_TMPDIR")
            and Path(os.environ["PYSCF_TMPDIR"]).is_dir()
            and args.output.parent.is_dir()
            and not os.path.lexists(args.output),
            "scratch or output not ready",
            "Use an existing SSD scratch directory and an unused output name.",
        )
        data = json.dumps(run(args.workers), allow_nan=False)
        with args.output.open("x") as output:
            print(data, file=output)
    except (ValueError, TypeError, KeyError, OSError, RuntimeError, ArithmeticError, ImportError) as exc:
        refusal(exc, "electronic calculation unavailable", "Inspect inputs, dependencies and scratch.")

"""N2 quadruple-zeta counterpoise check on a fixed bond. See jsik2 #1892."""

import argparse
import json
import os
import resource
import sys
import time
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import correlation
import nitrogen
import score
import surface
import virial
from study import check, refusal, report

BASIS = "aug-cc-pvqz"
PRIOR = ((12, 4.12), (0, 3.8), (23, 4.8))
TRAIN = PRIOR + nitrogen.TRAIN


def poses():
    for grid, points in (("primary", TRAIN), ("angular", nitrogen.RESERVED)):
        _, n, m = surface.GRIDS[grid]
        angles = list(surface.orientations(n, m))
        for i, r in points:
            yield grid, i, r, angles[i]


def compute(job):
    from pyscf import lib

    start, length, (rule, i, r, angle) = job
    check(
        time.monotonic() - start < 2600, "electronic time budget", "Review observed cost before proceeding."
    )
    check(lib.num_threads() == 1, "set one thread per worker")
    energy = correlation.interaction("N", length, angle, r, BASIS, surface.electronic)
    usage = resource.getrusage(resource.RUSAGE_SELF)
    peak = usage.ru_maxrss / (1024**2 if sys.platform == "darwin" else 1024)
    check(peak < 4200, "worker memory target exceeded", "Review memory and the electronic basis.")
    return {
        "grid": rule,
        "index": i,
        "r_A": r,
        "orientation": angle,
        "RHF_MP2_K": energy.tolist(),
        "peak_MiB": peak,
    }


def compute_all():
    import pyscf

    start = time.monotonic()
    base = virial.frozen("N2", "primary")
    check(base["pyscf"] == pyscf.__version__, "version mismatch")
    jobs = [(start, base["bond_A"], p) for p in poses()]
    rows = []
    with ProcessPoolExecutor(max_workers=2) as pool:
        for row in pool.map(compute, jobs):
            rows.append(row)
            print(
                f"QZ {len(rows)}/{len(jobs)} {time.monotonic() - start:.1f}s peak {row['peak_MiB']:.1f} MiB",
                file=sys.stderr,
                flush=True,
            )
    return report(
        schema="fchem.n2.qz.v1",
        post_reveal=True,
        writes_to_chemdb=False,
        parent_sha256=score.FROZEN["N2"],
        pyscf=pyscf.__version__,
        basis=BASIS,
        frozen_core_per_N=1,
        methods=base["methods"],
        bond_A=base["bond_A"],
        rows=rows,
        elapsed_s=time.monotonic() - start,
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    try:
        check(
            os.getenv("PYSCF_TMPDIR")
            and Path(os.environ["PYSCF_TMPDIR"]).is_dir()
            and args.output.parent.is_dir()
            and not os.path.lexists(args.output),
            "scratch unavailable or destination in use",
            "Set PYSCF_TMPDIR on the build SSD and choose a fresh file.",
        )
        data = json.dumps(compute_all(), allow_nan=False, indent=2)
        with args.output.open("x") as out:
            print(data, file=out)
    except (OSError, ArithmeticError, ImportError, KeyError, ValueError, TypeError, RuntimeError) as exc:
        refusal(exc, "unresolved QZ interaction", "Inspect the parent, basis, resources and SCF convergence.")

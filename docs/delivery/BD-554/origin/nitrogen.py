"""Sparse, matched counterpoise calculations for N2. Geometry choices in jsik2 #1886."""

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
import score
import surface
import virial
from study import check, refusal, report

TRAIN = (
    (0, 3.15),
    (4, 3.32),
    (10, 3.64),
    (14, 3.64),
    (17, 3.8),
    (22, 4.12),
    (2, 4.12),
    (7, 4.32),
    (8, 4.8),
    (15, 4.8),
    (20, 5.1),
    (5, 5.5),
    (1, 6.7),
    (8, 6.7),
    (18, 6.7),
    (3, 9.0),
    (12, 9.0),
    (22, 9.0),
)
RESERVED = ((0, 3.32), (4, 3.64), (2, 3.96), (6, 4.55), (5, 5.5), (7, 7.7))
METHODS = ["RHF", "MP2", "CCSD", "CCSD(T)"]


def tasks():
    for rule, poses in (("basis", TRAIN), ("angular", RESERVED)):
        _, n, m = surface.GRIDS[rule]
        angles = list(surface.orientations(n, m))
        for i, radius in poses:
            yield rule, i, radius, angles[i]


def compute(task):
    from pyscf import lib

    length, basis, start, (grid, i, radius, angle) = task
    check(lib.num_threads() == 1, "use one thread per worker")
    check(time.monotonic() - start < 2700, "insufficient time remaining", "Review cost before a new run.")
    values = correlation.interaction("N", length, angle, radius, basis)
    usage = resource.getrusage(resource.RUSAGE_SELF)
    peak = usage.ru_maxrss / (1024**2 if sys.platform == "darwin" else 1024)
    check(peak < 2200, "worker memory target exceeded", "Review peak memory and worker count.")
    return {
        "rule": grid,
        "index": i,
        "orientation": angle,
        "r_A": radius,
        "energies_K": values.tolist(),
        "max_rss_MiB": peak,
    }


def run(workers, *, fixed_bond=False):
    import pyscf

    start = time.monotonic()
    base = virial.frozen("N2", "basis")
    check(base["pyscf"] == pyscf.__version__, "PySCF mismatch")
    length = base["bond_A"]
    selected = tasks()
    if fixed_bond:
        # Repeat all 27 QZ poses at the same TZ bond, including the original three minima.
        import basis

        length = virial.frozen("N2", "primary")["bond_A"]
        selected = basis.poses()
    inputs = [(length, base["basis"], start, task) for task in selected]
    rows = []
    with ProcessPoolExecutor(max_workers=workers) as pool:
        for row in pool.map(compute, inputs):
            rows.append(row)
            print(
                f"N2 {len(rows)}/{len(inputs)} at {time.monotonic() - start:.1f}s, peak {row['max_rss_MiB']:.1f} MiB",
                file=sys.stderr,
                flush=True,
            )
    return report(
        schema="fchem.n2.fixed-bond.v1" if fixed_bond else "fchem.n2.sparse.v1",
        post_reveal=True,
        writes_to_chemdb=False,
        parent_sha256=score.FROZEN["N2"],
        pyscf=pyscf.__version__,
        basis=base["basis"],
        bond_A=length,
        frozen_core_per_N=1,
        methods=METHODS,
        workers=workers,
        elapsed_s=time.monotonic() - start,
        rows=rows,
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("destination", type=Path)
    parser.add_argument("--workers", type=int, choices=range(1, 7), default=6)
    parser.add_argument("--fixed-bond", action="store_true", help="Recompute all 27 poses at the TZ bond")
    args = parser.parse_args()
    try:
        check(
            os.getenv("PYSCF_TMPDIR")
            and Path(os.environ["PYSCF_TMPDIR"]).is_dir()
            and args.destination.parent.is_dir()
            and not os.path.lexists(args.destination),
            "missing scratch or output path in use",
            "Set PYSCF_TMPDIR on the build volume and choose a fresh destination.",
        )
        payload = json.dumps(run(args.workers, fixed_bond=args.fixed_bond), allow_nan=False, indent=2)
        with args.destination.open("x") as f:
            print(payload, file=f)
    except (ArithmeticError, ImportError, OSError, RuntimeError, TypeError, KeyError, ValueError) as exc:
        refusal(
            exc,
            "unresolved N2 energies",
            "Inspect the frozen input, resources, SCF and coupled-cluster convergence.",
        )

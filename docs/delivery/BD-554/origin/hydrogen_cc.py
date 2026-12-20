"""Compute all rigid H2 triple-zeta pair energies, with separate radial checks (#1911)."""

import argparse
import json
import os
import resource
import sys
import time
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import correlation
import hydrogen
import score
import surface
from study import check, refusal, report

BASIS = "aug-cc-pvtz"
METHODS = ["DF-RHF", "DF-MP2", "DF-CCSD", "DF-CCSD(T)"]
WORKERS = 6


def compute(task):
    from pyscf import lib

    start, bond, angle, r = task
    check(lib.num_threads() == 1, "use one thread per CC worker")
    check(time.monotonic() - start < 2320, "worker time budget", "Review cost before further calculations.")
    values = correlation.interaction("H", bond, angle, r, BASIS)
    usage = resource.getrusage(resource.RUSAGE_SELF)
    peak = usage.ru_maxrss / (1024**2 if sys.platform == "darwin" else 1024)
    check(peak < 1800, "worker memory budget", "Inspect the electronic workspace size.")
    return values.tolist(), peak


def calculate():
    import pyscf

    start = time.monotonic()
    parent = hydrogen.parent()
    check(pyscf.__version__ == parent["pyscf"], "incompatible electronic solver")
    bond = parent["bond_A"]
    angles = list(surface.orientations(*hydrogen.ANGLES["coarse"]))
    radii = hydrogen.RADII + hydrogen.RESERVED
    tasks = [(start, bond, angle, r) for angle in angles for r in radii]
    peak = 0
    curves = []
    with ProcessPoolExecutor(max_workers=WORKERS) as pool:
        results = pool.map(compute, tasks)
        for index, angle in enumerate(angles):
            data = []
            for j, _ in enumerate(radii):
                values, usage = next(results)
                peak = max(peak, usage)
                data.append(values)
                n = index * len(radii) + j + 1
                elapsed = time.monotonic() - start
                check(elapsed < 2350, "total electronic time budget")
                if n % 6 == 0 or n == len(tasks):
                    print(
                        f"H2 TZ {n}/{len(tasks)} at {elapsed:.1f}s peak {peak:.1f} MiB",
                        file=sys.stderr,
                        flush=True,
                    )
            curves.append(
                {
                    "orientation": angle,
                    "energies_K": data[: len(hydrogen.RADII)],
                    "reserved_K": data[len(hydrogen.RADII) :],
                }
            )
    return report(
        schema="fchem.h2.cc-tz.v1",
        post_reveal=True,
        writes_to_chemdb=False,
        parent_sha256=score.FROZEN["H2"],
        pyscf=pyscf.__version__,
        bond_A=bond,
        basis=BASIS,
        methods=METHODS,
        frozen_core_per_H=0,
        r_A=hydrogen.RADII,
        reserved_A=hydrogen.RESERVED,
        curves=curves,
        workers=WORKERS,
        peak_worker_MiB=peak,
        elapsed_s=time.monotonic() - start,
    )


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("output", type=Path)
    args = cli.parse_args()
    try:
        check(
            os.getenv("PYSCF_TMPDIR")
            and Path(os.environ["PYSCF_TMPDIR"]).is_dir()
            and args.output.parent.is_dir()
            and not os.path.lexists(args.output),
            "missing scratch or output exists",
            "Choose SSD scratch and a fresh output file.",
        )
        payload = json.dumps(calculate(), allow_nan=False, indent=2)
        with args.output.open("x") as out:
            print(payload, file=out)
    except (
        ValueError,
        TypeError,
        KeyError,
        IndexError,
        ArithmeticError,
        RuntimeError,
        OSError,
        ImportError,
    ) as exc:
        refusal(exc, "unresolved H2 correlation", "Check the electronic inputs and solver limits.")

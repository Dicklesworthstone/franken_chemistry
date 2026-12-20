"""Direct MP2 aug-cc-pVQZ evaluation at every primary N2 geometry (#1894)."""

import argparse
import json
import os
import resource
import sys
import time
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import basis
import score
import surface
import virial
from study import check, refusal, report


def curve(inputs):
    from pyscf import lib

    start, length, angle = inputs
    check(lib.num_threads() == 1, "use one thread for each QZ worker")
    check(
        time.monotonic() - start < 2350,
        "cost exceeds budget",
        "Re-evaluate the cost before a new calculation.",
    )
    data = surface.curve(("N", basis.BASIS, length, angle))
    usage = resource.getrusage(resource.RUSAGE_SELF)
    peak = usage.ru_maxrss / (1024**2 if sys.platform == "darwin" else 1024)
    check(peak < 2700, "electronic worker memory too high", "Inspect the basis and scratch settings.")
    return data, peak


def calculate():
    import pyscf

    start = time.monotonic()
    parent = virial.frozen("N2", "primary")
    check(parent["pyscf"] == pyscf.__version__, "incompatible electronic solver")
    tasks = [(start, parent["bond_A"], row["orientation"]) for row in parent["curves"]]
    curves = []
    peak = 0
    with ProcessPoolExecutor(max_workers=4) as pool:
        for row, worker_peak in pool.map(curve, tasks):
            peak = max(peak, worker_peak)
            curves.append(row)
            print(
                f"QZ grid {len(curves)}/24 {time.monotonic() - start:.1f}s peak {peak:.1f} MiB",
                file=sys.stderr,
                flush=True,
            )
    return report(
        schema="fchem.n2.qz-grid.v1",
        post_reveal=True,
        writes_to_chemdb=False,
        parent_sha256=score.FROZEN["N2"],
        pyscf=pyscf.__version__,
        basis=basis.BASIS,
        methods=parent["methods"],
        bond_A=parent["bond_A"],
        frozen_core_per_N=1,
        r_A=parent["r_A"],
        curves=curves,
        peak_worker_MiB=peak,
        elapsed_s=time.monotonic() - start,
    )


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("destination", type=Path)
    args = cli.parse_args()
    try:
        check(
            os.getenv("PYSCF_TMPDIR")
            and Path(os.environ["PYSCF_TMPDIR"]).is_dir()
            and args.destination.parent.is_dir()
            and not os.path.lexists(args.destination),
            "scratch or output path not ready",
            "Choose SSD scratch and a fresh file.",
        )
        payload = json.dumps(calculate(), allow_nan=False)
        with args.destination.open("x") as output:
            print(payload, file=output)
    except (OSError, ArithmeticError, KeyError, ValueError, TypeError, RuntimeError, ImportError) as exc:
        refusal(exc, "unresolved QZ grid", "Inspect the input surface and counterpoise calculations.")

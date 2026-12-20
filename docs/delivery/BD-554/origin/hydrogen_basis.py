"""Fixed-bond MP2/aug-cc-pVQZ for the 9 by 26 hydrogen control surface."""

import argparse
import json
import os
import resource
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import basis
import correlation
import hydrogen
import score
import surface
from study import check, refusal, report


def calculate():
    import pyscf
    from pyscf import lib

    start = time.monotonic()
    base = hydrogen.parent()
    check(
        base["pyscf"] == pyscf.__version__ and lib.num_threads() == 1, "use the same solver, single threaded"
    )
    curves = []
    for angle in surface.orientations(*hydrogen.ANGLES["coarse"]):
        values = []
        for r in hydrogen.RADII:
            check(time.monotonic() - start < 1750, "electronic time budget", "Review observed cost.")
            pair = correlation.interaction("H", base["bond_A"], angle, r, basis.BASIS, surface.electronic)
            values.append(pair.tolist())
        curves.append({"orientation": angle, "energies_K": values})
        peak = resource.getrusage(resource.RUSAGE_SELF).ru_maxrss / (
            1024**2 if sys.platform == "darwin" else 1024
        )
        check(peak < 2400, "hydrogen worker peak memory", "Review electronic basis and available memory.")
        print(
            f"H2 QZ {len(curves)}/9 in {time.monotonic() - start:.1f}s, peak {peak:.1f} MiB",
            file=sys.stderr,
            flush=True,
        )
    return report(
        schema="fchem.h2.qz.v1",
        post_reveal=True,
        writes_to_chemdb=False,
        parent_sha256=score.FROZEN["H2"],
        pyscf=pyscf.__version__,
        bond_A=base["bond_A"],
        methods=base["methods"],
        basis=basis.BASIS,
        frozen_core_per_H=0,
        r_A=hydrogen.RADII,
        curves=curves,
        elapsed_s=time.monotonic() - start,
        peak_MiB=peak,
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
            "Choose SSD scratch and a fresh file.",
        )
        payload = json.dumps(calculate(), allow_nan=False, indent=2)
        with args.output.open("x") as out:
            print(payload, file=out)
    except (ValueError, TypeError, OSError, ArithmeticError, KeyError, RuntimeError, ImportError) as exc:
        refusal(exc, "unresolved H2 electronic control", "Check the solver, bond and counterpoise grids.")

"""Single matched hydrogen calculation with the aug-cc-pV5Z orbital basis."""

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
import quintet_lock as plan
import score
import surface
from study import check, refusal, report


def protocol():
    lock = score.load_diagnostic("H2.5z-lock.json")
    check(lock == plan.design(), "changed electronic prediction")
    return lock


def point(job):
    from pyscf import lib

    start, bond, angle, radius, deadline, cap = job
    check(lib.num_threads() == 1, "use single-thread electronic workers")
    check(time.monotonic() - start < deadline - 60, "insufficient electronic time remaining")
    energy = correlation.interaction("H", bond, angle, radius, plan.BASIS, surface.electronic)
    peak = resource.getrusage(resource.RUSAGE_SELF).ru_maxrss / (
        1024**2 if sys.platform == "darwin" else 1024
    )
    check(peak < cap and time.monotonic() - start < deadline, "hydrogen resource limit")
    return energy.tolist(), peak


def calculate(*, anchors=False):
    import pyscf

    start = time.monotonic()
    lock = protocol()
    check(pyscf.__version__ == lock["pyscf"], "different electronic solver")
    angles = lock["orientations"]
    radii = [lock["calibration_A"]] if anchors else lock["r_A"]
    jobs = [
        (start, lock["bond_A"], angle, r, lock["time_limit_s"], lock["max_worker_MiB"])
        for angle in angles
        for r in radii
    ]
    curves, peak = [], 0.0
    with ProcessPoolExecutor(max_workers=lock["workers"]) as workers:
        results = workers.map(point, jobs)
        for i, angle in enumerate(angles):
            energies = []
            for j in range(len(radii)):
                energy, usage = next(results)
                energies.append(energy)
                peak = max(peak, usage)
                n = i * len(radii) + j + 1
                if n % 9 == 0:
                    print(
                        f"H2 5Z {n}/{len(jobs)} at {time.monotonic() - start:.1f}s, peak {peak:.1f} MiB",
                        file=sys.stderr,
                        flush=True,
                    )
            curves.append({"orientation": angle, "energies_K": energies})
    elapsed = time.monotonic() - start
    check(elapsed < lock["time_limit_s"], "electronic budget exceeded")
    return report(
        schema="fchem.h2.5z-anchors.v1" if anchors else "fchem.h2.5z.v1",
        r_A=radii,
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        lock_sha256=score.DIAGNOSTICS["H2.5z-lock.json"],
        curves=curves,
        peak_worker_MiB=peak,
        elapsed_s=elapsed,
        **{k: lock[k] for k in ("pyscf", "basis", "bond_A", "methods", "frozen_core_per_H", "workers")},
    )


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("output", type=Path)
    cli.add_argument("--anchors", action="store_true", help="compute only the nine calibration points")
    args = cli.parse_args()
    try:
        check(
            os.getenv("PYSCF_TMPDIR")
            and Path(os.environ["PYSCF_TMPDIR"]).is_dir()
            and args.output.parent.is_dir()
            and not os.path.lexists(args.output),
            "choose fresh output and electronic scratch",
        )
        payload = json.dumps(calculate(anchors=args.anchors), allow_nan=False, indent=2)
        with args.output.open("x") as out:
            print(payload, file=out)
    except (
        OSError,
        ArithmeticError,
        TypeError,
        KeyError,
        IndexError,
        RuntimeError,
        ValueError,
        ImportError,
    ) as exc:
        refusal(exc, "unresolved five-zeta hydrogen surface", "Inspect solver, scratch and resources.")

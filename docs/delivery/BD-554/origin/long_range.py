"""Predict and measure a new outer shell without changing any inner energy or extrapolating data."""

import argparse
import json
import os
import resource
import sys
import time
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import correlation
import five_zeta
import five_zeta_check
import hydrogen_cc
import quintet_lock as plan
import score
import surface
from study import check, refusal, report

RADII = (22.0, 26.0, 32.0, 40.0)
EDGE = 19.0


def parent():
    lock = five_zeta.protocol()
    mp2 = five_zeta_check.validate(score.load_diagnostic("H2.5z.json"), lock)
    _, _, weights, _, _, _, delta = plan.inputs()
    check(lock["r_A"][-2:] == [16.0, EDGE], "different last two knots")
    return lock, weights, mp2 + delta


def predict(last, weights):
    """Fit per-angle r^-5 and r^-6 terms, with zero mean r^-5 coefficient and exact edge matching."""
    check(
        last.shape == (len(weights), 2)
        and np.isfinite(last).all()
        and min(weights) > 0
        and abs(sum(weights) - 1) < 1e-12,
        "invalid tail inputs",
    )
    first = 16.0 / EDGE
    a = (last[:, 1] - first**6 * last[:, 0]) / (1 - first)
    a -= weights @ a
    b = last[:, 1] - a
    return np.column_stack([a, b])


def design():
    lock, weights, values = parent()
    a, b = predict(values[:, -2:], weights).T
    x = EDGE / np.asarray(RADII)
    return report(
        schema="fchem.h2.tail-plan.v1",
        numerical_only=True,
        post_reveal=True,
        writes_to_chemdb=False,
        source=score.DIAGNOSTICS["H2.5z.json"],
        lock=score.DIAGNOSTICS["H2.5z-lock.json"],
        basis=[plan.BASIS, hydrogen_cc.BASIS],
        methods=[lock["methods"], hydrogen_cc.METHODS],
        bond_A=lock["bond_A"],
        pyscf=lock["pyscf"],
        frozen_core_per_H=0,
        orientations=lock["orientations"],
        r_A=list(RADII),
        edge_A=EDGE,
        T_K=lock["T_K"],
        coefficients_K=np.column_stack([a, b]).tolist(),
        predicted_K=(np.outer(a, x**5) + np.outer(b, x**6)).tolist(),
        tolerance_K=5e-6,
        relative=0.05,
        workers=4,
        max_worker_MiB=2600,
        time_limit_s=1000,
        blocks=8,
        samples=8192,
        slices=[16, 32, 64],
        odd_fraction=0.75,
        seeds=[[6131000 + 100 * i + j for j in range(8)] for i in range(6)],
        gates=[
            "MP2 5Z plus CCSD(T) minus MP2 at TZ. Each error within max(5 microkelvin, 5% absolute direct).",
            "Interpolate r^5 U linearly in 1/r between adjacent knots from 19 to 40 A. Hold the interior fixed.",
            "Predict negative classical and quantum changes smaller than 0.25 cm3/mol. Allow 3 paired SE either way.",
            "Each analytic shell prediction within 0.01 cm3/mol of direct, including three paired SE.",
            "Sample free rotor paths out to 40 A plus four thermal lengths. No inference of convergence past 40 A.",
        ],
    )


def point(job):
    from pyscf import lib

    start, lock, angle, r = job
    check(
        lib.num_threads() == 1 and time.monotonic() - start < lock["time_limit_s"] - 60, "tail worker budget"
    )
    values = []
    for basis, evaluator in zip(lock["basis"], (surface.electronic, correlation.point), strict=True):
        values.append(correlation.interaction("H", lock["bond_A"], angle, r, basis, evaluator).tolist())
    peak = resource.getrusage(resource.RUSAGE_SELF).ru_maxrss / (
        1024**2 if sys.platform == "darwin" else 1024
    )
    check(peak < lock["max_worker_MiB"] and time.monotonic() - start < lock["time_limit_s"], "tail budget")
    return values, peak


def calculate():
    import pyscf

    start = time.monotonic()
    lock = score.load_diagnostic("H2.tail-lock.json")
    check(lock == design() and lock["pyscf"] == pyscf.__version__, "different long-range protocol")
    jobs = [(start, lock, a, r) for a in lock["orientations"] for r in RADII]
    curves, peak = [], 0.0
    with ProcessPoolExecutor(max_workers=lock["workers"]) as pool:
        results = pool.map(point, jobs)
        for i, a in enumerate(lock["orientations"]):
            values = []
            for _ in RADII:
                pair, usage = next(results)
                peak = max(peak, usage)
                values.append(pair)
            curves.append({"orientation": a, "energies_K": values})
            print(
                f"H2 tail {i + 1}/9 in {time.monotonic() - start:.1f}s, peak {peak:.1f} MiB",
                file=sys.stderr,
                flush=True,
            )
    elapsed = time.monotonic() - start
    check(elapsed < lock["time_limit_s"], "long-range time budget")
    return report(
        schema="fchem.h2.tail.v1",
        numerical_only=True,
        post_reveal=True,
        writes_to_chemdb=False,
        lock=score.DIAGNOSTICS["H2.tail-lock.json"],
        curves=curves,
        elapsed_s=elapsed,
        peak_worker_MiB=peak,
        **{
            k: lock[k] for k in ("pyscf", "basis", "methods", "bond_A", "workers", "r_A", "frozen_core_per_H")
        },
    )


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--compute", type=Path, metavar="NEW_RECORD")
    dest = cli.parse_args().compute
    try:
        if dest is None:
            print(json.dumps(design(), allow_nan=False, indent=2))
        else:
            check(
                os.getenv("PYSCF_TMPDIR")
                and Path(os.environ["PYSCF_TMPDIR"]).is_dir()
                and dest.parent.is_dir()
                and not os.path.lexists(dest),
                "choose fresh output and scratch",
            )
            payload = json.dumps(calculate(), allow_nan=False, indent=2)
            with dest.open("x") as stream:
                print(payload, file=stream)
    except (OSError, KeyError, ValueError, TypeError, ArithmeticError, RuntimeError, ImportError) as exc:
        refusal(
            exc,
            "unsupported long-range calculation",
            "Review the fixed bond, cutoffs and electronic protocol.",
        )

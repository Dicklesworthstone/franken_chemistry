"""One costed full-counterpoise calculation at fixed bond. Never reads a measured property."""

import argparse
import json
import os
import resource
import sys
import time
from concurrent.futures import ProcessPoolExecutor
from functools import partial
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import asymptote as plan
import correlation
import score
from study import check, refusal, report


def protocol():
    lock = score.load_diagnostic("H2.asymptote-lock.json")
    check(lock == plan.design(), "changed dissociation forecast")
    return lock


def state(atoms, basis, *, mode, lock):
    from pyscf import cc, gto, mp, scf

    if mode == "repeat":
        atoms = [(atom, np.roll(xyz, 1)) for atom, xyz in atoms[2:] + atoms[:2]]
    tol = lock["repeat_tolerances" if mode == "repeat" else "tolerances"]
    mol = gto.M(atom=atoms, basis=basis, unit="Angstrom", verbose=0, max_memory=1400)
    check(mol.nao_nr() == lock["n_ao"] and mol.nelectron in (2, 4), "unexpected counterpoise basis")
    mf = scf.RHF(mol)
    mf.chkfile = None
    mf.conv_tol, mf.conv_tol_grad = tol[:2]
    mf.max_cycle = 100
    mf.kernel()
    check(mf.converged and not hasattr(mf, "with_df"), "unresolved conventional reference")
    second = mp.MP2(mf, frozen=0)
    high = cc.CCSD(mf, frozen=0)
    if mode == "hybrid":
        second = second.density_fit(auxbasis=basis + "-ri")
        high = high.density_fit(auxbasis=basis + "-ri")
    check(
        all(hasattr(m, "with_df") == (mode == "hybrid") for m in (second, high)),
        "unexpected correlation backend",
    )
    second.kernel(with_t2=False)
    high.conv_tol, high.conv_tol_normt = tol[2:]
    high.max_cycle = 100
    high.kernel()
    check(high.converged, "unresolved correlation")
    triples = high.ccsd_t() if mol.nelectron == 4 else 0.0
    result = np.array([mf.e_tot, second.e_tot, high.e_tot, high.e_tot + triples])
    check(np.isfinite(result).all(), "nonfinite electronic calculation")
    return result


def point(job, evaluator=state):
    from pyscf import lib

    start, lock, setting = job
    mode, i, r = setting
    check(
        lib.num_threads() == 1 and time.monotonic() - start < lock["time_limit_s"] - 150,
        "worker or time budget",
    )
    energies = correlation.interaction(
        "H",
        lock["bond_A"],
        lock["orientations"][i],
        r,
        lock["basis"],
        partial(evaluator, mode=mode, lock=lock),
    )
    peak = resource.getrusage(resource.RUSAGE_SELF).ru_maxrss / (
        1024**2 if sys.platform == "darwin" else 1024
    )
    check(peak < lock["max_worker_MiB"] and time.monotonic() - start < lock["time_limit_s"], "worker cap")
    return {"job": setting, "energies_K": energies.tolist()}, peak


def run(lock, evaluator):
    import pyscf

    start = time.monotonic()
    check(lock["pyscf"] == pyscf.__version__, "different solver")
    jobs = [(start, lock, j) for j in lock["jobs"]]
    data = []
    peak = 0.0
    with ProcessPoolExecutor(max_workers=lock["workers"]) as pool:
        for i, (entry, usage) in enumerate(pool.map(partial(point, evaluator=evaluator), jobs), 1):
            data.append(entry)
            peak = max(peak, usage)
            if i == 1 or i % 3 == 0:
                print(
                    f"H2 CP {i}/{len(jobs)} after {time.monotonic() - start:.1f}s peak {peak:.1f} MiB",
                    file=sys.stderr,
                    flush=True,
                )
    elapsed = time.monotonic() - start
    check(elapsed < lock["time_limit_s"], "time budget")
    return data, elapsed, peak


def calculate():
    lock = protocol()
    data, elapsed, peak = run(lock, state)
    return report(
        schema="fchem.h2.dissociation.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        lock=score.DIAGNOSTICS["H2.asymptote-lock.json"],
        rows=data,
        elapsed_s=elapsed,
        peak_worker_MiB=peak,
        **{
            k: lock[k]
            for k in (
                "bond_A",
                "basis",
                "methods",
                "orientations",
                "n_ao",
                "workers",
                "pyscf",
                "tolerances",
                "repeat_tolerances",
                "frozen_core_per_H",
            )
        },
    )


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("output", type=Path)
    dest = cli.parse_args().output
    try:
        check(
            os.getenv("PYSCF_TMPDIR")
            and Path(os.environ["PYSCF_TMPDIR"]).is_dir()
            and dest.parent.is_dir()
            and not os.path.lexists(dest),
            "use fresh output and scratch",
        )
        payload = json.dumps(calculate(), allow_nan=False, indent=2)
        with dest.open("x") as out:
            print(payload, file=out)
    except (OSError, KeyError, TypeError, ValueError, ArithmeticError, RuntimeError, ImportError) as exc:
        refusal(
            exc, "incomplete conventional calculation", "Check convergence, resources and full ghost basis."
        )

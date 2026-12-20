"""Counterpoise energies at the hydrogen well. All electrons, fixed bond and one thread per worker."""

import argparse
import json
import os
import resource
import sys
import time
from concurrent.futures import FIRST_COMPLETED, ProcessPoolExecutor, wait
from contextlib import nullcontext
from functools import partial
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import charge
import correlation
import ri_pairs
import score
import well_lock as plan
from study import check, refusal, report


def state(atoms, basis, *, mode="fit", tol=None, incore_cc=False):
    from pyscf import cc, mp

    if mode == "repeat":
        atoms = [(atom, np.roll(xyz, 1)) for atom, xyz in atoms[2:] + atoms[:2]]
    mf = charge.reference(atoms, basis, fitted=mode != "direct")
    isolated = len(atoms) == 2 and basis == plan.TZ and mf.mol.nelectron == 2 and mf.mol.nao_nr() == 46
    check(
        isolated or (len(atoms) == 4 and mf.mol.nelectron in (2, 4) and mf.mol.nao_nr() in (92, 184)),
        "unexpected hydrogen state",
    )
    if tol is None:
        mf.conv_tol, mf.conv_tol_grad = 1e-10, None
    else:
        mf.conv_tol, mf.conv_tol_grad = tol[:2]
    hf = charge.solve(mf)
    aux = basis + "-ri"
    second = mp.MP2(mf, frozen=0).density_fit(auxbasis=aux)
    second.kernel(with_t2=False)
    high = cc.CCSD(mf, frozen=0).density_fit(auxbasis=aux)
    high.conv_tol, high.conv_tol_normt = (1e-10, 1e-8) if tol is None else tol[2:]
    high.max_cycle = 100
    if incore_cc:
        from pyscf.lib.misc import h5filewrite_options

        # Confine the HDF5 driver to the unnamed DF integral file in this worker.
        with h5filewrite_options(driver="core", backing_store=False):
            eris = high.ao2mo()
        check(eris.feri.driver == "core", "expected memory-resident RI integrals")
        high.incore_complete = True
    else:
        eris = high.ao2mo()
    check(high.with_df.auxbasis == second.with_df.auxbasis == aux, "unmatched RI basis")
    with nullcontext() if mode == "stock" else ri_pairs.factorized(eris):
        high.kernel(eris=eris)
        check(high.converged, "unresolved coupled cluster amplitudes")
        triples = high.ccsd_t(eris=eris) if mf.mol.nelectron == 4 else 0.0
    values = np.array([hf, second.e_tot, high.e_tot, high.e_tot + triples])
    check(np.isfinite(values).all(), "nonfinite electronic result")
    return values


def protocol():
    lock = score.load_diagnostic("H2.well-lock.json")
    check(lock == plan.design(), "changed well experiment")
    return lock


def point(task):
    from pyscf import lib

    start, lock, job = task
    mode, i, r = job
    tick = time.monotonic()
    if tick - start > lock["time_limit_s"] - 120:
        raise RuntimeError("time budget for remaining QZ calculations")
    check(lib.num_threads() == 1, "expected one numerical thread")
    basis = plan.TZ if mode in ("tz", "direct_tz", "fine_tz") else plan.QZ
    angle = lock["fine" if mode.startswith("fine") else "orientations"][i]
    tol = lock["repeat_tolerances" if mode == "repeat" else "tolerances"]
    method = partial(state, mode="direct" if mode == "direct_tz" else mode, tol=tol)
    try:
        values = correlation.interaction("H", lock["bond_A"], angle, r, basis, method)
    except (ValueError, RuntimeError, ArithmeticError) as exc:
        raise RuntimeError(f"failed {job}: {exc}") from exc
    peak = resource.getrusage(resource.RUSAGE_SELF).ru_maxrss / (
        1024**2 if sys.platform == "darwin" else 1024
    )
    if peak >= lock["max_worker_MiB"] or time.monotonic() - start >= lock["time_limit_s"]:
        raise RuntimeError("QZ worker cap")
    return {"job": job, "energies_K": values.tolist(), "wall_s": time.monotonic() - tick, "peak_MiB": peak}


def calculate(log, spent=0):
    import pyscf

    start = time.monotonic() - spent
    lock = protocol()
    check(0 <= spent < lock["time_limit_s"] - 120, "invalid previous run time")
    check(pyscf.__version__ == lock["pyscf"], "changed PySCF version")
    jobs = lock["jobs"]
    data = [None] * len(jobs)
    peak = 0.0
    with ProcessPoolExecutor(max_workers=lock["workers"]) as pool:
        # Bound outstanding work so a failed numerical control cannot queue the full experiment.
        pending = {pool.submit(point, (start, lock, jobs[k])): k for k in range(lock["workers"])}
        for i in range(len(jobs)):
            task = next(iter(wait(pending, return_when=FIRST_COMPLETED).done))
            k = pending.pop(task)
            job = jobs[k]
            row = task.result()
            check(row["job"] == job, "changed job order")
            data[k] = row
            peak = max(peak, row["peak_MiB"])
            print(json.dumps(row, allow_nan=False), file=log, flush=True)
            if i < 2 or (i + 1) % 6 == 0 or job[0] == "stock" or i + 1 == len(jobs):
                print(
                    f"{i + 1}/{len(jobs)} {job} in {row['wall_s']:.1f}s at {time.monotonic() - start:.1f}s "
                    f"peak {peak:.1f} MiB",
                    file=sys.stderr,
                    flush=True,
                )
            if job[0] in ("stock", "fit") and job[1:] == [4, 3.32]:
                pair = [data[jobs.index([m, 4, 3.32])] for m in ("fit", "stock")]
                if all(pair):
                    check(
                        max(abs(np.subtract(pair[0]["energies_K"], pair[1]["energies_K"]))) < lock["noise_K"],
                        "stock QZ mismatch",
                    )
            j = i + lock["workers"]
            if j < len(jobs):
                pending[pool.submit(point, (start, lock, jobs[j]))] = j
    elapsed = time.monotonic() - start
    check(elapsed < lock["time_limit_s"], "QZ time cap")
    return report(
        schema="fchem.h2.well.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        lock=score.DIAGNOSTICS["H2.well-lock.json"],
        elapsed_s=elapsed,
        previous_s=spent,
        peak_worker_MiB=max(e["peak_MiB"] for e in data),
        rows=data,
        **{
            k: lock[k]
            for k in (
                "workers",
                "basis",
                "control_basis",
                "bond_A",
                "pyscf",
                "methods",
                "tolerances",
                "repeat_tolerances",
                "frozen_core_per_H",
            )
        },
    )


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("output", type=Path)
    cli.add_argument("--spent-seconds", type=int, default=0, help="time charged for previous attempts")
    args = cli.parse_args()
    dest = args.output
    try:
        check(
            os.getenv("PYSCF_TMPDIR")
            and Path(os.environ["PYSCF_TMPDIR"]).is_dir()
            and dest.parent.is_dir()
            and not os.path.lexists(dest),
            "use fresh output and scratch",
        )
        with dest.with_suffix(".progress.jsonl").open("x") as log:
            payload = json.dumps(calculate(log, args.spent_seconds), allow_nan=False, indent=2)
        with dest.open("x") as out:
            print(payload, file=out)
    except (OSError, KeyError, TypeError, ValueError, ArithmeticError, RuntimeError, ImportError) as exc:
        if isinstance(exc, RuntimeError):
            print(str(exc), file=sys.stderr)
        refusal(exc, "incomplete QZ calculation", "Check RHF, amplitudes, integrals and resources.")

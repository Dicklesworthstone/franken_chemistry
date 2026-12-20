"""Separate solver precision from the density-fitted reference for weak hydrogen interactions."""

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
import hydrogen_cc
import long_range as shell
import score
from study import check, refusal, report

TOLERANCES = {"HF": 1e-12, "gradient": 1e-9, "CCSD": 1e-13, "amplitudes": 1e-11}
RADII = (shell.EDGE, *shell.RADII)
CONTROL = (RADII[0], RADII[-1])


def state(atoms, basis, *, fitted=True):
    from pyscf import cc, gto, mp, scf

    mol = gto.M(atom=atoms, basis=basis, unit="Angstrom", verbose=0, max_memory=1100)
    mf = scf.RHF(mol)
    if fitted:
        mf = mf.density_fit()
    mf.chkfile = None
    mf.conv_tol = TOLERANCES["HF"]
    mf.conv_tol_grad = TOLERANCES["gradient"]
    mf.kernel()
    check(mf.converged and np.isfinite(mf.e_tot), "tight reference failed")
    if not fitted:
        return np.array([mf.e_tot])
    second = mp.MP2(mf, frozen=0).density_fit(auxbasis=basis + "-ri")
    second.kernel(with_t2=False)
    result = [mf.e_tot, second.e_tot]
    if basis == hydrogen_cc.BASIS:
        high = cc.CCSD(mf, frozen=0).density_fit(auxbasis=basis + "-ri")
        high.conv_tol = TOLERANCES["CCSD"]
        high.conv_tol_normt = TOLERANCES["amplitudes"]
        high.max_cycle = 100
        high.kernel()
        check(high.converged, "tight coupled cluster failed")
        triples = high.ccsd_t() if mol.nelectron >= 3 else 0.0
        result.extend([high.e_tot, high.e_tot + triples])
    check(np.isfinite(result).all(), "nonfinite tight reference")
    return np.array(result)


def conventional(atoms, basis):
    return state(atoms, basis, fitted=False)


def point(job):
    from pyscf import lib

    start, lock, i, r, control = job
    check(lib.num_threads() == 1 and time.monotonic() - start < 1300, "precision worker budget")
    atom = ("H", lock["bond_A"], lock["orientations"][i], r)
    if control:
        values = float(correlation.interaction(*atom, lock["basis"][0], conventional)[0])
    else:
        values = [correlation.interaction(*atom, basis, state).tolist() for basis in lock["basis"]]
    peak = resource.getrusage(resource.RUSAGE_SELF).ru_maxrss / (
        1024**2 if sys.platform == "darwin" else 1024
    )
    check(peak < 2600 and time.monotonic() - start < 1500, "precision budget")
    return values, peak


def calculate():
    import pyscf

    start = time.monotonic()
    lock = score.load_diagnostic("H2.tail-lock.json")
    check(lock == shell.design() and pyscf.__version__ == lock["pyscf"], "changed solver or design")
    jobs = [(start, lock, 0, r, True) for r in CONTROL]
    jobs.extend((start, lock, i, r, False) for i in range(9) for r in RADII)
    peak = 0.0
    data = []
    with ProcessPoolExecutor(max_workers=4) as pool:
        for n, (values, usage) in enumerate(pool.map(point, jobs), 1):
            data.append(values)
            peak = max(peak, usage)
            if n <= 2 or (n - 2) % 5 == 0:
                print(
                    f"H2 precision {n}/47 in {time.monotonic() - start:.1f}s peak {peak:.1f}",
                    file=sys.stderr,
                    flush=True,
                )
    elapsed = time.monotonic() - start
    check(elapsed < 1500, "precision calculation exceeded time")
    curves = [
        {"orientation": a, "energies_K": data[2 + 5 * i : 7 + 5 * i]}
        for i, a in enumerate(lock["orientations"])
    ]
    return report(
        schema="fchem.h2.precision.v1",
        lock=score.DIAGNOSTICS["H2.tail-lock.json"],
        numerical_only=True,
        post_reveal=True,
        writes_to_chemdb=False,
        elapsed_s=elapsed,
        peak_worker_MiB=peak,
        tolerances=TOLERANCES,
        r_A=RADII,
        curves=curves,
        unfitted_index=0,
        unfitted_A=CONTROL,
        unfitted_5Z_HF_K=data[:2],
        **{k: lock[k] for k in ("basis", "methods", "pyscf", "bond_A", "frozen_core_per_H", "workers")},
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
            "choose fresh output and scratch",
        )
        payload = json.dumps(calculate(), allow_nan=False, indent=2)
        with dest.open("x") as stream:
            print(payload, file=stream)
    except (OSError, KeyError, ValueError, TypeError, ArithmeticError, RuntimeError, ImportError) as exc:
        refusal(exc, "unsupported precision test", "Inspect memory, convergence and the frozen shell inputs.")

"""Independent 5Z test. Constrain the RHF fit, leave the MP2 correlation fitting unchanged."""

import argparse
import json
import os
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import charge
import dissociation
import score
from study import check, refusal, report


def protocol():
    fixed = dissociation.protocol()
    old = score.load_diagnostic("H2.tail-lock.json")
    check(old["basis"] == ["aug-cc-pv5z", fixed["basis"]], "different basis pair")
    return {
        **{key: fixed[key] for key in ("bond_A", "orientations", "pyscf", "frozen_core_per_H")},
        "jobs": [job for job in fixed["jobs"] if job[0] != "hybrid"],
        "basis": old["basis"][0],
        "methods": ["fragment constrained DF-RHF", "RI-MP2"],
        "tolerances": fixed["tolerances"][:2],
        "repeat_tolerances": fixed["repeat_tolerances"][:2],
        "workers": 3,
        "time_limit_s": 1050,
        "max_worker_MiB": 2900,
    }


def state(atoms, basis, *, mode, lock):
    from pyscf import mp

    if mode == "repeat":
        atoms = [(atom, np.roll(xyz, 1)) for atom, xyz in atoms[2:] + atoms[:2]]
    mf = charge.reference(atoms, basis)
    # Use plain SCF throughout. DIIS failed in the near-singular residual
    # eigensolve for a ghost at 14 Å. Keep the same convergence thresholds.
    mf.diis = None
    mf.conv_tol, mf.conv_tol_grad = lock["repeat_tolerances" if mode == "repeat" else "tolerances"]
    with charge.constrain(mf):
        hf = charge.solve(mf)
        second = mp.MP2(mf, frozen=0).density_fit(auxbasis=basis + "-ri")
        second.kernel(with_t2=False)
        check(
            np.isfinite(second.e_tot) and abs(second.e_tot - hf - second.e_corr) < 1e-12,
            "unmatched MP2 reference",
        )
        return np.array([hf, second.e_tot])


def calculate():
    lock = protocol()
    data, elapsed, peak = dissociation.run(lock, state)
    return report(
        schema="fchem.h2.constrained-5z.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        lock=score.DIAGNOSTICS["H2.asymptote-lock.json"],
        rows=data,
        elapsed_s=elapsed,
        peak_worker_MiB=peak,
        **{k: v for k, v in lock.items() if k != "jobs"},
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
        result = json.dumps(calculate(), allow_nan=False, indent=2)
        with dest.open("x") as out:
            print(result, file=out)
    except (OSError, KeyError, TypeError, ValueError, ArithmeticError, RuntimeError, ImportError) as exc:
        refusal(
            exc,
            "incomplete constrained MP2",
            "Check the auxiliary bases, charge constraints and RHF convergence.",
        )

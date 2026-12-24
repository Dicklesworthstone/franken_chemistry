"""Q32. Run the three fixed, neutral electronic calculations on a single thread."""
import argparse
import gc
import json
import os
from pathlib import Path
import runpy
import sys

import numpy as np
import pyscf
from pyscf import gto, lib, scf

m = runpy.run_path(str(Path(__file__).resolve().with_name("dipoles.py")))
check = m["check"]
BASIS, AUX = "6-31g*", "def2-universal-jkfit"


def electronic(g, *, cap=680):
    mol = gto.M(atom=list(zip(g["atoms"], g["xyz_A"], strict=True)), unit="Angstrom", basis=BASIS,
                charge=0, spin=0, verbose=0, max_memory=2200)
    # The compact bridgehead controls in Q150 have a different, disjoint size budget.
    size = (cap in (680, 820) and 550 <= mol.nao_nr() < cap) or (cap == 551 and 250 <= mol.nao_nr() < cap)
    check(size and mol.nelectron % 2 == 0,
          "outside molecular budget")
    mf = scf.RHF(mol).density_fit(auxbasis=AUX)
    mf.chkfile = None
    mf.conv_tol, mf.conv_tol_grad, mf.max_cycle = 1.e-9, 1.e-5, 70
    total = float(mf.kernel())
    check(mf.converged and np.isfinite(total), "unconverged RHF")
    dm = mf.make_rdm1()
    population = float(np.einsum("ij,ji->", dm, mf.get_ovlp()))
    mu = scf.hf.dip_moment(mol, dm, verbose=0)
    other = scf.hf.dip_moment(mol, dm, origin=np.array([4., -7., 2.]), verbose=0)
    error = float(np.max(abs(mu-other)))
    check(abs(population-mol.nelectron) < 1.e-6 and error < 1.e-6, "charge or origin error")
    return dict(**g, nao=mol.nao_nr(), Eh=total, converged=True, cycles=mf.cycles,
                dipole_D=mu.tolist(), population=population, shift_error_D=error)


def acquire(dest):
    ssd = Path(os.environ["BUILD_SSD"]).resolve()
    lib.num_threads(1)
    check(dest.resolve().is_relative_to(ssd) and Path(lib.param.TMPDIR).resolve().is_relative_to(ssd)
          and lib.num_threads() == 1, "use one thread, fresh output and PySCF scratch on build SSD")
    with dest.open("x", encoding="utf8") as output:
        def write(obj):
            print(json.dumps(obj, allow_nan=False, separators=(",", ":")), file=output, flush=True)
        write(dict(schema="quiet.dipoles.v1", status="Estimated", admitted=False, grants=[], reference=m["DIGEST"],
                   pyscf=pyscf.__version__, numpy=np.__version__, basis=BASIS, aux=AUX))
        for g in m["geometries"]():
            row = electronic(g)
            write(row)
            print(g["name"], row["cycles"], "RHF iterations", flush=True)
            gc.collect()
    m["analyze"](dest.read_bytes())


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    try:
        acquire(args.output)
    except (OSError, RuntimeError, MemoryError, TypeError, KeyError, ValueError) as error:
        print(json.dumps(dict(status="Refused", code="FCHEM-RUNG-OUT-OF-DOMAIN", reason=str(error), grants=[],
                              next="Resolve the first geometry, budget, solver or basis failure.")), file=sys.stderr)
        sys.exit(2)

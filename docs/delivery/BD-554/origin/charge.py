"""Test fragment charge conservation in the H2 density-fitted RHF reference only."""

import argparse
import json
import os
import resource
import sys
import time
from concurrent.futures import ProcessPoolExecutor
from contextlib import contextmanager
from functools import partial
from pathlib import Path

import numpy as np
from scipy.constants import physical_constants

sys.path.insert(0, str(Path(__file__).resolve().parent))
import correlation
import score
import surface
from study import check, refusal, report

BOHR_A = physical_constants["Bohr radius"][0] * 1e10
RADII = (19, 24, 36, 40)
CONTROL = (19, 40)


def jobs():
    return [["TZ", r, i] for r in RADII for i in range(9)] + [["5Z", r, 0] for r in CONTROL]


def projection(mf):
    """Return target minus fitted overlap by fragment and the inverse-metric charge Gram matrix."""
    from pyscf import lib
    from pyscf.gto import ft_ao

    fit = mf.with_df
    if fit.auxmol is None:
        fit.build()
    aux, mol = fit.auxmol, mf.mol
    check(mol.natm in (2, 4) and mol.natm == aux.natm, "expected one or two H2 fragments")
    n = mol.natm // 2

    def fragments(basis):
        spans = basis.aoslice_by_atom()[:, 2:]
        return np.repeat(np.arange(mol.natm) // 2, spans[:, 1] - spans[:, 0])

    # q is the zero wavevector transform of each auxiliary function.
    q = ft_ao.ft_ao(aux, np.zeros((1, 3)))[0].real
    charges = q[:, None] * (fragments(aux)[:, None] == np.arange(n))
    low = np.linalg.cholesky(aux.intor("int2c2e", hermi=1))
    v = np.linalg.solve(low, charges)
    # fit.loop yields the whitened three-centre integrals in lower triangle order.
    # Refuse a rank-reduced fit. Its transform could differ from this Cholesky factor.
    nao = mol.nao_nr()
    packed = np.zeros((n, nao * (nao + 1) // 2))
    offset = 0
    for block in fit.loop():
        packed += v[offset : offset + len(block)].T @ block
        offset += len(block)
    check(offset == len(q), "unsupported auxiliary decomposition")
    share = 0.5 * (np.arange(n)[:, None] == fragments(mol))
    target = mf.get_ovlp() * (share[:, :, None] + share[:, None, :])
    return target - lib.unpack_tril(packed), v.T @ v


def factors(defect, gram):
    check(np.isfinite(defect).all() and np.isfinite(gram).all(), "invalid charge projection")
    return np.linalg.solve(np.linalg.cholesky(gram), defect.reshape(len(gram), -1)).reshape(defect.shape)


@contextmanager
def constrain(mf):
    """Replace the robust fitted ERI by G - Dᵀ H⁻¹ D. Apply the low rank update to J and K."""
    rank = factors(*projection(mf))
    original = mf.get_jk

    def corrected(mol=None, dm=None, hermi=1, with_j=True, with_k=True, omega=None):
        check((mol is None or mol is mf.mol) and omega is None and hermi == 1, "unsupported Coulomb operator")
        if dm is None:
            dm = mf.make_rdm1()
        check(dm.shape == rank.shape[1:] and np.isrealobj(dm), "expected one real RHF density")
        j, k = original(mol, dm, hermi, with_j, with_k, omega)
        if with_j:
            j = j - np.einsum("pij,p->ij", rank, np.einsum("pij,ji->p", rank, dm))
        if with_k:
            k = k - (rank @ dm @ rank).sum(axis=0)
        return j, k

    check("get_jk" not in vars(mf), "unexpected instance override")
    mf.get_jk = corrected
    try:
        yield
    finally:
        # Break the cycle with the bound solver before releasing its temporary handles.
        vars(mf).pop("get_jk")


def reference(atoms, basis, fitted=True):
    from pyscf import gto, scf

    mol = gto.M(atom=atoms, basis=basis, unit="Angstrom", verbose=0, max_memory=1100)
    mf = scf.RHF(mol)
    if fitted:
        mf = mf.density_fit()
    mf.chkfile = None
    mf.conv_tol, mf.conv_tol_grad = 1e-12, 1e-9
    mf.max_cycle = 100
    return mf


def solve(mf):
    energy = mf.kernel()
    check(mf.converged and np.isfinite(energy), "unresolved charge test")
    return energy


def isolated(bond, basis):
    mf = reference([("H", (0, 0, z)) for z in (-bond / 2, bond / 2)], basis)
    solve(mf)
    delta = float(np.einsum("ij,ji", projection(mf)[0][0], mf.make_rdm1()))
    return {"deficit_e": delta, "coefficient_K_A": -(delta**2) * surface.HARTREE_K * BOHR_A}


def state(atoms, basis, *, direct):
    mf = reference(atoms, basis)
    energies = [solve(mf)]
    with constrain(mf):
        energies.append(solve(mf))
    if direct:
        energies.append(solve(reference(atoms, basis, False)))
    return np.array(energies)


def point(job):
    from pyscf import lib

    start, lock, setting = job
    name, r, i = setting
    check(lib.num_threads() == 1 and time.monotonic() - start < 1050, "charge worker budget")
    values = correlation.interaction(
        "H",
        lock["bond_A"],
        lock["orientations"][i],
        r,
        lock["basis"][int(name == "TZ")],
        partial(state, direct=r not in CONTROL),
    )
    peak = resource.getrusage(resource.RUSAGE_SELF).ru_maxrss / (
        1024**2 if sys.platform == "darwin" else 1024
    )
    check(peak < 2900 and time.monotonic() - start < 1200, "charge budget")
    return {"job": setting, "energies_K": values.tolist()}, peak


def calculate():
    import pyscf
    from pyscf import lib

    start = time.monotonic()
    lock = score.load_diagnostic("H2.tail-lock.json")
    check(lock["pyscf"] == pyscf.__version__ and lib.num_threads() == 1, "unexpected solver")
    monomers = {
        name: isolated(lock["bond_A"], basis) for name, basis in zip(("5Z", "TZ"), lock["basis"], strict=True)
    }
    print(json.dumps(monomers), file=sys.stderr, flush=True)
    data = []
    peak = 0.0
    with ProcessPoolExecutor(max_workers=2) as pool:
        for row, usage in pool.map(point, [(start, lock, job) for job in jobs()]):
            peak = max(peak, usage)
            data.append(row)
            if len(data) % 9 == 0 or len(data) >= 37:
                print(
                    f"Charge {len(data)} after {time.monotonic() - start:.1f}s peak {peak:.1f}",
                    file=sys.stderr,
                    flush=True,
                )
    elapsed = time.monotonic() - start
    check(elapsed < 1200, "charge time budget")
    return report(
        schema="fchem.h2.charge.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        source=score.DIAGNOSTICS["H2.tail-lock.json"],
        monomers=monomers,
        workers=2,
        methods=["DF-RHF", "fragment constrained DF-RHF", "RHF at 24 and 36 A only"],
        pyscf=pyscf.__version__,
        elapsed_s=elapsed,
        peak_worker_MiB=peak,
        rows=data,
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    dest = parser.parse_args().output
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
            exc, "incomplete charge test", "Check the auxiliary projection, ghost basis and RHF convergence."
        )

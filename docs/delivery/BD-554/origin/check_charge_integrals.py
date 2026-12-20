"""Optional PySCF cross-check against direct three-centre integrals and dense robust ERIs."""

import sys
from pathlib import Path

import numpy as np
from pyscf import df, lib
from pyscf.gto import ft_ao

sys.path.insert(0, str(Path(__file__).resolve().parent))
import charge
import score
from study import check, refusal


def compare(mf):
    # Independently solve the charge-constrained normal equations by a saddle point system.
    mol = mf.mol
    aux = mf.with_df.auxmol
    n = mol.nao_nr()
    j = aux.intor("int2c2e")
    b = df.incore.aux_e2(mol, aux, intor="int3c2e", aosym="s1").reshape(n * n, -1).T
    q = ft_ao.ft_ao(aux, np.zeros((1, 3)))[0].real
    split = aux.aoslice_by_atom()[2, 2]
    left = np.arange(len(q)) < split
    constraints = np.array([q * left, q * ~left])
    overlap = mol.intor("int1e_ovlp")
    a = overlap.copy()
    a[mol.aoslice_by_atom()[2, 2] :] = 0
    a = (a + a.T) / 2
    target = np.stack([a, overlap - a]).reshape(2, -1)
    system = np.block([[j, constraints.T], [constraints, np.zeros((2, 2))]])
    c = np.linalg.solve(system, np.vstack([b, target]))[:-2]
    np.testing.assert_allclose(constraints @ c, target, atol=2e-12)
    eri = (b.T @ c + c.T @ b - c.T @ j @ c).reshape((n,) * 4)
    dm = mf.make_rdm1()
    before = mf.get_jk(dm=dm)
    with charge.constrain(mf):
        coul, exch = mf.get_jk(dm=dm)
        np.testing.assert_allclose(coul, np.einsum("ijkl,lk->ij", eri, dm), rtol=0, atol=3e-11)
        np.testing.assert_allclose(exch, np.einsum("ijkl,jk->il", eri, dm), rtol=0, atol=3e-11)
        np.testing.assert_allclose(mf.get_jk(dm=dm, with_k=False)[0], coul, rtol=0, atol=3e-11)
        np.testing.assert_allclose(mf.get_jk(dm=dm, with_j=False)[1], exch, rtol=0, atol=3e-11)
    np.testing.assert_array_equal(before, mf.get_jk(dm=dm))


def run():
    check(lib.num_threads() == 1, "use one numerical thread")
    plan = score.load_diagnostic("H2.tail-lock.json")
    raw = score.load_diagnostic("H2.charge.json")
    for name, basis in zip(("5Z", "TZ"), plan["basis"], strict=True):
        deficit = charge.isolated(plan["bond_A"], basis)["deficit_e"]
        np.testing.assert_allclose(deficit, raw["monomers"][name]["deficit_e"], atol=1e-11, rtol=0)
    for right in ("H", "ghost-H"):
        mf = charge.reference(
            [("H", (0, 0, -0.38)), ("H", (0, 0, 0.38)), (right, (0.38, 0, 5)), (right, (-0.38, 0, 5))],
            "cc-pvdz",
        )
        charge.solve(mf)
        compare(mf)
    print("Both isolated charges and dense constrained J and K for dimer and ghost agree.")


if __name__ == "__main__":
    try:
        run()
    except (AssertionError, ArithmeticError, ValueError, TypeError, RuntimeError, OSError, KeyError) as exc:
        refusal(
            exc, "charge projection mismatch", "Check the auxiliary metric, solver version and ghost basis."
        )

"""Ab initio harmonic predictions from the atom/bond graph, with no target frequencies."""
import json
from pathlib import Path
import sys
import time

import numpy as np
import pyscf
from pyscf import dft, gto
from pyscf.hessian import thermo
import rdkit
from rdkit import Chem
from rdkit.Chem import AllChem
from scipy.optimize import minimize

PANEL = ("formaldehyde", "acetaldehyde", "acetone", "butanone", "methyl_formate",
         "ethyl_formate", "methyl_acetate", "ethyl_acetate", "methyl_propionate", "dimethyl_carbonate")
# Monoisotopic 1H, 12C, 16O, 13C neutral masses, u.
MASS = {"H": 1.00782503223, "C": 12.0, "O": 15.99491461957}
C13 = 13.00335483507


def molecule(graph):
    """Construct geometry from the issued Rust graph. Reject a different canonical connectivity."""
    rw = Chem.RWMol()
    for atom in graph["atoms"]:
        assert atom["q"] == 0 and atom["iso"] is None and atom["el"] in MASS
        a = Chem.Atom(atom["el"])
        a.SetNoImplicit(True)
        a.SetNumExplicitHs(atom["h"])
        rw.AddAtom(a)
    for edge in graph["bonds"]:
        rw.AddBond(edge["a"], edge["b"], {1: Chem.BondType.SINGLE, 2: Chem.BondType.DOUBLE}[edge["o"]])
    mol = rw.GetMol()
    Chem.SanitizeMol(mol)
    assert Chem.MolToInchiKey(mol) == Chem.MolToInchiKey(Chem.MolFromSmiles(graph["canonical"]))
    return Chem.AddHs(mol)


def start(graph, rank):
    mol = molecule(graph)
    config = AllChem.ETKDGv3()
    config.randomSeed = 81523
    config.numThreads = 1
    ids = list(AllChem.EmbedMultipleConfs(mol, numConfs=40, params=config))
    energies = AllChem.MMFFOptimizeMoleculeConfs(mol, numThreads=1, maxIters=600)
    distinct = []
    for energy, i in sorted((e, n) for n, (code, e) in zip(ids, energies, strict=True) if code == 0):
        if not distinct or energy-distinct[-1][0] > .02:
            distinct.append((energy, i))
    conf = mol.GetConformer(distinct[rank][1])
    return [a.GetSymbol() for a in mol.GetAtoms()], conf.GetPositions(), [e for e, _ in distinct]


def solve(graph, rank=0):
    symbols, coords, energies = start(graph, rank)
    mol = gto.M(atom=list(zip(symbols, coords, strict=True)), basis="def2-svp", unit="Angstrom",
                max_memory=1550, verbose=0)
    mf = dft.RKS(mol, xc="PBE").density_fit()
    mf.grids.level = 1
    mf.conv_tol = 1e-10
    mf.chkfile = None
    grad = mf.nuc_grad_method()
    grad.grid_response = True
    scanner = grad.as_scanner()

    def evaluate(flat):
        trial = mol.set_geom_(flat.reshape(-1, 3), unit="Bohr", inplace=False)
        e, g = scanner(trial)
        if not scanner.base.converged:
            raise ValueError("Unconverged SCF")
        return e, g.ravel()

    opt = minimize(evaluate, mol.atom_coords().ravel(), method="BFGS", jac=True,
                   options=dict(gtol=2e-5, maxiter=140))
    residual = float(np.max(np.abs(opt.jac)))
    if residual > 5e-5:
        raise ValueError(f"Unresolved geometry {opt.message} {residual}")
    geom = opt.x.reshape(-1, 3)
    evaluate(opt.x)
    system = scanner.base
    h = system.Hessian()
    # CPU RKS Hessians use a fixed quadrature grid. Recheck by a bond-direction
    # finite difference of the grid-responsive gradients on representative cases.
    h.grid_response = False
    raw = h.kernel()
    assert np.max(np.abs(system.mol.atom_coords()-geom)) < 1e-8
    assert np.max(np.abs(raw-raw.transpose(1, 0, 3, 2))) < 1e-5
    return dict(symbols=symbols, bohr=geom.tolist(), hessian=raw.tolist(), gradient=residual,
                hartree=float(system.e_tot), steps=opt.nit, mmff_energies=energies, start_rank=rank,
                pyscf=pyscf.__version__, rdkit=rdkit.__version__, numpy=np.__version__)


def spectrum(record, label=None):
    coords = np.array(record["bohr"])
    symbols = record["symbols"]
    m = np.array([MASS[s] for s in symbols])
    if label is not None:
        assert symbols[label] == "C"
        m[label] = C13
    mol = gto.M(atom=list(zip(symbols, coords, strict=True)), unit="Bohr", verbose=0)
    result = thermo.harmonic_analysis(mol, np.array(record["hessian"]), mass=m, imaginary_freq=False)
    freq = result["freq_wavenumber"]
    modes = result["norm_mode"]
    # Projection of each normal displacement onto each carbonyl bond length.
    bonds = [(i, j) for i, s in enumerate(symbols) if s == "C"
             for j, u in enumerate(symbols) if u == "O" and np.linalg.norm(coords[i]-coords[j]) < 2.42]
    strengths = []
    for i, j in bonds:
        v = coords[i]-coords[j]
        strengths.append(((modes[:, i]-modes[:, j]) @ (v/np.linalg.norm(v)))**2)
    score = np.sum(strengths, axis=0)
    chosen = sorted(np.argsort(score)[-len(bonds):])
    return dict(bonds=bonds, minimum=float(min(freq)), frequencies=[float(freq[k]) for k in chosen],
                stretch=[[float(vec[k]) for vec in strengths] for k in chosen])


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Assertions required")
    name = sys.argv[1]
    rank = int(sys.argv[2]) if len(sys.argv) == 3 else 0
    graphs = json.loads(Path("graphs.json").read_bytes())["graphs"]
    begun = time.monotonic()
    record = solve(graphs[name], rank)
    print(json.dumps(dict(name=name, **record), allow_nan=False, sort_keys=True))
    print(name, rank, round(time.monotonic()-begun, 2), spectrum(record), file=sys.stderr)

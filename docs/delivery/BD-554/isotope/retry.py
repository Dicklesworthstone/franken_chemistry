"""Retry a failed optimization with an MMFF starting metric, unchanged start, method and tolerance."""
import json
from pathlib import Path
import sys
import numpy as np
from rdkit import Chem
from rdkit.Chem import AllChem
from scipy.optimize import minimize

sys.path.insert(0, str(Path(__file__).resolve().parent))
import modes


def retry(graph, rank):
    def preconditioned(fun, x0, method, jac, options):
        mol = modes.molecule(graph)
        mol.AddConformer(Chem.Conformer(mol.GetNumAtoms()))
        xyz = x0 * .52917721092
        for i, p in enumerate(xyz.reshape(-1, 3)):
            mol.GetConformer().SetAtomPosition(i, p)
        ff = AllChem.MMFFGetMoleculeForceField(mol, AllChem.MMFFGetMoleculeProperties(mol))

        def g(x):
            return np.asarray(ff.CalcGrad(x.tolist()))

        delta = .0001
        approx = np.array([(g(xyz+step)-g(xyz-step))/(2*delta) for step in delta*np.eye(xyz.size)])
        eig, vec = np.linalg.eigh((approx + approx.T)*.5*.52917721092**2/627.50947)
        inv = (vec/np.clip(eig, .005, 2.)) @ vec.T
        opts = dict(options, hess_inv0=(inv+inv.T)*.5, maxiter=220)
        return minimize(fun, x0, method=method, jac=jac, options=opts)

    original = modes.minimize
    try:
        modes.minimize = preconditioned
        return modes.solve(graph, rank)
    finally:
        modes.minimize = original


if __name__ == "__main__":
    name, rank_text = sys.argv[1:]
    rank = int(rank_text)
    graph = json.loads(Path("graphs.json").read_bytes())["graphs"][name]
    if name in modes.PANEL and name != "ethyl_acetate":
        raise ValueError("No other panel recovery")
    result = retry(graph, rank)
    with Path(f"{name}.{rank}.json").open("x") as output:
        print(json.dumps(dict(name=name, retry="MMFF metric", **result), sort_keys=True, allow_nan=False), file=output)
    print(name, rank, result["steps"], result["gradient"], modes.spectrum(result))

"""Sensitivity only. Re-diagonalize within the two carbonyl stretches using responsive gradients."""
import json
from pathlib import Path
import sys
import numpy as np
from pyscf import dft, gto

sys.path.insert(0, str(Path(__file__).resolve().parent))
import modes
from tracer import load, SITES, normal
from anharmonic import AMU, WAVENUMBERS


def gaps(record, sites=SITES):
    xyz = np.asarray(record["bohr"])
    mol = gto.M(atom=list(zip(record["symbols"], xyz, strict=True)), unit="Bohr",
                basis="def2-svp", max_memory=1550, verbose=0)
    mf = dft.RKS(mol, xc="PBE").density_fit()
    mf.grids.level = 1
    mf.conv_tol = 1e-11
    mf.chkfile = None
    grad = mf.nuc_grad_method()
    grad.grid_response = True
    evaluate = grad.as_scanner()
    out = {}
    for name, label in dict(parent=None, **sites).items():
        modes2 = modes.spectrum(record, label)["frequencies"]
        full = normal(record, label)
        indices = [np.argmin(abs(full["freq_wavenumber"] - v)) for v in modes2]
        u = full["norm_mode"][indices]
        step = .003
        force = []
        for direction in u:
            slopes = []
            for sign in (-1, 1):
                _, g = evaluate(mol.set_geom_(xyz + sign*step*direction, unit="Bohr", inplace=False))
                if not evaluate.base.converged:
                    raise ValueError("Unconverged gradient")
                slopes.append(np.einsum("kij,ij->k", u, g))
            force.append((slopes[1] - slopes[0])/(2*step*AMU))
        k = np.asarray(force)
        w2 = np.linalg.eigvalsh((k+k.T)*.5)
        if min(w2) <= 0:
            raise ValueError("Nonpositive projected curvature")
        a, b = WAVENUMBERS*np.sqrt(w2)
        out[name] = dict(gap=float(b-a), fixed=modes2[1]-modes2[0],
                         asymmetry=float(np.linalg.norm(k-k.T)/np.linalg.norm(k)))
    return out


if __name__ == "__main__":
    rank = int(sys.argv[1])
    result = gaps(load("reporter", rank))
    with Path(f"reporter.{rank}.mixing").open("x") as stream:
        print(json.dumps(result, indent=2, allow_nan=False), file=stream)
    print(result)

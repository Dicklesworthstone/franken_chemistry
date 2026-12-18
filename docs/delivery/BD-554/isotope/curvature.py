"""Probe fixed-grid modes by grid-responsive central gradient differences, without changing any forecasts."""
import json
from pathlib import Path
import sys

import numpy as np
from pyscf import dft, gto

sys.path.insert(0, str(Path(__file__).resolve().parent))
from tracer import load, normal
from anharmonic import AMU, WAVENUMBERS
import modes


def audit(r):
    xyz = np.array(r["bohr"])
    mol = gto.M(atom=list(zip(r["symbols"], xyz, strict=True)), unit="Bohr", basis="def2-svp",
                verbose=0, max_memory=1550)
    mf = dft.RKS(mol, xc="PBE").density_fit()
    mf.grids.level = 1
    mf.conv_tol = 1e-11
    mf.chkfile = None
    grad = mf.nuc_grad_method()
    grad.grid_response = True
    scan = grad.as_scanner()
    n = normal(r)
    freq = n["freq_wavenumber"]
    indices = [0] + [int(np.argmin(abs(freq-f))) for f in modes.spectrum(r)["frequencies"]]
    result = []
    for i in indices:
        direction = n["norm_mode"][i]
        step = .003
        slopes = []
        for sign in (-1, 1):
            trial = mol.set_geom_(xyz+sign*step*direction, unit="Bohr", inplace=False)
            _, g = scan(trial)
            if not scan.base.converged:
                raise ValueError("Unconverged gradient")
            slopes.append(float(np.sum(g*direction)))
        k = (slopes[1]-slopes[0])/(2*step*AMU)
        projected = np.sign(k) * np.sqrt(abs(k)) * WAVENUMBERS
        result.append(dict(fixed=float(freq[i]), projected=float(projected)))
    return result


if __name__ == "__main__":
    for name in sys.argv[1:]:
        species, rank = name.split(".")
        check = audit(load(species, int(rank)))
        with Path(name+".audit").open("x") as stream:
            print(json.dumps(check, allow_nan=False), file=stream)
        print(name, check, flush=True)

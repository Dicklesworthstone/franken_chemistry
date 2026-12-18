"""A one-mode anharmonic check using displaced PBE energies, without spectral fitting."""
import json
from pathlib import Path
import sys

import numpy as np
from pyscf import dft, gto
from pyscf.hessian import thermo

sys.path.insert(0, str(Path(__file__).resolve().parent))
import modes

WAVENUMBERS = 219474.63137
AMU = 1822.88848621


def displace(record, audit=False):
    coord = np.asarray(record["bohr"])
    symbols = record["symbols"]
    mol = gto.M(atom=list(zip(symbols, coord, strict=True)), basis="def2-svp", unit="Bohr",
                max_memory=1550, verbose=0)
    normal = thermo.harmonic_analysis(mol, np.array(record["hessian"]),
                                      mass=np.array([modes.MASS[s] for s in symbols]), imaginary_freq=False)
    target, = modes.spectrum(record)["frequencies"]
    mode = normal["norm_mode"][np.argmin(abs(normal["freq_wavenumber"]-target))]
    omega = target/WAVENUMBERS
    dy = mode/np.sqrt(2*omega*AMU)
    mf = dft.RKS(mol, xc="PBE").density_fit()
    mf.grids.level = 1
    mf.conv_tol = 1e-11
    mf.chkfile = None
    scanner = mf.as_scanner()

    def geom(y):
        return mol.set_geom_(coord+y*dy, unit="Bohr", inplace=False)

    def energy(y):
        result = scanner(geom(y))
        if not scanner.converged:
            raise ValueError("Unconverged displacement")
        return result

    if abs(energy(0)-record["hartree"]) > 1e-7:
        raise ValueError("Inconsistent geometry")
    half = 1.5
    lower, upper = energy(-half), energy(half)
    left, right = energy(-2*half), energy(2*half)
    # y = a + a†. Cancel the linear term and the quadratic force constant.
    c3 = (right-left-2*(upper-lower))/(12*half**3)
    c4 = (right+left-4*(upper+lower)+6*record["hartree"])/(24*half**4)
    shift = (12*c4 - 60*c3**2/omega)*WAVENUMBERS
    result = dict(harmonic=target, correction=shift, corrected=target+shift, cubic=c3, quartic=c4)
    if audit:
        grad = mf.nuc_grad_method()
        grad.grid_response = True
        check = grad.as_scanner()
        step = .015
        slopes = []
        for y in [-step, step]:
            _, g = check(geom(y))
            if not check.base.converged:
                raise ValueError("Unconverged gradient")
            slopes.append(float(np.sum(g*dy)))
        ratio = (slopes[1]-slopes[0])/(step*omega)
        result["curvature_ratio"] = ratio
    return result


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Assertions required")
    for name in sys.argv[1:]:
        if name not in modes.PANEL:
            raise ValueError("Not a panel molecule")
        raw = json.loads(Path(f"{name}.0.json").read_bytes())
        out = displace(raw, name in ("formaldehyde", "acetone", "methyl_acetate"))
        with Path(f"{name}.correction.json").open("x") as stream:
            print(json.dumps(out, sort_keys=True, allow_nan=False), file=stream)
        print(name, out, flush=True)

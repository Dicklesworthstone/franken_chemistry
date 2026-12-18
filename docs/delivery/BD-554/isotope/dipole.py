"""Exploratory IR strength check for the two C=O modes. No band strengths used as targets."""
import json
from pathlib import Path
import sys
import numpy as np
from pyscf import gto, dft

sys.path.insert(0, str(Path(__file__).resolve().parent))
from tracer import SITES, normal, load
import modes


def derivatives(record, sites=SITES):
    coords = np.array(record["bohr"])
    mol = gto.M(atom=list(zip(record["symbols"], coords, strict=True)), unit="Bohr", basis="def2-svp",
                verbose=0, max_memory=1550)
    mf = dft.RKS(mol, xc="PBE").density_fit()
    mf.grids.level = 1
    mf.conv_tol = 1e-11
    mf.chkfile = None
    scan = mf.as_scanner()

    def moment(x):
        displaced = mol.set_geom_(x, unit="Bohr", inplace=False)
        scan(displaced)
        if not scan.converged:
            raise ValueError("Unconverged dipole")
        return scan.dip_moment(unit="AU", verbose=0)

    result = {}
    for name, site in dict(parent=None, **sites).items():
        spec = modes.spectrum(record, label=site)
        vibrations = normal(record, site)
        strengths = []
        for nu in spec["frequencies"]:
            k = np.argmin(abs(vibrations["freq_wavenumber"]-nu))
            displacement = vibrations["norm_mode"][k]
            # Q in bohr sqrt(u). Squared slope in e^2/u, common prefactor cancels.
            step = .025
            slope = (moment(coords+step*displacement)-moment(coords-step*displacement))/(2*step)
            strengths.append(float(slope @ slope))
        result[name] = dict(squared_slopes=strengths, weaker_over_stronger=min(strengths)/max(strengths))
    return result


if __name__ == "__main__":
    print(json.dumps(derivatives(load("reporter", int(sys.argv[1]))), indent=2, allow_nan=False))

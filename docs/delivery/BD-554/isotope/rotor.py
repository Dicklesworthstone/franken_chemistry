"""Independent test on the same geometries before retrieving any CCCBDB records.

Exclude formaldehyde because we consulted its isotope spectroscopy. For each of
the other nine, use the first complete experimental neutral-parent A,B,C triple
in the NIST CCCBDB experimental data page, ordered largest to smallest (cm^-1).
Do not search conformers for a better match. No isotopologue, reconstruction
from tabulated geometry or theoretical substitute for missing triples. Keep
the missing count. Equilibrium calculations versus gas experimental constants
can differ due to zero-point motion, torsion, conformer and isotopic conventions.

Primary per molecule = mean absolute percent error across A,B,C. Screen requires
at least five complete molecules, average <=2%, no individual constant >5% off,
and strictly better average than MMFF94 starts over identical molecules.
"""
import json
from pathlib import Path
import sys

import numpy as np
from scipy.constants import h, c, atomic_mass, physical_constants

sys.path.insert(0, str(Path(__file__).resolve().parent))
import modes

BOHR = physical_constants["Bohr radius"][0]


def abc(symbols, xyz, unit):
    """Principal moments about the center of mass. Coordinates supplied in units of 'unit' meters."""
    m = np.array([modes.MASS[s] for s in symbols])
    x = xyz - np.average(xyz, axis=0, weights=m)
    cov = x.T @ (x * m[:, None])
    inertias = np.linalg.eigvalsh(np.eye(3) * np.trace(cov) - cov) * atomic_mass * unit**2
    if not np.all(inertias > 0):
        raise ValueError("Not an asymmetric rotor")
    return (h / (8 * np.pi**2 * inertias * c * 100)).tolist()


def calculate():
    graphs = json.loads(Path("graphs.json").read_bytes())["graphs"]
    result = {}
    for name in modes.PANEL[1:]:
        q = json.loads(Path(name+".0.json").read_bytes())
        symbols, start, _ = modes.start(graphs[name], 0)
        if symbols != q["symbols"] or q["name"] != name or q["start_rank"] != 0:
            raise ValueError(name)
        result[name] = {"mmff": abc(symbols, start, 1e-10),
                        "pbe": abc(symbols, np.array(q["bohr"]), BOHR)}
    return result


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Assertions required")
    print(json.dumps(calculate(), indent=2, allow_nan=False, sort_keys=True))

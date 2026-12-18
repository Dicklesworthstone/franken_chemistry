"""Exploratory route comparison by single points, no rate, solvation or free energy claims."""
import json
from pathlib import Path
import sys
from pyscf import dft, gto

sys.path.insert(0, str(Path(__file__).resolve().parent))
from tracer import HARTREE_KJ, load

NAMES = ("vinyl", "acetaldehyde", "acetate", "water", "glycolate", "reporter")


def single(name, rank):
    r = load(name, rank)
    mol = gto.M(atom=list(zip(r["symbols"], r["bohr"], strict=True)), unit="Bohr",
                basis="def2-tzvp", verbose=0, max_memory=1550)
    mf = dft.RKS(mol, xc="PBE0").density_fit()
    mf.grids.level = 3
    mf.conv_tol = 1e-10
    mf.chkfile = None
    energy = float(mf.kernel())
    if not mf.converged:
        raise ValueError("SCF failed " + name)
    with Path(f"{name}.{rank}.single").open("x") as stream:
        print(energy, file=stream)
    print(name, rank, energy, flush=True)


def report(rank):
    e = {name: float(Path(f"{name}.{rank if name == 'reporter' else 0}.single").read_text()) for name in NAMES}
    transfer = (e["reporter"] + e["acetaldehyde"] - e["vinyl"] - e["glycolate"]) * HARTREE_KJ
    direct = (e["reporter"] + e["water"] - e["acetate"] - e["glycolate"]) * HARTREE_KJ
    return dict(transfer=transfer, direct=direct, contrast=transfer-direct)


if __name__ == "__main__":
    if len(sys.argv) == 1:
        print(json.dumps([report(i) for i in (0, 1)], indent=2))
    else:
        for arg in sys.argv[1:]:
            compound, start = arg.split(".")
            if compound not in NAMES:
                raise ValueError(compound)
            single(compound, int(start))

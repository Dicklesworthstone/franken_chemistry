"""Label-site decision using the two prescribed starts. Separate exploratory electronic reaction energy."""
import json
from pathlib import Path
import sys

import numpy as np
from pyscf import gto
from pyscf.hessian import thermo

sys.path.insert(0, str(Path(__file__).resolve().parent))
import modes

SITES = {"acetyl13": 6, "glycolyl13": 2}
HARTREE_KJ = 2625.49964
CM_KJ = 0.01196265656


def load(name, rank=0):
    r = json.loads(Path(f"{name}.{rank}.json").read_bytes())
    if r["name"] != name or r["start_rank"] != rank or r["gradient"] > 5e-5:
        raise ValueError("Mismatched or unconverged record")
    return r


def assignments(graphs):
    ref = graphs["reporter"]
    for name, idx in SITES.items():
        labeled = graphs[name]
        expected = [dict(a, iso=13 if i == idx else None) for i, a in enumerate(ref["atoms"])]
        if expected != labeled["atoms"] or labeled["bonds"] != ref["bonds"]:
            raise ValueError("Isotope mapping disagrees with issued graph")


def normal(r, label=None):
    atoms = r["symbols"]
    mol = gto.M(atom=list(zip(atoms, r["bohr"], strict=True)), unit="Bohr", verbose=0)
    m = np.array([modes.C13 if i == label else modes.MASS[s] for i, s in enumerate(atoms)])
    return thermo.harmonic_analysis(mol, np.array(r["hessian"]), mass=m, imaginary_freq=False)


def screen(r, idx, bonds=((2, 3), (6, 8))):
    spec = modes.spectrum(r, label=idx)
    if len(bonds) != 2 or spec["bonds"] != list(bonds) or idx not in (bonds[0][0], bonds[1][0]):
        raise ValueError("Unexpected carbonyl assignments")
    lo, hi = spec["frequencies"]
    strengths = np.array(spec["stretch"])
    fractions = strengths / strengths.sum(axis=1)[:, None]
    # Column of the desired lower mode and column of its partner, respectively.
    order = [0, 1] if idx == bonds[0][0] else [1, 0]
    purity = fractions[[0, 1], order]
    return dict(frequencies=[lo, hi], separation=hi-lo, minimum=spec["minimum"],
                fractions=fractions.tolist(), passes=bool(hi-lo >= 30 and min(purity) >= .8))


def energy(product, donor, coproduct):
    records = [product, load(coproduct), load("glycolate"), load(donor)]
    signs = np.array([1, 1, -1, -1])
    electronic = float(signs @ np.array([r["hartree"] for r in records])) * HARTREE_KJ
    freqs = [normal(r)["freq_wavenumber"] for r in records]
    minima = {r["name"]: float(min(v)) for r, v in zip(records, freqs, strict=True)}
    zp = None
    if min(minima.values()) > 0:
        zp = electronic + .5 * CM_KJ * float(signs @ np.array([sum(v) for v in freqs]))
    return dict(electronic_kj_mol=electronic, lowest_cm=minima, with_zpe_kj_mol=zp)


def run():
    graphs = json.loads(Path("graphs.json").read_bytes())["graphs"]
    assignments(graphs)
    starts = []
    for rank in (0, 1):
        r = load("reporter", rank)
        if r["symbols"][:9] != [a["el"] for a in graphs["reporter"]["atoms"]]:
            raise ValueError("Atom order changed")
        parent = modes.spectrum(r)
        lo, hi = parent["frequencies"]
        starts.append(dict(rank=rank, parent=parent, separation=hi-lo,
                           transfer=energy(r, "vinyl", "acetaldehyde"),
                           direct=energy(r, "acetate", "water"),
                           **{name: screen(r, idx) for name, idx in SITES.items()}))
    eligible = {name: min(s[name]["separation"] for s in starts) for name in SITES
                if all(s[name]["passes"] for s in starts)}
    return dict(starts=starts, eligible=eligible, preferred=max(eligible, key=eligible.get, default=None))


if __name__ == "__main__":
    print(json.dumps(run(), allow_nan=False, indent=2))

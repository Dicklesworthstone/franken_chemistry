"""Post-reveal matched counterpoise check. Never changes the frozen potentials or forecasts."""

import argparse
import hashlib
import json
import math
import os
import sys
import time
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import forecast
import score
import surface
from study import check, refusal, report


def point(atoms, basis):
    from pyscf import cc, gto, mp, scf

    frozen = surface.frozen_cores(atoms)
    mol = gto.M(atom=atoms, basis=basis, unit="Angstrom", verbose=0, max_memory=1100)
    reference = scf.RHF(mol).density_fit()
    reference.chkfile = None
    reference.conv_tol = 1.0e-10
    reference.kernel()
    check(reference.converged, "unconverged HF", "Inspect the electronic state before comparing increments.")
    second = mp.MP2(reference, frozen=frozen).density_fit(auxbasis=basis + "-ri")
    second.kernel(with_t2=False)
    coupled = cc.CCSD(reference, frozen=frozen).density_fit(auxbasis=basis + "-ri")
    coupled.conv_tol = 1.0e-10
    coupled.conv_tol_normt = 1.0e-8
    coupled.kernel()
    check(coupled.converged, "unconverged CCSD", "Check amplitudes and the chosen single-reference state.")
    # No triples can be excited from a two-electron hydrogen monomer.
    triples = coupled.ccsd_t() if mol.nelectron - 2 * frozen >= 3 else 0.0
    energies = np.array([reference.e_tot, second.e_tot, coupled.e_tot, coupled.e_tot + triples])
    check(np.isfinite(energies).all(), "unresolved electronic energy")
    return energies


def selected(raw):
    """Sort discrete minima by energy, with reproducible index ties."""
    minima = []
    for i, row in enumerate(raw["curves"]):
        value, j = min((e[1], j) for j, e in enumerate(row["energies_K"]))
        minima.append((value, i, j))
    check(raw["grid"] == "basis" and len(minima) == 24, "expected 24 double-zeta orientations")
    return [(rank, *sorted(minima)[rank - 1][1:]) for rank in (1, 12, 24)]


def interaction(atom, length, orientation, r, basis, evaluator=point):
    """Full counterpoise subtraction for a fixed pair geometry, energies in kelvin."""
    a, b, phi, _ = orientation
    u = length / 2 * np.array([math.sqrt(1 - a * a), 0.0, a])
    v = length / 2 * np.array([math.sqrt(1 - b * b) * math.cos(phi), math.sqrt(1 - b * b) * math.sin(phi), b])
    center = np.array([0.0, 0.0, r])

    def energy(left, right):
        return evaluator([(left, u), (left, -u), (right, center + v), (right, center - v)], basis)

    ghost = "ghost-" + atom
    # Evaluate both ghosts even on a symmetric pose, independently testing the shortcut in surface.py.
    ea, eb = energy(atom, ghost), energy(ghost, atom)
    if a == b:
        check(
            np.max(abs(ea - eb)) * surface.HARTREE_K < 0.01,
            "equivalent fragments disagree",
            "Check ghost centers, electronic thresholds and angular symmetry.",
        )
    return (energy(atom, atom) - ea - eb) * surface.HARTREE_K


def compare(raw, rank, i, j):
    start = time.monotonic()
    atom = surface.species(raw["molecule"])
    r = raw["r_A"][j]
    values = interaction(atom, raw["bond_A"], raw["curves"][i]["orientation"], r, raw["basis"])
    stored = raw["curves"][i]["energies_K"][j]
    check(
        np.max(abs(values[:2] - stored)) < 0.01, "unmatched pair energy", "Check the frozen input and method."
    )
    row = {
        "rank": rank,
        "angle_index": i,
        "r_A": r,
        "MP2_K": values[1],
        "CCSD_K": values[2],
        "CCSD_T_K": values[3],
        "triples_K": values[3] - values[2],
        "shift_K": values[3] - values[1],
        "MP2_replay_error_K": values[1] - stored[1],
        "elapsed_s": time.monotonic() - start,
    }
    print(f"{atom}2 {json.dumps(row)}", file=sys.stderr, flush=True)
    return row


def run(name):
    import pyscf

    check(
        os.environ.get("PYSCF_TMPDIR") and Path(os.environ["PYSCF_TMPDIR"]).is_dir(),
        "missing scratch",
        "Set PYSCF_TMPDIR on the build volume.",
    )
    folder = HERE / "frozen" / name
    blob = (folder / "forecast.json").read_bytes()
    data = (folder / "basis.cp.json").read_bytes()
    check(
        hashlib.sha256(blob).hexdigest() == score.FROZEN[name]
        and hashlib.sha256(data).hexdigest() == json.loads(blob)["input_sha256"]["basis"],
        "mismatched reference surface",
        "Use the frozen double-zeta file.",
    )
    raw = json.loads(data)
    forecast.model(raw)
    check(raw["pyscf"] == pyscf.__version__, "version mismatch", "Use the electronic version on the surface.")
    return report(
        schema="fchem.pair.correlation.v1",
        species=name,
        basis=raw["basis"],
        pyscf=pyscf.__version__,
        post_reveal=True,
        writes_to_chemdb=False,
        rows=[compare(raw, *q) for q in selected(raw)],
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("species", choices=score.FROZEN)
    args = parser.parse_args()
    try:
        print(json.dumps(run(args.species), allow_nan=False, indent=2))
    except (OSError, ValueError, TypeError, KeyError, ArithmeticError, RuntimeError, ImportError) as exc:
        refusal(exc, "electronic check unavailable", "Check PySCF, frozen files, scratch and convergence.")

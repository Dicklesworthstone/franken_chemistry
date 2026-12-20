"""Compute counterpoise-corrected rigid, closed-shell dimer potentials. No phase inputs."""

import argparse
import json
import math
import os
import re
import sys
import time
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import numpy as np
from scipy.constants import physical_constants
from scipy.optimize import minimize_scalar

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from study import check, read_json, refusal, report

HARTREE_K = physical_constants["Hartree energy"][0] / physical_constants["Boltzmann constant"][0]
# Angstroms between molecular centers. Same mesh for both basis sets.
RADII = (
    2.4,
    2.7,
    2.95,
    3.15,
    3.32,
    3.48,
    3.64,
    3.8,
    3.96,
    4.12,
    4.32,
    4.55,
    4.8,
    5.1,
    5.5,
    6.0,
    6.7,
    7.7,
    9.0,
    11.0,
    14.0,
)
GRIDS = {"primary": ("aug-cc-pvtz", 3, 4), "angular": ("aug-cc-pvtz", 2, 3), "basis": ("aug-cc-pvdz", 3, 4)}


def species(record):
    """Only closed-shell homonuclear rotors with the specified bonding. No geometry lookup."""
    allowed = {"N#N": ("N", 3, 2), "[H][H]": ("H", 1, 0)}
    fix = "Supply an unlabelled neutral N#N or [H][H] for the rigid-rotor pilot."
    check(
        isinstance(record, dict)
        and isinstance(record.get("graph"), dict)
        and isinstance(record.get("wasm_sha256"), str)
        and re.fullmatch("[0-9a-f]{64}", record["wasm_sha256"]),
        "invalid graph record",
        fix,
    )
    g = record["graph"]
    check(isinstance(g.get("canonical"), str) and g["canonical"] in allowed, "unsupported graph", fix)
    atom, order, heavy = allowed[g["canonical"]]
    # Compare JSON types as well as values. Python treats False == 0 and True == 1.
    expected = {
        "schema": "fchem.smiles.v1",
        "ok": True,
        "admission": "unadmitted",
        "formula": atom + "2",
        "heavy_atoms": heavy,
        "rings": 0,
        "ring_sizes": [],
        "stereo": [],
        "atoms": [{"el": atom, "h": 0, "q": 0, "iso": None, "ring": False}] * 2,
        "bonds": [{"a": 0, "b": 1, "o": order, "aromatic": False, "ring": False}],
    }
    observed = {key: g.get(key) for key in expected}
    check(
        isinstance(g.get("molecule_id"), str)
        and re.fullmatch("fchem:molecule:[0-9a-f]{64}", g["molecule_id"])
        and isinstance(g.get("input"), str)
        and g["input"].strip()
        and json.dumps(observed, sort_keys=True) == json.dumps(expected, sort_keys=True),
        "unsupported or inconsistent graph",
        fix,
    )
    return atom


def orientations(n, m):
    # Head-tail symmetry folds both cosines to [0,1]. Identical molecules can be swapped.
    # Positive nodes from the even full-interval rule have weights summing to one.
    nodes, weights = np.polynomial.legendre.leggauss(2 * n)
    for i in range(n, 2 * n):
        for j in range(i, 2 * n):
            for k in range(m):
                phi = math.pi * (k + 0.5) / m
                yield (
                    float(nodes[i]),
                    float(nodes[j]),
                    phi,
                    float(weights[i] * weights[j] * (1 if i == j else 2) / m),
                )


def frozen_cores(atoms):
    # One occupied 1s orbital on EACH real nitrogen. Never split a core manifold.
    return sum(label == "N" for label, _ in atoms)


def electronic(atoms, basis):
    from pyscf import gto, mp, scf

    frozen = frozen_cores(atoms)
    mol = gto.M(atom=atoms, basis=basis, unit="Angstrom", verbose=0, max_memory=1100)
    mf = scf.RHF(mol).density_fit()
    mf.chkfile = None
    mf.conv_tol = 1e-10
    mf.kernel()
    check(
        mf.converged and math.isfinite(mf.e_tot),
        "unconverged electronic state",
        "Check the geometry, SCF residual and basis before recomputing the entire curve.",
    )
    corr = mp.MP2(mf, frozen=frozen).density_fit(auxbasis=basis + "-ri")
    corr.kernel(with_t2=False)
    check(math.isfinite(corr.e_tot), "nonfinite correlation energy")
    return np.array([mf.e_tot, corr.e_tot])


def bond(atom, basis):
    def energy(r):
        return electronic([(atom, (0.0, 0.0, -r / 2)), (atom, (0.0, 0.0, r / 2))], basis)[1]

    sol = minimize_scalar(energy, method="bounded", bounds=(0.7, 1.8), options={"xatol": 1e-6})
    check(
        sol.success and 0.701 < sol.x < 1.799 and min(energy(sol.x + d) for d in (-0.001, 0.001)) > sol.fun,
        "bond minimum unresolved",
        "Inspect the isolated electronic potential and basis convergence.",
    )
    return float(sol.x)


def curve(task):
    atom, basis, length, orientation = task
    a, b, phi, _ = orientation
    va = np.array([math.sqrt(1 - a * a), 0.0, a]) * length / 2
    vb = (
        np.array([math.sqrt(1 - b * b) * math.cos(phi), math.sqrt(1 - b * b) * math.sin(phi), b]) * length / 2
    )
    energies = []
    for r in RADII:
        center = np.array([0.0, 0.0, r])

        def e(left, right, center=center):
            return electronic([(left, va), (left, -va), (right, center + vb), (right, center - vb)], basis)

        # Both fragment energies in the dimer basis, including the absent partner's ghosts.
        ghost = "ghost-" + atom
        ea = e(atom, ghost)
        eb = ea if a == b else e(ghost, atom)
        energies.append(((e(atom, atom) - ea - eb) * HARTREE_K).tolist())
    return {"orientation": orientation, "energies_K": energies}


def run(record, grid, workers):
    import pyscf

    atom = species(record)
    basis, n, m = GRIDS[grid]
    t0 = time.monotonic()
    length = bond(atom, basis)
    tasks = [(atom, basis, length, angle) for angle in orientations(n, m)]
    print(f"{basis} bond={length:.7f} A, {len(tasks)} orientations", file=sys.stderr, flush=True)
    rows = []
    with ProcessPoolExecutor(max_workers=workers) as pool:
        for row in pool.map(curve, tasks):
            rows.append(row)
            print(
                f"{grid} {len(rows)}/{len(tasks)} {time.monotonic() - t0:.1f}s", file=sys.stderr, flush=True
            )
    return report(
        schema="fchem.pair.v1",
        molecule=record,
        grid=grid,
        basis=basis,
        pyscf=pyscf.__version__,
        frozen_core_per_N=1,
        methods=["DF-RHF", "frozen-core DF-MP2"],
        bond_A=length,
        r_A=RADII,
        curves=rows,
        elapsed_s=time.monotonic() - t0,
        workers=workers,
        writes_to_chemdb=False,
    )


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("graph", type=Path)
    cli.add_argument("output", type=Path)
    cli.add_argument("--grid", choices=GRIDS, default="primary")
    cli.add_argument("--workers", type=int, choices=range(1, 5), default=1)
    args = cli.parse_args()
    try:
        check(
            bool(os.getenv("PYSCF_TMPDIR"))
            and Path(os.environ["PYSCF_TMPDIR"]).is_dir()
            and args.output.parent.is_dir()
            and not os.path.lexists(args.output),
            "scratch or output not ready",
            "Set PYSCF_TMPDIR on the build SSD and choose an unused output path.",
        )
        result = run(read_json(args.graph.read_bytes()), args.grid, args.workers)
        payload = json.dumps(result, allow_nan=False)
        with args.output.open("x") as out:
            print(payload, file=out)
    except (TypeError, KeyError, ValueError, OSError, ArithmeticError, ImportError, RuntimeError) as error:
        refusal(
            error,
            "unable to generate pair surface",
            "Check graph JSON, PySCF dependencies, electronic convergence and scratch paths.",
        )

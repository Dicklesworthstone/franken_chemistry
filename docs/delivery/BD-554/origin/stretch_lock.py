"""Define a single matched hydrogen bond-motion experiment before computing its electronic energies."""

import json
import sys
from pathlib import Path

import numpy as np
from scipy.constants import Avogadro, Boltzmann, hbar, proton_mass

sys.path.insert(0, str(Path(__file__).resolve().parent))
import score
import surface
import well
import well_lock as parent
from study import check, refusal, report

R = parent.R
T = parent.T
EXTRA = parent.EXTRA
ORDERS = (2, 3, 4)
CONTROL = (2.7, 2.95, 3.32, 3.64, 4.8)


def schedule(lock):
    """0 is the old rigid bond, 1 is the minimum. Higher orders integrate two independent bonds."""
    jobs = []

    def add(grid, i, r, orders):
        a, b, _, _ = lock[grid][i]
        for n in orders:
            for j in range(max(n, 1)):
                for k in range(max(n, 1)):
                    if a != b or j <= k:
                        jobs.append([grid, i, r, n, j, k])

    for r in R:
        for i in range(9):
            add("coarse", i, r, (0, 1, 2))
    for r in CONTROL:
        for i in (0, 4, 8):
            add("coarse", i, r, (3, 4) if r == 3.32 else (3,))
    for i in (0, 4, 8):
        for r in parent.PROBE:
            jobs.append(["repeat", i, r, 2, 0, 1])
    for r in EXTRA:
        for i in range(9):
            add("coarse", i, r, (0, 1, 2))
    for i in range(24):
        add("fine", i, 3.32, (0, 1, 2))
    return jobs


def design():
    source = well.protocol()
    record = score.load_diagnostic("H2.correlation.json")
    check(
        record["bond_A"] == source["bond_A"] and record["slices"] == [16, 32, 64],
        "inconsistent rigid reference",
    )
    lock = report(
        schema="fchem.h2.stretch-plan.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        rigid_sha256=record["input_sha256"],
        well_sha256=score.DIAGNOSTICS["H2.well-paths.json"],
        pyscf=source["pyscf"],
        basis=parent.TZ,
        frozen_core_per_H=0,
        methods=source["methods"],
        tolerances=source["tolerances"],
        repeat_tolerances=source["repeat_tolerances"],
        rigid_A=source["bond_A"],
        coarse=source["orientations"],
        fine=source["fine"],
        isotope="1H",
        nuclear_mass_kg=proton_mass,
        molecular_g_mol=2000 * Avogadro * proton_mass,
        kinetic_K_A2=hbar**2 * 1e20 / (proton_mass * Boltzmann),
        hartree_K=surface.HARTREE_K,
        bond_A=[(30 + 2 * i) / 100 for i in range(81)],
        steps=[320, 640],
        orders=list(ORDERS),
        r_A=list(R),
        extra_A=list(EXTRA),
        T_K=list(T),
        samples=8192,
        blocks=8,
        slices=[16, 32, 64],
        odd_fraction=0.75,
        seeds=[[8601000 + 100 * i + j for j in range(8)] for i in range(6)],
        workers=6,
        max_worker_MiB=1900,
        time_limit_s=2550,
        mesh_A=0.0001,
        mesh_K=1.0,
        tail_mass=1e-8,
        repeat_K=0.0001,
        replay_K=0.01,
        quad_floor_K=0.10,
        quad_energy=0.005,
        quad_shift=0.05,
        surrogate_floor_K=0.25,
        surrogate_fraction=0.15,
        slice_limit=0.05,
        paired_limit=0.10,
        rules=[
            "All-electron fitted RHF and RI CCSD(T) with both ghosts. Monomer uses the same basis and RI CCSD.",
            "J=0 reduced radial wavefunction, cubic BO curve, Dirichlet ends. Ground state only. Effective length <r^-2>^-1/2.",
            "Expect 0.73 to 0.76 A equilibrium, 0.75 to 0.80 A mean, rotor length between equilibrium and mean.",
            "Require stability of mean, effective length, equilibrium and width to 0.0001 A and zero point to 1 K versus coarser knots, kinetic grid and inward walls.",
            "Use independent two-node Gaussian rules on each molecule. Infer the opposite mixed pose only at equal polar angles.",
            "Check 2 vs 3 at 15 poses and 3 vs 4 at three. Require max(0.10 K,0.5% absolute higher potential,5% absolute higher shift from rigid).",
            "Require old TZ CCSD(T) replay to 0.01 K and tighter rotated fragment exchange to 0.0001 K. Block propagation on numerical or quadrature failure.",
            "Predict averaged minus rigid changes at 27 held distances via PCHIP and 24 orientations via rank two at 3.32 A. Expect max(0.25 K,15% absolute change) at every pose.",
            "Use only direct 9 x 26 surfaces for thermodynamics even if a sparse prediction fails. No angular convergence claim.",
            "19 A cutoff. Same nuclear masses throughout. Compare old, equilibrium and averaged interactions crossed with all three inertias on shared paths.",
            "At 100 K expect equilibrium B2 above old, averaged below equilibrium, total shift from old -3 to -0.1 cm3/mol, inertia effect below 0.2 in magnitude.",
            "Expect 32 to 64 slice shift <=0.05 including three SE and total paired SE <=0.10 at all six temperatures.",
            "Also estimate sensitivity using MP2 shifts and by adding the TZ motion response to the old 5Z plus QZ interaction. No matching beyond 19 A.",
            "No new experimental inputs, tuning, validation or phase forecast.",
        ],
    )
    lock["jobs"] = schedule(lock)
    check(
        len({tuple(j) for j in lock["jobs"]}) == len(lock["jobs"]) and np.isfinite(lock["kinetic_K_A2"]),
        "bad bond schedule",
    )
    return lock


if __name__ == "__main__":
    try:
        print(json.dumps(design(), indent=2, allow_nan=False))
    except (OSError, KeyError, ValueError, TypeError, ArithmeticError) as exc:
        refusal(
            exc, "unavailable stretch protocol", "Check the fixed bond, mass and previous TZ calculation."
        )

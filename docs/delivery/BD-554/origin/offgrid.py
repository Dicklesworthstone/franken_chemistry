"""Lock an independent quadrature of displaced H2 pairs before computing any new energies."""

import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import angular
import score
import stretch_angles as angles
import stretch_basis as plan
import stretch_mesh as mesh
import stretch_witness as witness
import well_predict
from study import check, report

LOCK = "H2.offgrid-lock.json"
RAW = "H2.offgrid.json"
SCORE = "H2.offgrid-score.json"
SCHEMA = "fchem.h2.offgrid.v1"
RADII = (2.7, 3.32)
PEAK = 3.95


def rule():
    """Fold the six-point Lobatto rule by inversion and molecular exchange."""
    p = np.polynomial.legendre.Legendre.basis(5)
    nodes = [math.sqrt((7 + sign * 2 * math.sqrt(7)) / 21) for sign in (-1, 1)] + [1.0]
    weights = 1 / (15 * p(np.array(nodes)) ** 2)
    result = []
    for i, a in enumerate(nodes):
        for j in range(i, 3):
            # A polar molecule has no azimuth. Integrate its full weight once.
            m = 1 if j == 2 else 3
            w = weights[i] * weights[j] * (1 if i == j else 2) / m
            for k in range(m):
                result.append([float(a), float(nodes[j]), math.pi * (k + 0.5) / m, float(w)])
    return result


def schedule(grid):
    jobs = []
    for r in (*RADII, PEAK):
        for i, (a, b, *_) in enumerate(grid):
            if r == PEAK and i != 11:
                continue
            jobs.append(["rigid", i, r, 0, 0])
            jobs.extend(["hold", i, r, j, k] for j in range(2) for k in range(2) if a != b or j <= k)
    return jobs + [
        ["control", 12, 3.32, 0, 1],
        ["repeat", 3, 2.7, 0, 1],
        ["repeat", 6, 3.32, 1, 0],
        ["repeat", 11, PEAK, 1, 1],
    ]


def pole_forecast(context, grid):
    """Use the previous smooth *potentials*, including their original radial interpolation."""
    fields = mesh.mesh_inputs(context)
    args = (np.array([PEAK]), *well_predict.directions(grid[-1:])[:3])
    fixed = angular.Surface(context.design["r_A"], fields[2], 3, 4, smooth=True).energy(*args)
    values = []
    for j in range(6):
        surfaces = mesh.potential(context, fields, j).surfaces
        base = surfaces["smooth"].energy(*args)
        if not j:
            values.append(float((base - fixed)[0]))
        values.append(float((surfaces["smooth_rotating"].energy(*args) - base)[0]))
    return values


def design():
    ctx = angles.inputs()
    old = ctx.design
    _, paths, _ = score.hydrogen_mesh()
    grid = rule()
    jobs = schedule(grid)
    check(
        len(grid) == 12
        and len(jobs) == len(set(map(tuple, jobs))) == 114
        and all(abs(a - x) > 1e-6 for a, *_ in grid for x, *_ in ctx.bond["coarse"] + ctx.bond["fine"])
        and [r["T_K"] for r in paths["rows"]] == old["T_K"],
        "different angular holdout",
    )
    op = angles.transform(old["orientations"], grid)
    w = np.asarray(old["orientations"])[:, 3]
    response = ctx.composite[:, [old["r_A"].index(r) for r in RADII]]
    factors = witness.bond_factors(old, ctx.weights)
    factors[1:] -= factors[0]
    inherit = (
        "pyscf",
        "qz",
        "five",
        "hartree_K",
        "rigid_A",
        "rule",
        "T_K",
        "tolerances",
        "repeat_tolerances",
        "workers",
        "max_worker_MiB",
        "time_limit_s",
        "repeat_K",
        "rigid_K",
        "shift_floor_K",
        "spin_floor_K",
        "fraction",
    )
    return report(
        schema="fchem.h2.offgrid-lock.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        sources={
            key: score.DIAGNOSTICS[key]
            for key in (
                plan.LOCK,
                plan.RAW,
                plan.SCORE,
                angles.SCORE,
                angles.PATHS,
                "H2.stretch-witness.json",
            )
        },
        **{k: old[k] for k in inherit},
        radii_A=list(RADII),
        probe_A=PEAK,
        orientations=grid + [old["orientations"][4]],
        jobs=jobs,
        weights=ctx.weights.tolist(),
        mean_K=np.einsum("i,irtc->rtc", w, response).tolist(),
        transferred_K=angles.transfer(op, response).tolist(),
        pole_K=pole_forecast(ctx, grid),
        factors=factors.tolist(),
        amplitude_limit_K=4,
        rules=[
            "Old gas comparisons, grids and sensitivity tests exposed. Only new electronic poses held out.",
            "Repeat old mixed pose 4 within .01 K. Compare three exchanged, rotated, tighter repeats within .002 K on every CP component.",
            "For each radius test MP2, increment and sum. Require absolute angular mean errors <= max(.05 K, 10% of absolute direct mean) at J=0.",
            "Subtract J=0 separately for each of six rotating laws. Require <= max(.005 K, 10% of absolute direct change).",
            "Test old mean and transferred angular integral against the same direct rule. Report pointwise RMS separately.",
            "At 3.95 A along the axis predict absolute 400 K change discrepancy divided by the mode factor below 4 K. Local diagnostic only.",
            "Only replay paired paths if all mean and numerical controls pass. Expect positive 100 K residual and negative 400 K rotation across all three representations.",
            "Reuse archived mass, seven weight laws, inertia, seeds, 19 A cutoff and 16/32/64 slices. No refit or new experimental score.",
        ],
    )


def protocol():
    lock = score.load_diagnostic(LOCK)
    check(lock == design(), "changed independent angular comparison")
    return lock


if __name__ == "__main__":
    plan.run(design, protocol, LOCK, SCHEMA)

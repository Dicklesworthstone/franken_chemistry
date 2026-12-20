"""Predict new displaced hydrogen energies between the two polar training radii."""

import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import offgrid
import polar
import score
import stretch_angles as angles
import stretch_basis as plan
from study import check, report

RADIUS = 3.15
LOCK = "H2.polar-radius-lock.json"
RAW = "H2.polar-radius.json"
SCORE = "H2.polar-radius-score.json"
SCHEMA = "fchem.h2.polar-radius.v1"


def interpolate(radii, values, r):
    """Linear interpolation of r^7 times each coefficient, strictly between the knots."""
    lo, hi = radii
    check(
        0 < lo < r < hi and values.shape == (2, 2, 7, 2) and np.isfinite(values).all(),
        "invalid polar interpolation",
    )
    t = (r - lo) / (hi - lo)
    return (1 - t) * (lo / r) ** 7 * values[0] + t * (hi / r) ** 7 * values[1]


def schedule(grid):
    jobs = []
    for i, (a, b, *_) in enumerate(grid):
        jobs.append(["rigid", i, RADIUS, 0, 0])
        for j in range(2):
            for k in range(2):
                if a != b or j <= k:
                    jobs.append(["hold", i, RADIUS, j, k])
    return jobs + [
        ["control", 16, 3.32, 0, 1],
        ["repeat", 3, RADIUS, 1, 0],
        ["repeat", 6, RADIUS, 0, 1],
        ["repeat", 11, RADIUS, 1, 1],
    ]


def design():
    previous, evidence = score.hydrogen_offgrid()
    fitted = score.load_diagnostic(polar.ARCHIVE)
    ctx = angles.inputs()
    source = ctx.design
    check(
        evidence["replay"]
        and fitted == polar.evaluate()
        and fitted["hits"] == 14
        and RADIUS in source["r_A"]
        and all(job[2] != RADIUS for lock in (source, previous) for job in lock["jobs"])
        and ctx.weights.tolist() == previous["weights"],
        "previously computed displacements or unmatched response",
    )
    target = previous["orientations"][:12]
    grid = target + source["orientations"]
    jobs = schedule(grid)
    check(
        len(jobs) == len(set(map(tuple, jobs))) == 96 and grid[16] == previous["orientations"][12],
        "different radius controls",
    )
    coarse = ctx.composite[:, source["r_A"].index(RADIUS)]
    op = angles.transform(source["orientations"], target)
    old = angles.transfer(op, coarse)
    coefficients = interpolate(
        previous["radii_A"], np.array([row["coefficients_K"] for row in fitted["rows"]]), RADIUS
    )
    a, b, _, w = np.asarray(target).T
    parts = np.einsum("ik,ktc->itc", polar.features(a, b), coefficients)
    change = np.concatenate((parts, parts.sum(axis=-1, keepdims=True)), axis=-1)
    check(np.max(abs(np.einsum("i,itc->tc", w, change))) < 1e-12, "changed polar mean")
    keys = (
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
        "repeat_K",
        "rigid_K",
        "shift_floor_K",
        "spin_floor_K",
        "fraction",
        "weights",
    )
    return report(
        schema="fchem.h2.polar-radius-lock.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        sources={
            k: score.DIAGNOSTICS[k] for k in (plan.LOCK, plan.RAW, offgrid.LOCK, offgrid.SCORE, polar.ARCHIVE)
        },
        **{k: previous[k] for k in keys},
        r_A=RADIUS,
        training_A=previous["radii_A"],
        power=7,
        time_limit_s=1800,
        orientations=grid,
        jobs=jobs,
        coefficient_K=coefficients.tolist(),
        coarse_K=coarse.tolist(),
        original_K=old.tolist(),
        corrected_K=(old + change).tolist(),
        poles=fitted["held"],
        rms_ratio=0.5,
        rules=[
            "Exposed rigid and TZ coarse data at 3.15 A, experimental references and the endpoint studies. Only the larger-basis displacements and new polar rule are held out.",
            "One interpolation of r^7 times each endpoint coefficient. No target fitting. Compare rigid-subtracted 5Z MP2, QZ increment and sum separately for ground and all six thermal changes.",
            "Require one historical mixed control within .01 K and all three tighter rotated repeats within .002 K on every CP component. Require all nine old rigid pairs within .01 K.",
            "Require the 12-direction mean errors within max(.05 K at J=0 or .005 K thermal, 10% absolute direct mean) on each term.",
            "Predict at least twofold lower conditional weighted RMS on the three polar directions for the combined energy under all seven laws.",
            "Predict no increase in combined weighted RMS on the nine interior directions or worst absolute combined error over all twelve, separately for each law.",
            "Retain individual regressions. As a diagnostic only, replace the forecast nine directions with the direct ones to separate radial error. Never substitute this score.",
            "No gas or phase update. This is one standalone numerical test.",
        ],
    )


def protocol():
    lock = score.load_diagnostic(LOCK)
    check(lock == design(), "changed polar radius prediction")
    return lock


if __name__ == "__main__":
    plan.run(design, protocol, LOCK, SCHEMA)

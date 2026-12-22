"""Freeze predictions for the missing rigid hydrogen geometries before running either basis."""

import argparse
import json
import os
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import gas_support
import score
import tilt
import triple
from study import check, refusal, report

LOCK = "H2.exterior-lock.json"
RAW = "H2.exterior.json"
SCORE = "H2.exterior-score.json"
SCHEMA = "fchem.h2.exterior.v1"
EXTERIOR = (5.1, 6.7, 2.4)
ENDPOINTS = (4.55, 2.7)
RADII = tuple(sorted((*gas_support.RADII, *EXTERIOR)))


def prediction(points, i, r):
    """Hold the scaled right-angle offset at the nearer boundary. Transport only the twist contrast."""
    edge = 2.7 if r <= 2.7 else 4.55
    pivot = 3 * (i // 3) + 1
    check(
        (i, r) not in points and i in range(9) and r in EXTERIOR + ENDPOINTS,
        "exposed or unsupported geometry",
    )
    contrast = points[i, 3.32] - points[pivot, 3.32]
    return (points[pivot, edge] * edge**6 + contrast * 3.32**6) / r**6


def design():
    cfg = tilt.protocol()
    old, data, _ = score.hydrogen_excitation()
    _, points = gas_support.observations(old, data)
    targets = [(i, r) for r in EXTERIOR + ENDPOINTS for i in range(9) if (i, r) not in points]
    check(
        len(targets) == 39
        and len(points) == 33
        and set(targets) | set(points) == {(i, r) for i in range(9) for r in RADII},
        "unexpected prior coverage",
    )
    # Use both bases at every new pose. Repeat all three tilt classes in the weak tail.
    repeats = [(i, r) for r in EXTERIOR[:2] for i in gas_support.PIVOTS] + [(4, 2.4)]
    jobs = []
    for i, r in targets:
        modes = ("dz", "tz", "dz_tight", "tight") if (i, r) in repeats else ("dz", "tz")
        jobs.extend([mode, i, r] for mode in modes)
    return report(
        schema="fchem.h2.exterior-lock.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        sources={
            name: score.DIAGNOSTICS[name]
            for name in (
                tilt.LOCK,
                tilt.SCORE,
                triple.SCORE,
                "H2.excitation-score.json",
                gas_support.ARCHIVE,
            )
        },
        **{
            key: cfg[key]
            for key in (
                "orientations",
                "bond_A",
                "hartree_K",
                "pyscf",
                "basis",
                "orbitals",
                "frozen",
                "levels",
                "max_MiB",
                "blas_threads",
                "workers",
                "T_K",
            )
        },
        max_s=3100,
        tolerances={"main": [1e-11, 1e-7, 1e-12, 1e-10, 1e-8], "tight": [1e-12, 1e-8, 1e-13, 1e-11, 1e-9]},
        jobs=jobs,
        forecasts=[{"pose": i + 1, "r_A": r, "D_K": prediction(points, i, r)} for i, r in targets],
        limits={
            **{key: cfg["limits"][key] for key in ("repeat_K", "replay_K", "ghost_K", "residual_factor")},
            "noise_floor_K": 0.00002,
            "old_noise_K": 0.001,
            "mae_K_A6": 45,
            "max_K_A6": 100,
            "mean_K_A6": 30,
            "fraction_of_zero_mae": 0.5,
            "quadrature_cm3_mol": 1e-9,
        },
        rules=[
            "Earlier DZ, conventional, 33 TZ points, gas and experimental comparisons exposed. No new fluid data.",
            "D is full CI minus conventional CCSD(T) in TZ less the same change in DZ, each with two ghost subtractions.",
            "Freeze r^6 D from the nearest 90 degree boundary plus the scaled twist contrast at 3.32 A. Null D=0.",
            "Apply all fragment controls first. Recompute both bases at every new pose. Rotate and exchange both bases on repeats.",
            "New sign threshold in K is max(0.00002, twice largest paired repeat change in D, eight times max monomer or symmetry discrepancy).",
            "Keep raw values. Withhold signs at or below threshold. Use 0.001 K separately on previously exposed D.",
            "At EACH radius score only new points. Require scaled MAE <=45, maximum <=100 and MAE <= half zero MAE.",
            "Require a resolved negative weighted nine-pose mean with scaled absolute mean error <=30 at each radius. Use old pivots on both sides at the boundaries.",
            "Keep individual sign outcomes and unresolved counts separate. All five radii must pass. Do not adjust after scoring.",
            "Integrate D on the corrected native and transferred references, 2.4 to 6.7 A only. Interpolate r^6 D in 1/r and separately D in r.",
            "Require 32 vs 64 node agreement per band. Report signed per-pose terms and vary all nodes by their noise scale in both directions.",
            "Predict more negative combined outer bands than inner flank at 100 K, reversed at 400 K on the native reference. Require both interpolants and both noise directions.",
            "No extrapolated gas value, quantum or phase inference. Preserve earlier failures.",
        ],
    )


def protocol():
    plan = score.load_diagnostic(LOCK)
    check(plan == design(), "changed exterior forecast")
    return plan


def calculate(path, spent):
    cfg = protocol()
    progress = path.with_suffix(".progress.jsonl")
    check(not os.path.lexists(path) and path != progress, "use a fresh output path")
    # Retain partial work on timeout, never allow partial evidence into the scorer.
    with progress.open("x") as log:

        def record(job, rows):
            if rows:
                print(json.dumps(rows[-1], allow_nan=False), file=log, flush=True)

        result = triple.run_jobs(path, spent, cfg, LOCK, SCHEMA, record)
        record(None, result["rows"])
    with path.open("xb") as out:
        out.write(tilt.encode(result))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path)
    parser.add_argument("--spent-s", type=int, default=0)
    args = parser.parse_args()
    try:
        if args.output:
            calculate(args.output, args.spent_s)
        else:
            sys.stdout.buffer.write(tilt.encode(design()))
    except (
        ValueError,
        RuntimeError,
        TypeError,
        KeyError,
        IndexError,
        ArithmeticError,
        ImportError,
        OSError,
    ) as exc:
        refusal(
            exc,
            f"cannot calculate exterior differences ({exc})",
            "Check the archived grids, fresh output, solver and remaining single-run budget.",
        )

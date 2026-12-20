"""Full composition sensitivity of the normal-hydrogen 5Z comparison. No experimental inputs."""

import json
import sys
import time
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import angular
import coupled
import five_zeta
import five_zeta_check
import nuclear
import quintet_lock as plan
import rotor_paths
import score
from study import check, number, refusal, report


def composition(fraction):
    check(number(fraction) and 0 <= fraction <= 1, "bad odd fraction")
    x = fraction
    return np.array([(1 - x) ** 2, 2 * x * (1 - x), x * x])


def extrema(means):
    """Closed interval, including a possible interior vertex."""
    check(len(means) == 3 and np.isfinite(means).all(), "invalid spin components")
    a, b, c = map(float, means)
    curvature = a - 2 * b + c
    points = [0.0, 1.0]
    if curvature and 0 < (a - b) / curvature < 1:
        points.append((a - b) / curvature)
    values = [float(composition(x) @ means) for x in points]
    return {
        "min": min(values),
        "max": max(values),
        "at_min": points[values.index(min(values))],
        "at_max": points[values.index(max(values))],
    }


def summarize(paths, control):
    """Propagate one error per independent path block. Do not treat slices as repeats."""
    check(
        paths.shape == (8, 3, 3) and control.shape == (8, 3) and np.isfinite(paths).all(),
        "incomplete spin traces",
    )
    normal = composition(0.75) @ paths
    replay = float(np.max(abs(normal - control)))
    check(replay < 1e-10, "normal mixture failed path replay")
    stats = [coupled.summary(a) for a in paths[:, :, -1].T]
    limits = extrema([s["mean"] for s in stats])
    # Convex combinations bound the norm of the centered block vector,
    # even with arbitrary correlations between the three components.
    se = max(s["SE"] for s in stats)
    step = float(np.max(abs((paths[:, :, 2] - paths[:, :, 1]).mean(axis=0))))
    pad = 3 * se + step
    return {
        "range": limits,
        "pair_stats": stats,
        "max_SE": se,
        "max_slice_change": step,
        "sensitivity": [limits["min"] - pad, limits["max"] + pad],
        "normal_max_abs_replay": replay,
        "blocks": paths.tolist(),
    }


def diagnose():
    start = time.monotonic()
    lock = five_zeta.protocol()
    raw = score.load_diagnostic("H2.5z.json")
    final = score.load_diagnostic("H2.5z-score.json")
    check(
        final["input_sha256"] == score.DIAGNOSTICS["H2.5z.json"]
        and final["lock_sha256"] == score.DIAGNOSTICS["H2.5z-lock.json"]
        and final["slices"] == [16, 32, 64],
        "different composition parent",
    )
    energy = five_zeta_check.validate(raw, lock)
    old, _, _, _, _, _, correction = plan.inputs()
    bond, control = coupled.surfaces()
    mesh = {"cells": control["cells"], "five": angular.Surface(plan.cc.R, energy + correction, 2, 3)}
    rows = []
    for t, src in zip(lock["T_K"], final["rows"], strict=True):
        check(src["T_K"] == t and len(set(src["seeds"])) == 8, "invalid temperature or path schedule")
        sigma = nuclear.scale(old["mass_g_mol"], t)
        bridge = rotor_paths.Bridge((sigma / bond) ** 2, coupled.SLICES)
        blocks = []
        for seed in src["seeds"]:
            check(time.monotonic() - start < 400, "spin sensitivity time limit")
            sample = coupled.block(seed, t, sigma, bridge, mesh, include_fine=False, spin_key="five")
            blocks.append(sample["spin_pairs"])
        paths = np.array(blocks) + mesh["five"].classical(t)
        rows.append({"T_K": t, **summarize(paths, np.asarray(src["blocks"]["five"]))})
        print(f"H2 spin {t} K in {time.monotonic() - start:.1f}s", file=sys.stderr, flush=True)
    return report(
        schema="fchem.h2.spin-range.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        source=score.DIAGNOSTICS["H2.5z-score.json"],
        B2_unit="cm3/mol",
        pairs=["even-even", "mixed", "odd-odd"],
        slices=final["slices"],
        angular_count=9,
        intermolecular_exchange=False,
        rows=rows,
    )


if __name__ == "__main__":
    try:
        print(json.dumps(diagnose(), allow_nan=False, indent=2))
    except (OSError, TypeError, KeyError, IndexError, ArithmeticError, RuntimeError, ValueError) as exc:
        refusal(exc, "unsupported spin comparison", "Check both rotor paths and the fixed 5Z interaction.")

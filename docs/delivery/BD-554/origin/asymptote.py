"""Prospective H₂ dissociation test. This module has no access to any new electronic data."""

import json
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import score
from study import check, refusal, report

TRAIN = (11.0, 14.0, 16.0, 19.0)
TEST = (22.0, 26.0, 32.0, 40.0)
ZERO = 400.0
EDGE = TRAIN[-1]
BASIS = "aug-cc-pvtz"
MODES = ("direct", "hybrid", "repeat")
METHODS = ["RHF", "MP2", "CCSD", "CCSD(T)"]
TOL = [1e-12, 1e-9, 1e-13, 1e-11]
STRICT = [1e-13, 1e-10, 1e-14, 1e-12]


def schedule():
    # Obtain all information for prediction before touching the held-out geometries.
    return (
        [("direct", i, r) for r in TRAIN for i in range(9)]
        + [("direct", i, r) for r in (*TEST, ZERO) for i in range(9)]
        + [("hybrid", i, r) for r in (EDGE, TEST[-1]) for i in range(9)]
        + [("repeat", i, r) for r in (EDGE, TEST[-1]) for i in (0, 4, 8)]
    )


def design():
    prior = score.load_diagnostic("H2.tail-lock.json")
    old = score.load_diagnostic("H2.precision.json")
    check(
        prior["basis"][1] == BASIS
        and old["lock"] == score.DIAGNOSTICS["H2.tail-lock.json"]
        and prior["r_A"] == list(TEST)
        and prior["edge_A"] == EDGE,
        "different hydrogen controls",
    )
    return report(
        schema="fchem.h2.asymptote-plan.v1",
        numerical_only=True,
        post_reveal=True,
        writes_to_chemdb=False,
        prior_sha256=score.DIAGNOSTICS["H2.precision.json"],
        basis=BASIS,
        methods=METHODS,
        n_ao=92,
        train_A=list(TRAIN),
        test_A=list(TEST),
        zero_A=ZERO,
        jobs=[list(job) for job in schedule()],
        tolerances=TOL,
        repeat_tolerances=STRICT,
        workers=4,
        max_worker_MiB=2900,
        time_limit_s=2800,
        pose_floor_K=5e-6,
        pose_relative=0.05,
        mean_floor_K=5e-7,
        mean_relative=0.02,
        noise_K=2.5e-7,
        min_signal_ratio=10.0,
        B2_limit=0.01,
        rules=[
            "Direct conventional all-electron full counterpoise. Hybrid uses RI MP2 and CC on conventional RHF.",
            "Repeat after a cyclic axis rotation and exchanging fragments with tighter thresholds.",
            "x = 19 A / r. Fit the angular mean divided by x^6 to constant plus x^2, least squares through the edge.",
            "Fit the mean-free residual divided by x^5 to a cubic in x, interpolating all four knots.",
            "At every held-out distance require every pose and the angular mean within max(floor, relative times absolute direct).",
            "Require the maximum absolute direct CCSD(T) at 400 A and the largest CCSD(T) repeat difference below the noise limit.",
            "The smallest absolute held-out angular mean must exceed ten times that measured numerical floor.",
            "If supported compare classical 19-40 A integrals at all six temperatures. Keep residual past 40 separate.",
            "No measured data. Do not edit original predictions, fitted calculations or their failures.",
        ],
        **{k: prior[k] for k in ("pyscf", "orientations", "bond_A", "frozen_core_per_H", "T_K")},
    )


def fit(samples, weights):
    """Return coefficients of x^5, x^6, x^7, x^8 for each folded angular cell."""
    check(
        samples.shape == (9, 4)
        and weights.shape == (9,)
        and np.isfinite(samples).all()
        and np.all(weights > 0)
        and abs(weights.sum() - 1) < 1e-13,
        "invalid training energies or angular rule",
    )
    x = EDGE / np.array(TRAIN)
    mean = weights @ samples
    q = x**2 - 1
    slope = q @ (mean / x**6 - mean[-1]) / (q @ q)
    residual = (samples - mean) / x**5
    coeff = np.linalg.solve(np.vander(x, 4, increasing=True), residual.T).T
    coeff -= weights @ coeff
    coeff[:, 1] += mean[-1] - slope
    coeff[:, 3] += slope
    check(np.isfinite(coeff).all(), "unstable long-range coefficients")
    return coeff


def predict(coeff, r):
    r = np.asarray(r)
    check(
        np.isfinite(r).all() and (r >= EDGE).all() and coeff.shape == (9, 4) and np.isfinite(coeff).all(),
        "outside fitted tail",
    )
    x = EDGE / r
    return coeff @ np.stack([x**i for i in range(5, 9)])


if __name__ == "__main__":
    try:
        print(json.dumps(design(), indent=2, allow_nan=False))
    except (ArithmeticError, TypeError, ValueError, KeyError, OSError) as exc:
        refusal(
            exc,
            "incompatible dissociation test",
            "Inspect the fixed hydrogen inputs and previous precision run.",
        )

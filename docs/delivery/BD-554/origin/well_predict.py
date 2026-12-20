"""Use only the 27 declared training interactions. No access to unobserved QZ corrections."""

import argparse
import json
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import angular
import score
import triangle
import well
import well_lock as plan
from study import check, number, read_json, refusal, report


def validate(row, job, lock):
    check(
        isinstance(row, dict)
        and row["job"] == job
        and type(row["job"][1]) is int
        and number(row["job"][2])
        and number(row["peak_MiB"])
        and 0 < row["peak_MiB"] < lock["max_worker_MiB"]
        and number(row["wall_s"])
        and 0 < row["wall_s"] < lock["time_limit_s"]
        and isinstance(row["energies_K"], list)
        and len(row["energies_K"]) == 4
        and all(map(number, row["energies_K"])),
        "invalid QZ counterpoise record",
    )
    return np.asarray(row["energies_K"])


def directions(rule):
    a, b, phi, w = np.asarray(rule).T
    sin_a, sin_b = np.sqrt(1 - a * a), np.sqrt(1 - b * b)
    u = np.column_stack((sin_a, np.zeros_like(a), a))
    v = np.column_stack((sin_b * np.cos(phi), sin_b * np.sin(phi), b))
    axis = np.zeros_like(u)
    axis[:, 2] = 1
    return u, v, axis, w


def harmonics(u, v, axis):
    # P0 P0, symmetric P0 P2, and P2 P2 with azimuthal order 0,1,2.
    return angular.features(triangle.dot(u, axis), triangle.dot(v, axis), triangle.dot(u, v))[
        :, [0, 1, 3, 6, 9]
    ]


def angles(lock, delta):
    """Three predictions of the basis change at 3.32 Å, from the same nine orientations."""
    u, v, z, w = directions(lock["orientations"])
    a, b, d, weights = directions(lock["fine"])
    check(delta.shape == (9,) and np.isfinite(delta).all(), "invalid coarse changes")
    root = np.sqrt(w)
    c, _, rank, _ = np.linalg.lstsq(harmonics(u, v, z) * root[:, None], delta * root, rcond=None)
    values = harmonics(a, b, d) @ c
    mean = w @ delta
    check(rank == 5 and abs(weights @ values - mean) < 1e-10, "inconsistent angular quadrature")
    cells = triangle.cells(a, b, d, *triangle.angular_bins(2, 3))
    return {
        "coarse_K": delta.tolist(),
        "coefficients_K": c.tolist(),
        "predicted_K": {
            "constant": np.full(len(weights), mean).tolist(),
            "cells": delta[cells].tolist(),
            "harmonics": values.tolist(),
        },
    }


def predict(rows):
    lock = well.protocol()
    jobs = lock["jobs"][: 9 * len(plan.ANCHORS)]
    check(len(rows) == len(jobs), "expected only the declared calibration rows")
    samples = np.array([validate(row, job, lock) for row, job in zip(rows, jobs, strict=True)])
    samples = samples.reshape(len(plan.ANCHORS), 9, 4)
    changes = (samples[:, :, 3] - samples[:, :, 1]).T
    tz = plan.prior()[2]
    return report(
        schema="fchem.h2.well-prediction.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        lock=score.DIAGNOSTICS["H2.well-lock.json"],
        anchors_A=list(plan.ANCHORS),
        reserved_A=[r for r in plan.R if r not in plan.ANCHORS],
        samples_K=changes.tolist(),
        predicted_K=plan.sparse(tz, changes).tolist(),
        angular=angles(lock, changes[:, plan.ANCHORS.index(3.32)] - tz[:, plan.R.index(3.32)]),
    )


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("anchors", type=Path, help="ordered JSON list of 27 training records")
    try:
        result = predict(read_json(cli.parse_args().anchors.read_bytes()))
        print(json.dumps(result, indent=2, allow_nan=False))
    except (IndexError, KeyError, ValueError, TypeError, OSError, ArithmeticError) as exc:
        refusal(
            exc, "invalid training rows", "Check the declared index, radius, methods and numerical inputs."
        )

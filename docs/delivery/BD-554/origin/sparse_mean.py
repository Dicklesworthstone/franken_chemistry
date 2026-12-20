"""Retrospective cost of resolving the hydrogen angular mean at one more distance."""

import json
import sys
from itertools import combinations
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import offgrid_check
import polar_radius
import score
import stretch_basis as plan
import stretch_basis_check as basis
import well_predict
from study import check, refusal, report

ARCHIVE = "H2.sparse-mean.json"


def quadrature(grid):
    """Choose from geometry alone. Positive support must reproduce all five moments."""
    u, v, axis, w = well_predict.directions(grid)
    x = well_predict.harmonics(u, v, axis)
    check(
        x.shape == (9, 5)
        and np.isfinite(x).all()
        and np.all(w > 0)
        and abs(w.sum() - 1) < 1e-12
        and np.linalg.matrix_rank(x) == 5,
        "invalid angular design",
    )
    moments = w @ x
    for size in range(1, 6):
        candidates = []
        for indices in combinations(range(9), size):
            rows = list(indices)
            weights, _, rank, _ = np.linalg.lstsq(x[rows].T, moments, rcond=None)
            if rank < size or min(weights) <= 1e-12 or np.max(abs(weights @ x[rows] - moments)) > 1e-12:
                continue
            difference = -w.copy()
            difference[rows] += weights
            norm2 = float(np.sum(difference**2 / w))
            candidates.append((round(norm2, 12), rows, weights.tolist()))
        if candidates:
            norm2, rows, weights = min(candidates)
            costs = [3 if a == b else 4 for a, b, *_ in grid]
            return {
                "indices": rows,
                "weights": weights,
                "candidates": len(candidates),
                "norm_squared": norm2,
                "displacements": sum(costs[i] for i in rows),
                "full_displacements": sum(costs),
            }
    raise ValueError("unresolved positive angular rule")


def predict(radii, delta, tz, weights, r):
    """Remove the entire target distance from the large basis before interpolation."""
    keep = np.asarray(radii) != r
    knots = np.asarray(radii)[keep]
    check(
        len(knots) >= 2 and knots[0] < r < knots[-1] and delta.shape == (9, len(radii), 2, 2, 2),
        "expected an interior radius",
    )
    values = basis.interpolate(knots, delta[:, keep], [r], 6)
    return basis.project(tz + values[:, 0], weights)


def correction(rule, predicted, selected):
    index = rule["indices"]
    w = np.asarray(rule["weights"])
    check(
        len(index) == len(set(index)) == len(w)
        and all(0 <= i < 9 for i in index)
        and min(w) > 0
        and abs(w.sum() - 1) < 1e-12
        and predicted.shape == (9, 7, 3)
        and selected.shape == (len(w), 7, 3)
        and np.isfinite(selected).all()
        and np.isfinite(predicted).all(),
        "invalid sparse correction",
    )
    return np.einsum("i,itc->tc", w, selected - predicted[index])


def comparison(rule, w, predicted, direct):
    change = correction(rule, predicted, direct[rule["indices"]])
    target = np.einsum("i,itc->tc", w, direct)
    bias = np.einsum("i,itc->tc", w, predicted) - target
    residual = bias + change
    check(np.isfinite(residual).all(), "invalid response mean")
    return {
        "direct_K": target.tolist(),
        "original_error_K": bias.tolist(),
        "sparse_offset_K": change.tolist(),
        "sparse_error_K": residual.tolist(),
        "halved": (2 * abs(residual) <= abs(bias)).tolist(),
        "worse": (abs(residual) > abs(bias)).tolist(),
    }


def local(lock, result, row):
    """Compare mean corrections on the same twelve poses with identical rigid energies."""
    data = basis.records(
        score.load_diagnostic(polar_radius.RAW),
        dict(lock, _digest=score.DIAGNOSTICS[polar_radius.LOCK]),
        schema=polar_radius.SCHEMA,
    )
    r = lock["r_A"]
    fixed, direct = offgrid_check.responses(data, lock, r, range(12))
    w = np.array(lock["orientations"][:12])[:, 3]
    corrected = np.array(lock["corrected_K"])[:, :, 2]
    bias = np.array(row["original_error_K"])[:, 2]
    offset_sparse = np.array(row["sparse_offset_K"])[:, 2]
    reference = result["local_cm3_per_mol_A"]
    check(
        np.array_equal(direct, result["direct_K"])
        and offgrid_check.trace(r, lock["T_K"], w, fixed, direct[:, :, 2]) == reference["direct"],
        "unmatched local trace",
    )
    errors = {"original": reference["corrected"]}
    for method, offset in (("sparse", offset_sparse), ("full", -bias)):
        values = offgrid_check.trace(r, lock["T_K"], w, fixed, corrected + offset)
        errors[method] = {k: np.subtract(values[k], v).tolist() for k, v in reference["direct"].items()}
    for method in ("sparse", "full"):
        errors[method + "_hits"] = sum(
            int(np.count_nonzero(2 * np.abs(errors[method][k]) <= np.abs(errors["original"][k])))
            for k in reference["direct"]
        )
    return errors


def evaluate():
    lock, result = score.hydrogen_polar_radius()
    source = plan.protocol()
    grid = source["orientations"]
    check(
        result["numerics"]
        and lock["orientations"][12:] == grid
        and lock["r_A"] not in source["training_A"]
        and len(source["training_A"]) == 6,
        "different mean grids or unresolved numerical controls",
    )
    rule = quadrature(grid)
    w = np.asarray(grid)[:, 3]
    ref = basis.inputs(source)
    _, _, tz, weights = ref
    check(weights.tolist() == lock["weights"], "mismatched bond weights")
    train = score.load_diagnostic(plan.RAW)["rows"][: source["training_count"]]
    delta = basis.mixed_differences(train, source, ref)
    radii = source["training_A"]
    rows = []
    for r in [*radii[1:-1], lock["r_A"]]:
        prior = tz[:, source["r_A"].index(r)]
        predicted = predict(radii, delta, prior, weights, r)
        if r in radii:
            direct = basis.project(prior + delta[:, radii.index(r)], weights)
        else:
            check(np.max(abs(predicted - lock["coarse_K"])) < 1e-11, "changed baseline")
            direct = np.asarray(result["direct_coarse_K"])
        rows.append({"r_A": r, **comparison(rule, w, predicted, direct)})
    traces = local(lock, result, rows[-1])
    hits = np.sum([row["halved"] for row in rows], axis=(0, 1)).tolist()
    return report(
        schema="fchem.h2.sparse-mean.v1",
        post_reveal=True,
        numerical_only=True,
        retrospective=True,
        writes_to_chemdb=False,
        sources={
            key: score.DIAGNOSTICS[key]
            for key in (plan.LOCK, plan.RAW, polar_radius.LOCK, polar_radius.RAW, polar_radius.SCORE)
        },
        T_K=lock["T_K"],
        terms=result["terms"],
        rule=rule,
        rows=rows,
        hits=hits,
        mean_target=hits[2] >= 28,
        local_cm3_per_mol_A=traces,
        local_target=traces["sparse_hits"] >= 10,
    )


if __name__ == "__main__":
    try:
        print(json.dumps(evaluate(), indent=2, allow_nan=False))
    except (ValueError, TypeError, IndexError, KeyError, ArithmeticError, OSError, RuntimeError) as exc:
        refusal(exc, "unsupported angular mean correction", "Check the frozen radial and polar controls.")

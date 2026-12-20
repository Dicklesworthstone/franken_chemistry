"""Retrospective test of a zero-mean hydrogen correction on excluded polar orientations."""

import json
import sys
from pathlib import Path

import numpy as np
from scipy.special import eval_legendre

sys.path.insert(0, str(Path(__file__).resolve().parent))
import offgrid
import score
import stretch_basis as plan
from study import check, refusal, report

ARCHIVE = "H2.polar.json"


def features(a, b):
    """Two exchange-symmetric modes invisible at the original polar nodes."""
    x, y = eval_legendre(4, a), eval_legendre(4, b)
    return np.stack((x + y, x * eval_legendre(2, b) + y * eval_legendre(2, a)), axis=-1)


def fit(grid, residual):
    """Fit the two energy components independently. Never accept a pole here."""
    a, b, _, w = np.asarray(grid).T
    check(
        len(w) == 9
        and np.all(w > 0)
        and np.max(abs(np.array([a, b]))) < 1
        and residual.shape == (9, 7, 2)
        and np.isfinite(residual).all(),
        "invalid interior hydrogen grid",
    )
    root = np.sqrt(w[:, None])
    coeff, _, rank, s = np.linalg.lstsq(features(a, b) * root, residual.reshape(9, -1) * root, rcond=None)
    check(rank == 2 and s[1] > 1e-8 * s[0], "unresolved polar terms")
    return coeff.reshape(2, 7, 2), float(s[0] / s[1])


def predict(grid, baseline, interior):
    a, b, _, w = np.asarray(grid).T
    train = np.flatnonzero(b != 1)
    held = np.flatnonzero(b == 1)
    check(
        len(held) == 3
        and baseline.shape == (12, 7, 3)
        and np.isfinite(baseline).all()
        and np.all(w > 0)
        and abs(w.sum() - 1) < 1e-12,
        "different polar forecast grid",
    )
    coeff, cond = fit(grid[train], interior - baseline[train, :, :2])
    delta = np.einsum("ik,ktc->itc", features(a, b), coeff)
    check(np.max(abs(np.einsum("i,itc->tc", w, delta))) < 1e-11, "changed angular average")
    change = np.concatenate((delta, delta.sum(axis=-1, keepdims=True)), axis=-1)
    return (baseline + change)[held], coeff, cond


def compare(grid, baseline, direct):
    train = grid[:, 1] != 1
    check(direct.shape == (12, 7, 3) and np.isfinite(direct).all(), "invalid direct energies")
    forecast, coeff, cond = predict(grid, baseline, direct[train, :, :2])
    w = grid[~train, 3]
    actual = direct[~train]
    before, after = baseline[~train] - actual, forecast - actual

    def rms(error):
        return np.sqrt(np.einsum("i,itc->tc", w / w.sum(), error**2))

    old, new = rms(before), rms(after)
    return {
        "coefficients_K": coeff.tolist(),
        "condition": cond,
        "original_errors_K": before.tolist(),
        "corrected_errors_K": after.tolist(),
        "original_rms_K": old.tolist(),
        "corrected_rms_K": new.tolist(),
        "halved": (2 * new[:, 2] <= old[:, 2]).tolist(),
    }


def evaluate():
    lock, result = score.hydrogen_offgrid()
    check(result["numerics"], "unresolved off-grid energies")
    grid = np.array(lock["orientations"][:12])
    a, b, *_ = np.array(plan.protocol()["orientations"]).T
    check(np.max(abs(features(a, b))) < 1e-13, "changed original grid")
    rows = []
    for j, row in enumerate(result["rows"]):
        item = compare(grid, np.asarray(lock["transferred_K"])[:, j], np.asarray(row["direct_K"]))
        rows.append({"r_A": row["r_A"], **item})
    return report(
        schema="fchem.h2.polar.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        retrospective=True,
        lock=score.DIAGNOSTICS[offgrid.LOCK],
        source=score.DIAGNOSTICS[offgrid.SCORE],
        terms=result["terms"],
        T_K=result["T_K"],
        rows=rows,
        held=np.flatnonzero(grid[:, 1] == 1).tolist(),
        hits=sum(sum(r["halved"]) for r in rows),
    )


if __name__ == "__main__":
    try:
        print(json.dumps(evaluate(), allow_nan=False, indent=2))
    except (ValueError, TypeError, IndexError, KeyError, ArithmeticError, OSError, RuntimeError) as exc:
        refusal(exc, "unsupported polar extrapolation", "Restore both angular archives and the locked grid.")

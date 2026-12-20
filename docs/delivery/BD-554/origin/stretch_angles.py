"""Test angular transfer of hydrogen bond motion on disjoint subsets of the exposed archives."""

import json
import sys
from dataclasses import dataclass
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import score
import stretch_basis as plan
import stretch_basis_check as basis
import stretch_bond
import stretch_check
import stretch_paths
import well
import well_predict
from study import check, refusal, report

SCORE = "H2.stretch-angles.json"
PATHS = "H2.stretch-mesh.json"
SOURCES = (
    plan.LOCK,
    plan.RAW,
    plan.SCORE,
    plan.PATHS,
    "H2.stretch.json",
    "H2.stretch-score.json",
    "H2.stretch-relax.json",
    "H2.well-score.json",
    "H2.angular-transfer.json",
)


def transform(source, target, *, omit=False):
    """A row maps independent source energies to one target. Exclude an entire angle before fitting."""
    u, v, z, w = well_predict.directions(source)
    a, b, c, q = well_predict.directions(target)
    x = well_predict.harmonics(u, v, z)
    y = well_predict.harmonics(a, b, c)
    check(
        x.shape == (9, 5)
        and len(y) in ((9,) if omit else (12, 24))
        and np.isfinite(x).all()
        and np.isfinite(y).all()
        and np.all(w > 0)
        and np.all(q > 0)
        and abs(w.sum() - 1) < 1e-12
        and abs(q.sum() - 1) < 1e-12
        and (not omit or np.array_equal(source, target)),
        "incompatible angular grids",
    )
    op = np.zeros((len(y), 9))
    for i, row in enumerate(y):
        keep = np.arange(9) != i if omit else np.ones(9, dtype=bool)
        root = np.sqrt(w[keep])
        coef, _, rank, _ = np.linalg.lstsq(x[keep] * root[:, None], np.diag(root), rcond=None)
        check(rank == 5, "incomplete angular basis")
        op[i, keep] = row @ coef
    check(np.max(abs(op @ x - y)) < 1e-11, "lost degree-two angular modes")
    if not omit:
        check(np.max(abs(q @ op - w)) < 1e-12, "changed angular average")
    return op


def transfer(op, field):
    check(field.shape[0] == op.shape[1] and np.isfinite(field).all(), "invalid bond field")
    return np.tensordot(op, field, axes=(1, 0))


def fine_response(old, weights):
    """Read the 24 independent TZ dimers only at the separation where displacements exist."""
    state, data = stretch_check.records(score.load_diagnostic("H2.stretch.json"), old)
    check(
        state["rules"]["2"]["weight"] == weights[0].tolist(),
        "different ground-state weights",
    )
    changes = []
    for i in range(24):
        fixed = data["fine", i, 3.32, 0, 0, 0]
        shift = basis.field(data, {"orientations": old["fine"]}, "fine", i, 3.32, order=(2,)) - fixed
        changes.append(basis.parts(shift, shift))
    return basis.project(np.array(changes), weights)


def compare(predicted, actual, weights, lock):
    """Screen the angular mean. Retain the full distribution of individual errors as a diagnostic."""
    w = np.asarray(weights, dtype=float)
    check(
        predicted.shape == actual.shape == (len(w), 7, 3)
        and np.isfinite([predicted, actual]).all()
        and len(w) in (3, 12, 24)
        and np.isfinite(w).all()
        and np.all(w > 0),
        "invalid angular comparison",
    )
    w = w / w.sum()
    truth = transfer(w[None, :], actual)[0]
    delta = predicted - actual
    error = transfer(w[None, :], delta)[0]
    floors = np.array([lock["shift_floor_K"]] + [lock["spin_floor_K"]] * 6)[:, None]
    limit = np.maximum(floors, lock["fraction"] * abs(truth))
    hits = abs(error) <= limit
    return {
        "mean_K": truth.tolist(),
        "error_K": error.tolist(),
        "limit_K": limit.tolist(),
        "rms_K": np.sqrt(transfer(w[None, :], delta**2)[0]).tolist(),
        "max_K": np.max(abs(delta), axis=0).tolist(),
        "misses": np.argwhere(~hits).tolist(),
        "hits": int(hits.sum()),
        "within": bool(hits.all()),
    }


@dataclass(frozen=True)
class Inputs:
    design: dict
    bond: dict
    controls: dict
    baseline: dict
    lengths: list
    surfaces: dict
    tz: np.ndarray
    composite: np.ndarray
    weights: np.ndarray


def inputs():
    lock = plan.protocol()
    old = stretch_bond.protocol()
    angular = well.protocol()
    check(
        lock["orientations"] == old["coarse"] == angular["orientations"] and old["fine"] == angular["fine"],
        "different orientation order",
    )
    direct, _, previous = score.hydrogen_response()
    check(
        direct == basis.evaluate((HERE / "diagnostics" / plan.RAW).read_bytes())
        and direct["rotation"]
        and direct["numerics"],
        "unresolved basis responses",
    )
    # Reconstruct counterpoise differences and rotor weights from archived fragment energies.
    lengths, original, _ = stretch_paths.model_inputs(old)
    check(
        score.hydrogen_well()[0]["transfer"]["within"] and previous["effective_A"] == lengths[2],
        "unresolved rigid transfer or inertia",
    )
    ref = basis.inputs(lock)
    _, _, tz, weights = ref
    train = score.load_diagnostic(plan.RAW)["rows"][: lock["training_count"]]
    main = basis.fit(train, lock, ref)["6"]
    prior = basis.project(tz, weights)
    return Inputs(lock, old, direct, previous, lengths, original, prior, main, weights)


def assess(context):
    lock, old = context.design, context.bond
    prior, main = context.tz, context.composite
    angles = old["coarse"]
    skipped = transform(angles, angles, omit=True)
    fine = transform(angles, old["fine"])
    # Radial interpolants are independent by angle. A zero diagonal removes the target's
    # larger-basis displacement data at *all* training radii. Its TZ energy is an input.
    predicted = basis.reserved(prior + transfer(skipped, main - prior), lock)
    tz = basis.reserved(prior, lock)
    actual = np.asarray(context.controls["actual_K"])
    rows = []
    for j, r in enumerate(plan.HOLD):
        sl = slice(3 * j, 3 * j + 3)
        poses = lock["reserved"][sl]
        check(
            [a // 3 for a, _ in poses] == [0, 1, 2] and all(d == r for _, d in poses),
            "incomplete conditional angular rule",
        )
        w = [angles[a][3] for a, _ in poses]
        rows.append(
            {
                "r_A": r,
                "indices": [a for a, _ in poses],
                "transfer": compare(predicted[sl], actual[sl], w, lock),
                "copy": compare(tz[sl], actual[sl], w, lock),
            }
        )
    i = lock["r_A"].index(3.32)
    target = fine_response(old, context.weights)
    estimate = transfer(fine, prior[:, i])
    previous = score.hydrogen_stretch()[0]["angular"]
    check(
        np.max(abs(target[:, 0, 2] - previous["actual_K"])) < 1e-9
        and np.max(abs(estimate[:, 0, 2] - score.load_diagnostic("H2.stretch-prediction.json")["fine_K"]))
        < 1e-9,
        "inconsistent prior angular comparison",
    )
    check_fine = compare(estimate, target, np.asarray(old["fine"])[:, 3], lock)
    return report(
        schema="fchem.h2.stretch-angles.v1",
        numerical_only=True,
        post_reveal=True,
        writes_to_chemdb=False,
        sources={k: score.DIAGNOSTICS[k] for k in SOURCES},
        laws=["J=0", *lock["T_K"]],
        terms=list(basis.TERMS),
        held=rows,
        fine_TZ=check_fine,
        integrate=check_fine["within"] and all(row["transfer"]["within"] for row in rows),
        direct_fine_large_basis=False,
    )


if __name__ == "__main__":
    try:
        print(json.dumps(assess(inputs()), indent=2, allow_nan=False))
    except (
        KeyError,
        IndexError,
        TypeError,
        ValueError,
        OSError,
        ArithmeticError,
    ) as exc:
        refusal(
            exc,
            "unsupported angular response",
            "Check orientation coverage, numerical controls and the matched bond laws.",
        )

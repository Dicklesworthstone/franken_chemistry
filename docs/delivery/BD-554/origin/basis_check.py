"""Matched nitrogen basis experiment. No measured inputs or fitted phase quantities."""

import argparse
import hashlib
import json
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import basis
import fluid
import forecast
import increment
import score
import virial
from study import check, number, read_json, refusal, report

R = increment.RADII


def metadata(raw, base, schema):
    check(
        isinstance(raw, dict)
        and raw["schema"] == schema
        and raw["colour"] == "Estimated"
        and raw["post_reveal"] is True
        and raw["writes_to_chemdb"] is False
        and raw["admitted"] is False
        and raw["grants"] == []
        and raw["parent_sha256"] == score.FROZEN["N2"]
        and raw["basis"] == basis.BASIS
        and type(raw["frozen_core_per_N"]) is int
        and raw["frozen_core_per_N"] == 1
        and all(raw[k] == base[k] for k in ("bond_A", "pyscf", "methods")),
        "wrong counterpoise protocol",
        "Supply the unmodified nitrogen QZ run at the original TZ bond.",
    )


def geometry(row, expected):
    angle = row["orientation"]
    check(
        isinstance(angle, list)
        and len(angle) == 4
        and all(map(number, angle))
        and np.allclose(angle, expected, atol=1e-13, rtol=0),
        "wrong angular cell",
    )


def pair(u):
    return isinstance(u, list) and len(u) == 2 and all(map(number, u))


def fit_inputs(raw, base):
    metadata(raw, base, "fchem.n2.qz.v1")
    angular = virial.frozen("N2", "angular")
    check(angular["bond_A"] == base["bond_A"] and angular["basis"] == base["basis"], "different TZ surfaces")
    poses, values, reserved = [], [], []
    for row, (rule, i, r, angle) in zip(raw["rows"], basis.poses(), strict=True):
        geometry(row, angle)
        check(
            row["grid"] == rule
            and type(row["index"]) is int
            and row["index"] == i
            and row["r_A"] == r
            and pair(row["RHF_MP2_K"]),
            "QZ pose or methods changed",
        )
        tz = base if rule == "primary" else angular
        shift = row["RHF_MP2_K"][1] - tz["curves"][i]["energies_K"][R.index(r)][1]
        if rule == "primary":
            poses.append((angle, r))
            values.append(shift)
        else:
            reserved.append((i, angle, r, shift))
    check(
        len(set(basis.TRAIN)) == len(poses) == 21
        and len(reserved) == 6
        and all((angle, r) not in poses for _, angle, r, _ in reserved),
        "overlapping electronic samples",
    )
    return poses, values, reserved


def residual(i, r, actual, predicted):
    error = float(predicted - actual)
    limit = max(0.2, 0.10 * abs(float(actual)))
    return {
        "index": i,
        "r_A": r,
        "direct_K": float(actual),
        "estimated_K": float(predicted),
        "signed_error_K": error,
        "limit_K": limit,
        "within": abs(error) <= limit,
    }


def validate_grid(full, base, sparse):
    metadata(full, base, "fchem.n2.qz-grid.v1")
    check(full["r_A"] == list(R), "radial mesh changed")
    for row, expected in zip(full["curves"], base["curves"], strict=True):
        geometry(row, expected["orientation"])
        check(len(row["energies_K"]) == len(R) and all(map(pair, row["energies_K"])), "incomplete QZ mesh")
    # The cheap driver exploits exchange symmetry. The sparse calculation always used both ghosts.
    worst = max(
        float(np.max(abs(np.subtract(row["RHF_MP2_K"], full["curves"][i]["energies_K"][R.index(r)]))))
        for row, (i, r) in zip(sparse["rows"][: len(basis.TRAIN)], basis.TRAIN, strict=True)
    )
    check(worst < 0.01, "symmetric-fragment or method discrepancy")
    return worst


def shell_difference(reference, trial, w):
    """Signed and absolute B₂ changes. Resolve cancellation over angles and radii."""
    ref = fluid.PairFluid(R, reference, w)
    alt = fluid.PairFluid(R, trial, w)
    result = []
    for t in virial.TEMPERATURES:
        # The common impenetrable core cancels. Each interval has 16 nodes per angle.
        delta = ref.volume * (np.expm1(-ref.u / t) - np.expm1(-alt.u / t)) / fluid.MOLAR
        radial = delta.reshape(len(w), len(R) - 1, 16).sum(axis=(0, 2))
        result.append({"signed_by_interval": radial.tolist(), "integral_abs": float(abs(delta).sum())})
    return result


def changes(tz, direct, sparse, omissions, w):
    def solve(surface):
        return forecast.solve(fluid.PairFluid(R, surface, w))

    estimates = {"TZ": solve(tz), "QZ": solve(direct), "sparse_QZ": solve(sparse)}
    b = {k: [row["B2_cm3_mol"][str(t)] for t in virial.TEMPERATURES] for k, row in estimates.items()}
    omissions = [increment.contrast(b["sparse_QZ"], virial.b2(R, tz + d, w)) for d in omissions]
    return {
        "phase": estimates,
        "TZ_minus_QZ": increment.contrast(b["QZ"], b["TZ"]),
        "sparse_minus_QZ": increment.contrast(b["QZ"], b["sparse_QZ"]),
        "TZ_minus_sparse": increment.contrast(b["sparse_QZ"], b["TZ"]),
        "sparse_minus_QZ_shells": shell_difference(direct, sparse, w),
        "TZ_minus_QZ_shells": shell_difference(direct, tz, w),
        "delete_one": omissions,
        "stable_delete_one": all(o["within"] for o in omissions),
    }


def diagnose(sparse_blob, full_blob):
    base = virial.frozen("N2", "primary")
    sparse = read_json(sparse_blob)
    length = base["bond_A"]
    poses, values, reserved = fit_inputs(sparse, base)
    coeff, condition = increment.fit(length, poses, values)
    angles, tz = increment.mesh(base)
    design = increment.features(length, angles, R)[0]
    predicted = design @ coeff
    omissions = []
    for i in range(len(poses)):
        reduced, _ = increment.fit(length, poses[:i] + poses[i + 1 :], values[:i] + values[i + 1 :])
        omissions.append(design @ reduced)
    held = [
        residual(i, r, actual, increment.features(length, [angle], [r])[0][0, 0] @ coeff)
        for i, angle, r, actual in reserved
    ]
    # Only now open the full grid. All 21 independent refits above use training geometries only.
    full = read_json(full_blob)
    ghost = validate_grid(full, base, sparse)
    qz = increment.mesh(full)[1]
    withheld = [
        residual(i, r, qz[i, j] - tz[i, j], predicted[i, j])
        for i in range(len(angles))
        for j, r in enumerate(R)
        if (i, r) not in basis.TRAIN
    ]
    du = np.asarray(score.load_diagnostic("increment.json")["delta_K"])
    check(du.shape == tz.shape, "bad prior correlation increment")
    return report(
        schema="fchem.n2.basis-check.v1",
        post_reveal=True,
        writes_to_chemdb=False,
        input_sha256=[hashlib.sha256(b).hexdigest() for b in (sparse_blob, full_blob)],
        parent_sha256=score.FROZEN["N2"],
        increment_sha256=score.DIAGNOSTICS["increment.json"],
        T_K=list(virial.TEMPERATURES),
        r_A=list(R),
        B2_unit="cm3/mol",
        maximum_ghost_discrepancy_K=ghost,
        condition=condition,
        coefficients_K=coeff.tolist(),
        training_count=len(poses),
        angular=held,
        primary_holdouts=withheld,
        angular_pass_count=sum(row["within"] for row in held),
        primary_pass_count=sum(row["within"] for row in withheld),
        MP2=changes(tz, qz, tz + predicted, omissions, angles[:, -1]),
        composite=changes(tz + du, qz + du, tz + du + predicted, omissions, angles[:, -1]),
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("sparse", type=Path)
    parser.add_argument("grid", type=Path)
    args = parser.parse_args()
    try:
        print(
            json.dumps(diagnose(args.sparse.read_bytes(), args.grid.read_bytes()), allow_nan=False, indent=2)
        )
    except (ValueError, TypeError, ArithmeticError, OSError, IndexError, KeyError, RuntimeError) as exc:
        refusal(exc, "unresolved basis diagnostic", "Inspect the original QZ samples and fluid stability.")

"""Score the locked hydrogen prediction and isolate the cost of radial interpolation."""

import argparse
import hashlib
import json
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import offgrid_check
import polar_radius as plan
import score
import stretch_angles as angles
import stretch_basis
import stretch_basis_check as basis
from study import check, read_json, refusal, report


def controls(data, lock):
    tests = offgrid_check.controls(lock, data)
    old = stretch_basis.protocol()
    idx = old["r_A"].index(lock["r_A"])
    five, qz, _, weights = basis.inputs(old)
    check(weights.tolist() == lock["weights"], "different thermal weights")
    for i in range(9):
        job = ("rigid", i + 12, lock["r_A"], 0, 0)
        ref = {"five": five[i, idx], "qz": qz[i, idx]}
        errors = {key: float(max(abs(data[job][key] - v))) for key, v in ref.items()}
        tests.append(
            {
                "job": list(job),
                "errors_K": errors,
                "limit_K": lock["rigid_K"],
                "within": max(errors.values()) <= lock["rigid_K"],
            }
        )
    return tests


def rms(errors, weights):
    """Return one conditional RMS for every bond law and energy term."""
    check(
        errors.shape == (len(weights), 7, 3)
        and len(weights) > 0
        and np.isfinite(errors).all()
        and np.isfinite(weights).all()
        and np.all(weights > 0),
        "invalid response comparison",
    )
    return np.sqrt(np.einsum("i,itc->tc", weights / weights.sum(), errors**2))


def comparison(lock, original, corrected, direct):
    a, b, _, w = np.array(lock["orientations"][:12]).T
    pole = (a == 1) | (b == 1)
    check(
        np.flatnonzero(pole).tolist() == lock["poles"]
        and pole.sum() == 3
        and direct.shape == original.shape == corrected.shape == (12, 7, 3)
        and np.isfinite([direct, original, corrected]).all()
        and np.max(abs(np.einsum("i,itc->tc", w, original - corrected))) < 1e-11,
        "changed angular split or mean",
    )
    before, after = original - direct, corrected - direct
    growth = abs(after) - abs(before)
    measures = {}
    for label, index in (("pole", pole), ("interior", ~pole)):
        measures[label] = (rms(before[index], w[index]), rms(after[index], w[index]))
    measures["worst"] = (np.max(abs(before), axis=0), np.max(abs(after), axis=0))
    gates = {}
    for key, (old, new) in measures.items():
        ratio = lock["rms_ratio"] if key == "pole" else 1
        gates[key] = (new[:, 2] <= ratio * old[:, 2]).tolist()
    return {
        "original": {k: v[0].tolist() for k, v in measures.items()},
        "corrected": {k: v[1].tolist() for k, v in measures.items()},
        "mean": angles.compare(corrected, direct, w, lock),
        "regressions": (growth > 0).sum(axis=0).tolist(),
        "largest_increase_K": np.maximum(growth.max(axis=0), 0).tolist(),
        "worst_original_index": np.argmax(abs(before), axis=0).tolist(),
        "worst_corrected_index": np.argmax(abs(after), axis=0).tolist(),
        "gates": gates,
    }


def passed(tests, forecast):
    return (
        len(tests) == 13
        and all(row["within"] is True for row in tests)
        and forecast["mean"]["within"] is True
        and all(forecast["gates"][k] == [True] * 7 for k in ("pole", "interior", "worst"))
    )


def local_integrand(lock, fixed, direct):
    """Use identical rigid energies throughout. Never continue these values to another radius."""
    w = np.array(lock["orientations"][:12])[:, 3]
    check(
        fixed.shape == (12,)
        and direct.shape == (12, 7)
        and np.isfinite(fixed).all()
        and np.isfinite(direct).all()
        and np.all(w > 0)
        and abs(w.sum() - 1) < 1e-12,
        "invalid fixed-radius comparison",
    )

    def trace(values):
        return offgrid_check.trace(lock["r_A"], lock["T_K"], w, fixed, values)

    reference = trace(direct)
    result = {"direct": reference}
    for label in ("original", "corrected"):
        response = np.array(lock[label + "_K"])[:, :, 2]
        offset = w @ (response - direct)
        for key, values in ((label, response), (label + "_centered", response - offset)):
            calculated = trace(values)
            result[key] = {k: np.subtract(calculated[k], v).tolist() for k, v in reference.items()}
    count = sum(
        int(np.count_nonzero(np.abs(result["corrected"][k]) > 0.8 * np.abs(result["original"][k])))
        for k in reference
    )
    return dict(result, below_20_percent_gain=count, expected=count >= 10)


def evaluate(blob):
    lock = plan.protocol()
    data = basis.records(
        read_json(blob), dict(lock, _digest=score.DIAGNOSTICS[plan.LOCK]), schema=plan.SCHEMA
    )
    checks = controls(data, lock)
    fixed, target = offgrid_check.responses(data, lock, lock["r_A"], range(12))
    _, source = offgrid_check.responses(data, lock, lock["r_A"], range(12, 21))
    original, corrected = np.array(lock["original_K"]), np.array(lock["corrected_K"])
    forecast = comparison(lock, original, corrected, target)
    # Replace only the coarse response. Both angular coefficients remain frozen.
    grid = lock["orientations"]
    op = angles.transform(grid[12:], grid[:12])
    radial = angles.transfer(op, source - np.array(lock["coarse_K"]))
    matched = comparison(lock, original + radial, corrected + radial, target)
    numerics = all(test["within"] for test in checks)
    return report(
        schema="fchem.h2.polar-radius-score.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        input_sha256=hashlib.sha256(blob).hexdigest(),
        lock=score.DIAGNOSTICS[plan.LOCK],
        T_K=lock["T_K"],
        r_A=lock["r_A"],
        terms=list(basis.TERMS),
        controls=checks,
        numerics=numerics,
        passed=passed(checks, forecast),
        direct_K=target.tolist(),
        direct_coarse_K=source.tolist(),
        forecast=forecast,
        radial_delta_K=radial.tolist(),
        matched_diagnostic=matched,
        local_cm3_per_mol_A=local_integrand(lock, fixed, target[:, :, 2]) if numerics else None,
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("ledger", type=Path)
    args = parser.parse_args()
    try:
        print(json.dumps(evaluate(args.ledger.read_bytes()), indent=2, allow_nan=False))
    except (ValueError, TypeError, IndexError, KeyError, ArithmeticError, OSError, RuntimeError) as exc:
        refusal(
            exc,
            "unsupported hydrogen radius ledger",
            "Check the two basis ledgers, geometry order and frozen polar prediction.",
        )

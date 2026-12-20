"""Score the sealed 3.48 Å mean prediction against the complete two-basis ledger."""

import argparse
import hashlib
import json
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import score
import sparse_trial as trial
import stretch_basis as plan
import stretch_basis_check as basis
from study import check, read_json, refusal, report


def controls(lock, data):
    old = plan.protocol()
    five, qz, *_ = basis.inputs(old)
    idx = old["r_A"].index(lock["r_A"])
    earlier = basis.records(score.load_diagnostic(plan.RAW), old)
    tests = []
    for job, energies in data.items():
        tag, i, r, j, k = job
        if tag == "rigid":
            ref = {"five": five[i, idx], "qz": qz[i, idx]}
        elif tag == "control":
            ref = earlier["train", i, r, j, k]
        elif tag == "repeat":
            ref = data["hold" if i in lock["held"] else "train", i, r, j, k]
        else:
            continue
        limit = lock["repeat_K" if tag == "repeat" else "rigid_K"]
        error = {key: float(np.max(abs(energies[key] - value))) for key, value in ref.items()}
        tests.append(
            {"job": list(job), "limit_K": limit, "error_K": error, "within": max(error.values()) <= limit}
        )
    check(len(tests) == 6, "missing sparse controls")
    return tests


def compare(lock, predicted, direct):
    known, held = lock["sparse"]["indices"], lock["held"]
    w = np.array(lock["orientations"])[:, 3]
    check(direct.shape == (9, 7, 3) and np.isfinite(direct).all(), "invalid nine-direction sample")
    target = np.einsum("i,itc->tc", w, direct)
    reserve = np.average(direct[held], weights=w[held], axis=0)
    implied = np.einsum("i,itc->tc", w[known], direct[known]) + w[held].sum() * np.array(
        predicted["reserve_mean_K"]
    )
    check(np.max(abs(implied - predicted["mean_K"])) < 1e-11, "changed implied reserve")
    original = np.array(lock["original_mean_K"]) - target
    sparse = np.array(predicted["mean_K"]) - target
    before = np.array(lock["original_K"])[held] - direct[held]
    after = before + predicted["offset_K"]
    limits = np.maximum(
        np.abs(target) * lock["fraction"],
        np.array([lock["shift_floor_K"]] + [lock["spin_floor_K"]] * 6)[:, None],
    )
    halved = 2 * abs(sparse) <= abs(original)
    return {
        "direct_mean_K": target.tolist(),
        "original_error_K": original.tolist(),
        "sparse_error_K": sparse.tolist(),
        "reserve_mean_K": reserve.tolist(),
        "reserve_error_K": np.subtract(predicted["reserve_mean_K"], reserve).tolist(),
        "held_original_K": before.tolist(),
        "held_shifted_K": after.tolist(),
        "point_regressions": (abs(after) > abs(before)).sum(axis=0).tolist(),
        "limits_K": limits.tolist(),
        "halved": halved.tolist(),
        "hits": halved.sum(axis=0).tolist(),
        "absolute_hits": int(np.count_nonzero(abs(sparse) <= limits)),
    }


def passed(lock, tests, errors):
    return (
        len(tests) == 6
        and all(row["within"] is True for row in tests)
        and errors["absolute_hits"] == 21
        and errors["hits"][2] >= lock["min_combined"]
        and sum(errors["hits"]) >= lock["min_total"]
    )


def evaluate(blob, forecast_blob):
    lock = dict(trial.protocol(), _digest=score.DIAGNOSTICS[trial.LOCK])
    raw = read_json(blob)
    check(raw["previous_s"] == 0, "not a fresh prediction")
    data = basis.records(raw, lock, schema=trial.SCHEMA)
    prediction = trial.predict(raw["rows"][: lock["forecast_count"]])
    check(
        (json.dumps(prediction, allow_nan=False, indent=2) + "\n").encode() == forecast_blob,
        "forecast differs from the first 17 pairs",
    )
    tests = controls(lock, data)
    direct = np.empty((9, 7, 3))
    for tag, indices in (("train", lock["sparse"]["indices"]), ("hold", lock["held"])):
        direct[indices] = trial.responses(data, lock, tag, indices)
    errors = compare(lock, prediction, direct)
    return report(
        schema="fchem.h2.sparse-trial-score.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        lock=lock["_digest"],
        input_sha256=hashlib.sha256(blob).hexdigest(),
        prediction_sha256=hashlib.sha256(forecast_blob).hexdigest(),
        T_K=lock["T_K"],
        terms=list(basis.TERMS),
        controls=tests,
        direct_K=direct.tolist(),
        errors=errors,
        passed=passed(lock, tests, errors),
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("ledger", type=Path)
    parser.add_argument("prediction", type=Path)
    args = parser.parse_args()
    try:
        print(
            json.dumps(
                evaluate(args.ledger.read_bytes(), args.prediction.read_bytes()), indent=2, allow_nan=False
            )
        )
    except (ValueError, TypeError, IndexError, KeyError, ArithmeticError, OSError, RuntimeError) as exc:
        refusal(exc, "unmatched sparse trial", "Check the sealed forecast and all 36 pairs in order.")

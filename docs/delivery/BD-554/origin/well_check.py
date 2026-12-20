"""Score the frozen QZ hydrogen experiment. Keep numerical controls separate from predictions."""

import argparse
import hashlib
import json
import sys
from pathlib import Path

import numpy as np
from scipy.interpolate import PchipInterpolator

sys.path.insert(0, str(Path(__file__).resolve().parent))
import angular_transfer
import score
import well
import well_lock as plan
import well_predict
from study import check, number, read_json, refusal, report


def records(raw, lock):
    for key in (
        "workers",
        "basis",
        "control_basis",
        "bond_A",
        "pyscf",
        "methods",
        "tolerances",
        "repeat_tolerances",
        "frozen_core_per_H",
    ):
        # In JSON a Boolean is not a valid substitute for the integer frozen-core count.
        check(type(raw[key]) is type(lock[key]) and raw[key] == lock[key], "changed well metadata")
    check(
        raw["schema"] == "fchem.h2.well.v1"
        and raw["colour"] == "Estimated"
        and raw["admitted"] is False
        and raw["grants"] == []
        and raw["post_reveal"] is True
        and raw["numerical_only"] is True
        and raw["writes_to_chemdb"] is False
        and raw["lock"] == score.DIAGNOSTICS["H2.well-lock.json"]
        and number(raw["elapsed_s"])
        and type(raw["previous_s"]) is int
        and 0 <= raw["previous_s"] < raw["elapsed_s"] < lock["time_limit_s"]
        and len(raw["rows"]) == len(lock["jobs"]),
        "invalid well protocol or time budget",
    )
    data = {
        tuple(job): well_predict.validate(row, job, lock)
        for job, row in zip(lock["jobs"], raw["rows"], strict=True)
    }
    check(
        len(data) == len(lock["jobs"])
        and max(r["wall_s"] for r in raw["rows"]) <= raw["elapsed_s"] - raw["previous_s"]
        and max(r["peak_MiB"] for r in raw["rows"]) == raw["peak_worker_MiB"],
        "inconsistent calculation ledger",
    )
    return data


def grid(data, mode, radii, indices):
    return np.asarray([[data[mode, i, r] for r in radii] for i in indices])


def increment(a):
    return a[..., 3] - a[..., 1]


def maximum(values):
    return float(np.max(abs(values)))


def controls(data, lock, raw, qz):
    tz = np.asarray([r["energies_K"] for r in raw["curves"]])
    old_qz = plan.quintet_lock.inputs()[5]
    selected = [0, 4, 8]
    old = tz[np.ix_(selected, [plan.R.index(r) for r in plan.PROBE])]
    fit, repeat, direct, triple, direct_tz = (
        grid(data, mode, plan.PROBE, selected) for mode in ("fit", "repeat", "direct", "tz", "direct_tz")
    )
    stock = maximum(data["stock", 4, 3.32] - data["fit", 4, 3.32])
    noise = maximum(repeat - fit)
    replay = maximum(qz[..., 1] - old_qz)
    tz_replay = maximum(triple - old)
    ref_qz = increment(fit) - increment(direct)
    ref_tz = increment(triple) - increment(direct_tz)
    bias = maximum(ref_qz - ref_tz)
    return {
        "stock_K": stock,
        "repeat_K": noise,
        "replay_MP2_K": replay,
        "replay_TZ_K": tz_replay,
        "numerical": max(noise, stock) < lock["noise_K"] and max(replay, tz_replay) <= lock["mp2_replay_K"],
        "reference_QZ_K": ref_qz.tolist(),
        "reference_TZ_K": ref_tz.tolist(),
        "reference_effect_K": bias,
        "reference_within": bias <= lock["reference_K"],
    }


def errors(lock, radii, expected, actual):
    check(
        expected.shape == actual.shape == (9, len(radii)) and np.isfinite([expected, actual]).all(),
        "invalid reserved poses",
    )
    limit = np.maximum(lock["floor_K"], lock["relative"] * abs(actual))
    diff = expected - actual
    misses = np.argwhere(abs(diff) > limit)
    well = [j for j, r in enumerate(radii) if r in plan.WELL]
    return {
        "count": diff.size,
        "hits": diff.size - len(misses),
        "max_K": maximum(diff),
        "rms_K": float(np.sqrt(np.mean(diff**2))),
        "signed_K": diff.tolist(),
        "well_max_K": maximum(diff[:, well]) if well else None,
        "misses": [[int(i), radii[j]] for i, j in misses],
        "within": len(misses) == 0,
    }


def angular_errors(lock, predictions, fine):
    w = np.asarray(lock["fine"])[:, 3]
    scores = {}
    for k, forecast in predictions["predicted_K"].items():
        error = np.asarray(forecast) - fine
        scores[k] = {
            "max_K": maximum(error),
            "rms_K": float(np.sqrt(w @ (error**2))),
            "signed_K": error.tolist(),
        }
    return scores


def orientation(data, lock, predictions, supported):
    poses = range(len(lock["fine"]))
    fine = increment(grid(data, "fine", [3.32], poses)) - increment(grid(data, "fine_tz", [3.32], poses))
    fine = fine[:, 0]
    mean = float(np.asarray(lock["fine"])[:, 3] @ fine)
    coarse = float(np.asarray(lock["orientations"])[:, 3] @ predictions["coarse_K"])
    scores = angular_errors(lock, predictions, fine)
    h = scores["harmonics"]
    win = h["max_K"] < 0.15 and h["rms_K"] < min(0.05, scores["cells"]["rms_K"], scores["constant"]["rms_K"])
    return {
        "coarse_K": coarse,
        "fine_K": mean,
        "change_K": mean - coarse,
        "actual_K": fine.tolist(),
        "within": abs(mean - coarse) <= lock["angular_mean_K"] if supported else None,
        "methods": scores,
        "supported": supported,
        "harmonic_within": win if supported else None,
    }


def full_interaction(data, lock, rows, supported):
    rule = score.load_diagnostic("H2.angular-transfer.json")
    check(rule == angular_transfer.design(rows), "changed angular forecast")
    actual = grid(data, "fine", [rule["r_A"]], range(len(lock["fine"])))[:, 0, 3]
    scores = angular_errors(lock, rule, actual)
    best = scores["transfer"]
    success = best["max_K"] < rule["max_K"] and best["rms_K"] < min(
        rule["rms_K"], scores["cells"]["rms_K"], scores["harmonics"]["rms_K"]
    )
    return {
        "source": score.DIAGNOSTICS["H2.angular-transfer.json"],
        "actual_K": actual.tolist(),
        "methods": scores,
        "within": success if supported else None,
    }


def evaluate(blob):
    raw = read_json(blob)
    lock = well.protocol()
    data = records(raw, lock)
    pred = score.load_diagnostic("H2.well-prediction.json")
    check(well_predict.predict(raw["rows"][:27]) == pred, "changed calibration or prediction")
    prior, _, tz, _ = plan.prior()
    coarse = range(len(lock["orientations"]))
    qz = grid(data, "fit", plan.R, coarse)
    gates = controls(data, lock, prior, qz)
    angle = orientation(data, lock, pred["angular"], gates["numerical"] and gates["reference_within"])
    idx = [plan.R.index(r) for r in pred["reserved_A"]]
    delta = increment(qz)
    predictions = {
        "tz": tz,
        "inverse": np.asarray(lock["inverse_cube_K"]),
        "sparse": np.asarray(pred["predicted_K"]),
    }
    reserved = {k: errors(lock, pred["reserved_A"], v[:, idx], delta[:, idx]) for k, v in predictions.items()}
    extra = increment(grid(data, "radial", plan.EXTRA, coarse))
    radial = errors(lock, plan.EXTRA, PchipInterpolator(plan.R, delta, axis=1)(plan.EXTRA), extra)
    return report(
        schema="fchem.h2.well-check.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        input_sha256=hashlib.sha256(blob).hexdigest(),
        lock_sha256=raw["lock"],
        prediction_sha256=score.DIAGNOSTICS["H2.well-prediction.json"],
        controls=gates,
        angular=angle,
        transfer=full_interaction(data, lock, raw["rows"][:27], angle["supported"]),
        QZ_increment_K=delta.tolist(),
        reserved=reserved,
        radial=radial,
        integrate=gates["numerical"],
    )


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("input", type=Path)
    try:
        print(json.dumps(evaluate(cli.parse_args().input.read_bytes()), indent=2, allow_nan=False))
    except (OSError, ValueError, IndexError, KeyError, ArithmeticError, TypeError) as exc:
        refusal(
            exc,
            "unresolved well controls",
            "Check the fixed forecast, whole counterpoise ledger and controls.",
        )

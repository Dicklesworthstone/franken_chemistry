"""Predict and score the mixed basis and displacement differences in the H2 pair energy."""

import argparse
import hashlib
import json
import sys
from pathlib import Path

import numpy as np
from scipy.interpolate import PchipInterpolator

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import five_zeta
import five_zeta_check
import score
import stretch_basis as plan
import stretch_bond
import stretch_check
import well
import well_check
from study import check, number, read_json, refusal, report

TERMS = ("MP2", "CCSD(T)-MP2", "sum")


def parts(five, qz):
    """Use separate counterpoise differences before forming the composite."""
    return np.stack((five[..., 1], well_check.increment(qz)), axis=-1)


def inputs(lock):
    """Only the older rigid basis grids and TZ displacement results are visible here."""
    qz = well_check.grid(
        well_check.records(score.load_diagnostic("H2.well.json"), well.protocol()),
        "fit",
        lock["r_A"],
        range(9),
    )
    raw = score.load_diagnostic("H2.5z.json")
    mp2 = five_zeta_check.validate(raw, five_zeta.protocol())
    five = np.array([c["energies_K"] for c in raw["curves"]])
    check(np.array_equal(mp2, five[:, :, 1]), "different rigid MP2 curve")
    state, data = stretch_check.records(score.load_diagnostic("H2.stretch.json"), stretch_bond.protocol())
    check(state["rules"]["2"] == lock["rule"], "different stretch nodes")
    ref = []
    for i in range(9):
        row = []
        for r in lock["r_A"]:
            fixed = data["coarse", i, r, 0, 0, 0]
            # Only differences relative to the same method's fixed geometry enter.
            response = field(data, lock, "coarse", i, r, order=(2,)) - fixed
            row.append(parts(response, response))
        ref.append(row)
    prior, relax, _ = score.hydrogen_stretch()
    weights = np.array(
        [
            lock["rule"]["weight"],
            *[z["weights"]["2"] for z in relax["rotation"]["rows"]],
        ]
    )
    check(
        weights.shape == (7, 2) and np.all(weights > 0) and np.max(abs(weights.sum(axis=1) - 1)) < 1e-11,
        "invalid bond weights",
    )
    tz = np.asarray(ref)
    origin = project(tz, weights)
    check(
        np.max(
            abs(origin[:, :, 0, 2] - np.subtract(prior["CCSD_T_K"]["averaged"], prior["CCSD_T_K"]["rigid"]))
        )
        < 1e-9
        and np.max(abs(origin[:, :, 0, 0] - np.subtract(prior["MP2_K"]["averaged"], prior["MP2_K"]["rigid"])))
        < 1e-9
        and np.max(
            abs(
                np.moveaxis(origin[:, :, 1:, 2], 2, 0)
                - np.asarray([z["shift_K"] for z in relax["rotation"]["rows"]])
            )
        )
        < 1e-9,
        "inconsistent prior bond projection",
    )
    return five, qz, tz, weights


def field(data, lock, tag, i, r, order=()):
    """Reconstruct a 2 x 2 tensor. An unequal polar pair needs both mixed displacements."""
    a, b, *_ = lock["orientations"][i]

    def get(j, k):
        if a == b and j > k:
            j, k = k, j
        return data[tag, i, r, *order, j, k]

    return np.array([[get(j, k) for k in range(2)] for j in range(2)])


def project(response, weights):
    """Return the J=0 average and six changes from that average, for MP2, the increment and their sum."""
    check(
        response.shape[-3:] == (2, 2, 2) and weights.shape == (7, 2) and np.isfinite(response).all(),
        "misaligned response tensor",
    )
    values = np.einsum("...ijc,ti,tj->...tc", response, weights, weights)
    values[..., 1:, :] -= values[..., :1, :].copy()
    return np.concatenate((values, values.sum(axis=-1, keepdims=True)), axis=-1)


def validate(row, job, lock, *, five_only=False):
    check(
        row["job"] == job
        and (
            ("lock" not in row and "_digest" not in lock)
            or row.get("lock") == lock.get("_digest", score.DIAGNOSTICS[plan.LOCK])
        )
        and all(type(x) is type(y) for x, y in zip(row["job"], job, strict=True))
        and number(row["wall_s"])
        and 0 < row["wall_s"] < lock["time_limit_s"]
        and number(row["peak_MiB"])
        and 0 < row["peak_MiB"] < lock["max_worker_MiB"],
        "invalid response job or budget",
    )
    _, i, _, j, k = job
    a, b, *_ = lock["orientations"][i]
    out = {}
    stages = (("five", 2),) if five_only else (("five", 2), ("qz", 4))
    check(set(row["hartree"]) == {k for k, _ in stages}, "different basis stages")
    for key, n in stages:
        e = row["hartree"][key]
        check(
            isinstance(e, list)
            and len(e) == 3
            and all(isinstance(v, list) and len(v) == n and all(number(y) and y < 0 for y in v) for v in e),
            "incomplete pair or ghost",
        )
        left, right, both = np.array(e)
        if key == "qz":
            check(
                left[2] == left[3] and right[2] == right[3],
                "nonzero two-electron triples",
            )
        if a == b and j == k:
            check(
                max(abs(left - right)) * lock["hartree_K"] < lock["rigid_K"],
                "unequal symmetric fragments",
            )
        out[key] = (both - left - right) * lock["hartree_K"]
    return out


def extract(rows, jobs, lock):
    check(isinstance(rows, list) and len(rows) == len(jobs), "incorrect response count")
    return {tuple(job): validate(row, job, lock) for row, job in zip(rows, jobs, strict=True)}


def interpolate(x, values, radii, power):
    """Continue only the *mixed difference*. The original TZ response remains fully resolved."""
    r = np.array(radii)
    x = np.array(x)
    check(
        x.ndim == r.ndim == 1
        and min(x) > 0
        and min(r) > 0
        and np.all(np.diff(x) > 0)
        and values.shape == (9, len(x), 2, 2, 2)
        and np.isfinite(values).all()
        and power in (5, 6),
        "invalid mixed-difference grid",
    )
    scaled = values * x[None, :, None, None, None] ** power
    prediction = PchipInterpolator(x, scaled, axis=1)(np.clip(r, x[0], x[-1]))
    return prediction / r[None, :, None, None, None] ** power


def mixed_differences(training, lock, reference):
    """The two-basis change relative to TZ at each training pose and bond pair."""
    five, qz, tz, _ = reference
    data = extract(training, lock["jobs"][: lock["training_count"]], lock)
    absolute = {k: parts(v["five"], v["qz"]) for k, v in data.items()}
    fixed = parts(five, qz)
    delta = []
    for i in range(9):
        curve = []
        for r in lock["training_A"]:
            idx = lock["r_A"].index(r)
            curve.append(field(absolute, lock, "train", i, r) - fixed[i, idx] - tz[i, idx])
        delta.append(curve)
    return np.array(delta)


def fit(training, lock, reference):
    """Fit on exactly the first 180 configurations. No repeat or reserve enters the fit."""
    _, _, tz, weights = reference
    delta = mixed_differences(training, lock, reference)
    forecasts = {}
    for power in (6, 5):
        values = interpolate(lock["training_A"], delta, lock["r_A"], power)
        forecasts[str(power)] = project(tz + values, weights)
    return forecasts


def reserved(response, lock):
    return np.asarray([response[i, lock["r_A"].index(r)] for i, r in lock["reserved"]])


def predict(training, lock, reference):
    surfaces = fit(training, lock, reference)
    return report(
        schema="fchem.h2.stretch-basis-prediction.v1",
        numerical_only=True,
        post_reveal=True,
        writes_to_chemdb=False,
        lock=score.DIAGNOSTICS[plan.LOCK],
        terms=list(TERMS),
        laws=["J=0", *lock["T_K"]],
        reserved=lock["reserved"],
        predictions_K={k: reserved(v, lock).tolist() for k, v in surfaces.items()},
    )


def errors(predicted, actual, lock):
    check(
        predicted.shape == actual.shape == (18, 7, 3) and np.isfinite([predicted, actual]).all(),
        "invalid reserved comparison",
    )
    diff = predicted - actual
    floors = np.asarray([lock["shift_floor_K"]] + [lock["spin_floor_K"]] * 6)
    limit = np.maximum(floors[None, :, None], lock["fraction"] * abs(actual))
    within = abs(diff) <= limit
    return {
        "errors_K": diff.tolist(),
        "limit_K": limit.tolist(),
        "shift_hits": within[:, 0].sum(axis=0).tolist(),
        "rotation_hits": within[:, 1:].sum(axis=(0, 1)).tolist(),
        "misses": np.argwhere(~within).tolist(),
        "shift_within": bool(within[:, 0].all()),
        "rotation_within": bool(within[:, 1:].all()),
    }


def records(raw, lock, *, schema=plan.SCHEMA):
    def valid_recovery(count, digest):
        return type(count) is int and (
            (count == 0 and digest is None)
            or (
                count > 0
                and raw["previous_s"] > 0
                and isinstance(digest, str)
                and len(digest) == 64
                and all(c in "0123456789abcdef" for c in digest)
            )
        )

    legacy = schema == plan.SCHEMA and "recovered_five" not in raw
    first = 0 if legacy else raw["recovered_five"]
    check(
        raw["schema"] == schema
        and raw["colour"] == "Estimated"
        and raw["writes_to_chemdb"] is False
        and raw["admitted"] is False
        and raw["grants"] == []
        and raw["post_reveal"] is True
        and raw["numerical_only"] is True
        and raw["lock"] == lock.get("_digest", score.DIAGNOSTICS[plan.LOCK])
        and raw["pyscf"] == lock["pyscf"]
        and raw["workers"] == lock["workers"]
        and type(raw["previous_s"]) is int
        and valid_recovery(raw["recovered"], raw["previous_sha256"])
        and 0 <= raw["recovered"] < len(lock["jobs"])
        and (legacy or type(raw["incore_cc"]) is bool)
        and valid_recovery(first, raw.get("previous_five_sha256"))
        and first + raw["recovered"] <= len(lock["jobs"])
        and number(raw["elapsed_s"])
        and 0 <= raw["previous_s"] < raw["elapsed_s"] < lock["time_limit_s"],
        "changed electronic protocol",
    )
    data = extract(raw["rows"], lock["jobs"], lock)
    check(
        max(r["peak_MiB"] for r in raw["rows"]) == raw["peak_worker_MiB"]
        and max(r["wall_s"] for r in raw["rows"]) <= raw["elapsed_s"]
        and sum(r["wall_s"] for r in raw["rows"]) <= raw["elapsed_s"] * lock["workers"],
        "inconsistent response resources",
    )
    return data


def controls(data, lock, reference):
    five, qz, _, _ = reference
    tests = {"rigid": [], "repeat": []}
    for (tag, i, r, j, k), values in data.items():
        if tag not in tests:
            continue
        idx = lock["r_A"].index(r)
        old = {"five": five[i, idx], "qz": qz[i, idx]} if tag == "rigid" else data["train", i, r, j, k]
        error = {key: float(max(abs(values[key] - old[key]))) for key in old}
        tests[tag].append(
            {
                "i": i,
                "r_A": r,
                "errors_K": error,
                "within": max(error.values()) <= lock[tag + "_K"],
            }
        )
    return tests


def evaluate(blob):
    lock = plan.protocol()
    raw = read_json(blob)
    data = records(raw, lock)
    reference = inputs(lock)
    training = raw["rows"][: lock["training_count"]]
    prediction = score.load_diagnostic(plan.PRED)
    check(prediction == predict(training, lock, reference), "changed reserved predictions")
    five, qz, tz, weights = reference
    absolute = {k: parts(v["five"], v["qz"]) for k, v in data.items() if k[0] == "hold"}
    fixed = parts(five, qz)
    held = [field(absolute, lock, "hold", i, r) - fixed[i, lock["r_A"].index(r)] for i, r in lock["reserved"]]
    actual = project(np.asarray(held), weights)
    tests = controls(data, lock, reference)
    ok = all(len(group) == 3 and all(r["within"] for r in group) for group in tests.values())
    results = {
        k: errors(np.asarray(predicted), actual, lock) for k, predicted in prediction["predictions_K"].items()
    }
    old = errors(reserved(project(tz, weights), lock), actual, lock)
    integrate = ok and results["6"]["shift_within"]
    return report(
        schema="fchem.h2.stretch-basis-score.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        input_sha256=hashlib.sha256(blob).hexdigest(),
        lock=raw["lock"],
        prediction=score.DIAGNOSTICS[plan.PRED],
        controls=tests,
        numerics=ok,
        actual_K=actual.tolist(),
        prior=old,
        results=results,
        integrate=integrate,
        rotation=integrate and results["6"]["rotation_within"],
    )


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("input", type=Path)
    cli.add_argument("--predict", action="store_true", help="accept training rows only")
    args = cli.parse_args()
    try:
        blob = args.input.read_bytes()
        if args.predict:
            design = plan.protocol()
            output = predict(read_json(blob), design, inputs(design))
        else:
            output = evaluate(blob)
        print(json.dumps(output, indent=2, allow_nan=False))
    except (
        KeyError,
        IndexError,
        ValueError,
        TypeError,
        OSError,
        ArithmeticError,
    ) as exc:
        refusal(
            exc,
            "unsupported basis response",
            "Check the training subset, both ghost fragments and the fixed grid.",
        )

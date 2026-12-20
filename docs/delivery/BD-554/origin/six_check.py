"""Score the unseen counterpoise energy steps independently of the electronic solver."""

import hashlib
import json
import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import score
import six_zeta as plan
from study import check, number, read_json, refusal, report

BANDS = (2.95, 3.64, 5.50)


def interaction(row, lock):
    """Use total and reference separately as a second route to the interaction correlation."""
    fragments = row["hartree"]
    check(
        isinstance(fragments, list)
        and len(fragments) == 3
        and all(
            isinstance(state, list)
            and len(state) == 3
            and all(map(number, state))
            and state[0] < 0
            and state[1] < 0
            and abs(state[0] + state[1] - state[2]) < 1e-12
            for state in fragments
        ),
        "incomplete or inconsistent reference, correlation or total",
    )
    a, b, d = fragments
    k = lock["hartree_K"]
    values = [k * math.fsum([x, -y, -z]) for x, y, z in zip(d, a, b, strict=True)]
    check(abs(values[2] - values[0] - values[1]) < 1e-6, "failed counterpoise identity")
    _, i, _ = row["job"]
    left, right = lock["orientations"][i][:2]
    if left == right:
        check(max(abs(x - y) * k for x, y in zip(a, b, strict=True)) < 0.01, "symmetric ghost mismatch")
    return values


def records(raw, lock):
    check(
        raw["schema"] == "fchem.h2.six.v1"
        and raw["lock"] == score.DIAGNOSTICS[plan.LOCK]
        and raw["colour"] == "Estimated"
        and raw["admitted"] is False
        and raw["grants"] == []
        and raw["post_reveal"] is True
        and raw["numerical_only"] is True
        and raw["writes_to_chemdb"] is False
        and raw["wheel_sha256"] == lock["wheel_sha256"]
        and raw["pyscf"] == lock["pyscf"]
        and type(raw["workers"]) is int
        and raw["workers"] == lock["workers"]
        and number(raw["elapsed_s"])
        and type(raw["prior_charge_s"]) is int
        and 0 <= raw["prior_charge_s"] < lock["time_limit_s"]
        and 0 < raw["elapsed_s"] < lock["time_limit_s"] - raw["prior_charge_s"]
        and isinstance(raw["rows"], list)
        and len(raw["rows"]) == len(lock["jobs"]) == 270,
        "unmatched sixth-basis run",
    )
    values = {}
    for row, job in zip(raw["rows"], lock["jobs"], strict=True):
        check(
            row["job"] == job
            and type(row["job"][1]) is int
            and number(row["job"][2])
            and number(row["wall_s"])
            and 0 < row["wall_s"] <= raw["elapsed_s"]
            and number(row["peak_MiB"])
            and 0 < row["peak_MiB"] < lock["max_worker_MiB"]
            and tuple(job) not in values,
            "missing, duplicated or invalid sixth-basis record",
        )
        values[tuple(job)] = interaction(row, lock)
    return values


def controls(data, lock, five):
    rows = []
    limits = lock["limits"]
    for i, r in lock["controls"]:
        base = five[i, lock["r_A"].index(r)]
        old = data["five", i, r]
        direct = data["six", i, r]
        replay = max(abs(old[0] - base[0]), abs(old[2] - base[1]))
        repeat = max(abs(x - y) for x, y in zip(direct, data["repeat", i, r], strict=True))
        extended = data["wide6", i, r][1] - data["wide5", i, r][1]
        shift = extended - (direct[1] - old[1])
        rows.append(
            {
                "i": i,
                "r_A": r,
                "repeat_K": repeat,
                "replay_K": replay,
                "fit_K": shift,
                "within": bool(
                    repeat < limits["repeat_K"]
                    and replay < limits["replay_K"]
                    and abs(shift) < limits["fit_K"]
                ),
            }
        )
    return rows


def compare(prediction, actual, lock):
    err = np.asarray(prediction) - actual
    check(err.shape == actual.shape == (9, 26) and np.isfinite(err).all(), "incomplete angular comparison")
    limits = lock["limits"]
    within = abs(err) <= np.maximum(limits["absolute_K"], limits["relative"] * abs(actual))
    weights = np.asarray(lock["orientations"])[:, 3]
    mean = weights @ err
    radii = lock["r_A"]
    regions = []
    for j in range(len(BANDS) + 1):
        cols = np.searchsorted(BANDS, radii, side="right") == j
        values = err[:, cols]
        regions.append(
            {
                "count": values.size,
                "hits": int(within[:, cols].sum()),
                "signed_K": float(values.mean()),
                "MAE_K": float(abs(values).mean()),
                "max_K": float(abs(values).max()),
            }
        )
    return {
        "error_K": err.tolist(),
        "mean_K": mean.tolist(),
        "MAE_K": float(abs(err).mean()),
        "signed_K": float(err.mean()),
        "hits": int(within.sum()),
        "within": within.tolist(),
        "regions": regions,
        "well": all(abs(float(mean[radii.index(r)])) <= limits["well_mean_K"] for r in (3.15, 3.32, 3.48)),
    }


def assess(lock, checks, errors):
    primary = errors["primary"]
    decisions = {
        "numerics": len(checks) == 9 and all(row["within"] for row in checks),
        "poses": primary["hits"] >= lock["limits"]["min_hits"],
        "well": primary["well"],
        "improvement": primary["MAE_K"] < errors["zero"]["MAE_K"] / 2,
    }
    return {**decisions, "passed": all(decisions.values())}


def evaluate(blob):
    lock = plan.protocol()
    data = records(read_json(blob), lock)
    five = np.array([c["energies_K"] for c in score.load_diagnostic("H2.5z.json")["curves"]])
    six = np.array([[data["six", i, r] for r in lock["r_A"]] for i in range(9)])
    actual = six[:, :, 1] - (five[:, :, 1] - five[:, :, 0])
    checks = controls(data, lock, five)
    errors = {key: compare(pred, actual, lock) for key, pred in lock["predictions_K"].items()}
    tests = assess(lock, checks, errors)
    return report(
        schema="fchem.h2.six-score.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        lock=score.DIAGNOSTICS[plan.LOCK],
        input_sha256=hashlib.sha256(blob).hexdigest(),
        r_A=lock["r_A"],
        bands_A=list(BANDS),
        terms=["RHF", "MP2 correlation", "MP2"],
        interaction_K=six.tolist(),
        step_K=actual.tolist(),
        rhf_step_K=(six[:, :, 0] - five[:, :, 0]).tolist(),
        controls=checks,
        errors=errors,
        checks=tests,
        integrate=tests["numerics"],
    )


if __name__ == "__main__":
    try:
        check(len(sys.argv) == 2, "expected one sixth-basis data file")
        print(json.dumps(evaluate(Path(sys.argv[1]).read_bytes()), indent=2, allow_nan=False))
    except (ValueError, KeyError, TypeError, IndexError, ArithmeticError, RuntimeError, OSError) as exc:
        refusal(
            exc,
            "unresolved hydrogen step",
            "Inspect the forecast, fragment records, coordinates and controls.",
        )

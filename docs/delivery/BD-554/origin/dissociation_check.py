"""Test interaction energies before integrating. A failed gate returns the numerical findings alone."""

import argparse
import hashlib
import json
import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import asymptote as plan
import dissociation
import long_range_check as shell
import score
from study import check, number, read_json, refusal, report


def rows(raw, lock, *, prediction=False):
    jobs = lock["jobs"][: 9 * len(plan.TRAIN)] if prediction else lock["jobs"]
    check(
        isinstance(raw, dict)
        and raw["schema"] == "fchem.h2.dissociation.v1"
        and raw["lock"] == score.DIAGNOSTICS["H2.asymptote-lock.json"]
        and raw["post_reveal"] is True
        and raw["numerical_only"] is True
        and raw["colour"] == "Estimated"
        and raw["admitted"] is False
        and raw["grants"] == []
        and raw["writes_to_chemdb"] is False
        and all(type(raw[k]) is int for k in ("n_ao", "workers", "frozen_core_per_H"))
        and all(
            raw[k] == lock[k]
            for k in (
                "bond_A",
                "basis",
                "methods",
                "orientations",
                "n_ao",
                "workers",
                "pyscf",
                "tolerances",
                "repeat_tolerances",
                "frozen_core_per_H",
            )
        )
        and number(raw["elapsed_s"])
        and 0 < raw["elapsed_s"] < lock["time_limit_s"]
        and number(raw["peak_worker_MiB"])
        and 0 < raw["peak_worker_MiB"] < lock["max_worker_MiB"]
        and isinstance(raw["rows"], list)
        and len(raw["rows"]) in (len(jobs), len(lock["jobs"])),
        "incompatible dissociation record",
    )
    out = {}
    for rec, job in zip(raw["rows"][: len(jobs)], jobs, strict=True):
        energies = rec["energies_K"]
        check(
            rec["job"] == job
            and type(rec["job"][1]) is int
            and isinstance(energies, list)
            and len(energies) == 4
            and all(map(number, energies)),
            "invalid method, order, distance or energies",
        )
        out[tuple(job)] = np.array(energies)
    return out


def grid(data, radii, mode="direct"):
    return np.array([[data[mode, i, r] for r in radii] for i in range(9)])


def train(data, w):
    samples = grid(data, plan.TRAIN)[:, :, -1]
    coeff = plan.fit(samples, w)
    return coeff, plan.predict(coeff, plan.TEST)


def controls(data, w, lock):
    """Change just the correlation fitting, then the reference. All three calculations use TZ."""
    prior = score.load_diagnostic("H2.precision.json")
    fitted = np.array([[p[1] for p in row["energies_K"]] for row in prior["curves"]])
    check(
        prior["r_A"] == [plan.EDGE, *plan.TEST]
        and prior["basis"][1] == plan.BASIS
        and prior["bond_A"] == lock["bond_A"]
        and [r["orientation"] for r in prior["curves"]] == lock["orientations"]
        and [prior["tolerances"][k] for k in ("HF", "gradient", "CCSD", "amplitudes")] == lock["tolerances"],
        "unmatched reference",
    )
    effects = []
    for r in (plan.EDGE, plan.TEST[-1]):
        hybrid = grid(data, [r], "hybrid")[:, 0]
        direct = grid(data, [r])[:, 0]
        old = fitted[:, prior["r_A"].index(r)]
        check(np.max(abs(direct[:, 0] - hybrid[:, 0])) < lock["noise_K"], "changed reference orbitals")
        effects.append(
            {
                "r_A": r,
                "direct_K": (w @ direct).tolist(),
                "hybrid_K": (w @ hybrid).tolist(),
                "fitted_K": (w @ old).tolist(),
                "fit_correlation_K": (w @ (hybrid - direct)).tolist(),
                "fit_reference_K": (w @ (old - hybrid)).tolist(),
                "prior_composite_K": float(
                    w
                    @ np.array(score.load_diagnostic("H2.precision-score.json")["tighter_K"])[
                        :, prior["r_A"].index(r)
                    ]
                ),
            }
        )
    return effects


def compare(data, w, lock, forecast):
    direct = grid(data, plan.TEST)[:, :, -1]
    zero = grid(data, [plan.ZERO])[:, 0, -1]
    repeats = [
        float(vals[-1] - data["direct", i, r][-1]) for (kind, i, r), vals in data.items() if kind == "repeat"
    ]
    floor = max(max(abs(zero)), max(map(abs, repeats)))
    mean = w @ direct
    delta = forecast - direct
    errors = w @ delta
    passed = abs(delta) <= np.maximum(lock["pose_floor_K"], lock["pose_relative"] * abs(direct))
    angular = abs(errors) <= np.maximum(lock["mean_floor_K"], lock["mean_relative"] * abs(mean))
    gates = {
        "separated": bool(floor < lock["noise_K"]),
        "signal": bool(min(abs(mean)) > lock["min_signal_ratio"] * floor),
        "poses": bool(passed.all()),
        "means": bool(angular.all()),
    }
    return {
        "direct_K": direct.tolist(),
        "signed_K": delta.tolist(),
        "within": passed.tolist(),
        "count": int(passed.sum()),
        "mean_K": mean.tolist(),
        "mean_error_K": errors.tolist(),
        "mean_within": angular.tolist(),
        "separated_K": zero.tolist(),
        "repeat_change_K": repeats,
        "noise_K": float(floor),
        "gates": gates,
        "supported": all(gates.values()),
    }


def exterior(coeff, w, t, low=plan.EDGE, high=math.inf, order=32):
    """Change variable to x = edge/r. No subtraction of two nearly equal Boltzmann factors."""
    check(number(t) and t > 0 and plan.EDGE <= low < high, "invalid exterior interval")
    lo, hi = plan.EDGE / high, plan.EDGE / low
    u, weights = np.polynomial.legendre.leggauss(order)
    x = lo + (u + 1) * (hi - lo) / 2
    energy = plan.predict(coeff, plan.EDGE / x)
    terms = w @ (-np.expm1(-energy / t))
    return float(shell.FACTOR * plan.EDGE**3 * (hi - lo) / 2 * (weights @ (terms / x**4)))


def integrals(coeff, w, energy, edge, lock):
    # Match the original interpolation method to direct knots. Also apply the same interpolation
    # to the predicted knots so quadrature/interpolation error is visible separately.
    direct = shell.Shell(np.column_stack([edge, energy["direct_K"]]))
    knots = shell.Shell(plan.predict(coeff, shell.KNOTS))
    records = []
    for t in lock["T_K"]:
        estimate = exterior(coeff, w, t, high=plan.TEST[-1])
        actual = direct.integrate(t, w)
        difference = estimate - actual["classical"]
        records.append(
            {
                "T_K": t,
                "predicted": estimate,
                "direct": actual,
                "error": difference,
                "on_predicted_knots": knots.integrate(t, w)["classical"],
                "past_40": exterior(coeff, w, t, low=plan.TEST[-1]),
                "within": abs(difference) <= lock["B2_limit"],
            }
        )
    return records


def evaluate(blob, *, prediction=False):
    lock = dissociation.protocol()
    data = rows(read_json(blob), lock, prediction=prediction)
    w = np.asarray(lock["orientations"])[:, 3]
    coeff, forecast = train(data, w)
    result = report(
        schema="fchem.h2.asymptote-prediction.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        lock=score.DIAGNOSTICS["H2.asymptote-lock.json"],
        train_A=list(plan.TRAIN),
        test_A=list(plan.TEST),
        coefficients_K=coeff.tolist(),
        forecast_K=forecast.tolist(),
    )
    if prediction:
        return result
    energy = compare(data, w, lock, forecast)
    series = []
    if energy["supported"]:
        edge = grid(data, [plan.EDGE])[:, 0, -1]
        series = integrals(coeff, w, energy, edge, lock)
    result.update(
        schema="fchem.h2.asymptote-score.v1",
        input_sha256=hashlib.sha256(blob).hexdigest(),
        controls=controls(data, w, lock),
        energy=energy,
        B2_unit="cm3/mol",
        rows=series,
        usable=bool(series) and all(row["within"] for row in series),
    )
    return result


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("record", type=Path)
    cli.add_argument(
        "--predict", action="store_true", help="print predictions based only on the four training knots"
    )
    args = cli.parse_args()
    try:
        print(
            json.dumps(evaluate(args.record.read_bytes(), prediction=args.predict), allow_nan=False, indent=2)
        )
    except (OSError, KeyError, IndexError, ValueError, TypeError, ArithmeticError, RuntimeError) as exc:
        refusal(exc, "invalid dissociation comparison", "Review the full matched schedule, solver and units.")

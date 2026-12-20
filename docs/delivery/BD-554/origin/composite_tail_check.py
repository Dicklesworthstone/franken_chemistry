"""Evaluate the larger-basis prediction with unchanged dissociation gates."""

import argparse
import hashlib
import json
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import asymptote as plan
import composite_tail
import dissociation
import dissociation_check as direct
import score
from study import check, number, read_json, refusal, report


def combined(raw, lock, tz, *, prediction=False):
    n = 9 * len(plan.TRAIN)
    schedule = lock["jobs"][:n] if prediction else lock["jobs"]
    check(
        raw["schema"] == "fchem.h2.constrained-5z.v1"
        and raw["lock"] == score.DIAGNOSTICS["H2.asymptote-lock.json"]
        and raw["post_reveal"] is raw["numerical_only"] is True
        and raw["admitted"] is raw["writes_to_chemdb"] is False
        and raw["colour"] == "Estimated"
        and raw["grants"] == []
        and type(raw["frozen_core_per_H"]) is int
        and all(raw[k] == v for k, v in lock.items() if k != "jobs")
        and number(raw["elapsed_s"])
        and 0 < raw["elapsed_s"] < lock["time_limit_s"]
        and number(raw["peak_worker_MiB"])
        and 0 < raw["peak_worker_MiB"] < lock["max_worker_MiB"]
        and isinstance(raw["rows"], list)
        and len(raw["rows"]) in (len(lock["jobs"]), len(schedule)),
        "incompatible constrained calculation",
    )
    control = score.load_diagnostic("H2.charge.json")
    checks = {
        r: rec["energies_K"][1]
        for rec in control["rows"]
        for name, r, i in [rec["job"]]
        if name == "5Z" and i == 0
    }
    data = {}
    for job, row in zip(schedule, raw["rows"][: len(schedule)], strict=True):
        values = row["energies_K"]
        check(
            job == row["job"]
            and type(row["job"][1]) is int
            and isinstance(values, list)
            and len(values) == 2
            and all(map(number, values)),
            "unexpected constrained row",
        )
        kind, i, r = job
        if kind == "direct" and i == 0 and r in checks:
            check(abs(values[0] - checks[r]) < 2.5e-7, "changed 5Z RHF projection")
        key = tuple(job)
        increment = tz[key][3] - tz[key][1]
        data[key] = np.array([*values, values[1] + increment])
    return data


def evaluate(blob, *, prediction=False):
    lock = dissociation.protocol()
    tz = direct.rows(score.load_diagnostic("H2.direct.json"), lock, prediction=prediction)
    data = combined(read_json(blob), composite_tail.protocol(), tz, prediction=prediction)
    w = np.asarray(lock["orientations"])[:, 3]
    coeff, forecast = direct.train(data, w)
    result = report(
        schema="fchem.h2.constrained-prediction.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        source=score.DIAGNOSTICS["H2.direct.json"],
        lock=score.DIAGNOSTICS["H2.asymptote-lock.json"],
        train_A=list(plan.TRAIN),
        test_A=list(plan.TEST),
        coefficients_K=coeff.tolist(),
        forecast_K=forecast.tolist(),
    )
    if prediction:
        return result
    energy = direct.compare(data, w, lock, forecast)
    old = score.load_diagnostic("H2.tail-lock.json")
    previous = direct.compare(data, w, lock, np.array(old["predicted_K"]))
    baseline = score.load_diagnostic("H2.asymptote-score.json")
    check(
        baseline["usable"] is True
        and old["r_A"] == list(plan.TEST)
        and old["tolerance_K"] == lock["pose_floor_K"]
        and old["relative"] == lock["pose_relative"],
        "incompatible prior tolerance or energy",
    )
    rows = []
    if energy["supported"]:
        edge = direct.grid(data, [plan.EDGE])[:, 0, -1]
        rows = direct.integrals(coeff, w, energy, edge, lock)
        for row, other in zip(rows, baseline["rows"], strict=True):
            check(row["T_K"] == other["T_K"], "different comparison temperature")
            row["change_from_TZ"] = row["direct"]["classical"] - other["direct"]["classical"]
    result.update(
        schema="fchem.h2.constrained-score.v1",
        input_sha256=hashlib.sha256(blob).hexdigest(),
        old_forecast_count=previous["count"],
        energy=energy,
        rows=rows,
        B2_unit="cm3/mol",
        usable=bool(rows) and all(row["within"] for row in rows),
    )
    return result


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--predict", action="store_true")
    cli.add_argument("archive", type=Path)
    args = cli.parse_args()
    try:
        print(
            json.dumps(
                evaluate(args.archive.read_bytes(), prediction=args.predict), allow_nan=False, indent=2
            )
        )
    except (OSError, ValueError, KeyError, TypeError, IndexError, ArithmeticError) as exc:
        refusal(
            exc, "incomplete 5Z comparison", "Inspect the job order, solver controls and matched increments."
        )

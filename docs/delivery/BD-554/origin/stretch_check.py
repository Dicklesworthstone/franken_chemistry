"""Reconstruct counterpoise energies, average independent stretches and score reserved poses."""

import argparse
import hashlib
import json
import sys
from pathlib import Path

import numpy as np
from scipy.interpolate import PchipInterpolator

sys.path.insert(0, str(Path(__file__).resolve().parent))
import score
import stretch_bond as bond
import stretch_lock as plan
import well_predict
from study import check, number, read_json, refusal, report


def validate(row, job, lock):
    check(
        isinstance(row, dict)
        and row["job"] == job
        and all(type(a) is type(b) for a, b in zip(row["job"], job, strict=True))
        and number(row["peak_MiB"])
        and 0 < row["peak_MiB"] < lock["max_worker_MiB"]
        and number(row["wall_s"])
        and 0 < row["wall_s"] < lock["time_limit_s"],
        "invalid calculation index or budget",
    )
    e = row["hartree"]
    if job[0] == "isolated":
        check(isinstance(e, list) and len(e) == 1 and number(e[0]) and e[0] < 0, "invalid isolated energy")
        return e[0]
    check(
        isinstance(e, list)
        and len(e) == 3
        and all(isinstance(v, list) and len(v) == 4 and all(map(number, v)) for v in e),
        "missing pair or fragment energies",
    )
    left, right, pair = np.asarray(e)
    check(left[2] == left[3] and right[2] == right[3], "unexpected two-electron triples")
    grid, i, _, _, j, k = job
    a, b, _, _ = lock["coarse" if grid == "repeat" else grid][i]
    if a == b and j == k:
        check(max(abs(left - right)) * lock["hartree_K"] < 0.01, "inequivalent symmetric fragments")
    return (pair - left - right) * lock["hartree_K"]


def records(raw, lock):
    check(
        raw["schema"] == "fchem.h2.stretch.v1"
        and raw["colour"] == "Estimated"
        and raw["post_reveal"] is True
        and raw["numerical_only"] is True
        and raw["admitted"] is False
        and raw["writes_to_chemdb"] is False
        and raw["grants"] == []
        and raw["lock"] == score.DIAGNOSTICS["H2.stretch-lock.json"]
        and raw["pyscf"] == lock["pyscf"]
        and raw["workers"] == lock["workers"]
        and type(raw["previous_s"]) is int
        and number(raw["elapsed_s"])
        and 0 <= raw["previous_s"] < raw["elapsed_s"] < lock["time_limit_s"],
        "inconsistent bond protocol",
    )
    rows = raw["isolated"] + raw["pairs"]
    check(
        max(row["peak_MiB"] for row in rows) == raw["peak_worker_MiB"]
        and max(row["wall_s"] for row in rows) <= raw["elapsed_s"] - raw["previous_s"],
        "inconsistent execution metadata",
    )
    monomer = [
        validate(row, ["isolated", r], lock) for row, r in zip(raw["isolated"], lock["bond_A"], strict=True)
    ]
    state = bond.analyze(lock, monomer)
    check(state == raw["bond"], "changed vibrational state or quadrature")
    data = {tuple(job): validate(row, job, lock) for row, job in zip(raw["pairs"], lock["jobs"], strict=True)}
    return state, data


def average(data, lock, rules, grid, i, r, order):
    """Use the triangular shortcut only at orientations equivalent under molecular exchange."""
    w = rules[str(order)]["weight"]
    a, b, _, _ = lock[grid][i]
    total = np.zeros(4)
    for j, u in enumerate(w):
        for k, v in enumerate(w):
            l1, l2 = (k, j) if a == b and j > k else (j, k)
            total += u * v * data[grid, i, r, order, l1, l2]
    return total


def surfaces(data, lock, state, grid="coarse", radii=plan.R):
    return {
        label: np.asarray(
            [
                [average(data, lock, state["rules"], grid, i, r, n) for r in radii]
                for i in range(len(lock[grid]))
            ]
        )
        for n, label in enumerate(("rigid", "equilibrium", "averaged"))
    }


def training_jobs(lock):
    return [job for job in lock["jobs"] if job[0] == "coarse" and job[2] in plan.R and job[3] <= 2]


def predict(training, lock):
    """This input schema contains only the isolated curve and the 9 by 26 training geometries."""
    check(set(training) == {"isolated", "pairs"}, "unexpected prediction input")
    state = bond.analyze(
        lock,
        [
            validate(row, ["isolated", r], lock)
            for row, r in zip(training["isolated"], lock["bond_A"], strict=True)
        ],
    )
    data = {
        tuple(job): validate(row, job, lock)
        for row, job in zip(training["pairs"], training_jobs(lock), strict=True)
    }
    u = surfaces(data, lock, state)
    delta = u["averaged"][:, :, 3] - u["rigid"][:, :, 3]
    angles = well_predict.angles(
        {"orientations": lock["coarse"], "fine": lock["fine"]}, delta[:, plan.R.index(3.32)]
    )
    return report(
        schema="fchem.h2.stretch-prediction.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        lock=score.DIAGNOSTICS["H2.stretch-lock.json"],
        changes_K=delta.tolist(),
        extra_K=PchipInterpolator(plan.R, delta, axis=1)(plan.EXTRA).tolist(),
        fine_K=angles["predicted_K"]["harmonics"],
    )


def compare(predicted, actual, lock):
    diff = np.asarray(predicted) - actual
    limit = np.maximum(lock["surrogate_floor_K"], lock["surrogate_fraction"] * abs(actual))
    bad = np.argwhere(abs(diff) > limit)
    return {
        "actual_K": actual.tolist(),
        "signed_K": diff.tolist(),
        "limit_K": limit.tolist(),
        "max_K": float(abs(diff).max()),
        "count": diff.size,
        "hits": diff.size - len(bad),
        "misses": bad.tolist(),
    }


def convergence(data, lock, state):
    checks = []
    for r in plan.CONTROL:
        for i in (0, 4, 8):

            def energy(n, i=i, r=r):
                return float(average(data, lock, state["rules"], "coarse", i, r, n)[3])

            rigid = energy(0)
            for low in (2, 3) if r == 3.32 else (2,):
                hi = energy(low + 1)
                diff = energy(low) - hi
                limit = max(
                    lock["quad_floor_K"], lock["quad_energy"] * abs(hi), lock["quad_shift"] * abs(hi - rigid)
                )
                checks.append(
                    {
                        "i": i,
                        "r_A": r,
                        "lower_order": low,
                        "higher_K": hi,
                        "error_K": diff,
                        "limit_K": limit,
                        "within": abs(diff) <= limit,
                    }
                )
    return checks


def replay(lock, data, samples, radial, fine):
    old = plan.parent.prior()[0]
    prev = score.load_diagnostic("H2.well.json")
    prior_fine = np.asarray([row["energies_K"] for row in prev["rows"] if row["job"][0] == "fine_tz"])
    check(
        lock["rigid_sha256"] == score.load_diagnostic("H2.correlation.json")["input_sha256"]
        and len(prior_fine) == len(lock["fine"]),
        "changed rigid controls",
    )
    errors = [
        samples["rigid"] - np.array([row["energies_K"] for row in old["curves"]]),
        radial["rigid"] - np.array([row["reserved_K"] for row in old["curves"]]),
        fine["rigid"][:, 0] - prior_fine,
    ]
    strict = np.array(
        [
            data["repeat", i, r, 2, 0, 1] - data["coarse", i, r, 2, 0, 1]
            for r in plan.parent.PROBE
            for i in (0, 4, 8)
        ]
    )
    return max(float(np.max(abs(e))) for e in errors), float(np.max(abs(strict)))


def evaluate(blob):
    raw = read_json(blob)
    lock = bond.protocol()
    state, data = records(raw, lock)
    sample = surfaces(data, lock, state)
    radial = surfaces(data, lock, state, radii=plan.EXTRA)
    fine = surfaces(data, lock, state, "fine", [3.32])
    prediction = score.load_diagnostic("H2.stretch-prediction.json")
    check(
        prediction
        == predict({"isolated": raw["isolated"], "pairs": raw["pairs"][: len(training_jobs(lock))]}, lock),
        "inconsistent training data or prediction",
    )
    old, strict = replay(lock, data, sample, radial, fine)
    tests = convergence(data, lock, state)
    supported = old <= lock["replay_K"] and strict <= lock["repeat_K"] and all(x["within"] for x in tests)
    return report(
        schema="fchem.h2.stretch-score.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        input_sha256=hashlib.sha256(blob).hexdigest(),
        lock=raw["lock"],
        prediction=score.DIAGNOSTICS["H2.stretch-prediction.json"],
        bond=state,
        replay_K=old,
        repeat_K=strict,
        quadrature=tests,
        integrate=supported,
        radial=compare(prediction["extra_K"], radial["averaged"][:, :, 3] - radial["rigid"][:, :, 3], lock),
        angular=compare(prediction["fine_K"], fine["averaged"][:, 0, 3] - fine["rigid"][:, 0, 3], lock),
        CCSD_T_K={k: v[:, :, 3].tolist() for k, v in sample.items()},
        MP2_K={k: v[:, :, 1].tolist() for k, v in sample.items()},
    )


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("input", type=Path)
    cli.add_argument("--predict", action="store_true", help="use only ordered training records")
    args = cli.parse_args()
    try:
        blob = args.input.read_bytes()
        result = predict(read_json(blob), bond.protocol()) if args.predict else evaluate(blob)
        print(json.dumps(result, indent=2, allow_nan=False))
    except (KeyError, IndexError, ValueError, OSError, TypeError, ArithmeticError) as exc:
        refusal(
            exc, "invalid bond result", "Check all monomer and dimer jobs, both ghosts and the locked grid."
        )

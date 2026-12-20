"""Test canonical count response against independent confined grand-canonical samples."""

import json
import math
import sys
from pathlib import Path

import numpy as np
from scipy.optimize import brentq
from scipy.special import softmax

sys.path.insert(0, str(Path(__file__).resolve().parent))
import populations
import windows
from study import check, number

LIMIT = 0.02


def rows(sample, header):
    check(
        isinstance(sample, dict)
        and isinstance(sample.get("rows"), list)
        and json.dumps({k: v for k, v in sample.items() if k != "rows"}, sort_keys=True)
        == json.dumps(header, sort_keys=True),
        "wrong interaction, activity or schedule",
    )
    return sample["rows"]


def moments(row, job):
    """Retain every sweep including repeated states. Check the count ledger across blocks."""
    check(
        type(row["seed"]) is int and row["seed"] == job["seed"] and len(row["records"]) == job["blocks"],
        "wrong grand ensemble seed or blocks",
    )
    lo, hi = job["lower"], job["upper"]
    support = np.arange(lo, hi + 1)
    last = None
    out = []
    for rec in row["records"]:
        start, end = rec["start"], rec["end"]
        counts = rec["counts"]
        moves = [rec[k] for k in ("added", "removed", "moved")]
        check(
            isinstance(counts, list)
            and len(counts) == len(support)
            and all(type(i) is int and i >= 0 for i in [start, end, *moves, *counts])
            and sum(counts) == job["steps"]
            and lo <= start <= hi
            and lo <= end <= hi
            and (last is None or last == start)
            and counts[end - lo] > 0
            and sum(moves) <= job["steps"] * job["proposals"]
            and start + moves[0] - moves[1] == end
            and number(rec["mean_U_K"])
            and number(rec["drift_K"])
            and 0 <= rec["drift_K"] <= 1e-5,
            "inconsistent grand ensemble ledger",
        )
        last = end
        out.append(
            [support @ counts / job["steps"], support**2 @ counts / job["steps"], rec["mean_U_K"], *moves]
        )
    return np.asarray(out)


def conditional(logw, energy, n, target):
    """Log activity shift required to reproduce target mean N, with the branch held fixed."""
    check(
        n[0] < target < n[-1], "mean pinned to branch wall", "Obtain mobile trajectories inside both walls."
    )

    def mismatch(delta):
        return float(softmax(logw + n * delta) @ n - target)

    shift = brentq(mismatch, -30, 30, xtol=1e-13)
    p = softmax(logw)
    return np.array([shift, p @ n, p @ energy])


def branch(means, obs, job):
    n = np.arange(job["lower"], job["upper"] + 1)
    t = math.log(job["activity"] / windows.PARAMS["activity"])
    logw = populations.weights(means)[n] + n * t
    result = conditional(logw, means[n, 2], n, obs[0])
    # Same convention throughout: canonical prediction minus independent simulation.
    # The first entry is the required shift, so its sign follows observed minus predicted N.
    result[1:] -= obs[[0, 2]]
    return result


def omissions(blocks):
    return (blocks.sum(axis=0) - blocks) / (len(blocks) - 1)


def jackknife(values):
    return np.std(values, axis=0) * math.sqrt(len(values) - 1)


def residual(delta, se):
    return {
        "delta_mu_over_kT": float(delta),
        "SE": float(se),
        "within": bool(abs(delta) <= LIMIT),
        "beyond_3SE": bool(abs(delta) > 3 * se),
    }


def compare(x, sample, jobs):
    """Paired canonical block deletions across branches, independent grand runs per branch."""
    by_seed = np.array([moments(row, job) for row, job in zip(sample, jobs, strict=True)])
    check(
        len(jobs) == 4
        and all(j["activity"] == jobs[0]["activity"] for j in jobs)
        and jobs[0]["upper"] + 1 == jobs[2]["lower"],
        "inconsistent branch pair",
    )
    blocks = x.reshape(len(x), -1, x.shape[-1]).transpose(1, 0, 2)
    canonical = blocks.mean(axis=0)
    result = {"activity_A3_inv": jobs[0]["activity"], "absolute_limit": LIMIT}
    shifts, canonical_reps, grand_errors = [], [], []
    for i, name in ((0, "gas"), (2, "dense")):
        job = jobs[i]
        pair = by_seed[i : i + 2]
        grand = pair.reshape(-1, pair.shape[-1])
        obs = grand.mean(axis=0)
        diff = branch(canonical, obs, job)
        creps = np.array([branch(m, obs, job) for m in omissions(blocks)])
        greps = np.array([branch(canonical, m, job) for m in omissions(grand)])
        se = np.hypot(jackknife(creps), jackknife(greps))
        shifts.append(diff[0])
        canonical_reps.append(creps[:, 0])
        grand_errors.append(jackknife(greps)[0])
        diagnostics = []
        for run in pair:
            m = run.mean(axis=0)
            variance = float(m[1] - m[0] ** 2)
            tau = job["steps"] * float(run[:, 0].var(ddof=1)) / variance if variance > 0 else None
            diagnostics.append(
                {
                    "mean_N": float(m[0]),
                    "variance_N": variance,
                    "added": int(run[:, 3].sum()),
                    "removed": int(run[:, 4].sum()),
                    "moved": int(run[:, 5].sum()),
                    "count_variance_inflation": tau,
                    "mobile": bool(variance > 0 and m[3] > 0 and m[4] > 0),
                }
            )
        result[name] = dict(
            **residual(diff[0], se[0]),
            grand_N=float(obs[0]),
            canonical_N=float(obs[0] + diff[1]),
            SE_difference_N=float(se[1]),
            grand_U_K=float(obs[2]),
            canonical_U_K=float(obs[2] + diff[2]),
            SE_difference_U_K=float(se[2]),
            seeds=diagnostics,
            seed_shifts=[float(branch(canonical, s.mean(axis=0), job)[0]) for s in pair],
            time_half_shifts=[
                float(branch(canonical, s.mean(axis=(0, 1)), job)[0]) for s in np.split(pair, 2, axis=1)
            ],
        )
    # Both branches use the same canonical windows. Never add those errors as independent.
    gap_se = math.hypot(jackknife(canonical_reps[0] - canonical_reps[1]), *grand_errors)
    result["gas_minus_dense"] = residual(shifts[0] - shifts[1], gap_se)
    result["mobile"] = all(s["mobile"] for name in ("gas", "dense") for s in result[name]["seeds"])
    return result

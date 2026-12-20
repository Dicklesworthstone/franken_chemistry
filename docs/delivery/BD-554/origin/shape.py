"""Retrospective sensitivity of the finite transition width to time, starts and reweighting."""

import json
import math
import sys
from pathlib import Path

import numpy as np
from scipy.constants import R

sys.path.insert(0, str(Path(__file__).resolve().parent))
import bridge
import crossing_check as exchange
import drift
import grand_check as gc
import score
from study import check, refusal, report

FIELDS = ("lower_J_mol", "midpoint_J_mol", "upper_J_mol", "width_J_mol")


def endpoints(hist, split, temperature):
    """Use a common zero of chemical potential at the imposed activity for both runs."""
    endpoints = [
        R * temperature * exchange.shift_for_probability(hist, target, split) for target in (0.1, 0.5, 0.9)
    ]
    return np.array([*endpoints, endpoints[-1] - endpoints[0]])


def fields(x):
    return dict(zip(FIELDS, x.tolist(), strict=True))


def paired(differences):
    return {
        "units": len(differences),
        "mean": fields(differences.mean(axis=0)),
        "se": fields(differences.std(axis=0, ddof=1) / math.sqrt(len(differences))),
    }


def sensitivity(hist, split, temperature):
    streams, blocks, support = hist.shape
    check(
        streams >= 4
        and streams % 2 == blocks % 2 == 0
        and blocks >= 2
        and np.isfinite(hist).all()
        and np.all(hist >= 0),
        "invalid paired streams",
    )

    def estimate(h):
        return endpoints(h, split, temperature)

    # A single phase per half cannot support a finite inverse. Never drop that half.
    half = hist.reshape(streams, 2, blocks // 2, support).sum(axis=2)
    halves = np.array([[estimate(early), estimate(late)] for early, late in half])
    time = halves[:, 1] - halves[:, 0]
    totals = hist.sum(axis=1)
    individual = np.array([estimate(row) for row in totals])
    starts = individual[1::2] - individual[::2]
    start_halves = halves[1::2] - halves[::2]
    reps = np.array([estimate(h) for h in exchange.deletions(totals)])
    se = gc.jackknife(reps)
    check(np.all(se > 0), "degenerate endpoint uncertainty")
    corr = float(np.corrcoef(reps[:, 0], reps[:, 2])[0, 1])
    return {
        "estimate": fields(estimate(totals.sum(axis=0))),
        "se": fields(se),
        "late_minus_early": paired(time),
        "liquid_minus_vapor_start": paired(starts),
        "width_by_start_pair_J_mol": starts[:, 3].tolist(),
        "start_by_half": [paired(start_halves[:, i]) for i in (0, 1)],
        "start_width_by_half_J_mol": start_halves[:, :, 3].tolist(),
        "start_interaction_late_minus_early": paired(start_halves[:, 1] - start_halves[:, 0]),
        "endpoint_correlation": corr,
        "independence_width_se_J_mol": math.hypot(se[0], se[2]),
        "by_stream": [fields(r) for r in individual],
        "leave_stream_range": [fields(reps.min(axis=0)), fields(reps.max(axis=0))],
    }


def sample(header, lock, name):
    design = header["crossing"]
    core = design["vapor"], design["liquid"]
    rows = gc.rows(score.load_diagnostic(name), header)
    jobs = header["jobs"]
    split = lock["split_after"]
    check(all(j["initial"] == core[i % 2] for i, j in enumerate(jobs)), "incompatible start pairs")
    checked = [exchange.validate_stream(r, j, design, split, core) for r, j in zip(rows, jobs, strict=True)]
    check(all(exchange.coverage([s for _, s in checked]).values()), "inadequate crossing support")
    hist = np.stack([w[:, 0] for w, _ in checked])
    return {
        **sensitivity(hist, split, jobs[0]["temperature"]),
        "seed_parity_by_pair": [
            [j["seed"] % 2, k["seed"] % 2] for j, k in zip(jobs[::2], jobs[1::2], strict=True)
        ],
    }


def diagnose():
    a, _, a_lock = bridge.protocol()
    b, _, b_lock = drift.protocol()
    first = score.load_diagnostic("bridge-score.json")
    second = score.load_diagnostic("drift-score.json")
    check(
        first["resolved"]
        and second["coverage"]
        and first["input_sha256"] == score.DIAGNOSTICS["N2.bridge.json"]
        and second["input_sha256"] == score.DIAGNOSTICS["N2.drift.json"]
        and first["lock_sha256"] == a["lock_sha256"]
        and second["lock_sha256"] == b["lock_sha256"]
        and all(a_lock[k] == b_lock[k] for k in ("interaction", "cutoff_A", "split_after", "crossing"))
        and all(
            j[k] == a["jobs"][0][k]
            for j in a["jobs"] + b["jobs"]
            for k in ("temperature", "activity", "length", "lower", "upper", "proposals")
        )
        and len({j["seed"] for j in a["jobs"] + b["jobs"]}) == 18,
        "changed nitrogen comparison",
    )
    old, new = sample(a, a_lock, "N2.bridge.json"), sample(b, b_lock, "N2.drift.json")
    return report(
        schema="fchem.n2.shape.v1",
        post_reveal=True,
        exploratory=True,
        numerical_only=True,
        finite_boxes_only=True,
        writes_to_chemdb=False,
        inputs={k: score.DIAGNOSTICS[k] for k in ("bridge-score.json", "drift-score.json")},
        relaxation_resolved=second["resolved"],
        time_outcome=second["time"]["outcome"],
        start_outcome=second["start"]["outcome"],
        bridge=old,
        drift=new,
        change={k: new["estimate"][k] - old["estimate"][k] for k in FIELDS},
        change_se={k: math.hypot(new["se"][k], old["se"][k]) for k in FIELDS},
    )


if __name__ == "__main__":
    try:
        print(json.dumps(diagnose(), allow_nan=False, indent=2))
    except (OSError, ArithmeticError, TypeError, KeyError, IndexError, ValueError, RuntimeError) as exc:
        refusal(exc, "invalid width comparison", "Check the exchange streams and phase coverage per half.")

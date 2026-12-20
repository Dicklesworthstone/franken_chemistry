"""Score the independent nitrogen time test with streams as the error unit."""

import json
import math
import sys
from itertools import product
from pathlib import Path

import numpy as np
from scipy.stats import t

sys.path.insert(0, str(Path(__file__).resolve().parent))
import crossing_check as exchange
import drift
import grand_check as gc
import score
from study import check, refusal, report


def classify(mean, se, half_width, goal):
    if not 0 < se <= goal["se_goal"]:
        return "inconclusive"
    if abs(mean) > half_width:
        return "shift"
    if abs(mean) + half_width < goal["margin"]:
        return "bounded"
    return "inconclusive"


def paired(values, goal):
    """Equal weight per independent pair. Include all ties in the two-sided swap test."""
    x = np.asarray(values, dtype=float)
    n = len(x)
    check(x.shape == (n,) and 2 <= n <= 12 and np.isfinite(x).all(), "invalid relaxation pairs")
    mean = float(x.mean())
    se = 0.0 if np.ptp(x) == 0 else float(x.std(ddof=1) / math.sqrt(n))
    width = se * float(t.ppf(1 - goal["two_sided_alpha"] / 2, n - 1))
    swaps = np.array(list(product((-1, 1), repeat=n))) @ x
    return {
        "differences": x.tolist(),
        "mean": mean,
        "se": se,
        "interval": [mean - width, mean + width],
        "positive": int(np.sum(x > 0)),
        "as_extreme": int(np.sum(abs(swaps) >= abs(x.sum()) - 1e-12)),
        "assignments": len(swaps),
        "outcome": classify(mean, se, width, goal),
    }


def analyze(hist, split, goal):
    """Keep equal-stream paired differences separate from ratios of pooled sums."""
    n, blocks, counts = hist.shape
    check(
        (n, blocks) == (12, 28) and 0 <= split < counts - 1 and np.isfinite(hist).all() and np.all(hist >= 0),
        "invalid relaxation weights",
    )
    half = hist.reshape(n, 2, blocks // 2, counts).sum(axis=2)
    if np.any(half[:, :, : split + 1].sum(axis=2) <= 0) or np.any(half[:, :, split + 1 :].sum(axis=2) <= 0):
        return None

    def odds(h):
        return exchange.log_ratio(h, split)

    by_time = [[odds(a), odds(b)] for a, b in half]
    totals = hist.sum(axis=1)
    streams = np.array([odds(w) for w in totals])
    time = paired([b - a for a, b in by_time], goal)
    start = paired(streams[1::2] - streams[::2], goal)
    retained = exchange.deletions(totals)
    pooled = totals.sum(axis=0)
    # Descriptive only. The primary test has no pooling across streams or pilots.
    return {
        "time": time,
        "start": start,
        "by_half": by_time,
        "by_stream": streams.tolist(),
        "pooled_log_ratio": odds(pooled),
        "pooled_stream_se": float(gc.jackknife([odds(w) for w in retained])),
        "pooled_liquid_probability": float(pooled[split + 1 :].sum() / pooled.sum()),
        "pooled_by_time": [odds(w) for w in half.sum(axis=0)],
        "pooled_by_start": [odds(totals[i::2].sum(axis=0)) for i in (0, 1)],
    }


def compare(sample, header, lock):
    rows = gc.rows(sample, header)
    jobs = header["jobs"]
    goal, split = lock["goal"], lock["split_after"]
    design = header["crossing"]
    core = design["vapor"], design["liquid"]
    check(
        len(rows) == len(jobs) == 12
        and jobs == lock["jobs"]
        and design == lock["crossing"]
        and all(j["initial"] == core[i % 2] for i, j in enumerate(jobs)),
        "mismatched paired starts",
    )
    checked = [
        exchange.validate_stream(row, job, design, split, core) for row, job in zip(rows, jobs, strict=True)
    ]
    streams = [summary for _, summary in checked]
    observations = sum(sum(r["visits"]) for r in streams)
    check(observations == lock["budget"]["production"], "incomplete drift sample")
    enough = all(
        s["round_trips"] >= goal["minimum_trips"] and s["min_core_visits"] >= goal["minimum_visits"]
        for s in streams
    )
    summary = analyze(np.stack([w[:, 0] for w, _ in checked]), split, goal) if enough else None
    result = report(
        schema="fchem.n2.drift-score.v1",
        numerical_only=True,
        post_reveal=True,
        finite_boxes_only=True,
        writes_to_chemdb=False,
        lock_sha256=header["lock_sha256"],
        streams=streams,
        production_sweeps=observations,
        round_trips=sum(s["round_trips"] for s in streams),
        coverage=summary is not None,
    )
    if summary is not None:
        result.update(summary)
    result["resolved"] = summary is not None and all(
        summary[k]["outcome"] != "inconclusive" for k in ("time", "start")
    )
    if not result["resolved"]:
        result.update(
            refusal="FCHEM-RUNG-OUT-OF-DOMAIN",
            cause="ambiguous or imprecise contrast" if summary else "inadequate interphase support",
            fix="Design an independent test with more precise time and starting-state contrasts.",
        )
    return result


def diagnose():
    header, _, lock = drift.protocol()
    return {
        **compare(score.load_diagnostic("N2.drift.json"), header, lock),
        "input_sha256": score.DIAGNOSTICS["N2.drift.json"],
    }


if __name__ == "__main__":
    try:
        print(json.dumps(diagnose(), allow_nan=False, indent=2))
    except (OSError, ArithmeticError, TypeError, KeyError, IndexError, ValueError, RuntimeError) as exc:
        refusal(exc, "invalid drift record", "Restore the frozen design and complete stream ledgers.")

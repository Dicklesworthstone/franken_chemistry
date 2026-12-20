"""Post hoc angular reconstruction from the three sampled polar pairs at a right-angle twist."""

import json
import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import score
import triple
import triple_check
from study import check, number, refusal, report


def reconstruct(rows, orientations):
    """Fit offsets on the three anchors only. Average the pooled offset with polar weights."""
    groups = {}
    weights = {}
    for i, (a, b, phi, w) in enumerate(orientations, start=1):
        check(number(w) and w > 0, "invalid quadrature weight")
        groups.setdefault((a, b), {})[phi] = i
        weights[i] = w
    angles = (math.pi / 6, math.pi / 2, 5 * math.pi / 6)
    check(
        len(groups) == 3
        and len(weights) == 9
        and abs(math.fsum(weights.values()) - 1) < 1e-12
        and all(set(group) == set(angles) for group in groups.values()),
        "incomplete angular rule",
    )
    well = {x["pose"]: x for x in rows}
    check(
        len(rows) == 9
        and well.keys() == weights.keys()
        and all(type(x["pose"]) is int and x["r_A"] == 3.32 for x in rows),
        "need all nine well poses exactly once",
    )
    # The signed quantity being predicted is the correction to the small-basis estimate.
    anchors = {}
    for group in groups.values():
        anchor = well[group[math.pi / 2]]
        for i in group.values():
            anchors[i] = anchor["actual_K"] - anchor["forecast_K"]
    pooled = math.fsum(weights[i] * anchors[i] for i in weights)
    predictions = []
    for i, w in weights.items():
        x = well[i]
        predictions.append(
            {
                **x,
                "weight": w,
                "anchor": orientations[i - 1][2] == math.pi / 2,
                "pooled_K": x["forecast_K"] + pooled,
                "polar_K": x["forecast_K"] + anchors[i],
            }
        )
    return predictions, [list(g.values()) for g in groups.values()]


def analyze(sample, orientations):
    rows, groups = reconstruct(sample, orientations)
    # Variance after removing the common mean of the nine direct discrepancies.
    by_pose = {row["pose"]: row for row in rows}
    shift = {i: x["actual_K"] - x["forecast_K"] for i, x in by_pose.items()}
    w = {i: x["weight"] for i, x in by_pose.items()}

    def average(group):
        return math.fsum(w[i] * shift[i] for i in group) / math.fsum(w[i] for i in group)

    mean = average(w)
    centers = {i: average(group) for group in groups for i in group}
    between = math.fsum(w[i] * (centers[i] - mean) ** 2 for i in w)
    within = math.fsum(w[i] * (shift[i] - centers[i]) ** 2 for i in w)
    other = [x for x in rows if not x["anchor"]]
    comparison = {}
    temperatures = score.load_diagnostic("H2.excitation-lock.json")["T_K"]
    for method in ("forecast_K", "pooled_K", "polar_K"):
        errors = [abs(x[method] - x["actual_K"]) for x in other]
        shell = triple_check.shell(
            [{**x, "forecast_K": x[method]} for x in rows], orientations, temperatures
        )
        comparison[method] = {
            "six_MAE_K": math.fsum(errors) / len(other),
            "six_max_K": max(errors),
            "mean_error_K": math.fsum(x["weight"] * (x[method] - x["actual_K"]) for x in rows),
            "classical_cm3_mol_A": [
                {"T_K": x["T_K"], "estimate": x["using_DZ"], "direct": x["using_TZ"]} for x in shell
            ],
        }
    return report(
        schema="fchem.h2.twist.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        source_sha256=score.DIAGNOSTICS[triple.SCORE],
        scope="Exposed poses at 3.32 A only. No radial integral or held-out test.",
        between_K2=between,
        within_K2=within,
        rows=[
            {k: x[k] for k in ("pose", "anchor", "forecast_K", "pooled_K", "polar_K", "actual_K")}
            for x in rows
        ],
        methods=comparison,
    )


def evaluate():
    result = triple_check.archived()
    check(result["usable"], "unresolved larger-basis controls")
    rows = [row for row in result["comparison"]["rows"] if row["r_A"] == 3.32]
    return analyze(rows, triple.protocol()["orientations"])


if __name__ == "__main__":
    try:
        print(json.dumps(evaluate(), indent=2, allow_nan=False))
    except (ValueError, RuntimeError, TypeError, KeyError, IndexError, ArithmeticError, OSError) as exc:
        refusal(
            exc,
            "cannot reconstruct twist dependence",
            "Check the nine well orientations and both CI grids.",
        )

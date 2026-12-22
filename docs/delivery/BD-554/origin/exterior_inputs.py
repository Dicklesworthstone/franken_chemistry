"""Post-reveal sensitivity of the original error. No rescoring, refitting or new electronic jobs."""

import math
import sys
from collections import defaultdict
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import exterior
import exterior_check
import score
import tilt
from study import check, refusal, report

ARCHIVE = "H2.exterior-inputs.json"


def coefficients(i, r):
    """Derivative of the prediction times r^6 with respect to each *distinct* old input."""
    check(i in range(9) and r in exterior.EXTERIOR + exterior.ENDPOINTS, "unsupported forecast")
    edge, pivot = (2.7 if r <= 2.7 else 4.55), 3 * (i // 3) + 1
    check((i, r) != (pivot, edge), "known pivots cancel from prediction minus direct")
    terms = {(pivot, edge): edge**6}
    if i != pivot:
        terms.update({(i, 3.32): 3.32**6, (pivot, 3.32): -(3.32**6)})
    return terms


def sensitivity(shell, plan, dz):
    r = shell["r_A"]
    old = plan["limits"]["old_noise_K"]
    bound = plan["limits"]["mean_K_A6"]
    weights = [o[3] for o in plan["orientations"]]
    terms = defaultdict(float)
    fresh = 0.0
    rows = []
    for row in shell["rows"]:
        if not row["new"]:
            check(row["D_K"] == row["forecast_K"] and row["error_K"] is None, "changed known pivot")
            continue
        i = row["pose"] - 1
        coeff = coefficients(i, r)
        for point, value in coeff.items():
            terms[point] += weights[i] * value
        fresh += weights[i] * r**6 * row["noise_K"]
        width = old * math.fsum(abs(c) for c in coeff.values()) / r**6
        label = exterior_check.direction(row["forecast_K"], width)
        rows.append(
            {
                "pose": i + 1,
                "forecast_width_K": width,
                "forecast_sign": label,
                "direct_sign": row["sign"],
                "disagrees": None if "unresolved" in (label, row["sign"]) else label != row["sign"],
                "dz_recalculation_K": row["dz_K"] - dz[i, r],
            }
        )
    check(len(rows) == shell["count"], "different group size")
    previous = old * math.fsum(abs(c) for c in terms.values())
    residual = shell["scaled_mean_error_K_A6"]
    lo, hi = residual - previous - fresh, residual + previous + fresh
    # This fixed displacement only tests the arithmetic of a common change in the three 4.55 A pivots.
    example = residual + old * math.fsum(c for (_, x), c in terms.items() if x == 4.55)
    return {
        "r_A": r,
        "nominal": residual,
        "old_width": previous,
        "new_width": fresh,
        "low": lo,
        "high": hi,
        "inside_for_all": max(abs(lo), abs(hi)) <= bound,
        "outside_for_all": lo > bound or hi < -bound,
        "common_positive_4.55": example,
        "rows": rows,
    }


def evaluate():
    plan = exterior.protocol()
    study = exterior_check.archived()
    cfg, known, _ = score.hydrogen_excitation()
    check(study["usable"] and cfg["orientations"] == plan["orientations"], "unmatched numerical checks")
    dz = {
        (i, r): v
        for i, values in enumerate(known["errors"]["excitation"]["actual_K"])
        for r, v in zip(cfg["r_A"], values, strict=True)
    }
    groups = [sensitivity(shell, plan, dz) for shell in study["radii"]]
    points = [row for shell in groups for row in shell["rows"]]
    check(len(points) == 39, "incomplete sensitivity test")
    return report(
        schema="fchem.h2.exterior-inputs.v1",
        numerical_only=True,
        post_reveal=True,
        writes_to_chemdb=False,
        registered_after_scoring=True,
        forecast_passed=study["passed"],
        sources={
            name: score.DIAGNOSTICS[name]
            for name in (exterior.LOCK, exterior.SCORE, "H2.excitation-score.json")
        },
        scope="Conditional input perturbations in K A^6. No change to the original forecast or verdict.",
        groups=groups,
        unresolved_forecasts=sum(x["forecast_sign"] == "unresolved" for x in points),
        opposite_resolved_signs=sum(x["disagrees"] is True for x in points),
        max_dz_recalculation_K=max(abs(x["dz_recalculation_K"]) for x in points),
    )


if __name__ == "__main__":
    try:
        sys.stdout.buffer.write(tilt.encode(evaluate()))
    except (ValueError, RuntimeError, TypeError, KeyError, IndexError, ArithmeticError, OSError) as exc:
        refusal(exc, "unresolved input sensitivity", "Recover the matched exterior and original DZ grids.")

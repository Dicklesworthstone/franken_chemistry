"""Finite alternatives in common units for the cooling decisions. See ROUTE_OBSERVABLES.md."""

import sys
from fractions import Fraction as F
from itertools import combinations
from math import fsum
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import melt_window
import route_custody as custody
import route_twins as twins
from thermal_estimates import check, report

FIX = "List distinct support conditions and measure the surviving contrast under matched standards."
STAR = twins.T_STAR
MOLES = tuple(m / twins.trial.MASS[i] for i, m in enumerate((51.412, 35.642, 12.946), 1))
TERMS = ("entropy", "heat", "transverse")
MODELS = {
    "base": {},
    "entropy": {"entropy": 9000},
    "heat": {"heat": 10000},
    "transverse": {"transverse": -9000},
    "fast": {},
}


def row(unit, support, predictions, error, shared=None):
    return {
        "unit": unit,
        "support": support,
        "prediction": {name: str(v) for name, v in predictions.items()},
        "individual": str(error),
        "shared": {name: str(v) for name, v in (shared or {}).items()},
    }


def pairs(actions):
    return [
        {"left": a, "right": b, "decision": decision}
        for a, b in combinations(sorted(actions), 2)
        for decision in sorted(actions[a])
        if actions[a][decision] != actions[b][decision]
    ]


def rank(table):
    """Exact row reduction of the printed model differences."""
    pivots = {}
    for values in table:
        v = list(map(F, values))
        for i in sorted(pivots):
            v = [a - v[i] * b for a, b in zip(v, pivots[i], strict=True)]
        if any(v):
            k = next(i for i, x in enumerate(v) if x)
            pivots[k] = [x / v[k] for x in v]
    return len(pivots)


def joint(rows, left, right):
    """Intersect two observation boxes after projection of the same calibration map."""
    sources = sorted({k for r in rows for k in r["shared"]})
    check(len(sources) <= 8 and len(rows) <= 16, "oversized calibration model", FIX)
    # z_right - z_left ranges over [-2,2]. Shift by two to use a nonnegative LP.
    A, b = [], []
    for r in rows:
        a = [F(r["shared"].get(k, 0)) for k in sources]
        diff = F(r["prediction"][left]) - F(r["prediction"][right])
        radius = 2 * F(r["individual"])
        check(radius >= 0, "negative resolution", FIX)
        if abs(diff) > radius + 2 * sum(map(abs, a)):
            return None
        if any(a):
            for sign in (-1, 1):
                A.append([sign * v for v in a])
                b.append(radius + sign * (diff + 2 * sum(a)))
    if not A:
        return {}
    for i in range(len(sources)):
        A.append([int(k == i) for k in range(len(sources))])
        b.append(F(4))
    try:
        points = melt_window.region_extrema(A, b, [0] * len(sources), iter(range(512)))
    except (ValueError, ArithmeticError) as exc:
        raise custody.DomainError("unresolved joint error region", FIX) from exc
    return None if points is None else {k: str(x - 2) for k, x in zip(sources, points[0], strict=True)}


def diagnose(rows, opposite):
    results = []
    for pair in opposite:
        a, b = pair["left"], pair["right"]
        categories = {}
        for name, r in rows.items():
            diff = abs(F(r["prediction"][a]) - F(r["prediction"][b]))
            radius = F(r["individual"]) + sum(abs(F(v)) for v in r["shared"].values())
            categories[name] = {
                "class": "null" if not diff else "separating" if diff > 2 * radius else "overlap",
                "half_width_strictly_below": str(diff / 2),
            }
        results.append({**pair, "observations": categories, "full_overlap": joint(list(rows.values()), a, b)})
    return results


def response(name, terms):
    _, heat, mu = twins.shifts(MOLES, STAR, **terms)
    _, _, warm = twins.shifts(MOLES, 293.15, **terms)
    _, _, face = twins.shifts((1, 1, 0), STAR, **terms)
    _, _, line = twins.shifts((2, 2, 1), STAR, **terms)
    # Illustrative common reference. Kinetics is deliberately independent of the Gibbs perturbation.
    return {
        "binary": face[0],
        "trace": face[2],
        "line": line[2],
        "off_axis": mu[0] - mu[1],
        "temperature": warm[2] - mu[2],
        "phase": 140 - mu[1],
        "heat": -1 + heat * fsum(MOLES) / 100,
        "zero": 0,
        "early": "0.3" if name == "fast" else "-0.1",
    }


def catalog():
    values = {name: response(name, terms) for name, terms in MODELS.items()}
    specs = {
        "binary": ("J/mol", "M excess potential in 1:1 M:T liquid", 10, {}),
        "trace": ("J/mol", "C excess insertion into 1:1 M:T at infinite dilution", 50, {}),
        "line": ("J/mol", "C potential shift at 2:2:1", 25, {}),
        "off_axis": ("J/mol", "M minus T potential shift in issued homogeneous liquid", 10, {}),
        "temperature": ("J/mol", "C potential shift at 293.15 K minus 281.15 K, issued liquid", 50, {}),
        "phase": ("J/mol", "thymol crystal minus liquid potential in issued composition", 25, {}),
        "heat": ("J/active_g", "homogeneous mixing enthalpy with dry references", "0.05", {"heat_zero": "1"}),
        "zero": (
            "J/active_g",
            "matched independent blank on the same heat calibration",
            "0.05",
            {"heat_zero": "1"},
        ),
        "early": ("J/device_g", "60 s paired gain above the required load margin", "0.05", {}),
    }
    rows = {
        k: row(unit, s, {name: v[k] for name, v in values.items()}, e, shared)
        for k, (unit, s, e, shared) in specs.items()
    }
    actions = {
        name: {k: "positive" if F(v[k]) > 0 else "nonpositive" for k in ("phase", "heat", "early")}
        for name, v in values.items()
    }
    opposing = pairs(actions)
    differences = {
        k: [str(F(v["prediction"][name]) - F(v["prediction"]["base"])) for name in TERMS] for k, v in rows.items()
    }
    data = report(
        scope="finite synthetic alternatives only",
        origin="synthetic",
        models={k: v.copy() for k, v in MODELS.items()},
        actions=actions,
        bath_K=str(STAR),
        pressure_Pa=101000,
        standard="mole fraction, common pure liquid and dry references",
        moles_MTC=list(map(str, MOLES)),
        rows=rows,
        opposite=opposing,
        directions=list(TERMS),
        differences=differences,
        rank=rank(differences.values()),
        individual_tests=diagnose(rows, opposing),
    )
    return dict(data, commitment=custody.digest(data))


def main():
    check(len(sys.argv) == 1, "expected no inputs", FIX)
    return catalog()


if __name__ == "__main__":
    twins.trial.run(main)

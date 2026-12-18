"""Independent negative control for the archived calorimetry design. See ROUTE_PRESSURE.md."""

import sys
from collections import defaultdict
from fractions import Fraction as F
from itertools import combinations, pairwise, product
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_history as history
import solvent_resolution as old
import thermal_panel
from route_custody import matches
from thermal_estimates import DomainError, check, report

SCENARIOS = {
    "shared": (F(0), F(0)),
    "rounding": (F(".05"), F(0)),
    "finer": (F(".04"), F(0)),
    "extra_digit": (F(".005"), F(".01")),
}
SHIFT = F(".65")
BIN = F(".05")
PIN = "90889ffef29eb76cc06a669bd50b63348f64a804d6bceb1738fed0875d017b03"
FIX = "Recover the original per-event density and Cp records with their shared calibration and rounding rule."
RESTORE = "Restore both private ThermoML papers and verify the frozen projection and forecast."


def cells(group):
    centers, mass = {}, {}
    for row in group.values():
        a, b = (F(str(row["molar_mass_g_mol"][k])) for k in row["pair"])
        for feed in row["profiles"]:
            x = F(str(feed["x_first"]))
            mass[x] = (x * a + (1 - x) * b) / 1000  # kg/mol
            for isobar in feed["isobars"]:
                for t, band in zip(row["T_K"], isobar["density_kg_m3"], strict=True):
                    event = x, F(str(t)), isobar["pressure_Pa"]
                    mid = sum(F(str(v)) for v in band) / 2
                    check(
                        (10 * mid).denominator == 1 and centers.setdefault(event, mid) == mid,
                        "inconsistent shared event",
                        FIX,
                    )
    return centers, mass


def projection(xs, ts, table):
    """Remove the interaction of nonlinear-in-x and nonlinear-in-T residuals."""

    def residual(axis, ys):
        mid = sum(axis) / len(axis)
        mean = sum(ys) / len(axis)
        slope = sum((u - mid) * y for u, y in zip(axis, ys, strict=True)) / sum((u - mid) ** 2 for u in axis)
        return [y - mean - slope * (u - mid) for u, y in zip(axis, ys, strict=True)]

    rows = [residual(ts, [table[i, j] for j in range(len(ts))]) for i in range(len(xs))]
    out = table.copy()
    for j, col in enumerate(zip(*rows, strict=True)):
        for i, err in enumerate(residual(xs, col)):
            out[i, j] -= err
    return out


def inside(density, printed):
    return abs(density - printed) < BIN


def reconstruct(centers, mass):
    """Alternating projections propose an interior point. Only the exact final projection can pass."""
    xs, ts, ps = [sorted(set(axis)) for axis in zip(*centers, strict=True)]
    check(
        len(xs) >= 3
        and len(ts) >= 3
        and len({b - a for a, b in pairwise(ts)}) == 1
        and set(centers) == set(product(xs, ts, ps)),
        "missing or uneven support",
        FIX,
    )
    null = {}
    for p in ps:
        keys = {(i, j): (x, t, p) for i, x in enumerate(xs) for j, t in enumerate(ts)}
        table = {k: float(mass[x] / centers[x, t, p]) for k, (x, t, _) in keys.items()}
        rx, rt = list(map(float, xs)), list(map(float, ts))
        limits = {
            k: tuple(float(mass[x] / (centers[x, t, p] + s * F(".0495"))) for s in (1, -1))
            for k, (x, t, _) in keys.items()
        }
        for _ in range(512):
            table = projection(rx, rt, table)
            if all(lo <= table[k] <= hi for k, (lo, hi) in limits.items()):
                break
            table = {k: min(hi, max(lo, table[k])) for k, (lo, hi) in limits.items()}
        exact = projection(xs, ts, {k: F(v) for k, v in table.items()})
        for k, (x, t, _) in keys.items():
            rho = mass[x] / exact[k]
            check(inside(rho, centers[x, t, p]), "no strict interior witness found", FIX)
            null[x, t, p] = rho
    check(
        all(null[x, t, p] <= null[x, t, q] for x, t in product(xs, ts) for p, q in pairwise(ps)),
        "compression order",
        FIX,
    )
    return null


def designs(centers, mass):
    xs, ts, ps = [sorted(set(axis)) for axis in zip(*centers, strict=True)]
    triple = list(zip(ts, ts[1:], ts[2:]))
    blends = [(str(float(t)), {t: F(1)}) for _, t, _ in triple]
    if len(triple) == 2:
        t, u = ts[1:-1]
        for ratio in (F(2), F(1, 2)):
            w = ratio * u / (t + ratio * u)
            blends.append(("paired", {t: w, u: 1 - w}))
    for panel, weights in blends:
        for (l, x, h), (a, b) in product(combinations(xs, 3), combinations(ps, 2)):
            chord = {l: (x - h) / (h - l), x: F(1), h: (l - x) / (h - l)}
            cp = defaultdict(F)
            rho = defaultdict(F)
            for z, w in chord.items():
                for cold, t, hot in triple:
                    if t not in weights:
                        continue
                    scale = weights[t] * w
                    cp[z, t, b] += scale
                    cp[z, t, a] -= scale
                    for p, q in pairwise(v for v in ps if a <= v <= b):
                        factor = -scale * t * mass[z] * (q - p) / (2 * (hot - t) ** 2)
                        for k in (p, q):
                            rho[z, cold, k] += factor
                            rho[z, t, k] -= 2 * factor
                            rho[z, hot, k] += factor
            check(sum(map(abs, cp.values())) == 4, "Cp reference duplicated", FIX)
            if panel == "paired":
                check(sum(c == 0 for c in rho.values()) * 4 == len(rho), "uncancelled common temperatures", FIX)
            yield (
                panel,
                [str(z) for z in (l, x, h, a, b, *weights.values())],
                {k: v for k, v in rho.items() if v},
                cp,
            )


def classify(terms, reading, cp):
    """Minimize signed response over independent readings first, then bound a one-dimensional offset."""
    check(
        terms and min(reading, cp) >= 0 and all(d > SHIFT + reading for _, d in terms),
        "unresolved denominator or error budget",
        FIX,
    )
    mid = sum(c / d for c, d in terms)
    sign = 1 if mid >= 0 else -1
    worst = [(c * sign, d + (reading if c * sign > 0 else -reading)) for c, d in terms]
    # Each independently minimized corner remains continuous throughout the common offset.
    stack = [(-SHIFT, SHIFT)]
    for _ in range(63):
        if not stack:
            return "separated"
        lo, hi = stack.pop()
        x = (hi + lo) / 2
        h = (hi - lo) / 2
        value = sum(c / (d + x) for c, d in worst)
        if value <= 8 * cp:
            return "overlap"
        slope = -sum(c / (d + x) ** 2 for c, d in worst)
        # Minimum half second derivative over the offset interval.
        curvature = sum(c / (d + (hi if c > 0 else lo)) ** 3 for c, d in worst)
        if value - abs(slope) * h + min(0, curvature) * h * h <= 8 * cp:
            if any(sum(c / (d + t) for c, d in worst) <= 8 * cp for t in (lo, hi)):
                return "overlap"
            stack.extend(((lo, x), (x, hi)))
    if stack:
        raise DomainError("offset subdivision unresolved", FIX)
    return "separated"


def archived_centers(group):
    # Match each design to its exact midpoint in the original enumerator, independent of iteration order.
    grids = {name: {k: v for k, v in row.items() if k != "feeds"} for name, row in group.items()}
    if len(grids) == 2:
        earlier, later = (grids[k] for k in sorted(grids))
        grids["paired"] = {**earlier, "adjacent": {k: later[k] for k in ("T_K", "profiles")}}
    out = {}
    for name, grid in grids.items():
        for design, mid, _ in thermal_panel._calorimetry_choices(**grid, calibration=True):
            key = (name, *design["feeds"], *design["pressures_Pa"], *design.get("Cp_weights", [1]))
            check(key not in out, "duplicate archived design", RESTORE)
            out[key] = mid
    return out


def replay():
    cur = old.curvature
    data = old.study.locked(cur.inputs(), cur.INPUTS)
    old.study.locked(cur.predict(data), cur.FORECAST)
    reference = old.calibration_screen()
    check(matches(history.digest(reference), PIN), "changed scenario replay", RESTORE)
    studies = {}
    totals = dict.fromkeys(SCENARIOS, 0)
    for solvent, group in data.items():
        centers, mass = cells(group)
        alternative = reconstruct(centers, mass)
        rows = []
        midpoints = archived_centers(group)
        for panel, key, rho, cp in designs(centers, mass):
            check(sum(c / alternative[k] for k, c in rho.items()) == 0, "nonzero witness contrast", FIX)
            terms = [(c, centers[k]) for k, c in rho.items()]
            identity = (panel, *(float(F(v)) for v in key))
            check(
                midpoints.pop(identity, None) == sum(c / d for c, d in terms),
                "different midpoint or event support",
                RESTORE,
            )
            flags = {name: classify(terms, r, v) for name, (r, v) in SCENARIOS.items()}
            rows.append([panel, key, flags])
        check(not midpoints, "missing designs", RESTORE)
        prior = reference["studies"][solvent]
        check(
            prior["joint_rounding"]["status"] == "compatible"
            and prior["joint_rounding"]["cells"] == len(centers),
            "joint rounding mismatch",
            RESTORE,
        )
        for panel, grid in prior["panels"].items():
            for name, (r, v) in SCENARIOS.items():
                result = grid[name]
                chosen = [flag[name] for tag, _, flag in rows if tag == panel]
                check(
                    [
                        F(str(result[k]))
                        for k in ("shared_offset_kg_m3", "reading_error_kg_m3", "Cp_error_J_mol_K")
                    ]
                    == [SHIFT, r, v]
                    and result["choices"] == len(chosen)
                    and result["unresolved"] == 0
                    and all(result[k] == chosen.count(k) for k in ("separated", "overlap")),
                    "design discrepancy",
                    RESTORE,
                )
                totals[name] += chosen.count("separated")
        studies[solvent] = {
            "cells": len(centers),
            "choices": len(rows),
            "decisions_sha256": history.digest(rows),
            "maximum_witness_change_kg_m3": str(max(abs(centers[k] - d) for k, d in alternative.items())),
            "witness_sha256": history.digest([[*map(str, k), str(d)] for k, d in sorted(alternative.items())]),
        }
    count = sum(v["choices"] for v in studies.values())
    check(count == 744 and sum(v["cells"] for v in studies.values()) == 188, "input coverage", RESTORE)
    return report(
        scope="post-reveal identifiability control only",
        studies=studies,
        choices=count,
        scenarios=len(SCENARIOS),
        separated=totals,
        calibration_sha256=PIN,
        projection_sha256=cur.INPUTS,
        forecast_sha256=cur.FORECAST,
        physical_result=DomainError("unresolved within rounding cells", FIX).detail,
    )


def main():
    check(len(sys.argv) == 1, "run from private archive", RESTORE)
    try:
        return replay()
    except OSError as exc:
        raise DomainError("inaccessible density replay", RESTORE) from exc


if __name__ == "__main__":
    history.trial.run(main)

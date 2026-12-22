"""Is one extra H₂ distance enough to tell three tail curves apart? Dry design #2145."""

import math
import sys
import time
from itertools import combinations
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import exterior
import exterior_angles as angles
import exterior_check
import exterior_gas as gas
import exterior_precision as precision
import score
import tilt
import triple
import window_blend
from study import check, number, refusal, report

ARCHIVE = "H2.tail-design.json"
SOURCES = (
    exterior.LOCK,
    exterior.RAW,
    exterior.SCORE,
    gas.ARCHIVE,
    angles.ARCHIVE,
    precision.ARCHIVE,
    window_blend.ARCHIVE,
)
PAD = 1e-12
NOISE = 20e-6
TIGHT = 5e-6
GRID = tuple(k / 100 for k in range(511, 670))
MODELS = ("L", "S", "P")
PAIRS = ("LS", "LP", "SP")


def inputs():
    """Check provenance and geometry before using any of the exposed columns."""
    plan = exterior.protocol()
    result = exterior_check.archived()
    cfg, data, _ = score.hydrogen_excitation()
    field, noise = gas.samples(plan, result, cfg, data)
    old = score.load_diagnostic(gas.ARCHIVE)
    angular = score.load_diagnostic(angles.ARCHIVE)
    prior = score.load_diagnostic(precision.ARCHIVE)
    gap = score.load_diagnostic(window_blend.ARCHIVE)
    weights, selected = angles.rules(plan["orientations"])
    check(
        result["passed"] is old["pose_forecast_passed"] is prior["original_forecast_passed"] is False
        and prior["dry_only"] is True
        and prior["executed"] is False
        and gap["passed"] is False
        and gap["tests"]["last_gap"] == {"tested": 1, "passed": 0}
        and gap["sources"][gas.ARCHIVE] == angular["sources"][gas.ARCHIVE] == score.DIAGNOSTICS[gas.ARCHIVE]
        and gap["knots_A"] == old["radii_A"] == list(exterior.RADII)
        and old["radii_A"][-2:] == [5.1, 6.7]
        and field.tolist() == old["D_K"]
        and noise.tolist() == old["noise_K"]
        and (noise[:, -2:] == NOISE).all()
        and old["weights"] == angular["weights"][0]
        and selected == angular["sparse_index"]
        and np.allclose(weights, angular["weights"], rtol=0, atol=1e-12),
        "changed exposure or mismatched tail inputs",
        "Recover the pinned paired differences, angular rules and original outcomes before making a new design.",
    )
    return field, noise, np.asarray(angular["weights"]), plan


def coefficients(a, r, b):
    """Rows multiply D(a), D(b). S and P interpolate r^6 D in 1/r and 1/r^2 respectively."""
    check(all(number(x) for x in (a, r, b)) and 0 < a < r < b, "distance must be inside its two anchors")
    t = (r - a) / (b - a)
    left, right = a / r, b / r
    out = np.array(
        [
            [1 - t, t],
            [(1 - t) * left**7, t * right**7],
            [(1 - t) * left**8 * (r + b) / (a + b), t * right**8 * (r + a) / (a + b)],
        ]
    )
    check(np.isfinite(out).all() and (out > 0).all(), "invalid radial coefficients")
    return out


def angular_gap(shifts):
    """Minimize the absolute value *after* mixing the signed vertex contrasts."""
    check(shifts.shape == (15,) and np.isfinite(shifts).all(), "expected all 15 angular extrema")
    lo, hi = float(min(shifts)), float(max(shifts))
    return max(0.0, lo, -hi)


def smallest(covers, pairs):
    """First minimum-size subset of original pose numbers covering every requested pair."""
    check(pairs and all(p in PAIRS for p in pairs), "unknown model comparison")
    # At most one witness per pair is necessary. No cover if even a single pair has none.
    for size in range(1, len(pairs) + 1):
        for poses in combinations(range(1, 10), size):
            if all(any(i in covers[p] for i in poses) for p in pairs):
                return list(poses)
    return []


def candidate(r, endpoints, weights):
    """For each pair, distinguish boxes of possible observations, including the new point's error."""
    check(
        endpoints.shape == (9, 2)
        and np.isfinite(endpoints).all()
        and weights.shape == (16, 9)
        and (weights >= 0).all()
        and np.allclose(weights.sum(axis=1), 1, rtol=0, atol=PAD),
        "incomplete endpoint or angular support",
    )
    c = coefficients(5.1, r, 6.7)
    predictions = c @ endpoints.T
    sizes = c.sum(axis=1) + 1
    comparisons = {}
    for key, (i, j) in zip(PAIRS, combinations(range(3), 2), strict=True):
        delta = predictions[i] - predictions[j]
        projections = weights @ delta
        mean_gap = angular_gap(projections[1:])
        pose_gap = np.abs(delta)
        scale = float(sizes[i] + sizes[j])
        cost = NOISE * scale
        comparisons[key] = {
            "signed_range_K": [float(min(projections[1:])), float(max(projections[1:]))],
            "original_margin_K": abs(float(projections[0])) - cost,
            "angular_margin_K": mean_gap - cost,
            "exact_target_margin_K": mean_gap - NOISE * (scale - 2),
            "angular_contact_K": mean_gap / scale,
            "column_margin_K": float(max(pose_gap)) - cost,
            "column_contact_K": float(max(pose_gap)) / scale,
            "poses": (np.flatnonzero(pose_gap > cost + PAD) + 1).tolist(),
            "tight_poses": (np.flatnonzero(pose_gap > TIGHT * scale + PAD) + 1).tolist(),
        }
    return {
        "r_A": r,
        "objective_K": min(comparisons[key]["angular_margin_K"] for key in ("LS", "LP")),
        "pairs": comparisons,
    }


def select(rows):
    check(
        tuple(v["r_A"] for v in rows) == GRID and all(number(v["objective_K"]) for v in rows),
        "incomplete candidate search",
    )
    best = max(v["objective_K"] for v in rows)
    return next(v for v in rows if best - v["objective_K"] <= PAD)


def forecast(row, endpoints):
    c = coefficients(5.1, row["r_A"], 6.7)
    details = {}
    for label, coeff in zip(MODELS, c, strict=True):
        predicted = endpoints @ coeff
        half = float(coeff.sum() + 1) * NOISE
        details[label] = {
            "coefficients": coeff.tolist(),
            "prediction_K": predicted.tolist(),
            "half_width_K": half,
            "reported_range_K": np.column_stack((predicted - half, predicted + half)).tolist(),
        }
    witnesses = {k: v["poses"] for k, v in row["pairs"].items()}
    tight = {k: v["tight_poses"] for k, v in row["pairs"].items()}
    return {
        "r_A": row["r_A"],
        "models": details,
        "separate_L": smallest(witnesses, PAIRS[:2]),
        "separate_all": smallest(witnesses, PAIRS),
        "tight_separate_all": smallest(tight, PAIRS),
    }


def residuals(predicted, observed, allowance):
    """All three errors are independent by pose. A single incompatible pose rejects a fixed curve."""
    check(
        predicted.shape == observed.shape == allowance.shape == (9,)
        and np.isfinite([predicted, observed, allowance]).all()
        and (allowance >= 0).all(),
        "invalid reported differences or tolerances",
    )
    errors = predicted - observed
    bad = np.flatnonzero(abs(errors) > allowance + PAD)
    return {
        "residual_K": errors.tolist(),
        "half_width_K": allowance.tolist(),
        "rejected_poses": (bad + 1).tolist(),
        "compatible": len(bad) == 0,
    }


def historical(field, noise):
    """Withhold each exposed interior column, retaining its original reported error scale."""
    check(
        field.shape == noise.shape == (9, 8) and np.isfinite([field, noise]).all() and (noise >= 0).all(),
        "invalid historical columns",
    )
    rows = []
    for j in range(1, 7):
        a, r, b = exterior.RADII[j - 1 : j + 2]
        cols = [j - 1, j + 1]
        outcomes = {}
        for key, coeff in zip(MODELS, coefficients(a, r, b), strict=True):
            predicted = field[:, cols] @ coeff
            half = noise[:, cols] @ coeff + noise[:, j]
            outcomes[key] = residuals(predicted, field[:, j], half)
        rows.append(
            {
                "r_A": r,
                "anchors_A": [a, b],
                "models": outcomes,
                "compatible": [k for k, v in outcomes.items() if v["compatible"]],
            }
        )
    return rows


def tests(rows, chosen, history):
    selected = select(rows)
    check(
        chosen["r_A"] == selected["r_A"] and [v["r_A"] for v in history] == list(exterior.RADII[1:-1]),
        "unpaired selection or historical tests",
    )
    return {
        "expected_radius": 5.55 <= chosen["r_A"] <= 5.9,
        "angular_margin": selected["objective_K"] > 0.0001 + PAD,
        "angular_SP_unresolved": all(v["pairs"]["SP"]["angular_margin_K"] <= PAD for v in rows),
        "exact_target_SP_unresolved": all(v["pairs"]["SP"]["exact_target_margin_K"] <= PAD for v in rows),
        "no_full_separation": not any(all(v["pairs"][key]["poses"] for key in PAIRS) for v in rows),
        "tight_separation": bool(chosen["tight_separate_all"]),
        "five_sufficient": 1 <= len(chosen["separate_L"]) <= 5,
        "four_rejections": sum(not v["compatible"] for v in history) >= 4,
        "last_rejected": not history[-1]["compatible"],
    }


def cost(plan):
    """Size one hypothetical column with three tighter repeats. Never append to the existing proposal."""
    raw = score.load_diagnostic(exterior.RAW)
    paired = precision.time_pairs(raw, plan)
    overhead = raw["elapsed_s"] - math.fsum(v["wall_s"] for v in raw["rows"])
    peaks = [v["peak_MiB"] for v in raw["rows"]]
    check(
        number(overhead) and overhead >= 0 and all(number(v) and v > 0 for v in peaks),
        "missing resource history",
    )
    reserve = 120.0
    return {
        "jobs": 24,
        "fragments": 72,
        "tight_poses": [2, 5, 8],
        "workers": 1,
        "blas_threads": 5,
        "startup_and_dispatch_s": reserve,
        "observed_overhead_s": overhead,
        "observed_max_stress_s": reserve + overhead + 9 * max(paired["main"]) + 3 * max(paired["tight"]),
        "observed_peak_MiB": max(peaks),
    }


def evaluate(spent):
    check(
        type(spent) is int and 0 <= spent < 3600,
        "invalid time charge",
        "Include prior attempts. Stop when the cumulative 3600 seconds are spent.",
    )
    deadline = time.monotonic() + min(600, 3600 - spent)

    def guard():
        check(
            time.monotonic() < deadline and triple.peak() < 2048,
            "tail design time or memory budget",
            "Retain the attempt and withhold any partial design.",
        )

    guard()
    field, noise, weights, plan = inputs()
    endpoints = field[:, -2:]
    rows = []
    for radius in GRID:
        guard()
        rows.append(candidate(radius, endpoints, weights))
    chosen = forecast(select(rows), endpoints)
    history = historical(field, noise)
    decisions = tests(rows, chosen, history)
    budget = cost(plan)
    guard()
    return report(
        schema="fchem.h2.tail-design.v1",
        registration="fc-bd-001-308so #2145",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        dry_only=True,
        executed=False,
        original_forecast_passed=False,
        last_gap_prediction_passed=False,
        sources={name: score.DIAGNOSTICS[name] for name in SOURCES},
        models={"L": "D linear in r", "S": "r^6 D linear in 1/r", "P": "r^6 D linear in 1/r^2"},
        scope="Conditional on the original nine poses, archived thresholds and three proposed curves. No new observations.",
        limits={"pad_K": PAD, "common_K": NOISE, "hypothetical_K": TIGHT},
        anchors_A=[5.1, 6.7],
        chosen=chosen,
        tests=decisions,
        passed=all(decisions.values()),
        budget=budget,
        history=history,
        search=rows,
    )


def verify(record, spent):
    check(
        tilt.encode(record) == tilt.encode(evaluate(spent)),
        "the single-distance design does not replay",
        "Recover the pinned inputs, full grid, unsuccessful interpolations and all registered decisions.",
    )
    return record


if __name__ == "__main__":
    try:
        check(
            len(sys.argv) == 3 and sys.argv[1] == "--spent-s" and sys.argv[2].isdigit(),
            "provide prior run seconds with --spent-s",
            "Use only the pinned research data and include the cumulative time already charged.",
        )
        sys.stdout.buffer.write(tilt.encode(evaluate(int(sys.argv[2]))))
    except (ValueError, RuntimeError, TypeError, KeyError, IndexError, ArithmeticError, OSError) as exc:
        refusal(
            exc,
            "invalid tail design",
            "Recover the original paired columns, angular weights and tolerances.",
        )

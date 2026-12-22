"""Does the scaled H2 correction stay constant on the two directly sampled outer shells?"""

import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import exterior
import exterior_check as audit
import exterior_gas as gas
import gas_support
import score
import tilt
from study import check, number, refusal, report

ARCHIVE = "H2.exterior-contrast.json"
A, B = 5.10, 6.70
GUARD = 1e-10  # cm3/mol, larger than the required difference between quadratures


def contrast(study, plan):
    """Eliminate the *same* forecast coefficient before propagating direct input thresholds."""
    check(
        study["usable"] is True
        and study["lock"] == score.DIAGNOSTICS[exterior.LOCK]
        and study["input_sha256"] == score.DIAGNOSTICS[exterior.RAW],
        "unusable exterior run",
    )
    noise = study["controls"]["noise_K"]
    limit = plan["limits"]["mean_K_A6"]
    w = [p[3] for p in plan["orientations"]]
    check(
        number(noise)
        and noise >= plan["limits"]["noise_floor_K"]
        and number(limit)
        and limit > 0
        and len(w) == 9
        and all(number(x) and x > 0 for x in w)
        and abs(math.fsum(w) - 1) < 1e-12,
        "invalid direct comparison",
    )
    targets = {(p["pose"], p["r_A"]): p["D_K"] for p in plan["forecasts"]}
    pair = [s for s in study["radii"] if s["r_A"] in (A, B)]
    check([s["r_A"] for s in pair] == [A, B], "incomplete outer pair")
    for shell in pair:
        check(
            len(shell["rows"]) == 9
            and all(
                row["new"] is True
                and type(row["pose"]) is int
                and row["pose"] == i
                and row["r_A"] == shell["r_A"]
                and number(row["D_K"])
                and row["noise_K"] == noise
                and row["forecast_K"] == targets[i, row["r_A"]]
                for i, row in enumerate(shell["rows"], 1)
            ),
            "incomplete or mismatched direct inputs",
        )
    near, far = pair
    width = (A**6 + B**6) * noise
    poses = []
    for a, b in zip(near["rows"], far["rows"], strict=True):
        check(
            abs(a["forecast_K"] * A**6 - b["forecast_K"] * B**6) < 1e-10,
            "the two predictions no longer share a coefficient",
        )
        x, y = a["D_K"] * A**6, b["D_K"] * B**6
        first, second = (audit.direction(r["D_K"], noise) for r in (a, b))
        poses.append(
            {
                "pose": a["pose"],
                "X": x,
                "Y": y,
                "difference": x - y,
                "low": x - y - width,
                "high": x - y + width,
                "sign": audit.direction(x - y, width),
                "sign_change": None if "unresolved" in (first, second) else first != second,
            }
        )
    signed = math.fsum(row["difference"] * weight for row, weight in zip(poses, w, strict=True))
    difference = far["scaled_mean_error_K_A6"] - near["scaled_mean_error_K_A6"]
    check(abs(signed - difference) < 1e-10, "scaled residuals do not cancel")
    low, high = signed - width, signed + width
    return {
        "unit": "K A^6",
        "range_A": [A, B],
        "poses": poses,
        "noise_K": noise,
        "signed": signed,
        "low": low,
        "high": high,
        "limit": limit,
        "threshold_to_reach_limit_K": max(0.0, abs(signed) - limit) / (A**6 + B**6),
        "smallest_worst_mean_error": abs(signed) / 2,
        "smallest_worst_mean_error_range": [max(0, abs(signed) - width) / 2, (abs(signed) + width) / 2],
        "carry_below_negative_limit": high < -limit,
        "two_mean_bands_always_overlap": abs(signed) + width <= 2 * limit,
    }


def monotonicity(x, y, t):
    """Show that carry minus interpolation increases with X and decreases with Y.

    In units of r^6, the interpolant is X+u(Y-X) with 0<=u<=1. Its subtracted
    derivative in X leaves a positive factor times 1-(1-u) exp(u(X-Y)/(Tr^6)).
    log(1-u) <= -u, so it suffices that even the largest X-Y is below TA^6.
    """
    check(
        x.shape == y.shape == (9,)
        and np.isfinite(x).all()
        and np.isfinite(y).all()
        and number(t)
        and t > 0,
        "invalid paired coefficient box",
    )
    margin = 1 - float(np.max(x - y)) / (t * A**6)
    check(margin > 1e-12, "unresolved derivative sign", "Check the full shared box before using corners.")
    return margin


def changes(kernel, t, x, y, noise):
    """Use the same X for carry and interpolation. Never take two unrelated maxima."""
    nodes, factor = kernel
    mask = (nodes > A) & (nodes < B)
    r, terms = nodes[mask], factor[:, mask]
    check(r.size > 0 and terms.shape == (9, r.size), "missing outer quadrature")
    u = (1 / A - 1 / r) / (1 / A - 1 / B)
    values = []
    for sign in (-1, 0, 1):
        a = (x + sign * noise * A**6)[:, None]
        b = (y - sign * noise * B**6)[:, None]
        difference = u * (a - b) / r**6
        full = a / r**6 - difference
        # Stable subtraction of the two Boltzmann factors near the common anchor.
        paired = terms * np.exp(-full / t) * np.expm1(-difference / t)
        if sign == 0:
            original = (terms * np.expm1(-full / t)).sum(axis=1)
            carried = (terms * np.expm1(-a / (r**6 * t))).sum(axis=1)
        values.append(paired.sum(axis=1))
    values = np.asarray(values)
    check(np.isfinite(values).all() and (np.diff(values, axis=0) >= -1e-15).all(), "invalid paired range")
    return np.vstack([values, original, carried])


def compare(kernels, t, coefficients, earlier, tolerance):
    x, y = (np.asarray([p[k] for p in coefficients["poses"]]) for k in ("X", "Y"))
    noise = coefficients["noise_K"]
    margin = monotonicity(x + noise * A**6, y - noise * B**6, t)
    coarse, fine = (changes(k, t, x, y, noise) for k in kernels)
    error = max(
        float(np.max(abs(fine - coarse))), float(np.max(abs(fine.sum(axis=1) - coarse.sum(axis=1))))
    )
    low, center, high, full, carry = map(float, fine.sum(axis=1))
    check(
        error < min(tolerance, GUARD / 10)
        and abs(carry - full - center) < GUARD / 10
        and abs(full - earlier["signed"]) < GUARD / 10
        and np.max(abs(fine[3] - np.asarray(earlier["poses"]))) < GUARD / 10,
        "outer shell does not replay",
        "Recheck the basis, angular weights, interpolation, reference knots and numerical quadrature.",
    )
    return {
        "interpolated": full,
        "carried": carry,
        "difference": center,
        "low": low,
        "high": high,
        "negative": high < -GUARD,
        "max_quadrature_difference": error,
        "derivative_margin": margin,
        "by_pose": fine[:3].T.tolist(),
    }


def evaluate():
    plan = exterior.protocol()
    study = audit.archived()
    cfg, data, _ = score.hydrogen_excitation()
    original = score.load_diagnostic(gas.ARCHIVE)
    grid, noise = gas.samples(plan, study, cfg, data)
    check(
        tuple(gas.BANDS["far"]) == (A, B)
        and original["sources"][exterior.SCORE] == score.DIAGNOSTICS[exterior.SCORE]
        and original["D_K"] == grid.tolist()
        and original["noise_K"] == noise.tolist()
        and original["radii_A"] == list(exterior.RADII)
        and original["weights"] == [p[3] for p in plan["orientations"]]
        and [r["T_K"] for r in original["rows"]] == plan["T_K"],
        "different earlier gas study",
    )
    direct = contrast(study, plan)
    knots = np.asarray(cfg["r_A"])
    weights = np.asarray(original["weights"])
    rows = []
    for old, (t, fields) in zip(original["rows"], gas.references(cfg, data), strict=True):
        check(t == old["T_K"], "temperature order changed")
        row = {"T_K": t}
        for model, (_, corrected) in gas_support.MODELS.items():
            kernels = [gas.kernel(knots, fields[corrected], weights, t, n) for n in (32, 64)]
            row[model] = compare(
                kernels,
                t,
                direct,
                old[model]["scaled"]["bands"]["far"],
                plan["limits"]["quadrature_cm3_mol"],
            )
        rows.append(row)
    return report(
        schema="fchem.h2.exterior-contrast.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        registered_after_scoring=True,
        original_forecast_passed=study["passed"],
        sources={
            name: score.DIAGNOSTICS[name]
            for name in (exterior.LOCK, exterior.RAW, exterior.SCORE, gas.ARCHIVE)
        },
        scope="Carry the computed scaled difference at 5.10 A versus interpolation to 6.70 A. No revised score, fit or extrapolation.",
        coefficients=direct,
        unit="cm3/mol",
        rows=rows,
        tests={
            "below_minus_30": direct["carry_below_negative_limit"],
            "above_minus_60": direct["low"] > -2 * direct["limit"],
            "negative_both_references_all_temperatures": all(
                row[key]["negative"] for row in rows for key in gas_support.MODELS
            ),
        },
    )


if __name__ == "__main__":
    try:
        check(len(sys.argv) == 1, "use the pinned outer shells only")
        sys.stdout.buffer.write(tilt.encode(evaluate()))
    except (ArithmeticError, IndexError, KeyError, OSError, RuntimeError, TypeError, ValueError) as exc:
        refusal(
            exc, "invalid outer contrast", "Recover the two paired columns and their common gas reference."
        )

"""Stress the sparse rigid hydrogen rule against the exposed dense DZ calculation."""

import sys
from itertools import pairwise
from pathlib import Path

import numpy as np
from scipy.interpolate import PchipInterpolator, PPoly
from scipy.special import roots_legendre

sys.path.insert(0, str(Path(__file__).resolve().parent))
import exterior
import exterior_gas as gas
import gas_support as prior
import score
import tilt
from study import check, number, refusal, report

ARCHIVE = "H2.exterior-grid.json"


def crossings(a, b, cubic, left, right, scaled):
    """Find where an interpolated energy correction crosses the dense reference on one knot interval.

    Work in s=(r-a)/(b-a). For the scaled rule, multiply through by positive r^7.
    Then the interpolant numerator is linear in s, even on a subinterval of a wider panel.
    Absolute errors have corners at these roots. Splitting here makes both quadratures meaningful.
    """
    if scaled:
        polynomial = np.polynomial.polynomial.polymul(
            cubic, np.polynomial.polynomial.polypow([a, b - a], 7)
        )
        left *= a**7
        right *= b**7
    else:
        polynomial = cubic.copy()
    if len(polynomial) < 2:
        polynomial = np.pad(polynomial, (0, 2 - len(polynomial)))
    polynomial[0] -= left
    polynomial[1] -= right - left
    roots = np.polynomial.polynomial.polyroots(polynomial)
    return [a + float(z.real) * (b - a) for z in roots if abs(z.imag) < 1e-8 and 0 < z.real < 1]


def subintervals(knots, delta, methods):
    """Use the union of cuts over poses so all signed differences share the same nodes."""
    selected = knots[(knots >= gas.R[0]) & (knots <= gas.R[-1])]
    check(set(gas.R) <= set(selected), "incomplete dense DZ support")
    cuts = set(selected)
    for label, (radii, values, scaled) in methods.items():
        check(values.shape == (9, len(radii)) and np.isfinite(values).all(), f"invalid {label} data")
        for j, (a, b) in enumerate(pairwise(radii)):
            k = int(np.searchsorted(knots, a))
            check(b == knots[k + 1], "crossing must lie inside one dense panel")
            power = (b - a) ** np.arange(4)
            for i in range(9):
                cubic = delta.c[::-1, k, i] * power
                for x in crossings(a, b, cubic, values[i, j], values[i, j + 1], scaled):
                    if a + 1e-11 < x < b - 1e-11:
                        cuts.add(x)
    return np.array(sorted(cuts))


def summarize(reference, estimate):
    """Take absolute values before summing over both angle and radius."""
    err = estimate - reference
    return {
        "reference": float(reference.sum()),
        "estimate": float(estimate.sum()),
        "signed_error": float(err.sum()),
        "absolute_error": float(abs(err).sum()),
    }


def compare(knots, before, after, weights, t, dz, small):
    """Keep reference PCHIP slopes at all 26 distances, even outside the restricted integral."""
    check(
        before.shape == after.shape == dz.shape == (9, len(knots))
        and set(gas.R) <= set(knots)
        and np.all(np.diff(knots) > 0)
        and np.isfinite(dz).all()
        and np.max(abs(after - before - dz)) < 1e-9
        and weights.shape == (9,)
        and np.all(weights > 0)
        and abs(weights.sum() - 1) < 1e-12
        and t > 0,
        "incompatible DZ correction and references",
    )
    u = PchipInterpolator(knots, before, axis=1, extrapolate=False)
    v = PchipInterpolator(knots, after, axis=1, extrapolate=False)
    delta = PPoly(v.c - u.c, knots, extrapolate=False)
    grid = dz[:, np.searchsorted(knots, gas.R)]
    support = knots[(knots >= gas.R[0]) & (knots <= gas.R[-1])]
    lo, hi = gas.BANDS["window"]
    middle = support[(support >= lo) & (support <= hi)]
    sparse = prior.infer(small)
    methods = {
        name: (support, gas.interpolate(grid, support, name), name == "scaled") for name in gas.METHODS
    }
    methods["sparse"] = middle, sparse(middle), True
    cuts = subintervals(knots, delta, methods)

    def calculate(order):
        q, w = np.polynomial.legendre.leggauss(32) if order == 32 else roots_legendre(64)
        half = np.diff(cuts)[:, None] * 0.5
        x = cuts[:-1, None] + half * (q + 1)
        factor = -prior.FACTOR * weights[:, None, None] * w * half * x**2 * np.exp(-u(x) / t)
        truth = factor * np.expm1(-delta(x).transpose(2, 0, 1) / t)
        window = (x >= lo) & (x <= hi)
        out = {}
        for name in gas.METHODS:
            estimate = factor * np.expm1(-gas.interpolate(grid, x, name) / t)
            out[name] = {"covered": summarize(truth, estimate)}
            for key, (a, b) in gas.BANDS.items():
                hit = (x >= a) & (x < b)
                out[name][key] = summarize(truth[:, hit], estimate[:, hit])
        out["sparse"] = {
            "window": summarize(truth[:, window], factor[:, window] * np.expm1(-sparse(x[window]) / t))
        }
        return out

    coarse, fine = calculate(32), calculate(64)
    error = max(
        abs(value - fine[method][region][key])
        for method, regions in coarse.items()
        for region, row in regions.items()
        for key, value in row.items()
    )
    check(error <= 1e-9, "unresolved DZ absolute quadrature", "Check response crossings on each interval.")
    return {**coarse, "max_quadrature_difference": error}


def control():
    """The full DZ data are already exposed. This is a stress test of a numerical approximation."""
    cfg, data, _ = score.hydrogen_excitation()
    knots = np.array(cfg["r_A"])
    weights = np.array(cfg["orientations"])[:, 3]
    dz = np.array(data["errors"]["excitation"]["actual_K"])
    small, extra = prior.observations(cfg, data)
    old = score.load_diagnostic(prior.ARCHIVE)
    check(prior.scales(extra) == (old["core_scale_K"], old["tail_scale_K_A6"]), "changed old scales")
    results = []
    for (t, fields), previous in zip(gas.references(cfg, data), old["rows"], strict=True):
        row = {"T_K": t}
        for model, (start, end) in prior.MODELS.items():
            row[model] = compare(knots, fields[start], fields[end], weights, t, dz, small)
            window = row[model]["sparse"]["window"]
            check(
                t == previous["T_K"]
                and abs(window["reference"] - previous[model]["bands"]["window"]["signed"]) < 1e-10
                and (
                    model != "native"
                    or abs(window["estimate"] - previous[model]["known"]["window"]["five"]) < 1e-10
                ),
                "different reference or sparse DZ comparison",
            )
        results.append(row)
    check([row["T_K"] for row in results] == [100, 150, 200, 250, 300, 400], "changed temperature set")
    return results


def exceeds(value, noise, limit):
    check(all(number(x) for x in (value, noise, limit)) and min(noise, limit) >= 0, "invalid limit")
    if abs(value) > limit + noise:
        return "outside"
    return "inside" if abs(value) + noise <= limit else "unresolved"


def limits(points, core, tail):
    """Test the old numerical assumptions on the new points only, without estimating unsampled tails."""
    check(
        {(x["pose"], x["r_A"]) for x in points} == {(i, r) for i in range(1, 10) for r in exterior.EXTERIOR}
        and len(points) == 27
        and all(x["new"] is True for x in points),
        "invalid support for exterior limits",
    )
    output = {}
    for name, radii in (("core", (2.4,)), ("tail", (5.1, 6.7))):
        tests = []
        for row in points:
            r = row["r_A"]
            if r not in radii:
                continue
            cap = core if name == "core" else tail / r**6
            tests.append(
                {
                    "r_A": r,
                    "pose": row["pose"],
                    "D_K": row["D_K"],
                    "noise_K": row["noise_K"],
                    "limit_K": cap,
                    "verdict": {str(k): exceeds(row["D_K"], row["noise_K"], k * cap) for k in (1, 2)},
                }
            )
        output[name] = {
            "points": tests,
            "counts": {
                multiplier: {
                    word: sum(x["verdict"][multiplier] == word for x in tests)
                    for word in ("inside", "outside", "unresolved")
                }
                for multiplier in ("1", "2")
            },
        }
    return output


def endpoints(rows):
    """Hold out both twists around each of the three pivots at each window edge."""
    out = []
    for row in rows:
        if row["r_A"] not in exterior.ENDPOINTS:
            continue
        targets = [x for x in row["rows"] if x["new"]]
        check([x["pose"] for x in targets] == [1, 3, 4, 6, 7, 9], "missing held-out twist")
        errors = np.array([x["forecast_K"] - x["D_K"] for x in targets])
        check(abs(row["mae_K"] - abs(errors).mean()) < 1e-12, "new twist errors do not match")
        out.append(
            {
                "r_A": row["r_A"],
                "errors_K": errors.tolist(),
                "mae_K": row["mae_K"],
                "mean_error_K": float(errors.mean()),
                "max_K": float(abs(errors).max()),
                "directions": row["directions"],
            }
        )
    check([x["r_A"] for x in out] == list(exterior.ENDPOINTS), "missing endpoint comparison")
    return out


def evaluate():
    previous = score.load_diagnostic(prior.ARCHIVE)
    study = score.load_diagnostic(exterior.SCORE)
    current = score.load_diagnostic(gas.ARCHIVE)
    check(
        study["usable"] is True
        and current["sources"][exterior.SCORE] == score.DIAGNOSTICS[exterior.SCORE]
        and current["sources"][prior.ARCHIVE] == score.DIAGNOSTICS[prior.ARCHIVE]
        and current["pose_forecast_passed"] is study["passed"],
        "unmatched controls or interpolation study",
    )
    points = [x for shell in study["radii"] if shell["r_A"] in exterior.EXTERIOR for x in shell["rows"]]
    probes = limits(points, previous["core_scale_K"], previous["tail_scale_K_A6"])
    rows = control()
    for row, earlier, latest in zip(rows, previous["rows"], current["rows"], strict=True):
        check(row["T_K"] == earlier["T_K"] == latest["T_K"], "temperature mismatch")
        row["windows"] = {}
        for model in prior.MODELS:
            window = row["windows"][model] = {}
            for method, key in (("scaled", "five"), ("linear", "linear")):
                sparse = earlier[model]["additional"]["window"][key]
                completed = latest[model][method]["bands"]["window"]["signed"]
                window[method] = {
                    "sparse": sparse,
                    "completed": completed,
                    "difference": completed - sparse,
                }
    native = rows[0]["native"]
    tests = {
        "smaller_absolute_error": {
            str(row["T_K"]): row["native"]["scaled"]["covered"]["absolute_error"]
            < row["native"]["linear"]["covered"]["absolute_error"]
            for row in rows
        },
        "twists_improve_window_100K": native["scaled"]["window"]["absolute_error"]
        < native["sparse"]["window"]["absolute_error"],
        "outside_original_limits": any(x["counts"]["1"]["outside"] for x in probes.values()),
    }
    return report(
        schema="fchem.h2.exterior-grid.v1",
        numerical_only=True,
        post_reveal=True,
        writes_to_chemdb=False,
        sources={
            k: score.DIAGNOSTICS[k]
            for k in (prior.ARCHIVE, "H2.excitation-score.json", exterior.SCORE, gas.ARCHIVE)
        },
        scope="Exposed DZ control on 2.40–6.70 A and conditional D comparisons. No contribution outside this interval.",
        unit="cm3/mol",
        rows=rows,
        endpoints=endpoints(study["radii"]),
        limits=probes,
        tests=tests,
        passed=all(tests["smaller_absolute_error"].values())
        and tests["twists_improve_window_100K"]
        and tests["outside_original_limits"],
    )


if __name__ == "__main__":
    try:
        sys.stdout.buffer.write(tilt.encode(evaluate()))
    except (ValueError, RuntimeError, TypeError, KeyError, IndexError, ArithmeticError, OSError) as exc:
        refusal(
            exc,
            "unresolved grid comparison",
            "Check the sparse and completed grids and matched references.",
        )

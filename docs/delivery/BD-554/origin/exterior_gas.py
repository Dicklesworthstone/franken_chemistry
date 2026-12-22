"""Classical sensitivities between computed grid nodes of the rigid hydrogen calculation."""

import math
import sys
from pathlib import Path

import numpy as np
from scipy.interpolate import PchipInterpolator
from scipy.special import roots_legendre

sys.path.insert(0, str(Path(__file__).resolve().parent))
import basis_limit
import excitation_gas
import exterior
import exterior_check
import gas_support
import score
import six_gas
import stretch_angles
import tilt
from study import check, number, refusal, report

ARCHIVE = "H2.exterior-gas.json"
METHODS = ("scaled", "linear")
BANDS = {"inner": (2.4, 2.7), "window": (2.7, 4.55), "near": (4.55, 5.1), "far": (5.1, 6.7)}
R = np.asarray(exterior.RADII)


def interpolate(values, x, method):
    """Interpolate a pose field only on closed support. Both rules are monotone in every input."""
    check(
        method in METHODS
        and values.shape == (9, len(R))
        and np.isfinite(values).all()
        and np.all((x >= R[0]) & (x <= R[-1])),
        "unsupported pose, interpolation rule or distance",
        "Use all nine poses at the eight tabulated distances. Obtain new electronic data outside them.",
    )
    if method == "linear":
        return np.asarray([np.interp(x, R, row) for row in values])
    return np.asarray([np.interp(-1 / x, -1 / R, row * R**6) / x**6 for row in values])


def samples(plan, result, cfg, data):
    check(
        result["usable"] is True
        and result["lock"] == score.DIAGNOSTICS[exterior.LOCK]
        and result["controls"]["checks"]
        == dict.fromkeys(("residual", "monomer", "symmetry", "recovery", "repeat"), True)
        and [shell["r_A"] for shell in result["radii"]] == list(exterior.EXTERIOR + exterior.ENDPOINTS)
        and cfg["orientations"] == plan["orientations"]
        and cfg["bond_A"] == plan["bond_A"]
        and cfg["T_K"] == plan["T_K"]
        and cfg["r_A"] == data["r_A"],
        "incompatible basis controls or grid",
        "Resolve the fragment controls and match the rigid bond, orientations and temperatures.",
    )
    _, points = gas_support.observations(cfg, data)
    noise = {k: plan["limits"]["old_noise_K"] for k in points}
    floor = result["controls"]["noise_K"]
    check(number(floor) and floor >= plan["limits"]["noise_floor_K"], "invalid sign floor")
    for shell in result["radii"]:
        check([x["pose"] for x in shell["rows"]] == list(range(1, 10)), "missing or duplicated pose")
        for row in shell["rows"]:
            k = row["pose"] - 1, row["r_A"]
            check(
                type(row["pose"]) is int
                and row["new"] is (k not in points)
                and k[1] == shell["r_A"]
                and number(row["D_K"])
                and number(row["noise_K"]),
                "invalid pose, distance or threshold",
            )
            if row["new"]:
                check(row["noise_K"] == floor, "changed absolute sign threshold")
                points[k] = row["D_K"]
                noise[k] = row["noise_K"]
            else:
                check(row["D_K"] == points[k] and row["noise_K"] == noise[k], "changed boundary pivot")
    check(set(points) == {(i, r) for i in range(9) for r in R}, "incomplete eight-distance grid")

    def table(field):
        return np.asarray([[field[i, r] for r in R] for i in range(9)])

    return table(points), table(noise)


def nodes(knots, order):
    """Keep all original reference knots, including exterior neighbors, when computing PCHIP slopes."""
    check(
        knots.ndim == 1
        and np.isfinite(knots).all()
        and np.all(np.diff(knots) > 0)
        and set(R) <= set(knots)
        and order in (32, 64),
        "incomplete integration mesh",
    )
    covered = knots[(knots >= R[0]) & (knots <= R[-1])]
    u, w = np.polynomial.legendre.leggauss(32) if order == 32 else roots_legendre(64)
    half = np.diff(covered)[:, None] / 2
    x = covered[:-1, None] + half * (1 + u)
    return x, gas_support.FACTOR * half * w * x**2


def kernel(knots, reference, weights, temperature, order):
    check(
        reference.shape == (9, len(knots))
        and np.isfinite(reference).all()
        and weights.shape == (9,)
        and np.all(weights > 0)
        and abs(weights.sum() - 1) < 1e-12
        and math.isfinite(temperature)
        and temperature > 0,
        "invalid gas reference, angular weights or temperature",
    )
    x, volume = nodes(knots, order)
    u = PchipInterpolator(knots, reference, axis=1, extrapolate=False)(x)
    return x, -weights[:, None, None] * volume * np.exp(-u / temperature)


def integrate(knots, reference, weights, temperature, grid, noise, method, order):
    x, factor = kernel(knots, reference, weights, temperature, order)
    check(
        grid.shape == noise.shape and np.isfinite(noise).all() and np.all(noise >= 0),
        "invalid sign thresholds",
    )
    # Vary all nodes together. Positive interpolation weights and monotonicity of 1-exp(-D/T)
    # make the two extremes cover any independent perturbations inside these assumed scales.
    terms = np.array(
        [
            factor * np.expm1(-interpolate(grid + sign * noise, x, method) / temperature)
            for sign in (-1, 0, 1)
        ]
    )
    check(
        np.isfinite(terms).all() and np.all(np.diff(terms, axis=0) >= 0), "nonfinite or reversed response"
    )

    def band(a, b):
        hits = (x >= a) & (x < b)
        return terms[:, :, hits].sum(axis=2)

    return {key: band(a, b) for key, (a, b) in BANDS.items()}


def describe(values):
    low, center, high = values.sum(axis=1)
    return {
        "signed": float(center),
        "low": float(low),
        "high": float(high),
        "sign": "negative" if high < 0 else "positive" if low > 0 else "unresolved",
        "poses": values[1].tolist(),
        "pose_signs": [
            "negative" if hi < 0 else "positive" if lo > 0 else "unresolved"
            for lo, hi in zip(values[0], values[2], strict=True)
        ],
    }


def summarize(knots, reference, weights, temperature, grid, noise, method, tolerance):
    def run(order):
        return integrate(knots, reference, weights, temperature, grid, noise, method, order)

    bands, finer = run(32), run(64)
    bands["outer"] = bands["near"] + bands["far"]
    bands["covered"] = bands["inner"] + bands["window"] + bands["outer"]
    finer["outer"] = finer["near"] + finer["far"]
    finer["covered"] = finer["inner"] + finer["window"] + finer["outer"]
    error = max(
        float(np.max(abs(a - b)))
        for name in bands
        for a, b in ((bands[name], finer[name]), (bands[name].sum(axis=1), finer[name].sum(axis=1)))
    )
    check(
        error <= tolerance,
        "unresolved exterior quadrature",
        "Compare the two node rules on every reference interval and refine the failing interval.",
    )
    return {"max_quadrature_difference": error, "bands": {k: describe(v) for k, v in bands.items()}}


def references(cfg, data):
    """Restore the exact same two already-corrected baseline surfaces as the support study."""
    lock, energies, _ = score.hydrogen_six()
    ctx = stretch_angles.inputs()
    check(
        cfg["orientations"] == ctx.design["orientations"]
        and cfg["bond_A"] == ctx.design["rigid_A"]
        and cfg["r_A"] == ctx.design["r_A"],
        "unmatched rigid and composite data",
    )
    step = basis_limit.steps(ctx)[0]
    for i, t in enumerate(cfg["T_K"]):
        base = six_gas.grids(ctx, lock, energies, i, step)
        yield t, excitation_gas.grids(base, data)


def ordering(bands, t):
    """Demand separation even for opposing perturbations of the two bands."""
    check(t in (100, 400), "unregistered ordering test")
    first, second = ("outer", "inner") if t == 100 else ("inner", "outer")
    a, b = bands[first], bands[second]
    return bool(a["sign"] == b["sign"] == "negative" and a["high"] < b["low"])


def evaluate():
    plan = exterior.protocol()
    result = exterior_check.archived()
    cfg, data, _ = score.hydrogen_excitation()
    grid, noise = samples(plan, result, cfg, data)
    weights = np.asarray(cfg["orientations"])[:, 3]
    knots = np.asarray(cfg["r_A"])
    rows = []
    tests = {}
    for t, fields in references(cfg, data):
        row = {"T_K": t}
        for model, (_, corrected) in gas_support.MODELS.items():
            row[model] = {
                method: summarize(
                    knots,
                    fields[corrected],
                    weights,
                    t,
                    grid,
                    noise,
                    method,
                    plan["limits"]["quadrature_cm3_mol"],
                )
                for method in METHODS
            }
        if t in (100, 400):
            tests[str(t)] = {m: ordering(row["native"][m]["bands"], t) for m in METHODS}
        rows.append(row)
    check(list(tests) == ["100", "400"] and len(rows) == 6, "missing gas temperature")
    return report(
        schema="fchem.h2.exterior-gas.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        sources={
            k: score.DIAGNOSTICS[k]
            for k in (
                exterior.LOCK,
                exterior.SCORE,
                gas_support.ARCHIVE,
                "H2.excitation-score.json",
                "H2.six-lock.json",
                "H2.six-score.json",
            )
        },
        scope="Conditional classical change on 2.40–6.70 A only. Noise scenarios are not confidence intervals.",
        unit="cm3/mol",
        radii_A=R.tolist(),
        weights=weights.tolist(),
        D_K=grid.tolist(),
        noise_K=noise.tolist(),
        ranges_A={k: list(v) for k, v in BANDS.items()},
        rows=rows,
        tests=tests,
        ordering_passed=all(all(x.values()) for x in tests.values()),
        pose_forecast_passed=result["passed"],
    )


if __name__ == "__main__":
    try:
        sys.stdout.buffer.write(tilt.encode(evaluate()))
    except (ValueError, RuntimeError, TypeError, KeyError, IndexError, ArithmeticError, OSError) as exc:
        refusal(exc, "unresolved exterior gas comparison", "Check the pinned fragments and gas grids.")

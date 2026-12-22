"""One numerical perturbation per shared input when an interior H2 distance is removed."""

import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import exterior_gas as gas
import exterior_omit as omit
import gas_support as base
import score
import tilt
from study import check, number, refusal, report

ARCHIVE = "H2.exterior-paired.json"
GUARD = 1e-10  # cm3/mol. Also require the independent quadrature check to be tighter.
R = gas.R


def direction(low, high):
    check(number(low) and number(high) and low <= high, "invalid paired range")
    return "negative" if high < -GUARD else "positive" if low > GUARD else "unresolved"


def coefficients(j, method):
    """Recover the two positive weights at the missing knot by interpolating basis vectors."""
    check(type(j) is int and 0 < j < len(R) - 1 and method in gas.METHODS, "invalid omission")
    unit = np.zeros((9, len(R)))
    unit[0, j - 1] = unit[1, j + 1] = 1
    return omit.replace_shell(unit, j, method)[:2, j]


def margin(grid, noise, t, j, method):
    """Sufficient condition for both neighbor derivatives to be positive throughout both panels.

    Write the reduced field as F + h*e. F is the full field, h is the omitted
    basis function and e is predicted minus tabulated D at that node. Apart
    from a positive factor, the derivative of the change in B2 with respect
    to a neighbor is h*c - w*expm1(h*e/T), where c is its prediction weight
    and w its full interpolation weight. Use expm1(z) <= z*exp(z) for z >= 0.
    At h=0 there is no change. The omitted node enters only the full grid.
    """
    check(
        grid.shape == noise.shape == (9, len(R))
        and np.isfinite(grid).all()
        and np.isfinite(noise).all()
        and np.all(noise >= 0)
        and number(t)
        and t > 0,
        "invalid shared input or temperature",
    )
    c = coefficients(j, method)
    largest = omit.replace_shell(grid + noise, j, method)[:, j] - (grid - noise)[:, j]
    positive = max(0.0, float(np.max(largest))) / t
    # Bound both h and w using convexity in 1/r before undoing the sixth-power scaling.
    bound = float((R[j + 1] / R[j - 1]) ** 6) if method == "scaled" else 1.0
    z = bound * positive
    # If z >= min(c), this sufficient condition already fails. Avoid an unnecessary exponential.
    gap = float(min(c)) - z * math.exp(z) if z < min(c) else 0.0
    check(gap > 1e-12, "unresolved monotonicity", "Subdivide the panels or use the independent ranges.")
    return gap


def changes(x, factor, t, grid, noise, j, method):
    """Evaluate both extrema and the nominal change, with exactly zero contribution elsewhere."""
    mask = (x > R[j - 1]) & (x < R[j + 1])
    offset = noise.copy()
    offset[:, j] *= -1
    values = []
    for sign in (-1, 0, 1):
        full = grid + sign * offset
        delta = omit.replace_shell(full, j, method) - full
        original = gas.interpolate(full, x[mask], method)
        change = gas.interpolate(delta, x[mask], method)
        terms = factor[:, mask] * np.exp(-original / t) * np.expm1(-change / t)
        values.append(terms.sum(axis=1))
    result = np.asarray(values)
    check(np.isfinite(result).all() and np.all(np.diff(result, axis=0) >= -1e-15), "inverted paired change")
    return result


def separated(rows, winner):
    """A sufficient test. Overlap of the marginal intervals alone does not prove a rank reversal."""
    rival = max(max(abs(r["low"]), abs(r["high"])) for r in rows if r is not winner)
    smallest = max(winner["low"], -winner["high"], 0.0)
    return smallest > rival + 2 * GUARD


def compare(kernels, t, grid, noise, method, earlier):
    previous = earlier["omitted"]
    check([row["omit_A"] for row in previous] == list(R[1:-1]), "different omitted distances")
    rows = []
    for j, old in enumerate(previous, 1):
        gap = margin(grid, noise, t, j, method)
        a, b = (changes(x, f, t, grid, noise, j, method) for x, f in kernels)
        diff = float(max(np.max(abs(a - b)), np.max(abs(a.sum(axis=1) - b.sum(axis=1)))))
        low, center, high = map(float, a.sum(axis=1))
        check(
            diff < GUARD / 10
            and abs(center - old["signed"]) < GUARD / 10
            and old["low"] - GUARD < low <= center <= high < old["high"] + GUARD,
            "unresolved paired integral",
            "Compare the original and reduced fields on the same mesh and refine the quadrature.",
        )
        rows.append(
            {
                "omit_A": old["omit_A"],
                "low": low,
                "signed": center,
                "high": high,
                "sign": direction(low, high),
                "derivative_margin": gap,
                "max_quadrature_difference": diff,
                "pose_low": a[0].tolist(),
                "pose_high": a[2].tolist(),
            }
        )
    winner = max(rows, key=lambda entry: abs(entry["signed"]))
    check(winner["omit_A"] == earlier["largest_signed_at_A"], "inconsistent central estimate")
    return {"omitted": rows, "largest_signed_at_A": winner["omit_A"], "separated": separated(rows, winner)}


def evaluate():
    cfg, data, _ = score.hydrogen_excitation()
    full = score.load_diagnostic(gas.ARCHIVE)
    old = score.load_diagnostic(omit.ARCHIVE)
    check(
        old["sources"][gas.ARCHIVE] == score.DIAGNOSTICS[gas.ARCHIVE]
        and old["unit"] == full["unit"] == "cm3/mol"
        and full["radii_A"] == list(R),
        "mismatched omission archive",
    )
    grid = np.array(full["D_K"])
    noise = np.array(full["noise_K"])
    knots = np.array(cfg["r_A"])
    weights = np.array(cfg["orientations"])[:, 3]
    rows = []
    for (t, fields), before in zip(gas.references(cfg, data), old["rows"], strict=True):
        check(t == before["T_K"], "changed reference temperature")
        row = {"T_K": t}
        for name, (_, after) in base.MODELS.items():
            kernels = [gas.kernel(knots, fields[after], weights, t, order) for order in (32, 64)]
            row[name] = {
                method: compare(kernels, t, grid, noise, method, before[name][method])
                for method in gas.METHODS
            }
        rows.append(row)
    check([row["T_K"] for row in rows] == [100, 150, 200, 250, 300, 400], "incomplete temperatures")
    tests = {
        "native_scaled_100_3.96_negative": rows[0]["native"]["scaled"]["omitted"][3]["sign"] == "negative",
        "native_scaled_400_2.70_positive": rows[-1]["native"]["scaled"]["omitted"][0]["sign"] == "positive",
    }
    return report(
        schema="fchem.h2.exterior-paired.v1",
        numerical_only=True,
        post_reveal=True,
        registered_after_scoring=True,
        writes_to_chemdb=False,
        sources={name: score.DIAGNOSTICS[name] for name in (gas.ARCHIVE, omit.ARCHIVE)},
        scope="Shared D errors with fixed references. No interpolation error or physical uncertainty included.",
        guard=GUARD,
        unit="cm3/mol",
        rows=rows,
        tests=tests,
        passed=all(tests.values()),
    )


if __name__ == "__main__":
    try:
        sys.stdout.buffer.write(tilt.encode(evaluate()))
    except (ValueError, RuntimeError, TypeError, KeyError, IndexError, ArithmeticError, OSError) as exc:
        refusal(exc, "unresolved shared input test", "Recover the eight-distance and omission archives.")

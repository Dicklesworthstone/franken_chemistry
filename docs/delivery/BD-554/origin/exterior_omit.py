"""Omit one entire radial shell at a time. The integration interval never changes."""

import sys
from pathlib import Path

import numpy as np
from scipy.interpolate import PchipInterpolator

sys.path.insert(0, str(Path(__file__).resolve().parent))
import exterior
import exterior_gas as gas
import exterior_grid
import gas_support as old
import score
import tilt
from study import check, refusal, report

ARCHIVE = "H2.exterior-omit.json"
R = gas.R


def replace_shell(values, j, method):
    """The masked column may be absent or arbitrary. Read its neighbors only."""
    check(
        type(j) is int and 0 < j < len(R) - 1 and method in gas.METHODS and values.shape == (9, len(R)),
        "invalid omission",
        "Withhold one interior distance and keep both endpoints.",
    )
    a, r, b = R[j - 1 : j + 2]
    left, right = (b - r) / (b - a), (r - a) / (b - a)
    if method == "scaled":
        left *= (a / r) ** 7
        right *= (b / r) ** 7
    reconstructed = np.array(values, dtype=float)
    reconstructed[:, j] = left * values[:, j - 1] + right * values[:, j + 1]
    check(np.isfinite(reconstructed).all(), "nonfinite retained energy")
    return reconstructed


def errors(grid, noise, j, method):
    """Per-pose prediction errors. The limit combines both neighbors and the observed pose."""
    predicted = replace_shell(grid, j, method)[:, j]
    radius = replace_shell(noise, j, method)[:, j] + noise[:, j]
    diffs = predicted - grid[:, j]
    return {
        "predicted_K": predicted.tolist(),
        "errors_K": diffs.tolist(),
        "threshold_K": radius.tolist(),
        "resolved": (abs(diffs) > radius).tolist(),
        "mae_K": float(abs(diffs).mean()),
        "max_K": float(abs(diffs).max()),
        "mean_K": float(diffs.mean()),
    }


def compare_energy(grid, noise):
    check(
        grid.shape == noise.shape == (9, len(R))
        and np.isfinite(grid).all()
        and np.isfinite(noise).all()
        and np.all(noise >= 0),
        "incomplete energy or noise grid",
    )
    rows = []
    for j in range(1, len(R) - 1):
        row = {"r_A": float(R[j]), "neighbors_A": [float(R[j - 1]), float(R[j + 1])]}
        for method in gas.METHODS:
            row[method] = errors(grid, noise, j, method)
        row["scaled_smaller"] = row["scaled"]["mae_K"] < row["linear"]["mae_K"]
        if R[j] in (2.7, 5.1):
            subset = list(range(9)) if R[j] == 5.1 else [0, 2, 3, 5, 6, 8]
            check_set = {"poses": [i + 1 for i in subset]}
            for method in gas.METHODS:
                err = np.array(row[method]["errors_K"])[subset]
                rad = np.array(row[method]["threshold_K"])[subset]
                check_set[method] = {
                    "mae_K": float(abs(err).mean()),
                    "low_K": float(np.maximum(0, abs(err) - rad).mean()),
                    "high_K": float((abs(err) + rad).mean()),
                }
            check_set["passed"] = check_set["scaled"]["mae_K"] < check_set["linear"]["mae_K"]
            check_set["separated"] = check_set["scaled"]["high_K"] < check_set["linear"]["low_K"]
            row["new_test"] = check_set
        rows.append(row)
    return rows


def outside(knots, weights, t, before, after, total, covered):
    """Only the older DZ comparison has both reference fields beyond the new interval."""

    def pieces(order):
        x, volume = old.quadrature(knots, order)
        u, v = (PchipInterpolator(knots, y, axis=1, extrapolate=False)(x) for y in (before, after))
        terms = -weights[:, None, None] * volume * np.exp(-u / t) * np.expm1(-(v - u) / t)
        inner = float(terms[:, x < R[0]].sum())
        tail = float(terms[:, x > R[-1]].sum())
        check(
            abs(inner + tail + covered - total) < 1e-9 and abs(total) > 1e-12,
            "different DZ support or zero total",
        )
        return np.array([inner, tail])

    check(
        knots[0] == 1.8 and knots[-1] == 19 and set(R) <= set(knots) and np.all(np.diff(knots) > 0),
        "changed DZ integration boundaries",
    )
    exact, fine = pieces(32), pieces(64)
    check(np.max(abs(exact - fine)) <= 1e-9, "unresolved DZ domain split")
    return {
        "inner": float(exact[0]),
        "tail": float(exact[1]),
        "covered": covered,
        "total": total,
        "missing_net_fraction": float(abs(exact.sum() / total)),
    }


def perturb(knots, weights, t, reference, grid, noise, method, complete):
    """One omitted knot changes only its two adjacent panels, with constant error sign per pose."""
    full = complete["bands"]["covered"]
    rows = []
    for j in range(1, len(R) - 1):
        g, n = (replace_shell(v, j, method) for v in (grid, noise))
        shifted = gas.summarize(knots, reference, weights, t, g, n, method, 1e-9)
        result = shifted["bands"]["covered"]
        poses = np.subtract(result["poses"], full["poses"])
        # Treat the two grids as independently perturbed. This is deliberately conservative.
        low, high = result["low"] - full["high"], result["high"] - full["low"]
        rows.append(
            {
                "omit_A": float(R[j]),
                "signed": float(poses.sum()),
                "absolute": float(abs(poses).sum()),
                "pose_changes": poses.tolist(),
                "low": low,
                "high": high,
                "sign": "negative" if high < 0 else "positive" if low > 0 else "unresolved",
                "max_quadrature_difference": shifted["max_quadrature_difference"],
            }
        )
    scale = max(full["signed"] - full["low"], full["high"] - full["signed"])
    worst = max(rows, key=lambda x: abs(x["signed"]))
    return {
        "omitted": rows,
        "numerical_change": scale,
        "largest_signed_at_A": worst["omit_A"],
        "largest_absolute_at_A": max(rows, key=lambda x: x["absolute"])["omit_A"],
        "exceeds_numerical": abs(worst["signed"]) > scale,
    }


def evaluate():
    cfg, data, _ = score.hydrogen_excitation()
    previous = score.load_diagnostic(old.ARCHIVE)
    control = score.load_diagnostic(exterior_grid.ARCHIVE)
    current = score.load_diagnostic(gas.ARCHIVE)
    check(
        control["sources"][gas.ARCHIVE] == score.DIAGNOSTICS[gas.ARCHIVE]
        and current["sources"][old.ARCHIVE] == score.DIAGNOSTICS[old.ARCHIVE]
        and current["radii_A"] == list(exterior.RADII),
        "different grid or control",
    )
    knots = np.array(cfg["r_A"])
    weights = np.array(cfg["orientations"])[:, 3]
    grid = np.array(current["D_K"])
    noise = np.array(current["noise_K"])
    comparisons = compare_energy(grid, noise)
    rows = []
    for (t, fields), dense, baseline, complete in zip(
        gas.references(cfg, data), control["rows"], previous["rows"], current["rows"], strict=True
    ):
        check(t == dense["T_K"] == baseline["T_K"] == complete["T_K"], "changed temperature")
        row = {"T_K": t}
        for name, (before, after) in old.MODELS.items():
            part = row[name] = {}
            part["DZ_only"] = outside(
                knots,
                weights,
                t,
                fields[before],
                fields[after],
                baseline[name]["total"],
                dense[name]["scaled"]["covered"]["reference"],
            )
            for method in gas.METHODS:
                part[method] = perturb(
                    knots, weights, t, fields[after], grid, noise, method, complete[name][method]
                )
        rows.append(row)
    check([x["T_K"] for x in rows] == [100, 150, 200, 250, 300, 400], "incomplete temperatures")
    tests = {
        "new_2.70": comparisons[0]["new_test"]["passed"],
        "new_5.10": comparisons[-1]["new_test"]["passed"],
        "native_100_exceeds_numerical": rows[0]["native"]["scaled"]["exceeds_numerical"],
        "DZ_outside_below_tenth": all(
            row["native"]["DZ_only"]["missing_net_fraction"] < 0.1 for row in (rows[0], rows[-1])
        ),
    }
    return report(
        schema="fchem.h2.exterior-omit.v1",
        numerical_only=True,
        post_reveal=True,
        writes_to_chemdb=False,
        sources={
            name: score.DIAGNOSTICS[name]
            for name in (exterior.LOCK, old.ARCHIVE, gas.ARCHIVE, exterior_grid.ARCHIVE)
        },
        scope="Sensitivity to omitting one distance. D restricted to 2.40–6.70 A. Only the exposed DZ comparison extends beyond.",
        unit="cm3/mol",
        comparisons=comparisons,
        rows=rows,
        tests=tests,
        passed=all(tests.values()),
    )


if __name__ == "__main__":
    try:
        sys.stdout.buffer.write(tilt.encode(evaluate()))
    except (ValueError, RuntimeError, TypeError, KeyError, IndexError, ArithmeticError, OSError) as exc:
        refusal(
            exc, "unresolved distance omission study", "Recover the archived eight-shell and dense grids."
        )

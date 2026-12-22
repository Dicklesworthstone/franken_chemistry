"""How much can the hydrogen tail comparison move while preserving five angular moments?"""

import sys
from itertools import combinations
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import exterior
import exterior_check as audit
import exterior_contrast as contrast
import exterior_gas as gas
import exterior_inputs as inputs
import gas_support
import score
import sparse_mean
import tilt
import well_predict
from study import check, number, refusal, report

ARCHIVE = "H2.exterior-angles.json"
GUARD = contrast.GUARD


def rules(grid):
    """All vertices of X.T @ v = X.T @ w, v >= 0, on the original nine poses."""
    check(
        len(grid) == 9
        and all(len(p) == 4 and all(map(number, p)) and p[3] > 0 for p in grid)
        and all(0 <= a <= b <= 1 for a, b, _, _ in grid),
        "expected the nine original angular poses",
    )
    u, v, z, w = well_predict.directions(grid)
    x = well_predict.harmonics(u, v, z)
    earlier = score.load_diagnostic(sparse_mean.ARCHIVE)["rule"]
    chosen = sparse_mean.quadrature(grid)
    # The earlier enumeration excludes smaller supports. Six or more columns in
    # five dimensions are dependent, so their positive weights can move both ways.
    check(
        len(chosen["indices"]) == 5
        and chosen["indices"] == earlier["indices"]
        and max(abs(np.subtract(chosen["weights"], earlier["weights"]))) < 1e-12,
        "mismatched degree-two angular rule",
    )
    vertices = []
    selected = None
    for indices in combinations(range(9), 5):
        rows = list(indices)
        a = x[rows].T
        if np.linalg.matrix_rank(a, tol=1e-12) != 5:
            continue
        y = np.linalg.solve(a, x.T @ w)
        if min(y) <= 1e-12:
            continue
        vertex = np.zeros(9)
        vertex[rows] = y
        vertices.append(vertex)
        if rows == earlier["indices"]:
            selected = len(vertices)
    vertices = np.asarray(vertices)
    check(
        len(vertices) == earlier["candidates"] == 15
        and selected is not None
        and np.max(abs(vertices @ x - w @ x)) < 1e-12,
        "incomplete positive angular rules",
    )
    return np.vstack([w, vertices]), selected


def bounds(weights, selected, values):
    """Each row is one joint endpoint, not nine independently reweighted integrals."""
    check(
        values.shape == (3, 9)
        and np.isfinite(values).all()
        and np.all(np.diff(values, axis=0) >= 0)
        and weights.shape == (16, 9)
        and np.all(weights >= 0)
        and np.all(weights[0] > 0)
        and np.max(abs(weights.sum(axis=1) - 1)) < 1e-12
        and type(selected) is int
        and 1 <= selected < len(weights),
        "invalid pose intervals or angular weights",
    )
    estimates = weights @ values.T
    vertices = estimates[1:]
    at = [
        int(f(vertices[:, j])) + 1
        for j, f in ((1, np.argmin), (1, np.argmax), (0, np.argmin), (2, np.argmax))
    ]
    return {
        "full": estimates[0].tolist(),
        "sparse": estimates[selected].tolist(),
        "nominal": [float(estimates[i, 1]) for i in at[:2]],
        "joint": [float(estimates[at[2], 0]), float(estimates[at[3], 2])],
        "witnesses": at,
    }


def energy(plan, study, pair, weights, selected):
    """Old inputs shared across poses must have a common maximizing displacement."""
    shell = next(s for s in study["radii"] if s["r_A"] == contrast.B)
    check(pair["coefficients"] == contrast.contrast(study, plan), "changed outer comparison")
    old = plan["limits"]["old_noise_K"]
    signed, direct = [], []
    signs = {}
    for i, (row, pose) in enumerate(zip(shell["rows"], pair["coefficients"]["poses"], strict=True)):
        coefficients = inputs.coefficients(i, contrast.B)
        for key, c in coefficients.items():
            check(signs.setdefault(key, c > 0) == (c > 0), "incompatible common pivot displacements")
        width = old * sum(map(abs, coefficients.values())) + row["noise_K"] * contrast.B**6
        center = row["error_K"] * contrast.B**6
        signed.append([center - width, center, center + width])
        direct.append([pose["low"], pose["difference"], pose["high"]])
    original = bounds(weights, selected, np.asarray(signed).T)
    gap = bounds(weights, selected, np.asarray(direct).T)
    # How large would the equal absolute allowance have to be for *any*
    # admissible angular rule to put the direct gap back inside the mean limit?
    gap["first_contact_K"] = max(0.0, -plan["limits"]["mean_K_A6"] - gap["nominal"][1]) / (
        contrast.A**6 + contrast.B**6
    )
    ref = next(r for r in score.load_diagnostic(inputs.ARCHIVE)["groups"] if r["r_A"] == contrast.B)
    for result, expected, key in ((original, ref, "nominal"), (gap, pair["coefficients"], "signed")):
        check(
            max(abs(np.subtract(result["full"], [expected["low"], expected[key], expected["high"]])))
            < 1e-10,
            "nine-pose error does not replay",
        )
    return original, gap


def ordering(weights, selected, bands, original):
    """The outer and inner intervals use disjoint sets of energy nodes."""
    inner = bands["inner"]
    outer = bands["near"] + bands["far"]
    for name, values in (("inner", inner), ("outer", outer)):
        earlier = original["bands"][name]
        check(
            np.max(abs(values[1] - earlier["poses"])) < GUARD
            and max(abs(values.sum(axis=1) - [earlier["low"], earlier["signed"], earlier["high"]])) < GUARD,
            "different gas bands",
        )
    # The archived contributions already include the full angular weights.
    # Undo them once. Keep each pose paired before taking the angular extremes.
    w = weights[0]
    result = bounds(weights, selected, (outer - inner[::-1]) / w)
    result["inner_max"] = float(np.max(weights[1:] @ (inner[2] / w)))
    result["outer_max"] = float(np.max(weights[1:] @ (outer[2] / w)))
    result["both_negative"] = max(result["inner_max"], result["outer_max"]) < -GUARD
    return result


def evaluate():
    plan = exterior.protocol()
    study = audit.archived()
    pair = score.load_diagnostic(contrast.ARCHIVE)
    archived = score.load_diagnostic(gas.ARCHIVE)
    cfg, data, _ = score.hydrogen_excitation()
    grid, noise = gas.samples(plan, study, cfg, data)
    weights, selected = rules(plan["orientations"])
    check(
        weights[0].tolist() == archived["weights"]
        and pair["sources"][gas.ARCHIVE] == score.DIAGNOSTICS[gas.ARCHIVE]
        and gas.BANDS["inner"][1] < gas.BANDS["near"][0]
        and gas.BANDS["near"][1] == gas.BANDS["far"][0],
        "incompatible angular or distance grid",
    )
    original, gap = energy(plan, study, pair, weights, selected)
    rows = []
    error = 0.0
    carry_error = 0.0
    for (t, fields), old, remote in zip(
        gas.references(cfg, data), archived["rows"], pair["rows"], strict=True
    ):
        check(t == old["T_K"] == remote["T_K"], "different gas temperatures")
        row = {"T_K": t}
        for name, (_, corrected) in gas_support.MODELS.items():
            outer = remote[name]
            # The earlier 32/64 comparison includes each weighted pose. Undo
            # even the smallest weight to cover every normalized redistribution.
            carry_error = max(carry_error, float(outer["max_quadrature_difference"] / min(weights[0])))
            carried = bounds(weights, selected, np.asarray(outer["by_pose"]).T / weights[0])
            check(
                max(abs(np.subtract(carried["full"], [outer["low"], outer["difference"], outer["high"]])))
                < GUARD,
                "different direct gas comparison",
            )
            row[name] = {"carry_minus_interpolated": carried}
            for method in gas.METHODS:
                coarse, fine = [
                    gas.integrate(
                        np.asarray(cfg["r_A"]), fields[corrected], weights[0], t, grid, noise, method, n
                    )
                    for n in (32, 64)
                ]
                # Bound the discrepancy for every normalized rule by the largest unweighted pose error.
                error = max(
                    error,
                    sum(
                        float(np.max(abs((coarse[k] - fine[k]) / weights[0])))
                        for k in ("inner", "near", "far")
                    ),
                )
                row[name][method] = ordering(weights, selected, fine, old[name][method])
        rows.append(row)
    check(
        max(error, carry_error) < GUARD / 10
        and [r["T_K"] for r in rows] == plan["T_K"]
        and rows[0]["T_K"] == 100
        and rows[-1]["T_K"] == 400,
        "uncertain gas comparison",
    )
    limit = plan["limits"]["mean_K_A6"]
    return report(
        schema="fchem.h2.exterior-angles.v1",
        post_reveal=True,
        numerical_only=True,
        registered_after_scoring=True,
        writes_to_chemdb=False,
        original_forecast_passed=study["passed"],
        sources={
            k: score.DIAGNOSTICS[k]
            for k in (
                exterior.LOCK,
                exterior.SCORE,
                inputs.ARCHIVE,
                contrast.ARCHIVE,
                gas.ARCHIVE,
                sparse_mean.ARCHIVE,
            )
        },
        scope="Nonnegative weights on nine fixed poses with five fixed moments. No bound between poses or change of score.",
        weights=weights.tolist(),
        sparse_index=selected,
        witness_order=["nominal low", "nominal high", "joint low", "joint high"],
        energy_unit="K A^6",
        original=original,
        direct=gap,
        unit="cm3/mol",
        ordering_quadrature_limit=error,
        carry_quadrature_limit=carry_error,
        guard=GUARD,
        rows=rows,
        tests={
            "original_nominal_below_minus_30": original["nominal"][1] < -limit,
            "original_joint_reaches_minus_30": original["joint"][1] >= -limit,
            "direct_joint_reaches_minus_30": gap["joint"][1] >= -limit,
            "carry_always_more_negative": all(
                row[key]["carry_minus_interpolated"]["joint"][1] < -GUARD
                for row in rows
                for key in gas_support.MODELS
            ),
            "native_ordering": all(
                row["native"][m]["both_negative"]
                and (
                    row["native"][m]["joint"][1] < -GUARD
                    if row["T_K"] == 100
                    else row["native"][m]["joint"][0] > GUARD
                )
                for row in (rows[0], rows[-1])
                for m in gas.METHODS
            ),
        },
    )


if __name__ == "__main__":
    try:
        check(len(sys.argv) == 1, "use the pinned angular grid only")
        sys.stdout.buffer.write(tilt.encode(evaluate()))
    except (ArithmeticError, IndexError, KeyError, OSError, RuntimeError, TypeError, ValueError) as exc:
        refusal(
            exc,
            "invalid angular comparison",
            "Restore the nine paired poses, angular moments and gas bands.",
        )

"""Score the sealed rigid hydrogen exterior differences. Numerical agreement grants no authority."""

import hashlib
import math
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import exterior
import gas_support
import score
import tilt
import triple_check
from study import check, number, read_json, refusal, report

ROOT = Path(__file__).resolve().parent / "diagnostics"


def direction(value, threshold):
    """The signed estimate remains visible even when its direction is unresolved."""
    check(number(value) and number(threshold) and threshold >= 0, "invalid sign comparison")
    return "unresolved" if abs(value) <= threshold else ("negative" if value < 0 else "positive")


def corrections(values, plan, controls):
    def delta(basis, i, radius):
        interaction = values[basis, i, radius]
        return interaction[3] - interaction[2]

    def difference(i, radius):
        return delta("tz", i, radius) - delta("dz", i, radius)

    targets = [(x["pose"] - 1, x["r_A"]) for x in plan["forecasts"]]
    repeated = [(i, r) for mode, i, r in plan["jobs"] if mode == "tight"]
    expected = {(mode, i, r) for mode in ("dz", "tz") for i, r in targets}
    expected.update((mode, i, r) for mode in ("dz_tight", "tight") for i, r in repeated)
    check(
        len(targets) == 39 and len(repeated) == 7 and len(expected) == 92 and set(values) == expected,
        "missing matched basis or tighter control",
        "Supply both full grids of new poses, with paired repeats at all seven control geometries.",
    )
    repeats = []
    for i, r in repeated:
        dz = delta("dz_tight", i, r)
        tz = delta("tight", i, r)
        repeats.append(
            {
                "pose": i + 1,
                "r_A": r,
                "dz_change_K": dz - delta("dz", i, r),
                "tz_change_K": tz - delta("tz", i, r),
                "D_change_K": tz - dz - difference(i, r),
            }
        )
    shift = max(abs(x["D_change_K"]) for x in repeats)
    noise = max(
        plan["limits"]["noise_floor_K"],
        2 * shift,
        8 * max(controls["max_monomer_K"], controls["max_symmetry_K"]),
    )
    controls.update(repeats=repeats, max_paired_repeat_K=shift, noise_K=noise)
    return {(i, r): (delta("dz", i, r), delta("tz", i, r)) for i, r in targets}


def compare(rows, radius, weights, limits):
    """Old right-angle pivots enter both shell means but never count as predictions."""
    check(
        radius in exterior.EXTERIOR + exterior.ENDPOINTS
        and [x["pose"] for x in rows] == list(range(1, 10))
        and all(
            x["r_A"] == radius
            and type(x["pose"]) is int
            and type(x["new"]) is bool
            and all(number(x[k]) for k in ("forecast_K", "D_K", "noise_K"))
            and x["noise_K"] >= 0
            and (number(x["error_K"]) if x["new"] else x["error_K"] is None)
            for x in rows
        )
        and len(weights) == 9
        and all(number(w) and w > 0 for w in weights)
        and abs(math.fsum(weights) - 1) < 1e-12,
        "incomplete exterior angular rule",
    )

    def mean(key):
        return math.fsum(x[key] * w for x, w in zip(rows, weights, strict=True))

    actual = mean("D_K")
    threshold = mean("noise_K")
    targets = [x for x in rows if x["new"]]
    check(
        [x["pose"] for x in targets]
        == ([1, 3, 4, 6, 7, 9] if radius in exterior.ENDPOINTS else list(range(1, 10))),
        "unexpected exterior scoring set",
    )
    errors = [abs(x["error_K"]) for x in targets]
    mae = math.fsum(errors) / len(errors)
    baseline = math.fsum(abs(x["D_K"]) for x in targets) / len(errors)
    mean_error = mean("forecast_K") - actual
    scale = radius**6
    tests = {
        "mae": mae * scale <= limits["mae_K_A6"],
        "maximum": max(errors) * scale <= limits["max_K_A6"],
        "improvement": mae <= limits["fraction_of_zero_mae"] * baseline,
        "negative": direction(actual, threshold) == "negative",
        "mean": abs(mean_error) * scale <= limits["mean_K_A6"],
    }
    return {
        "r_A": radius,
        "rows": rows,
        "count": len(targets),
        "mae_K": mae,
        "null_mae_K": baseline,
        "max_K": max(errors),
        "mean_K": actual,
        "mean_noise_K": threshold,
        "mean_error_K": mean_error,
        "mean_sign": direction(actual, threshold),
        "directions": {
            key: sum(x["sign"] == key for x in targets) for key in ("negative", "positive", "unresolved")
        },
        "scaled_mae_K_A6": mae * scale,
        "scaled_max_K_A6": max(errors) * scale,
        "scaled_mean_error_K_A6": mean_error * scale,
        "tests": tests,
        "passed": all(tests.values()),
    }


def score_targets(grid, plan, noise):
    check(number(noise) and noise >= plan["limits"]["noise_floor_K"], "invalid sign floor")
    cfg, data, _ = score.hydrogen_excitation()
    old_dz, old = gas_support.observations(cfg, data)
    predictions = {(x["pose"] - 1, x["r_A"]): x["D_K"] for x in plan["forecasts"]}
    check(grid.keys() == predictions.keys() and not grid.keys() & old.keys(), "changed target coverage")
    result = []
    for radius in exterior.EXTERIOR + exterior.ENDPOINTS:
        rows = []
        for i in range(9):
            key = i, radius
            if key in grid:
                dz, tz = grid[key]
                actual, pred, threshold = tz - dz, predictions[key], noise
            else:
                dz, actual = old_dz[key], old[key]
                tz, pred, threshold = dz + actual, actual, plan["limits"]["old_noise_K"]
            rows.append(
                {
                    "pose": i + 1,
                    "r_A": radius,
                    "new": key in grid,
                    "dz_K": dz,
                    "tz_K": tz,
                    "forecast_K": pred,
                    "D_K": actual,
                    "noise_K": threshold,
                    "error_K": pred - actual if key in grid else None,
                    "sign": direction(actual, threshold),
                }
            )
        result.append(compare(rows, radius, [a[3] for a in plan["orientations"]], plan["limits"]))
    return result


def evaluate(blob):
    plan = exterior.protocol()
    raw = read_json(blob)
    values, controls = triple_check.recover_jobs(raw, plan, exterior.LOCK, exterior.SCHEMA)
    grid = corrections(values, plan, controls)
    usable = all(controls["checks"].values())
    radii = score_targets(grid, plan, controls["noise_K"]) if usable else []
    return report(
        schema="fchem.h2.exterior-score.v1",
        numerical_only=True,
        post_reveal=True,
        writes_to_chemdb=False,
        lock=raw["lock"],
        input_sha256=hashlib.sha256(blob).hexdigest(),
        controls=controls,
        usable=usable,
        radii=radii,
        passed=all(x["passed"] for x in radii) if usable else None,
    )


def archived():
    raw = (ROOT / exterior.RAW).read_bytes()
    stored = score.load_diagnostic(exterior.SCORE)
    check(
        hashlib.sha256(raw).hexdigest() == score.DIAGNOSTICS[exterior.RAW]
        and tilt.encode(evaluate(raw)) == tilt.encode(stored),
        "exterior fragments or score do not replay",
        "Recover the pinned exterior fragments and score before interpreting signs.",
    )
    return stored


if __name__ == "__main__":
    try:
        check(len(sys.argv) == 2, "supply the exterior fragment file")
        sys.stdout.buffer.write(tilt.encode(evaluate(Path(sys.argv[1]).read_bytes())))
    except (ValueError, RuntimeError, TypeError, KeyError, IndexError, ArithmeticError, OSError) as exc:
        refusal(exc, "cannot score the exterior test", "Check both basis runs and all paired repeats.")

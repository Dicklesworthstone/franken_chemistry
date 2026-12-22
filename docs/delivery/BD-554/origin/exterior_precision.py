"""Dry estimate for the next H₂ precision check. No solver, resume path or new energy inputs."""

import math
import random
import sys
from collections import defaultdict
from itertools import combinations
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import exterior
import exterior_check
import exterior_gas as gas
import exterior_inputs as inputs
import score
import tilt
from study import check, number, refusal, report

ARCHIVE = "H2.exterior-precision.json"
PIVOTS = (2, 5, 8)  # one-based poses throughout this report
NEW = (3.64, 7.70)
SEED = 554670
DRAWS = 10_000


def leverage(plan, miss, floor):
    """Vary only the assumed precision. The observed centers and original verdict are fixed."""
    limit = plan["limits"]
    old = limit["old_noise_K"]
    check(
        miss["r_A"] == 6.7 and number(floor) and 0 < floor < old,
        "unmatched endpoint sensitivity",
        "Use the old 6.70 Å signed error and a smaller, positive numerical threshold.",
    )
    # One pivot serves all three twists of its tilt pair. Combine before taking absolute values.
    weights = [o[3] for o in plan["orientations"]]
    terms = defaultdict(float)
    for i, weight in enumerate(weights):
        for key, derivative in inputs.coefficients(i, 6.7).items():
            terms[key] += weight * derivative
    check(len(terms) == 12, "unexpected number of distinct old inputs")
    scenarios = []
    for n in range(4):
        for subset in combinations(PIVOTS, n):
            half = (
                math.fsum(
                    abs(value) * (floor if r == 4.55 and i + 1 in subset else old)
                    for (i, r), value in terms.items()
                )
                + miss["new_width"]
            )
            hi = miss["nominal"] + half
            scenarios.append(
                {
                    "repeat_poses": list(subset),
                    "low": miss["nominal"] - half,
                    "high": hi,
                    "below_limit": hi < -limit["mean_K_A6"],
                    "margin_to_cutoff": -limit["mean_K_A6"] - hi,
                }
            )
    check(
        all(abs(miss[key] - scenarios[0][key]) < 1e-12 for key in ("low", "high")),
        "failed to recover the original sensitivity",
    )
    singles = [s for s in scenarios if len(s["repeat_poses"]) == 1]
    tests = {
        "pose_5_most_leverage": all(singles[1]["high"] < s["high"] for s in (singles[0], singles[2])),
        "single_insufficient": all(not s["below_limit"] for s in singles),
        "poses_2_and_5_sufficient": next(
            s["below_limit"] for s in scenarios if s["repeat_poses"] == [2, 5]
        ),
    }
    return {
        "unit": "K A^6",
        "target_A": 6.7,
        "assumed_repeat_threshold_K": floor,
        "unchanged_centers": True,
        "scenarios": scenarios,
        "tests": tests,
    }


def angular_leverage(plan, design, angles):
    """Intersect the two exposed sensitivity studies without changing either frozen file."""
    # The constant, symmetric P2 and P2 product fix the three tilt-pair masses.
    # Each pivot has the same derivative for all three twists of its tilt pair.
    # Tightening a pivot therefore moves every upper endpoint by the same amount.
    rule = [o[3] for o in plan["orientations"]]
    masses = {p: math.fsum(rule[p - 2 : p + 1]) for p in PIVOTS}
    low, high = angles["original"]["joint"]
    old = plan["limits"]["old_noise_K"]
    new = design["assumed_repeat_threshold_K"]
    cutoff = -plan["limits"]["mean_K_A6"]
    check(
        design["target_A"] == 6.70
        and number(new)
        and 0 < new < old
        and len(angles["weights"]) == 16
        and angles["weights"][0] == rule
        and all(
            len(w) == 9
            and all(number(v) and v >= 0 for v in w)
            and all(abs(math.fsum(w[p - 2 : p + 1]) - masses[p]) < 1e-12 for p in PIVOTS)
            for w in angles["weights"]
        )
        and low <= angles["original"]["full"][0] < angles["original"]["full"][2] <= high,
        "inconsistent pivot masses or original sensitivity",
    )
    choices = design["scenarios"]
    check(
        [tuple(x["repeat_poses"]) for x in choices]
        == [group for n in range(4) for group in combinations(PIVOTS, n)],
        "incomplete repeat choices",
    )
    result = []
    for row in choices:
        derivative = 4.55**6 * math.fsum(masses[p] for p in row["repeat_poses"])
        reduction = (old - new) * derivative
        check(
            abs(row["low"] - angles["original"]["full"][0] - reduction) < 1e-10
            and abs(row["high"] - angles["original"]["full"][2] + reduction) < 1e-10,
            "pivot sensitivity does not reproduce the original weights",
        )
        margin = cutoff - (high - reduction)
        result.append(
            {
                "low": low + reduction,
                "high": high - reduction,
                "below_limit": margin > 0,
                "contact_K": margin / derivative if margin > 0 and derivative > 0 else None,
            }
        )
    return result


def predictions(surface):
    """3.64 Å uses only the two bracketing columns. The far rule uses only the last column."""
    radii = surface["radii_A"]
    field = surface["D_K"]
    check(
        radii == list(exterior.RADII)
        and len(field) == 9
        and all(len(row) == len(radii) and all(map(number, row)) for row in field)
        and set(NEW).isdisjoint(radii),
        "changed, incomplete or previously tested grid",
    )
    a, b, r = 3.32, 3.96, NEW[0]
    w = (1 / a - 1 / r) / (1 / a - 1 / b)
    forecasts = []
    for pose, row in enumerate(field, 1):
        left, right = row[radii.index(a)], row[radii.index(b)]
        well = ((1 - w) * left * a**6 + w * right * b**6) / r**6
        line = left + (right - left) * (r - a) / (b - a)
        forecasts.append(
            {
                "pose": pose,
                "well_K": well,
                "linear_well_K": line,
                "tail_K": row[-1] * (radii[-1] / NEW[1]) ** 6,
            }
        )
    return forecasts


def time_pairs(raw, plan):
    """Resample a whole DZ/TZ pair, never two unrelated fragment timings."""
    check(
        raw["lock"] == score.DIAGNOSTICS[exterior.LOCK]
        and [r["job"] for r in raw["rows"]] == plan["jobs"]
        and raw["workers"] == 1
        and raw["blas_threads"] == 5,
        "unmatched timing history",
    )
    times = {"main": [], "tight": []}
    rows = raw["rows"]
    for i in range(0, len(rows), 2):
        first, second = rows[i : i + 2]
        key, pose, radius = first["job"]
        mode, expected = ("main", "tz") if key == "dz" else ("tight", "tight")
        check(
            key in ("dz", "dz_tight")
            and second["job"] == [expected, pose, radius]
            and all(number(x["wall_s"]) and x["wall_s"] > 0 for x in (first, second)),
            "missing or invalid timing pair",
        )
        times[mode].append(first["wall_s"] + second["wall_s"])
    check(len(times["main"]) == 39 and len(times["tight"]) == 7, "incomplete paired timing record")
    return times


def estimate(raw, plan):
    times = time_pairs(raw, plan)
    overhead = raw["elapsed_s"] - math.fsum(x["wall_s"] for x in raw["rows"])
    check(number(overhead) and overhead >= 0, "inconsistent control time")
    startup, dispatch, cap = 20.0, 100.0, 1600.0
    counts = {"main": 21, "tight": 9}
    rng = random.Random(SEED)
    fixed = startup + overhead + dispatch
    draws = sorted(
        fixed + math.fsum(rng.choice(times[name]) for name, n in counts.items() for _ in range(n))
        for _ in range(DRAWS)
    )
    stress = fixed + sum(n * max(times[name]) for name, n in counts.items())
    peak = max(float(row["peak_MiB"]) for row in raw["rows"])
    return {
        "seed": SEED,
        "draws": DRAWS,
        "method": "Independent whole-pair resampling by profile, nearest rank, includes startup and dispatch reserve.",
        "observations": {name: len(rows) for name, rows in times.items()},
        "pairs": counts,
        "jobs": 2 * sum(counts.values()),
        "fragments": 6 * sum(counts.values()),
        "observed_overhead_s": overhead,
        "startup_s": startup,
        "dispatch_reserve_s": dispatch,
        "quantiles_s": {f"p{k}": draws[DRAWS * k // 100 - 1] for k in (10, 50, 90)},
        "observed_max_stress_s": stress,
        "proposed_limit_s": cap,
        "remaining_at_stress_s": cap - stress,
        "observed_peak_MiB": peak,
        "limit_MiB": plan["max_MiB"],
        "workers": 1,
        "blas_threads": 5,
        "fits_observed_stress": stress < cap and peak < plan["max_MiB"],
    }


def evaluate():
    plan = exterior.protocol()
    observation = exterior_check.archived()
    source = score.load_diagnostic(gas.ARCHIVE)
    sensitivity = score.load_diagnostic(inputs.ARCHIVE)
    raw = score.load_diagnostic(exterior.RAW)
    miss = next(row for row in sensitivity["groups"] if row["r_A"] == 6.7)
    check(
        observation["usable"] is True
        and observation["passed"] is False
        and sensitivity["forecast_passed"] is observation["passed"]
        and source["sources"][exterior.SCORE]
        == sensitivity["sources"][exterior.SCORE]
        == score.DIAGNOSTICS[exterior.SCORE],
        "incompatible earlier results",
    )
    info = leverage(plan, miss, observation["controls"]["noise_K"])
    budget = estimate(raw, plan)
    return report(
        schema="fchem.h2.exterior-precision.v1",
        numerical_only=True,
        post_reveal=True,
        writes_to_chemdb=False,
        dry_only=True,
        executed=False,
        sources={
            name: score.DIAGNOSTICS[name]
            for name in (exterior.LOCK, exterior.RAW, exterior.SCORE, gas.ARCHIVE, inputs.ARCHIVE)
        },
        scope="Conditional precision and feasibility only. No additional energy observations or revised verdict.",
        original_forecast_passed=observation["passed"],
        leverage=info,
        budget=budget,
        proposed={
            "estimator": "Paired counterpoise D, same geometry, bases and electronic settings as the exterior lock.",
            "previously_exposed": {"r_A": 4.55, "poses": list(PIVOTS)},
            "well_A": NEW[0],
            "tail_A": NEW[1],
            "predictions": predictions(source),
            "tighter_poses_at_each_distance": list(PIVOTS),
            "limits": plan["limits"],
            "rules": [
                "Exclude the 4.55 A repeats from prediction scoring. Report center changes and consistency with the old 1 mK scale. Never revise the original score.",
                "Retain all controls and sign rules in the exterior lock, including rotated and exchanged pairs. Withhold all scores for a partial schedule or failed control.",
                "Require both new nine-pose groups to meet all five original criteria vs zero. Also require strictly lower well MAE than the direct linear estimate.",
                "Stop after all 60 jobs or at resource refusal. A retry consumes prior time. No chained execution and no use in a gas or phase forecast.",
            ],
        },
    )


if __name__ == "__main__":
    try:
        check(
            len(sys.argv) == 1,
            "dry estimate takes no arguments",
            "Replay the archived data without a solver.",
        )
        sys.stdout.buffer.write(tilt.encode(evaluate()))
    except (
        ValueError,
        RuntimeError,
        TypeError,
        KeyError,
        StopIteration,
        IndexError,
        ArithmeticError,
        OSError,
    ) as exc:
        refusal(
            exc, "inconsistent dry estimate", "Recover the original differences and recorded timing pairs."
        )

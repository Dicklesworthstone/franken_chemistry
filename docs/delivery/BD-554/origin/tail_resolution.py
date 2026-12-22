"""Can additional H₂ tail distances separate the two scaled curves? Numerical design #2148."""

import sys
import time
from fractions import Fraction as Q
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import exterior_angles
import exterior_gas as gas
import score
import tail_bounds as bound
import tail_design
import tilt
import triple
from study import check, refusal, report

ARCHIVE = "H2.tail-resolution.json"
MIDDLE = Q("5.52")
PROBES = [(Q("5.11"), MIDDLE, Q("6.69")), (Q("5.20"), MIDDLE, Q("6.60"))]
TARGET = 5 * bound.MICRO
SOURCES = (gas.ARCHIVE, exterior_angles.ARCHIVE, tail_design.ARCHIVE)


def load(spent):
    design = tail_design.verify(score.load_diagnostic(tail_design.ARCHIVE), spent)
    old = score.load_diagnostic(gas.ARCHIVE)
    angular = score.load_diagnostic(exterior_angles.ARCHIVE)
    check(
        old["radii_A"][-2:] == [5.1, 6.7]
        and len(old["D_K"]) == 9
        and design["dry_only"]
        and not design["executed"]
        and not design["original_forecast_passed"]
        and design["chosen"]["r_A"] == 5.74
        and design["limits"]["common_K"] == float(bound.E)
        and all(not row["compatible"] for row in design["history"]),
        "changed single-distance evidence",
    )
    # Use the decimal strings of the pinned values. Normalize each angular row to mass one.
    k = tuple(bound.A**6 * Q(str(v[-2])) - bound.B**6 * Q(str(v[-1])) for v in old["D_K"])
    means = []
    for row in angular["weights"]:
        w = tuple(Q(str(x)) for x in row)
        check(min(w) >= 0 and abs(sum(w) - 1) < bound.PAD, "invalid orientation rule")
        means.append(bound.dot(k, w) / sum(w))
    check(
        len(means) == 16 and (max(means) < 0 or min(means) > 0),
        "mean contrast crosses zero",
        "Check mixtures of the signed angular extrema before assessing resolution.",
    )
    return k, means, design


def continuum(k, x):
    """Contact is bracketed with an actual impossibility bound and a feasible pair of curves."""
    common = tuple(abs(k) * bound.common(v) for v in x)
    fixed = tuple(max(Q(0), abs(k) - bound.C * bound.E) * v for v in x)
    cases = {}
    for label, e, limits in (("equal", common[1], common), ("fixed", bound.E, fixed)):
        h = limits[1]
        errors = bound.shifts(k, e, x[1])
        bound.check_witness(k, e, h, errors, x[1])
        cases[label] = {
            "contact_K": float(h),
            "bracket_K": [str(v) for v in limits],
            "errors_K": [float(z) for z in errors],
        }
    return {"contrast_K_A6": float(k), **cases}


def one(r, k):
    """Exact contact for the new measurement at one radius with the original endpoint uncertainty."""
    widths = sum(map(abs, bound.columns(r)))
    return max(Q(0), (abs(k) * bound.kernel(r) - widths * bound.E) / 2)


def three(radii, k):
    h, c, errors = bound.triplet(radii, k, bound.E)
    cols = list(zip(*(bound.columns(r) for r in radii), strict=True))
    normal = bound.cross(cols[2], cols[1])
    norm = sum(map(abs, normal))
    check(norm > 0, "dependent cancellation columns")
    signal = tuple(k * bound.kernel(r) for r in radii)
    cancellation = (
        abs(bound.dot(normal, signal)) - bound.E * sum(abs(bound.dot(normal, v)) for v in cols)
    ) / (2 * norm)
    check(cancellation <= h, "inconsistent endpoint cancellation")
    return {
        "contact_K": float(h),
        "exact_K": str(h),
        "cancel_K": float(cancellation),
        "dual": [str(v) for v in c],
        "errors_K": [str(v) for v in errors],
        "separated": 2 * (h - TARGET) > bound.PAD,
    }


def evaluate(spent):
    check(type(spent) is int and 0 <= spent < 3600, "invalid cumulative time for tail design")
    start = time.monotonic()
    deadline = start + min(600, 3600 - spent)

    def guard():
        check(
            time.monotonic() < deadline and triple.peak() < 2048,
            "tail precision time or memory budget",
            "Retain every attempt. Withhold the design if the resource checks fail.",
        )

    guard()
    k, means, design = load(spent)
    guard()
    bracket, x = bound.maximum()
    a, b = bracket
    discrete = bound.common(bound.FACTOR * bound.gap(MIDDLE) / (2 * bound.denominator(MIDDLE)))
    # Cross-check the normalization against every archived one-point contact.
    single_error = 0.0
    for row in design["search"]:
        r = Q(str(row["r_A"]))
        factor = bound.kernel(r) / (2 + sum(map(abs, bound.columns(r))))
        pair = row["pairs"]["SP"]
        single_error = max(
            single_error,
            abs(float(max(map(abs, k)) * factor) - pair["column_contact_K"]),
            abs(float(min(map(abs, means[1:])) * factor) - pair["angular_contact_K"]),
        )
    check(single_error < 1e-14, "discrete contact not reproduced")

    pose = max(range(9), key=lambda i: abs(k[i]))
    rule = min(range(1, 16), key=lambda i: abs(means[i]))
    worst, best = means[rule], k[pose]
    cases = [continuum(v, x) for v in k]
    trials = []
    for radii in PROBES:
        guard()
        trials.append(
            {
                "r_A": [float(r) for r in radii],
                "angular": three(radii, worst),
                "column": three(radii, best),
            }
        )
    fixed_low, fixed_high = (max(Q(0), abs(v) - bound.C * bound.E) for v in (worst, best))
    loss = 1 - discrete / bound.common(x[1])
    exact = [i + 1 for i, v in enumerate(k) if abs(v) <= bound.C * bound.E]
    decisions = {
        "near_grid": MIDDLE - Q("0.005") < a < b < MIDDLE + Q("0.005"),
        "grid_loss": loss < Q("0.0001"),
        "equal_overlap": abs(best) * bound.common(x[1]) <= bound.E,
        "constant_possible": bool(exact),
        "mean_contact": 6 * bound.MICRO < fixed_low * x[0] and fixed_low * x[1] < 7 * bound.MICRO,
        "column_contact": 8 * bound.MICRO < fixed_high * x[0] and fixed_high * x[1] < 10 * bound.MICRO,
        "single_overlap": one(MIDDLE, best) <= TARGET,
        "near_edges_separate": trials[0]["angular"]["separated"],
        "inset_separate": trials[1]["angular"]["separated"],
    }
    guard()
    return report(
        schema="fchem.h2.tail-resolution.v1",
        registration="fc-bd-001-1hy3g #2148",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        dry_only=True,
        executed=False,
        original_forecast_passed=False,
        all_historical_columns_rejected=True,
        sources={name: score.DIAGNOSTICS[name] for name in SOURCES},
        scope="Two fixed radial shapes, nine poses and the stated five-moment means. Contact permits overlap.",
        error_order=["S_left", "S_right", "P_left", "P_right"],
        endpoint_K=float(bound.E),
        target_K=float(TARGET),
        pad_K=float(bound.PAD),
        optimum_A=float((a + b) / 2),
        bracket_A=[str(v) for v in bracket],
        factor_bounds=[str(v) for v in x],
        grid_relative_loss_upper=float(loss),
        contact_check_K=single_error,
        pose=pose + 1,
        angular_index=rule,
        poses=cases,
        original_mean=continuum(means[0], x),
        least_favorable=continuum(worst, x),
        constant_poses=exact,
        single={
            "r_A": float(MIDDLE),
            "column_contact_K": float(one(MIDDLE, best)),
            "angular_contact_K": float(one(MIDDLE, worst)),
        },
        triplets=trials,
        tests=decisions,
        passed=all(decisions.values()),
    )


def verify(record, spent):
    check(
        tilt.encode(record) == tilt.encode(evaluate(spent)),
        "the shared-endpoint calculation does not replay",
        "Restore the pinned sources, exact contacts, witnesses and all nine outcomes including the miss.",
    )
    return record


if __name__ == "__main__":
    try:
        check(
            len(sys.argv) == 3 and sys.argv[1] == "--spent-s" and sys.argv[2].isdigit(),
            "provide cumulative seconds with --spent-s",
        )
        sys.stdout.buffer.write(tilt.encode(evaluate(int(sys.argv[2]))))
    except (KeyError, IndexError, ValueError, TypeError, RuntimeError, ArithmeticError, OSError) as exc:
        refusal(
            exc,
            "invalid tail precision calculation",
            "Check the archived endpoint values, one-point design, certificates and cumulative budget.",
        )

"""Minimum H₂ tail distances at fixed numerical allowances. Post-reveal study #2151."""

import sys
import time
from fractions import Fraction as Q
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import exterior_angles as angles
import exterior_gas as gas
import score
import tail_bounds as bound
import tail_cover as cover
import tail_design as design
import tail_pairs as pairs
import tail_resolution as prior
import tilt
import triple
from study import check, refusal, report

ARCHIVE = "H2.tail-minimum.json"
SOURCES = (gas.ARCHIVE, angles.ARCHIVE, design.ARCHIVE, prior.ARCHIVE)
E, H = bound.E, prior.TARGET


def inputs(spent):
    stored = score.load_diagnostic(prior.ARCHIVE)
    check(
        stored["post_reveal"] is stored["dry_only"] is stored["numerical_only"] is True
        and not any(
            stored[k]
            for k in ("executed", "admitted", "writes_to_chemdb", "original_forecast_passed", "passed")
        )
        and stored["all_historical_columns_rejected"]
        and [k for k, v in stored["tests"].items() if not v] == ["inset_separate"]
        and stored["sources"] == {k: score.DIAGNOSTICS[k] for k in prior.SOURCES}
        and stored["endpoint_K"] == float(E)
        and stored["target_K"] == float(H)
        and stored["pad_K"] == float(bound.PAD),
        "changed precision assumptions or previous outcomes",
    )
    k, means, _ = prior.load(spent)
    pose = max(range(9), key=lambda i: abs(k[i]))
    angular = min(range(1, 16), key=lambda i: abs(means[i]))
    check(
        pose + 1 == stored["pose"] == 4 and angular == stored["angular_index"] == 10,
        "changed extremal projections",
    )
    endpoints = [tuple(Q(str(v)) for v in row[-2:]) for row in score.load_diagnostic(gas.ARCHIVE)["D_K"]]
    vertices = []
    for row in score.load_diagnostic(angles.ARCHIVE)["weights"][1:]:
        w = tuple(Q(str(v)) for v in row)
        vertices.append(tuple(bound.dot(w, col) / sum(w) for col in zip(*endpoints, strict=True)))
    check(
        [bound.A**6 * a - bound.B**6 * b for a, b in vertices] == means[1:],
        "inconsistent endpoint means",
    )
    return k, {"angular": means[angular], "column": k[pose]}, vertices, endpoints, stored


def straight(r, group):
    """Test L at just one of the distances in a proposed set, with its own endpoint errors."""
    check(isinstance(r, Q) and bound.A < r < bound.B and group, "missing interior comparison")
    t = (r - bound.A) / (bound.B - bound.A)
    sl, sr, pl, pr = bound.columns(r)
    margins = {}
    for name, (u, v) in (("LS", (sl, sr)), ("LP", (-pl, -pr))):
        signed = [(1 - t - u) * a + (t - v) * b for a, b in group]
        gap = max(Q(0), min(signed), -max(signed))
        margins[name] = gap - E * (1 + u + v) - 2 * H
    return margins


def certificate(radii, k):
    h, dual, errors = pairs.certify(radii, k, E)
    return {
        "r_A": list(map(float, radii)),
        "contact_K": float(h),
        "exact_K": str(h),
        "dual": list(map(str, dual)),
        "errors_K": list(map(str, errors)),
        "separated": 2 * (h - H) > bound.PAD,
    }


def evaluate(spent):
    check(type(spent) is int and 0 <= spent < 3600, "invalid cumulative seconds for pair comparison")
    deadline = time.monotonic() + min(600, 3600 - spent)

    def guard():
        check(
            time.monotonic() < deadline and triple.peak() < 2048,
            "pair comparison time or memory limit",
            "Preserve all attempts and include their cost. Withhold the result if the allowance is exhausted.",
        )

    guard()
    poses, values, vertices, ends, previous = inputs(spent)
    guard()
    # The contact is nondecreasing in |K| for every fixed choice of distances.
    r, slack = cover.single(values["column"], E)
    triangle = cover.cover(values["angular"], E, H, guard)
    upper = max(Q(value) for row in triangle for value in row["upper_K"])
    rows = pairs.search(values, E, H, guard)
    grid = {}
    for label, record in rows.items():
        best = certificate(record["pair"], values[label])
        check(record["best"] == Q(best["exact_K"]), "grid and certificate disagree")
        grid[label] = {"best": best, "ties": record["ties"], "above": record["above"]}
    check(upper >= rows["angular"]["best"] or slack < 0, "grid exceeds the continuous bound")

    # The preset pair and triplet are scored regardless of the best point on the grid.
    selected = {label: certificate(pairs.PLANNED, k) for label, k in values.items()}
    margins = straight(pairs.PLANNED[0], [ends[3]])
    triplet = prior.three(prior.PROBES[0], values["angular"])
    check(
        previous["triplets"][0]
        == {
            "r_A": list(map(float, prior.PROBES[0])),
            "angular": triplet,
            "column": prior.three(prior.PROBES[0], values["column"]),
        },
        "original near-edge comparison does not reproduce",
    )
    three = straight(prior.MIDDLE, vertices)
    decisions = {
        "single_exact_overlap": slack >= 0,
        "no_angular_pair": slack >= 0 and upper <= H,
        "planned_pose_four": selected["column"]["separated"] and min(margins.values()) > bound.PAD,
        "three_every_mean": triplet["separated"] and min(three.values()) > bound.PAD,
        "best_outer": rows["column"]["pair"][1] == Q("6.69"),
        "best_threshold": H < rows["column"]["best"] < 8 * bound.MICRO,
    }
    # No claim about the minimum unless both necessity and sufficiency hold.
    sufficient = []
    normals = tuple(pairs.directions(*(pairs.data(point) for point in pairs.PLANNED)))
    for i, k in enumerate(poses):
        h = pairs.threshold(normals, k, E)
        if 2 * (h - H) > bound.PAD and min(straight(pairs.PLANNED[0], [ends[i]]).values()) > bound.PAD:
            sufficient.append(i + 1)
    check((4 in sufficient) == decisions["planned_pose_four"], "inconsistent pose-four comparison")
    guard()
    return report(
        schema="fchem.h2.tail-minimum.v1",
        registration="fc-bd-001-s5ccu #2151",
        post_reveal=True,
        numerical_only=True,
        dry_only=True,
        executed=False,
        original_forecast_passed=False,
        inset_prediction_passed=False,
        all_historical_columns_rejected=True,
        writes_to_chemdb=False,
        sources={name: score.DIAGNOSTICS[name] for name in SOURCES},
        scope="Fewest distances for three fixed radial shapes. No claim of accuracy, phase evidence or solver authorization.",
        endpoint_K=float(E),
        target_K=float(H),
        pad_K=float(bound.PAD),
        pose=4,
        angular_index=10,
        error_order=previous["error_order"],
        single={"min_at_A": str(r), "min_slack_K_A8": str(slack)},
        continuous={"triangle": triangle, "angular_upper_K": float(upper)},
        pairs_tested=len(pairs.GRID) * (len(pairs.GRID) - 1) // 2,
        grid=grid,
        planned=selected,
        pose_four_L_margins_K={name: str(v) for name, v in margins.items()},
        sufficient_poses=sufficient,
        triplet={
            "r_A": previous["triplets"][0]["r_A"],
            "angular_L_margins_K": {name: str(v) for name, v in three.items()},
            "angular_contact_K": triplet["exact_K"],
        },
        minimum_distances={
            "angular": 3 if decisions["no_angular_pair"] and decisions["three_every_mean"] else None,
            "column": 2 if decisions["single_exact_overlap"] and decisions["planned_pose_four"] else None,
        },
        tests=decisions,
        passed=all(decisions.values()),
    )


def verify(record, spent):
    check(
        tilt.encode(evaluate(spent)) == tilt.encode(record),
        "the minimum-distance calculation does not replay",
        "Recover the exact pair certificates and the full triangle proof. Preserve previous failures.",
    )
    return record


if __name__ == "__main__":
    try:
        check(
            len(sys.argv) == 3 and sys.argv[1] == "--spent-s" and sys.argv[2].isdigit(),
            "supply cumulative seconds with --spent-s",
        )
        sys.stdout.buffer.write(tilt.encode(evaluate(int(sys.argv[2]))))
    except (KeyError, IndexError, ValueError, TypeError, RuntimeError, ArithmeticError, OSError) as exc:
        refusal(
            exc,
            "invalid minimum-distance comparison",
            "Check input provenance, contact certificates, the continuous domain and cumulative time.",
        )

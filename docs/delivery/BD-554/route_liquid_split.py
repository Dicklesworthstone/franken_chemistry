"""Check the proposed equimolar calorimetry bath against a mass-conserving liquid split."""

import sys
from fractions import Fraction as F
from hashlib import sha256
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_reciprocity as r
from thermal_estimates import DomainError, check, report

FIX = "Establish the liquid phases, compositions and common temperature before interpreting calorimetry."


def trial(rows, limits):
    result = r.evaluate(rows, "both", limits=limits)
    radius = F(result["radius_J_mol"])
    if radius and len(limits) == 1:
        # A positive multiplier means the split cap actually participates.
        # A contradiction using only clearing data would give no split bound.
        (name,) = limits
        weight = F(result["hard_multipliers"].get(name, 0))
        if weight:
            result["homogeneous_minus_split_lower_J_mol"] = str(2 * radius / (16 * weight))
    return result


def panel(rows, limits, *, individual=False):
    check(rows and limits, "incomplete split test", FIX)
    joined = trial(rows, limits)
    out = {"inequalities": len(rows), "sha256": sha256(r.score.encode(rows)).hexdigest(), "simultaneous": joined}
    if individual:
        out["one_at_a_time"] = {name: trial(rows, {name: limit}) for name, limit in limits.items()}
        check(
            all(F(test["radius_J_mol"]) <= F(joined["radius_J_mol"]) for test in out["one_at_a_time"].values()),
            "inconsistent simultaneous splits",
            r.PROOF,
        )
    return out


def reduced_panel(rows, limits):
    # Retain the extra solvents only on thymol branches. Drop all constraints
    # involving each omitted binary, including its own warm split test.
    keep = (*r.CORE, (2, 5), (2, 6))
    reduced = [row for row in rows if row.crystal != 1 or max(row.a, row.b) <= 4]
    joined = panel(reduced, limits)
    drops = {}
    for pair in keep:
        subset = r.without(reduced, pair)
        active = {name: limit for name, limit in limits.items() if name != r.label(pair)}
        sub = panel(subset, active)
        check(
            F(sub["simultaneous"]["radius_J_mol"]) <= F(joined["simultaneous"]["radius_J_mol"]),
            "nonmonotone omission",
            r.PROOF,
        )
        drops[r.label(pair)] = sub
    return {**joined, "drop_one": drops}


def exposed():
    params, _, all_rows = r.study_rows()
    limits = r.phase_limits(r.warm(params))
    results = {}
    for stress, rows in all_rows.items():
        six = [row for row in rows if 5 not in (row.a, row.b)]
        core = [row for row in six if 6 not in (row.a, row.b)]
        panels = {
            "core": panel(core, limits),
            "without_5": panel(six, limits),
            "complete": panel(rows, limits, individual=True),
        }
        a, b, c = (F(test["simultaneous"]["radius_J_mol"]) for test in panels.values())
        check(a <= b <= c, "inconsistent clearing subsets", r.PROOF)
        panels["extra_solvents_only_for_thymol"] = reduced_panel(rows, limits)
        middle = F(panels["extra_solvents_only_for_thymol"]["simultaneous"]["radius_J_mol"])
        check(a <= middle <= c, "inconsistent thymol subset", r.PROOF)
        results[stress] = panels
    return report(
        scope="Exposed clearing inequalities with constant H and S extended to the proposed bath. No new forecast.",
        model="Original UNIFAC plus x(1-x)(H-TS). Assume increasing corrected partial potential on each saturation bracket.",
        test="One equimolar liquid versus equal mole amounts of two liquids at x=1/4 and 3/4. Survival cannot establish stability.",
        bath_K=float(r.BATH),
        pressure_kPa=101,
        input_sha256=r.score.INPUT,
        source_sha256=r.score.SOURCE,
        cap_H_minus_TS_J_mol={name: str(limit.rhs) for name, limit in limits.items()},
        allowance="Nonnegative widening per clearing endpoint only. The split inequalities receive no allowance.",
        by_dx=results,
        physical=DomainError("independent phase observations needed", FIX).detail,
    )


def main():
    check(sys.argv[1:] == ["--exposed"], "expected --exposed", r.order.SOURCE)
    try:
        return exposed()
    except OSError as exc:
        raise DomainError("inaccessible clearing study", r.order.SOURCE) from exc


if __name__ == "__main__":
    r.score.trial.run(main)

"""Read-only arithmetic for the sealed H2 precision proposal. No solver, fit or resume path."""

import argparse
import hashlib
import hmac
import math
import sys
from collections import Counter, defaultdict
from fractions import Fraction
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import exterior
import exterior_angles
import exterior_check
import exterior_gas
import exterior_inputs
import exterior_precision as proposal
import score
import stretch
import tilt
import triple
import triple_check
from study import DomainError, check, number, read_json, refusal, report

LEDGER = "fchem.h2.exterior-precision-ledger.v1"
PIVOT = 4.55
HISTORY = 6.70
LOCK = "c4e7e8f0f6ff36d9b1c3baa0d22de0453aaea26500c8667fa5d27c4d040e9c2a"
FRAGMENTS = (("H", "ghost-H"), ("ghost-H", "H"), ("H", "H"))
READ_LIMIT = 2 * 1024 * 1024
LEDGER_KEYS = {
    "schema",
    "lock",
    "colour",
    "admitted",
    "grants",
    "post_reveal",
    "numerical_only",
    "writes_to_chemdb",
    "pyscf",
    "workers",
    "blas_threads",
    "prior_charge_s",
    "elapsed_s",
    "rows",
    "input_kind",
    "schedule_sha256",
}
STATE_KEYS = {
    "atoms_A",
    "energies",
    "electrons",
    "orbitals",
    "calls",
    "residual",
    "independent",
    "reference",
}


def schedule():
    """One ordering of the proposed pairs. Ledger poses use the zero-based triple.py convention."""
    jobs = []
    for radius in (PIVOT, *proposal.NEW):
        for pose in proposal.PIVOTS if radius == PIVOT else range(1, 10):
            modes = ("dz", "tz", "dz_tight", "tight") if pose in proposal.PIVOTS else ("dz", "tz")
            jobs.extend([mode, pose - 1, radius] for mode in modes)
    return jobs


def protocol():
    """Keep the dry proposal distinct from the original 92-job experiment."""
    dry = score.load_diagnostic(proposal.ARCHIVE)
    previous = exterior.protocol()
    result = exterior_check.archived()
    surface = score.load_diagnostic(exterior_gas.ARCHIVE)
    design, budget = dry["proposed"], dry["budget"]
    jobs = schedule()
    check(
        score.DIAGNOSTICS[proposal.ARCHIVE] == LOCK
        and dry["dry_only"] is True
        and dry["executed"] is False
        and dry["original_forecast_passed"] is result["passed"] is False
        and result["usable"] is True
        and all(score.DIAGNOSTICS[k] == v for k, v in dry["sources"].items())
        and design["predictions"] == proposal.predictions(surface)
        and design["limits"] == previous["limits"]
        and (design["well_A"], design["tail_A"]) == proposal.NEW
        and design["previously_exposed"] == {"r_A": PIVOT, "poses": list(proposal.PIVOTS)}
        and design["tighter_poses_at_each_distance"] == list(proposal.PIVOTS)
        and budget["workers"] == previous["workers"] == 1
        and budget["blas_threads"] == previous["blas_threads"] == 5
        and budget["limit_MiB"] == previous["max_MiB"] == 13000
        and budget["jobs"] == len(jobs) == 60
        and budget["fragments"] == 3 * len(jobs)
        and budget["pairs"] == {"main": 21, "tight": 9}
        and budget["proposed_limit_s"] == 1600,
        "incompatible precision proposal",
        "Restore the archived proposal and the previously exposed rigid-pair controls.",
    )
    # The old lock contains a different job list, forecast population and time limit.
    plan = {
        k: previous[k]
        for k in (
            "orientations",
            "bond_A",
            "hartree_K",
            "pyscf",
            "basis",
            "orbitals",
            "frozen",
            "levels",
            "max_MiB",
            "blas_threads",
            "workers",
            "tolerances",
            "limits",
        )
    }
    reserve = budget["startup_s"] + budget["dispatch_reserve_s"]
    plan.update(
        jobs=jobs,
        ledger_schema=LEDGER,
        proposal_sha256=LOCK,
        fixed_charge_s=reserve,
        total_limit_s=budget["proposed_limit_s"],
        max_s=budget["proposed_limit_s"] - reserve,
        predictions=design["predictions"],
        rules=design["rules"],
    )
    return plan


def schedule_digest(plan):
    """Identify a public plan. This checksum says nothing about who ran the jobs."""
    return hashlib.sha256(tilt.encode(plan)).hexdigest()


def historical_replay(plan):
    """Subtract inside each fragment first. Use only publicly exposed energies."""
    dz_raw = score.load_diagnostic("H2.excitation.json")
    tz_raw = score.load_diagnostic(triple.RAW)
    reference = score.load_diagnostic("H2.excitation-score.json")
    surface = score.load_diagnostic(exterior_gas.ARCHIVE)
    keys = {(i, r) for mode, i, r in plan["jobs"] if mode == "dz"}
    factor = plan["hartree_K"]

    def subtract(changes):
        a, b, dimer = changes
        return math.fsum((dimer, -a, -b)) * factor

    dz = {
        (i, r): subtract(f["ci"]["total"] - f["direct"][3] for f in row["hartree"])
        for row in dz_raw["rows"]
        for mode, i, r in [row["job"]]
        if mode == "main" and (i, r) in keys
    }
    tz = {
        (i, r): subtract(f["energies"][3] - f["energies"][2] for f in row["hartree"])
        for row in tz_raw["rows"]
        for mode, i, r in [row["job"]]
        if mode == "tz" and (i, r) in keys
    }
    check(
        dz.keys() == keys and tz.keys() == {(p - 1, PIVOT) for p in proposal.PIVOTS},
        "historical control coverage changed",
    )
    baseline = reference["errors"]["excitation"]["actual_K"]
    discrepancy = max(abs(x - baseline[i][reference["r_A"].index(r)]) for (i, r), x in dz.items())
    movement = max(
        abs((x - dz[i, r]) - surface["D_K"][i][surface["radii_A"].index(r)]) for (i, r), x in tz.items()
    )
    check(max(discrepancy, movement) < 1e-9, "old pivot or DZ control does not reproduce")
    return {
        "DZ_pairs": len(dz),
        "TZ_pairs": len(tz),
        "new_TZ_pairs": 0,
        "max_DZ_discrepancy_K": discrepancy,
        "max_pivot_discrepancy_K": movement,
        "sources": {
            name: score.DIAGNOSTICS[name]
            for name in (
                "H2.excitation.json",
                "H2.excitation-score.json",
                triple.RAW,
                exterior.LOCK,
                exterior.RAW,
                exterior.SCORE,
                exterior_gas.ARCHIVE,
            )
        },
    }


def preview():
    plan = protocol()
    return report(
        schema="fchem.h2.exterior-precision-schedule.v1",
        numerical_only=True,
        post_reveal=True,
        writes_to_chemdb=False,
        original_forecast_passed=False,
        executed=False,
        authorized=False,
        schedule_sha256=schedule_digest(plan),
        historical_replay=historical_replay(plan),
        plan=plan,
        scope="Read-only proposal. No new observations or authorization. Jobs are zero-based, poses one-based.",
    )


def atoms(plan, job, labels):
    """Return the declared nuclei and ghost positions in Angstrom, in the solver's order."""
    mode, i, radius = job
    bond = plan["bond_A"]
    positions = stretch.geometry(plan["orientations"][i], radius, bond, bond)
    a, b = labels
    rows = [[label, *xyz.tolist()] for label, xyz in zip((a, a, b, b), positions, strict=True)]
    if triple.MODES[mode][1] == "tight":
        rows = [[label, z, x, y] for label, x, y, z in rows[2:] + rows[:2]]
    return rows


def check_layout(raw, plan):
    """Check reported geometry independently of whether the numerical control tolerances pass."""
    check(
        isinstance(raw, dict)
        and raw.keys() == LEDGER_KEYS
        and raw["input_kind"] in ("synthetic", "unverified")
        and isinstance(raw["schedule_sha256"], str)
        and raw["schedule_sha256"].isascii()
        and hmac.compare_digest(raw["schedule_sha256"], schedule_digest(plan))
        and isinstance(raw["rows"], list)
        and len(raw["rows"]) == len(plan["jobs"]),
        "incomplete or differently registered precision ledger",
        "Supply all 60 jobs under the unchanged precision schedule. Partial scores are withheld.",
    )
    for row, job in zip(raw["rows"], plan["jobs"], strict=True):
        check(
            isinstance(row, dict)
            and row.keys() == {"job", "hartree", "peak_MiB", "wall_s"}
            and row["job"] == job
            and isinstance(row["hartree"], list)
            and len(row["hartree"]) == 3,
            "changed precision job, order or fragment count",
        )
        for fragment, labels in zip(row["hartree"], FRAGMENTS, strict=True):
            check(isinstance(fragment, dict) and fragment.keys() == STATE_KEYS, "wrong state fields")
            observed = fragment["atoms_A"]
            check(isinstance(observed, list) and len(observed) == 4, "missing molecular coordinates")
            for actual, expected in zip(observed, atoms(plan, job, labels), strict=True):
                check(
                    isinstance(actual, list)
                    and len(actual) == 4
                    and actual[0] == expected[0]
                    and all(
                        number(x) and abs(x - y) <= 5e-12
                        for x, y in zip(actual[1:], expected[1:], strict=True)
                    ),
                    "wrong ghost, orientation or exchange",
                    "Recover both ghost calculations and the dimer at the prescribed positions.",
                )


def check_dispatch(raw, plan):
    """Check the runner's two start deadlines after recover_jobs validates every time."""
    prior = raw["prior_charge_s"]
    elapsed = Fraction(raw["elapsed_s"])
    last = Fraction(raw["rows"][-1]["wall_s"])
    # One worker, sequential jobs. All unassigned time might precede the last job.
    # Subtract its duration from elapsed, including the overhead in the upper bound.
    # recover_jobs already checked that the exact sum fits in the reported time.
    check(
        prior < plan["max_s"] - 180
        and prior + elapsed - last < plan["max_s"] - 100,
        "late or unresolved precision dispatch",
        "Supply a complete sequential run whose reported times establish both start deadlines.",
    )


def paired(values, plan, controls):
    """Form the TZ minus DZ difference only after full counterpoise at each level."""

    def single(mode, i, r):
        energies = values[mode, i, r]
        return energies[3] - energies[2]

    grid = {}
    repeats = []
    for mode, i, r in plan["jobs"]:
        if mode != "dz":
            continue
        dz, tz = single("dz", i, r), single("tz", i, r)
        grid[i, r] = tz - dz
        if i + 1 in proposal.PIVOTS:
            a, b = single("dz_tight", i, r), single("tight", i, r)
            repeats.append(
                {
                    "pose": i + 1,
                    "r_A": r,
                    "dz_change_K": a - dz,
                    "tz_change_K": b - tz,
                    "D_change_K": (b - a) - (tz - dz),
                }
            )
    check(len(grid) == 21 and len(repeats) == 9, "incomplete paired control grid")
    shift = max(abs(row["D_change_K"]) for row in repeats)
    threshold = max(
        plan["limits"]["noise_floor_K"],
        2 * shift,
        8 * max(controls["max_monomer_K"], controls["max_symmetry_K"]),
    )
    check(number(threshold) and all(map(number, grid.values())), "nonfinite correction or sign floor")
    controls.update(repeats=repeats, max_paired_repeat_K=shift, noise_K=threshold)
    return grid


def sensitivity(grid, noise, plan):
    """Condition the *historical* mean on updated pivot centers. Never replace its failed score."""
    old = score.load_diagnostic(exterior_gas.ARCHIVE)
    angles = score.load_diagnostic(exterior_angles.ARCHIVE)
    history = score.load_diagnostic(exterior.SCORE)
    (shell,) = (s for s in history["radii"] if s["r_A"] == HISTORY)
    check(
        shell["passed"] is False and len(angles["weights"]) == 16, "missing original miss or angular rule"
    )
    old_noise = plan["limits"]["old_noise_K"]
    changes = []
    for pose in proposal.PIVOTS:
        i = pose - 1
        original = old["D_K"][i][old["radii_A"].index(PIVOT)]
        current = grid[i, PIVOT]
        change = current - original
        changes.append(
            {
                "pose": pose,
                "old_D_K": original,
                "D_K": current,
                "change_K": change,
                "sign": exterior_check.direction(current, noise),
                "center_within_old_scale": abs(change) <= old_noise,
                "intervals_overlap": abs(change) <= old_noise + noise,
            }
        )

    def interval(weights):
        terms = defaultdict(float)
        for i, weight in enumerate(weights):
            for key, derivative in exterior_inputs.coefficients(i, HISTORY).items():
                terms[key] += weight * derivative
        # Sum derivatives for the same input before taking any absolute values.
        target = math.fsum(w * row["D_K"] for w, row in zip(weights, shell["rows"], strict=True))
        center = (
            math.fsum(
                c * (grid[i, r] if r == PIVOT else old["D_K"][i][old["radii_A"].index(r)])
                for (i, r), c in terms.items()
            )
            - HISTORY**6 * target
        )
        width = math.fsum(abs(c) * (noise if r == PIVOT else old_noise) for (_, r), c in terms.items())
        width += HISTORY**6 * history["controls"]["noise_K"] * math.fsum(weights)
        return [center - width, center, center + width]

    primary, *vertices = map(interval, angles["weights"])
    return {
        "pivot_changes": changes,
        "angular_rule_sha256": score.DIAGNOSTICS[exterior_angles.ARCHIVE],
        "original_scaled_mean_error_K_A6": shell["scaled_mean_error_K_A6"],
        "conditional_low_center_high_K_A6": primary,
        "conditional_angular_range_K_A6": [min(v[0] for v in vertices), max(v[2] for v in vertices)],
        "original_forecast_passed": False,
    }


def compare(grid, radius, noise, plan):
    """Apply all five preregistered criteria to nine new poses. The well adds a strict comparator."""
    check(
        radius in proposal.NEW and number(noise) and noise >= plan["limits"]["noise_floor_K"],
        "invalid new radius or sign floor",
    )
    well = radius == proposal.NEW[0]
    weights = [a[3] for a in plan["orientations"]]
    rows = []
    for i, pred in enumerate(plan["predictions"]):
        actual = grid[i, radius]
        forecast = pred["well_K" if well else "tail_K"]
        row = {
            "pose": i + 1,
            "D_K": actual,
            "forecast_K": forecast,
            "error_K": forecast - actual,
            "sign": exterior_check.direction(actual, noise),
        }
        if well:
            row["linear_error_K"] = pred["linear_well_K"] - actual
        rows.append(row)
    check(len(rows) == 9, "missing comparison")

    def weighted(field):
        return math.fsum(w * row[field] for w, row in zip(weights, rows, strict=True))

    def mae(field):
        return math.fsum(abs(row[field]) for row in rows) / len(rows)

    scale, limits = radius**6, plan["limits"]
    error, null = mae("error_K"), mae("D_K")
    worst = max(abs(row["error_K"]) for row in rows)
    mean = weighted("D_K")
    sign = exterior_check.direction(mean, noise * math.fsum(weights))
    signed = scale * (weighted("forecast_K") - mean)
    tests = {
        "mae": scale * error <= limits["mae_K_A6"],
        "maximum": scale * worst <= limits["max_K_A6"],
        "improvement": error <= limits["fraction_of_zero_mae"] * null,
        "negative": sign == "negative",
        "mean": abs(signed) <= limits["mean_K_A6"],
    }
    if well:
        tests["beats_linear"] = error < mae("linear_error_K")
    counts = Counter(row["sign"] for row in rows)
    return {
        "r_A": radius,
        "rows": rows,
        "count": len(rows),
        "mae_K": error,
        "null_mae_K": null,
        "linear_mae_K": mae("linear_error_K") if well else None,
        "mean_K": mean,
        "mean_sign": sign,
        "scaled_mean_error_K_A6": signed,
        "scaled_mae_K_A6": scale * error,
        "scaled_max_K_A6": scale * worst,
        "directions": {s: counts[s] for s in ("negative", "positive", "unresolved")},
        "tests": tests,
        "passed": all(tests.values()),
    }


def evaluate(blob, expected):
    """Check a complete supplied receipt. No inferred authority or eligibility for any ledger."""
    check(
        len(blob) <= READ_LIMIT
        and isinstance(expected, str)
        and expected.isascii()
        and hmac.compare_digest(hashlib.sha256(blob).hexdigest(), expected),
        "wrong ledger digest",
        "Check the input size and the receipt digest retained by the independent custodian.",
    )
    raw, plan = read_json(blob), protocol()
    check_layout(raw, plan)
    prior = historical_replay(plan)
    values, controls = triple_check.recover_jobs(raw, plan, proposal.ARCHIVE, LEDGER)
    check_dispatch(raw, plan)
    grid = paired(values, plan, controls)
    usable = all(controls["checks"].values())
    pivots = sensitivity(grid, controls["noise_K"], plan) if usable else None
    groups = [compare(grid, r, controls["noise_K"], plan) for r in proposal.NEW] if usable else []
    result = report(
        schema="fchem.h2.exterior-precision-check.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        authorized=False,
        input_kind=raw["input_kind"],
        input_sha256=expected,
        schedule_sha256=raw["schedule_sha256"],
        proposal_sha256=LOCK,
        original_forecast_passed=False,
        historical_replay=prior,
        scope="Conditional arithmetic on supplied values only. No independent custody, solver proof or gas inference.",
        charged_s=raw["prior_charge_s"] + raw["elapsed_s"] + plan["fixed_charge_s"],
        peak_MiB=max(row["peak_MiB"] for row in raw["rows"]),
        controls=controls,
        usable=usable,
        sensitivity=pivots,
        radii=groups,
        passed=all(g["passed"] for g in groups) if usable else None,
    )
    if not usable:
        failed = sorted(name for name, ok in controls["checks"].items() if not ok)
        result.update(
            refusal="FCHEM-RUNG-OUT-OF-DOMAIN",
            cause="Failed electronic controls for " + ", ".join(failed),
            fix="Withhold both groups. Resolve the failed controls in an independently authorized study.",
        )
    return result


class Arguments(argparse.ArgumentParser):
    def error(self, message):
        raise DomainError(
            "unsupported precision arguments", "Supply both --ledger and --sha256, or neither."
        )


def main():
    parser = Arguments(description=__doc__, allow_abbrev=False)
    parser.add_argument("--ledger", type=Path, help="previously produced precision receipt")
    parser.add_argument("--sha256", help="independently retained digest of that receipt")
    try:
        opts = parser.parse_args()
        check((opts.ledger is None) == (opts.sha256 is None), "supply both ledger and digest, or neither")
        if opts.ledger is None:
            result = preview()
        else:
            check(opts.ledger.is_file(), "supply a complete ledger file")
            with opts.ledger.open("rb") as stream:
                result = evaluate(stream.read(READ_LIMIT + 1), opts.sha256)
        sys.stdout.buffer.write(tilt.encode(result))
    except (
        ValueError,
        TypeError,
        KeyError,
        AttributeError,
        IndexError,
        ArithmeticError,
        OSError,
        RecursionError,
    ) as exc:
        refusal(
            exc,
            "malformed precision receipt",
            "Recover the complete schedule with all three fragments per job.",
        )


if __name__ == "__main__":
    main()

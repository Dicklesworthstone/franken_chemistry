"""Compare the locked six-zeta predictions to direct correlation on paired normal-hydrogen paths."""

import json
import sys
import time
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import basis_limit
import five_zeta_check
import matched_tail
import score
import six_check
import six_zeta as plan
import stretch_angles
import stretch_basis_paths
from study import check, refusal, report

ARCHIVE = "H2.six-gas.json"
ORIGINAL = ("finite", *plan.POWERS, "direct", "full", "continued")
METHODS = (*ORIGINAL, "prior", "fixed")
MATCHED = ("finite", "full", "continued")
PAIR_LIMITS = {"update": 0.10, "reference": 0.02, "reference_limit": 0.02}


def grids(ctx, lock, energies, index, previous):
    """The common RHF control isolates correlation. Only full and continued include 6Z RHF."""
    check(energies["integrate"] is True, "unresolved sixth-basis controls")
    base = ctx.surfaces["high_rigid"] + ctx.composite[:, :, 0, 2]
    base = base + ctx.composite[:, :, index + 1, 2]
    out = {"rigid": ctx.surfaces["rigid"], "finite": base}
    for key in plan.POWERS:
        out[key] = base + lock["predictions_K"][key]
    step = np.asarray(energies["step_K"])
    out["direct"] = base + step
    out["full"] = out["direct"] + energies["rhf_step_K"]
    out["continued"] = out["full"] + basis_limit.factor(6, 3) * step
    out["prior"] = base + basis_limit.factor(5, 3) * previous
    out["fixed"] = out["direct"] + basis_limit.factor(6, 3) * step
    # Under a pure inverse cube, extending either pair would give the same limit.
    check(
        np.allclose(
            out["prior"] - out["fixed"], (216 / 91) * (out["primary"] - out["direct"]), rtol=0, atol=1e-10
        ),
        "inconsistent inverse-cube continuation",
    )
    return out


def comparisons(row, fields, weights, radii):
    """Pair paths before estimating uncertainty, including the separate fixed-RHF check."""

    def difference(name, reference):
        delta = row["classical"][name] - row["classical"][reference]
        block = np.subtract(row["blocks"][name], row["blocks"][reference])
        return {
            "classical": delta,
            "quantum": stretch_basis_paths.statistics(block),
            "bands": five_zeta_check.bands(
                (radii, fields[reference]), (radii, fields[name]), weights, row["T_K"], delta
            ),
        }

    row["errors"] = {k: difference("finite" if k == "zero" else k, "direct") for k in ("zero", *plan.POWERS)}
    row["pair"] = {
        "update": difference("fixed", "prior"),
        "reference": difference("full", "direct"),
        "reference_limit": difference("continued", "fixed"),
        "net": difference("continued", "prior"),
    }


def assess(lock, rows):
    schedule = score.load_diagnostic("H2.basis-limit-lock.json")
    check(
        [r["T_K"] for r in rows] == lock["T_K"] == schedule["T_K"]
        and [r["seeds"] for r in rows] == schedule["inner"]
        and all([r["matched"][k]["seeds"] for r in rows] == schedule["outer"] for k in MATCHED)
        and all(list(r["blocks"]) == list(METHODS) and list(r["matched"]) == list(MATCHED) for r in rows),
        "different sixth-basis gas comparison",
    )
    limits = lock["limits"]

    def size(item):
        return abs(item["mean"]) + 3 * item["SE"]

    decisions = {}
    for key in lock["predictions_K"]:
        decisions[key] = [
            abs(row["errors"][key]["classical"]) <= limits["gas"]
            and size(row["errors"][key]["quantum"]) <= limits["gas"]
            for row in rows
        ]
    sign = []
    for row in rows:
        x = row["matched"]["full"]["combined"]
        sign.append((-1 if row["T_K"] == 100 else 1) * x["mean"] > 3 * x["SE"])
    joins = all(
        size(m["quantum_correction"]) < limits["tail"]
        and all(size(z) < limits["switch"] for z in m["switch_changes"])
        for row in rows
        for m in row["matched"].values()
    )
    slices = all(
        size(v["last_step"]) <= limits["slice"]
        for r in rows
        for v in [*(r["quantum"][k] for k in ORIGINAL), *(m["combined"] for m in r["matched"].values())]
    )
    return {
        "limits": decisions,
        "sign": sign,
        "joins": joins,
        "slices": slices,
        "passed": all(decisions["primary"]) and all(sign) and joins and slices,
    }


def assess_pair(rows):
    check([r["T_K"] for r in rows] == [100, 150, 200, 250, 300, 400], "missing basis-pair comparisons")
    tests = {}
    for name, limit in PAIR_LIMITS.items():
        values = [row["pair"][name] for row in rows]
        tests[name] = [
            abs(x["classical"]) <= limit and abs(x["quantum"]["mean"]) + 3 * x["quantum"]["SE"] <= limit
            for x in values
        ]
    return {"limits": PAIR_LIMITS, "within": tests, "passed": all(all(x) for x in tests.values())}


def evaluate():
    start = time.monotonic()
    lock = plan.protocol()
    result = score.load_diagnostic(plan.SCORE)
    check(
        result["integrate"] is True
        and result["input_sha256"] == score.DIAGNOSTICS[plan.RAW]
        and result
        == six_check.evaluate((Path(__file__).resolve().parent / "diagnostics" / plan.RAW).read_bytes()),
        "ineligible electronic evidence",
    )
    ctx = stretch_angles.inputs()
    original, old = score.hydrogen_basis_limit()
    check(
        original == basis_limit.design(ctx)
        and original["T_K"] == lock["T_K"]
        and ctx.design["orientations"] == lock["orientations"]
        and ctx.design["r_A"] == lock["r_A"]
        and ctx.design["rigid_A"] == lock["bond_A"],
        "mismatched sixth-basis controls",
    )
    coeff = matched_tail.inputs()[2]
    correlation = basis_limit.steps(ctx)[0]
    rows = []
    deadline = start + lock["gas_limit_s"]
    for i, t in enumerate(lock["T_K"]):
        fields = grids(ctx, lock, result, i, correlation)
        row = basis_limit.integrate(ctx, original, fields, coeff, i, deadline, METHODS, MATCHED)
        previous = old["rows"][i]
        check(
            row["seeds"] == previous["seeds"]
            and row["matched"]["finite"] == previous["matched"]["finite"]
            and row["blocks"]["finite"] == previous["blocks"]["finite"]
            and row["blocks"]["prior"] == previous["blocks"]["mp2"]
            and row["classical"]["prior"] == previous["classical"]["mp2"],
            "different inner seeds or exterior control",
        )
        angles = np.asarray(lock["orientations"])[:, 3]
        comparisons(row, fields, angles, lock["r_A"])
        rows.append(row)
        check(time.monotonic() < deadline, "sixth-basis integration exceeded budget")
        print(f"Sixth-basis gas at {t} K in {time.monotonic() - start:.1f}s", file=sys.stderr, flush=True)
    return report(
        schema="fchem.h2.six-gas.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        source=score.DIAGNOSTICS[plan.SCORE],
        B2_unit="cm3/mol",
        methods=list(METHODS),
        matched=list(MATCHED),
        bands_A=list(five_zeta_check.BANDS),
        rows=rows,
        checks=assess(lock, rows),
        pair_checks=assess_pair(rows),
    )


if __name__ == "__main__":
    try:
        print(json.dumps(evaluate(), indent=2, allow_nan=False))
    except (ValueError, KeyError, TypeError, IndexError, ArithmeticError, RuntimeError, OSError) as exc:
        refusal(
            exc, "unresolved sixth-basis gas", "Check prediction controls, path pairing and exterior joins."
        )

"""Sensitivity to a two-point continuation of the rigid basis steps with the existing H2 bond model."""

import argparse
import json
import math
import sys
import time
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import coupled
import five_zeta
import five_zeta_check
import matched_tail as tail
import nuclear
import quintet_lock
import rotor_paths
import score
import stretch_angles
import stretch_basis_paths
import stretch_paths
from study import check, number, refusal, report

LOCK = "H2.basis-limit-lock.json"
ARCHIVE = "H2.basis-limit.json"
POWERS = {"primary": 3, "slow": 2.5, "fast": 3.5}
MATCHED = ("finite", *POWERS)
METHODS = (*MATCHED, "mp2", "increment", "total_mp2")
SOURCES = (
    "H2.qz.json",
    "H2.5z.json",
    "H2.cc-tz.json",
    "H2.well.json",
    "H2.stretch-basis-score.json",
    "H2.stretch-basis-paths.json",
    "H2.asymptote-score.json",
    "H2.matched-tail.json",
)


def factor(n, power):
    """Multiplier of E(n) - E(n-1) for E(n) = limit + c / n**power."""
    check(type(n) is int and n >= 2 and number(power) and power > 0, "invalid basis step")
    return 1 / math.expm1(power * math.log1p(1 / (n - 1)))


def design(ctx):
    prior = ctx.baseline
    outer = score.load_diagnostic("H2.matched-tail.json")
    temperatures = [row["T_K"] for row in prior["rows"]]
    inner_seeds = [r["seeds"] for r in prior["rows"]]
    outer_seeds = [r["seeds"] for r in outer["rows"]]
    check(
        temperatures == [r["T_K"] for r in outer["rows"]] == [100, 150, 200, 250, 300, 400]
        and list(tail.STARTS) == [11, 14, 16]
        and prior["cutoff_A"] == tail.EDGE == 19
        and prior["effective_A"] == ctx.lengths[2]
        and prior["odd_fraction"] == 0.75
        and prior["slices"] == [16, 32, 64]
        and prior["samples"] == 8192
        and all(len(s) == 8 for s in inner_seeds + outer_seeds)
        and len({x for group in inner_seeds + outer_seeds for x in group}) == 96,
        "different bonded gas or outer schedule",
    )
    return report(
        schema="fchem.h2.basis-limit-lock.v1",
        retrospective=True,
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        sources={k: score.DIAGNOSTICS[k] for k in SOURCES},
        T_K=temperatures,
        inner=inner_seeds,
        outer=outer_seeds,
        **{
            k: prior[k]
            for k in ("effective_A", "odd_fraction", "samples", "slices", "molecular_g_mol", "cutoff_A")
        },
        powers=POWERS,
        methods=list(METHODS),
        joins_A=list(tail.STARTS),
        matched=list(MATCHED),
        limits={"baseline": 1e-10, "slices": 0.05, "switch": 0.05, "join": 0.001, "change_100": [-1.5, -0.2]},
        time_limit_s=720,
        rules=[
            "Rigid MP2 correlation 4/5 and CCSD(T) minus MP2 increment 3/4. Fix 5Z RHF and all bond responses.",
            "At power 3 also move each step alone and test continuing total MP2 with the increment.",
            "Positive finite cutoff and negative primary cutoff and three continued matched estimates at 100 K.",
            "Primary matched minus finite matched at 100 K inside the change interval. Other matched temperatures positive.",
            "At every temperature the isolated MP2 decrease exceeds the absolute increment change.",
            "Use three sampling SE on all comparisons. No empirical selection or assertion of convergence.",
        ],
    )


def steps(ctx):
    """Recover differences of matched rigid interactions before applying any power law."""
    protocol = five_zeta.protocol()
    four = score.load_diagnostic("H2.qz.json")
    five = score.load_diagnostic("H2.5z.json")
    mp = five_zeta_check.validate(five, protocol)
    _, _, _, _, _, old_mp, tz = quintet_lock.inputs()
    check(
        four["frozen_core_per_H"] == five["frozen_core_per_H"] == 0
        and four["basis"] == "aug-cc-pvqz"
        and four["bond_A"] == five["bond_A"] == ctx.design["rigid_A"]
        and four["r_A"] == five["r_A"] == ctx.design["r_A"]
        and [c["orientation"] for c in four["curves"]]
        == protocol["orientations"]
        == ctx.design["orientations"]
        and mp.shape == old_mp.shape == tz.shape == (9, 26),
        "incompatible electronic grids",
    )
    rhf = np.subtract([c["energies_K"] for c in five["curves"]], [c["energies_K"] for c in four["curves"]])[
        :, :, 0
    ]
    # high_rigid contains an exactly zero bond response by construction.
    delta = ctx.surfaces["high_rigid"] - mp - tz
    check(np.isfinite([rhf, mp, old_mp, delta]).all(), "nonfinite rigid change")
    return mp - old_mp - rhf, delta, rhf


def grids(ctx, changes, index):
    corr, delta, rhf = changes
    ground = ctx.surfaces["high_rigid"] + ctx.composite[:, :, 0, 2]
    base = ground + ctx.composite[:, :, index + 1, 2]
    result = {"rigid": ctx.surfaces["rigid"], "finite": base}
    for key, p in POWERS.items():
        result[key] = base + factor(5, p) * corr + factor(4, p) * delta
    result["mp2"] = base + factor(5, 3) * corr
    result["increment"] = base + factor(4, 3) * delta
    result["total_mp2"] = result["primary"] + factor(5, 3) * rhf
    return result


def combine(inner, outer):
    """Subtract paired blocks within each independent stream, then combine the standard errors."""
    check(inner.shape == outer.shape == (8, 3), "incomplete basis blocks")
    a, b = coupled.summary(inner[:, -1]), coupled.summary(outer[:, -1])
    da, db = (coupled.summary(x[:, -1] - x[:, -2]) for x in (inner, outer))
    return {
        "mean": a["mean"] + b["mean"],
        "SE": math.hypot(a["SE"], b["SE"]),
        "last_step": {"mean": da["mean"] + db["mean"], "SE": math.hypot(da["SE"], db["SE"])},
    }


def thermal(ctx, lock, changes, coeff, index, deadline):
    return integrate(ctx, lock, grids(ctx, changes, index), coeff, index, deadline, METHODS, MATCHED)


def integrate(ctx, lock, fields, coeff, index, deadline, methods, joined_methods):
    """Compare a family of potentials to the same finite rotating control, pairing both streams."""
    check(
        set(fields) == {"rigid", *methods}
        and len(methods) == len(set(methods))
        and set(joined_methods) <= set(methods)
        and joined_methods[0] == "finite",
        "missing finite control or different basis methods",
    )
    old = ctx.baseline["rows"][index]
    t, seeds = old["T_K"], old["seeds"]
    pot = stretch_paths.Potentials(fields)
    classical, samples = stretch_paths.simulate(
        ctx.bond, ctx.lengths, pot, t, seeds, deadline, effective_only=True
    )
    blocks = {k: samples[k][:, 0, :] for k in methods}
    tol = lock["limits"]["baseline"]
    check(
        abs(classical["finite"] - old["classical"]["rotating"]) < tol
        and np.max(abs(blocks["finite"] - old["blocks"]["rotating"])) < tol,
        "changed finite gas control",
    )
    stats = stretch_basis_paths.statistics
    gas = {k: stats(x) for k, x in blocks.items()}
    shifts = {k: stats(x - blocks["finite"]) for k, x in blocks.items() if k != "finite"}
    sigma = nuclear.scale(lock["molecular_g_mol"], t)
    bridge = rotor_paths.Bridge((sigma / lock["effective_A"]) ** 2, lock["slices"][-1])
    matched, exterior = {}, {}
    for key in joined_methods:
        # This routine uses "five" for its inner estimate. Its original sign forecast applies only to that study.
        prior = {
            "T_K": t,
            "seeds": seeds,
            "classical": {"five": classical[key]},
            "quantum": {"five": gas[key]},
        }
        joined = tail.integrate(
            pot.surfaces[key], coeff, prior, lock["outer"][index], sigma, bridge, deadline
        )
        joined.pop("size_within")
        exterior[key] = np.asarray(joined["quantum_minus_classical"])[:, 0, :] + math.fsum(
            joined["classical_terms"][0].values()
        )
        joined["combined"] = combine(blocks[key], exterior[key])
        check(
            all(abs(joined["combined"][k] - joined["quantum"][k]) < tol for k in ("mean", "SE")),
            "inconsistent joined estimate",
        )
        if key != "finite":
            joined["paired"] = combine(blocks[key] - blocks["finite"], exterior[key] - exterior["finite"])
        matched[key] = joined
    return {
        "T_K": t,
        "seeds": seeds,
        "classical": {k: classical[k] for k in methods},
        "blocks": {k: v.tolist() for k, v in blocks.items()},
        "quantum": gas,
        "changes": shifts,
        "matched": matched,
    }


def assess(lock, rows):
    check(
        [r["T_K"] for r in rows] == lock["T_K"]
        and [r["seeds"] for r in rows] == lock["inner"]
        and all(list(r["quantum"]) == lock["methods"] and list(r["matched"]) == lock["matched"] for r in rows)
        and all([r["matched"][k]["seeds"] for r in rows] == lock["outer"] for k in MATCHED),
        "different basis comparison schedule",
    )

    def high(x):
        return x["mean"] + 3 * x["SE"]

    def low(x):
        return x["mean"] - 3 * x["SE"]

    def size(x):
        return abs(x["mean"]) + 3 * x["SE"]

    limits = lock["limits"]
    first = rows[0]
    lower, upper = limits["change_100"]
    change = first["matched"]["primary"]["paired"]
    tests = {
        "finite_positive": low(first["quantum"]["finite"]) > 0,
        "primary_negative": high(first["quantum"]["primary"]) < 0,
        "matched_negative": all(high(first["matched"][k]["combined"]) < 0 for k in POWERS),
        "matched_positive": all(low(m["combined"]) > 0 for r in rows[1:] for m in r["matched"].values()),
        "matched_change": lower <= low(change) and high(change) <= upper,
        "mp2_dominates": all(-high(r["changes"]["mp2"]) > size(r["changes"]["increment"]) for r in rows),
        "slices": all(
            size(z["last_step"]) <= limits["slices"]
            for r in rows
            for z in [*r["quantum"].values(), *(m["combined"] for m in r["matched"].values())]
        ),
        "joins": all(
            size(m["quantum_correction"]) < limits["join"]
            and all(size(z) < limits["switch"] for z in m["switch_changes"])
            for r in rows
            for m in r["matched"].values()
        ),
    }
    return {**tests, "passed": all(tests.values())}


def evaluate(ctx):
    started = time.monotonic()
    lock = score.load_diagnostic(LOCK)
    check(lock == design(ctx), "changed basis continuation")
    changes = steps(ctx)
    _, _, coeff, _ = tail.inputs()
    rows = []
    for j, t in enumerate(lock["T_K"]):
        rows.append(thermal(ctx, lock, changes, coeff, j, started + lock["time_limit_s"]))
        elapsed = time.monotonic() - started
        check(elapsed < lock["time_limit_s"], "basis continuation time budget exceeded")
        print(f"Basis continuation at {t} K in {elapsed:.1f}s", file=sys.stderr, flush=True)
    return report(
        schema="fchem.h2.basis-limit.v1",
        retrospective=True,
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        lock=score.DIAGNOSTICS[LOCK],
        B2_unit="cm3/mol",
        rows=rows,
        checks=assess(lock, rows),
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--design", action="store_true")
    args = parser.parse_args()
    try:
        context = stretch_angles.inputs()
        print(json.dumps(design(context) if args.design else evaluate(context), indent=2, allow_nan=False))
    except (ValueError, TypeError, IndexError, KeyError, ArithmeticError, OSError, RuntimeError) as exc:
        refusal(
            exc,
            "unsupported basis comparison",
            "Check electronic grids, effective inertia and matched gas streams.",
        )

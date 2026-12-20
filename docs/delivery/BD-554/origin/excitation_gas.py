"""Propagate the finite DZ comparisons on common paths. Transfer to larger bases is a sensitivity test."""

import json
import math
import sys
import time
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import basis_limit
import excitation as plan
import excitation_check
import five_zeta_check
import matched_tail
import score
import six_gas
import stretch_angles
import stretch_basis_paths
from study import check, refusal, report

METHODS = ("finite", "full", "adjusted", "post", "combined", "fitted", "conventional", "ci")
MATCHED = ("finite", "full", "combined")
CONTRASTS = {
    "native_fit": ("fitted", "conventional"),
    "native_post": ("conventional", "ci"),
    "native_both": ("fitted", "ci"),
    "transfer_fit": ("full", "adjusted"),
    "transfer_post": ("full", "post"),
    "transfer_both": ("full", "combined"),
}


def grids(base, result):
    check(result["integrate"] is True, "unresolved fitting, repeat or determinant controls")
    e = np.array(result["interaction_K"])
    check(e.shape == (9, 26, 9) and np.isfinite(e).all(), "different determinant surface")
    full = base["full"]
    delta = e[:, :, 8] - e[:, :, 7]
    increment = np.array(result["increment_K"])
    return {
        "rigid": base["rigid"],
        "finite": base["finite"],
        "full": full,
        "adjusted": full + increment,
        "post": full + delta,
        "combined": full + increment + delta,
        "fitted": e[:, :, 3],
        "conventional": e[:, :, 7],
        "ci": e[:, :, 8],
    }


def contrasts(row, fields, cfg):
    terms = {}
    radii = cfg["r_A"]
    weights = np.asarray(cfg["orientations"])[:, 3]
    for key, (old, new) in CONTRASTS.items():
        delta = row["classical"][new] - row["classical"][old]
        block = np.subtract(row["blocks"][new], row["blocks"][old])
        terms[key] = {
            "classical": delta,
            "quantum": stretch_basis_paths.statistics(block),
            "bands": five_zeta_check.bands(
                (radii, fields[old]), (radii, fields[new]), weights, row["T_K"], delta
            ),
        }
    return terms


def tail_shift(row):
    def outer(joined):
        return np.asarray(joined["quantum_minus_classical"])[:, 0, :] + math.fsum(
            joined["classical_terms"][0].values()
        )

    old, new = row["matched"]["full"], row["matched"]["combined"]
    check(old["seeds"] == new["seeds"], "unpaired matched shifts")
    delta = np.subtract(row["blocks"]["combined"], row["blocks"]["full"])
    value = basis_limit.combine(delta, outer(new) - outer(old))
    check(
        abs(value["mean"] - (new["combined"]["mean"] - old["combined"]["mean"])) < 1e-10,
        "unmatched exterior difference",
    )
    return {"classical": new["classical"] - old["classical"], "quantum": value}


def assess(cfg, rows):
    previous = score.load_diagnostic("H2.basis-limit-lock.json")
    check(
        [r["T_K"] for r in rows] == cfg["T_K"] == previous["T_K"]
        and [r["seeds"] for r in rows] == previous["inner"]
        and all(list(r["blocks"]) == list(METHODS) and list(r["matched"]) == list(MATCHED) for r in rows)
        and all([r["matched"][k]["seeds"] for r in rows] == previous["outer"] for k in MATCHED),
        "different excitation paths",
    )
    lim = cfg["limits"]

    def size(x):
        return abs(x["mean"]) + 3 * x["SE"]

    by_model = {}
    for key in ("native", "transfer"):
        tests = []
        for r in rows:
            fit, post = (r["contrasts"][key + "_" + part] for part in ("fit", "post"))
            bound = -lim["gas_post"] if r["T_K"] == 100 else 0
            tests.append(
                {
                    "fit": max(abs(fit["classical"]), size(fit["quantum"])) <= lim["gas_fit"],
                    "post": max(post["classical"], post["quantum"]["mean"] + 3 * post["quantum"]["SE"])
                    < bound,
                }
            )
        by_model[key] = tests
    slices = all(
        size(v["last_step"]) <= lim["slices"]
        for r in rows
        for v in [*r["quantum"].values(), *(m["combined"] for m in r["matched"].values())]
    )
    joins = all(
        size(m["quantum_correction"]) < lim["tail"]
        and all(size(x) < lim["switch"] for x in m["switch_changes"])
        for r in rows
        for m in r["matched"].values()
    )
    return {
        "models": by_model,
        "slices": slices,
        "joins": joins,
        "passed": slices
        and joins
        and all(all(test.values()) for group in by_model.values() for test in group),
    }


def evaluate():
    start = time.monotonic()
    cfg = plan.protocol()
    previous, energies, gas = score.hydrogen_six()
    data = score.load_diagnostic(plan.SCORE)
    check(
        data["integrate"] is True
        and data["input_sha256"] == score.DIAGNOSTICS[plan.RAW]
        and data
        == excitation_check.evaluate(
            (Path(__file__).resolve().parent / "diagnostics" / plan.RAW).read_bytes()
        ),
        "ineligible excitation comparison",
    )
    ctx = stretch_angles.inputs()
    lock = basis_limit.design(ctx)
    check(
        lock == score.load_diagnostic("H2.basis-limit-lock.json")
        and gas is not None
        and cfg["T_K"] == lock["T_K"]
        and cfg["r_A"] == ctx.design["r_A"]
        and cfg["orientations"] == ctx.design["orientations"]
        and cfg["bond_A"] == ctx.design["rigid_A"],
        "changed gas baseline",
    )
    step = basis_limit.steps(ctx)[0]
    coeff = matched_tail.inputs()[2]
    rows = []
    deadline = start + cfg["gas_s"]
    for i, t in enumerate(cfg["T_K"]):
        base = six_gas.grids(ctx, previous, energies, i, step)
        fields = grids(base, data)
        row = basis_limit.integrate(ctx, lock, fields, coeff, i, deadline, METHODS, MATCHED)
        old = gas["rows"][i]
        check(
            row["seeds"] == old["seeds"]
            and all(
                row["blocks"][k] == old["blocks"][k]
                and row["matched"][k] == old["matched"][k]
                and row["classical"][k] == old["classical"][k]
                for k in ("finite", "full")
            ),
            "changed reference paths",
        )
        row["contrasts"] = contrasts(row, fields, cfg)
        row["matched_change"] = tail_shift(row)
        rows.append(row)
        check(time.monotonic() < deadline, "excitation integration budget")
        print(f"Excitation gas at {t} K in {time.monotonic() - start:.1f}s", file=sys.stderr, flush=True)
    return report(
        schema="fchem.h2.excitation-gas.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        source=score.DIAGNOSTICS[plan.SCORE],
        methods=list(METHODS),
        matched=list(MATCHED),
        contrasts=CONTRASTS,
        B2_unit="cm3/mol",
        bands_A=list(five_zeta_check.BANDS),
        rows=rows,
        checks=assess(cfg, rows),
    )


if __name__ == "__main__":
    try:
        print(json.dumps(evaluate(), indent=2, allow_nan=False))
    except (ValueError, KeyError, IndexError, RuntimeError, ArithmeticError, TypeError, OSError) as exc:
        refusal(
            exc,
            "unresolved gas sensitivity",
            "Check electronic eligibility, common paths, baselines and joins.",
        )

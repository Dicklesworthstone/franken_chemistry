"""Propagate supported bond responses on exactly the earlier H2 effective-inertia paths."""

import argparse
import json
import sys
import time
from itertools import permutations
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import coupled
import five_zeta_check
import score
import stretch_basis as plan
import stretch_basis_check as response
import stretch_bond
import stretch_paths
import well_paths
from study import check, refusal, report


def grids(fixed, prior, models, control, index):
    """Keep the old isotropic control and add both mixed differences before the radial fit."""
    check(
        control["integrate"] is True and control["numerics"] is True,
        "unresolved displacement response",
        "Review the two electronic controls and all reserved changes.",
    )
    main, alternate = models["6"], models["5"]
    base = fixed + prior[:, :, 0, 2]
    dm, dc = np.moveaxis(main[:, :, 0, :2] - prior[:, :, 0, :2], -1, 0)
    values = {
        "transfer": base,
        "mp2": base + dm,
        "increment": base + dc,
        "corrected": fixed + main[:, :, 0, 2],
        "alternate": fixed + alternate[:, :, 0, 2],
    }
    check(np.max(abs(values["corrected"] - base - dm - dc)) < 1e-9, "inconsistent mixed energy split")
    if control["rotation"]:
        j = index + 1
        values.update(
            {
                "rotating_transfer": base + prior[:, :, j, 2],
                "rotating": values["corrected"] + main[:, :, j, 2],
                "rotating_alt": values["alternate"] + alternate[:, :, j, 2],
            }
        )
    return values


def contrasts(values):
    """Split the nonlinear B₂ change symmetrically between both orders of switching basis."""
    before, after = values["transfer"], values["corrected"]
    mp2, cc = values["mp2"], values["increment"]
    total = after - before
    out = {
        "mp2": ((mp2 - before) + (after - cc)) / 2,
        "increment": ((cc - before) + (after - mp2)) / 2,
        "cross": (after - cc) - (mp2 - before),
        "total": total,
        "interpolation": values["alternate"] - after,
    }
    check(np.max(abs(out["mp2"] + out["increment"] - total)) < 1e-10, "inconsistent basis split")
    if "rotating" in values:
        spin = values["rotating"] - after
        old = values["rotating_transfer"] - before
        out.update(
            {
                "centrifugal": spin,
                "centrifugal_transfer": old,
                "centrifugal_change": spin - old,
                "centrifugal_interpolation": values["rotating_alt"] - values["alternate"] - spin,
            }
        )
    return out


def statistics(samples):
    check(samples.shape == (8, 3) and np.isfinite(samples).all(), "incomplete paired gas samples")
    return {
        **coupled.summary(samples[:, 2]),
        "positive_blocks": int((samples[:, 2] > 0).sum()),
        "slice_means": samples.mean(axis=0).tolist(),
        "last_step": well_paths.slices(samples, 0.05),
    }


def summarize(lock, previous, values, classical, blocks):
    check(
        set(values) == set(classical) == set(blocks)
        and np.allclose(
            blocks["transfer"], np.asarray(previous["blocks"]["high_averaged"])[:, 2], rtol=0, atol=1e-10
        ),
        "unmatched prior paths",
    )
    paired = contrasts(blocks)
    changes = contrasts(classical)
    t = previous["T_K"]
    weights = np.array(lock["orientations"])[:, 3]
    bands = {}
    for label, a, b in (("total", "transfer", "corrected"), ("centrifugal", "corrected", "rotating")):
        if label in changes:
            bands[label] = five_zeta_check.bands(
                (lock["r_A"], values[a]), (lock["r_A"], values[b]), weights, t, changes[label]
            )
    return {
        "T_K": t,
        "seeds": previous["seeds"],
        "classical": classical,
        "classical_changes": changes,
        "bands": bands,
        "quantum": {k: statistics(z) for k, z in blocks.items()},
        "changes": {k: statistics(z) for k, z in paired.items()},
        "blocks": {k: z.tolist() for k, z in blocks.items()},
    }


def assess(rows, lock):
    check([r["T_K"] for r in rows] == lock["T_K"], "different temperature schedule")

    def inside(stat, lo, hi):
        return lo < stat["mean"] - 3 * stat["SE"] and stat["mean"] + 3 * stat["SE"] < hi

    def stable(key, limit):
        return all(abs(r["changes"][key]["mean"]) + 3 * r["changes"][key]["SE"] <= limit for r in rows)

    cold = rows[0]
    spin = rows[-1]["changes"].get("centrifugal")
    return {
        "decrease_100": inside(cold["changes"]["total"], -lock["gas_limit"], 0),
        "positive_100": inside(cold["quantum"]["corrected"], 0, np.inf),
        "positive_rotation_400": inside(spin, 0, np.inf) if spin else None,
        "interpolation": stable("interpolation", lock["gas_limit"]),
        "rotation_interpolation": stable("centrifugal_interpolation", lock["spin_limit"]) if spin else None,
        "slices": all(z["last_step"]["within"] for r in rows for z in r["quantum"].values()),
    }


FACTORS = ("average", "mp2", "increment")


def rotation_grids(values, prior, main, index):
    """Switch the baseline field and the two rotation terms independently on the same knots."""
    check("rotating" in values, "unsupported rotational differences")
    j = index + 1
    old = prior[:, :, j, 2]
    dm, dc = np.moveaxis(main[:, :, j, :2] - prior[:, :, j, :2], -1, 0)
    result = {name: values[name] for name in ("transfer", "corrected")}
    for mask in range(8):
        base = result["corrected" if mask & 1 else "transfer"]
        result[str(mask)] = base + old + (dm if mask & 2 else 0) + (dc if mask & 4 else 0)
    for m, name in (("0", "rotating_transfer"), ("7", "rotating")):
        check(np.max(abs(result[m] - values[name])) < 1e-10, "different rotational endpoints")
    return result


def attribute(samples):
    """Mean marginal effect over all switching orders, evaluated before averaging blocks."""
    effect = [samples[str(m)] - samples["corrected" if m & 1 else "transfer"] for m in range(8)]
    terms = dict.fromkeys(FACTORS, 0.0)
    for order in permutations(range(3)):
        mask = 0
        for bit in order:
            nxt = mask | (1 << bit)
            name = FACTORS[bit]
            terms[name] = terms[name] + (effect[nxt] - effect[mask]) / 6
            mask = nxt
    change = effect[7] - effect[0]
    check(np.max(abs(sum(terms.values()) - change)) < 1e-10, "incomplete rotational partition")
    # Use paired differences for the two fraction tests. Never divide by a noisy change.
    return {
        **terms,
        "change": change,
        "mp2_margin": 0.5 * change - terms["mp2"],
        "average_upper": -0.1 * change - terms["average"],
        "average_lower": -0.1 * change + terms["average"],
    }


def split_row(previous, classical, blocks):
    for key, saved in (
        ("transfer", "transfer"),
        ("corrected", "corrected"),
        ("0", "rotating_transfer"),
        ("7", "rotating"),
    ):
        check(
            abs(classical[key] - previous["classical"][saved]) < 1e-10
            and np.max(abs(blocks[key] - np.asarray(previous["blocks"][saved]))) < 1e-10,
            "different reference or rotating paths",
        )
    return {
        "T_K": previous["T_K"],
        "seeds": previous["seeds"],
        "classical": classical,
        "classical_terms": attribute(classical),
        "blocks": {k: z.tolist() for k, z in blocks.items()},
        "terms": {k: statistics(z) for k, z in attribute(blocks).items()},
    }


def split_report(rows):
    check(rows[-1]["T_K"] == 400, "different sign comparison")
    terms = rows[-1]["terms"]

    def positive(key):
        return terms[key]["mean"] > 3 * terms[key]["SE"]

    negative = terms["change"]["mean"] < -3 * terms["change"]["SE"]
    return report(
        schema="fchem.h2.stretch-basis-split.v1",
        numerical_only=True,
        post_reveal=True,
        writes_to_chemdb=False,
        source=score.DIAGNOSTICS[plan.PATHS],
        B2_unit="cm3/mol",
        factors=list(FACTORS),
        rows=rows,
        checks_400={
            "mp2_majority": negative and positive("mp2_margin"),
            "small_average": negative and positive("average_upper") and positive("average_lower"),
        },
    )


def evaluate(*, split=False):
    start = time.monotonic()
    lock = plan.protocol()
    proof = score.load_diagnostic(plan.SCORE)
    check(
        proof == response.evaluate((HERE / "diagnostics" / plan.RAW).read_bytes()), "changed response checks"
    )
    old = stretch_bond.protocol()
    original, _, previous = score.hydrogen_stretch()
    ref = response.inputs(lock)
    five, qz, tz, weights = ref
    fixed = response.parts(five, qz).sum(axis=-1)
    prior = response.project(tz, weights)
    rows = score.load_diagnostic(plan.RAW)["rows"]
    models = response.fit(rows[: lock["training_count"]], lock, ref)
    if split:
        check(proof["rotation"], "unresolved rotation")
        baseline = score.hydrogen_response()[2]["rows"]
    results = []
    for idx, before in enumerate(previous["rows"]):
        values = grids(fixed, prior, models, proof, idx)
        if split:
            values = rotation_grids(values, prior, models["6"], idx)
        # Keep the same control variate as the old study, even when only the effective length is used.
        values["rigid"] = np.array(original["CCSD_T_K"]["rigid"])
        t = before["T_K"]
        classical, blocks = stretch_paths.simulate(
            old,
            previous["effective_lengths_A"],
            stretch_paths.Potentials(values),
            t,
            before["seeds"],
            start + 480,
            effective_only=True,
        )
        paired = {k: z[:, 0, :] for k, z in blocks.items()}
        if split:
            results.append(split_row(baseline[idx], classical, paired))
        else:
            results.append(summarize(lock, before, values, classical, paired))
        print(
            f"Paired basis response at {t} K in {time.monotonic() - start:.1f}s", file=sys.stderr, flush=True
        )
    if split:
        return split_report(results)
    return report(
        schema="fchem.h2.stretch-basis-paths.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        source=score.DIAGNOSTICS[plan.SCORE],
        baseline=score.DIAGNOSTICS["H2.stretch-paths.json"],
        cutoff_A=previous["cutoff_A"],
        effective_A=previous["effective_lengths_A"][2],
        molecular_g_mol=old["molecular_g_mol"],
        odd_fraction=old["odd_fraction"],
        samples=old["samples"],
        slices=old["slices"],
        bands_A=five_zeta_check.BANDS,
        B2_unit="cm3/mol",
        rows=results,
        checks=assess(results, lock),
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--split", action="store_true", help="attribute the change in rotation on the archived paths"
    )
    args = parser.parse_args()
    try:
        print(json.dumps(evaluate(split=args.split), indent=2, allow_nan=False))
    except (KeyError, ValueError, TypeError, OSError, ArithmeticError, IndexError, RuntimeError) as exc:
        refusal(
            exc,
            "unresolved gas response",
            "Review the displacement controls, path pairs and resource budget.",
        )

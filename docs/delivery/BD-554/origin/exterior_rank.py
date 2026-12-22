"""Test whether a single perturbation of the hydrogen grid changes the leading omission."""

import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import exterior_gas as gas
import exterior_omit as omit
import exterior_paired as paired
import gas_support as base
import score
import tilt
from study import check, refusal, report

ARCHIVE = "H2.exterior-rank.json"


def challenge(grid, noise, original, kernel, t, method):
    """Try all six endpoint assignments. Reuse every perturbed D across all omissions."""
    rows = original["omitted"]
    check([p["omit_A"] for p in rows] == list(gas.R[1:-1]), "incomplete paired comparison")
    top = max(range(6), key=lambda i: abs(rows[i]["signed"]))
    check(rows[top]["omit_A"] == original["largest_signed_at_A"], "changed nominal leader")
    x, factor = kernel
    trials = []
    for j, target in enumerate(rows):
        edge = min if j == top else max
        endpoint = edge(("low", "high"), key=lambda k: abs(target[k]))
        s = 1 if endpoint == "high" else -1
        perturbation = np.zeros(len(gas.R))
        perturbation[j : j + 3] = (s, -s, s)
        varied = grid + perturbation * noise
        # On this single grid subtract the two Boltzmann factors on the whole interval.
        full = np.exp(-gas.interpolate(varied, x, method) / t)
        changes = []
        for i, row in enumerate(rows, 1):
            reduced = omit.replace_shell(varied, i, method)
            shortened = np.exp(-gas.interpolate(reduced, x, method) / t)
            change = float(np.sum(factor * (shortened - full)))
            check(
                row["low"] - paired.GUARD <= change <= row["high"] + paired.GUARD,
                "outside paired interval",
            )
            changes.append(change)
        check(abs(changes[j] - target[endpoint]) < paired.GUARD, "missed requested endpoint")
        rival = max((i for i in range(6) if i != top), key=lambda i: abs(changes[i]))
        trials.append(
            {
                "target_A": target["omit_A"],
                "endpoint": endpoint,
                "offset_thresholds": perturbation.tolist(),
                "changes": changes,
                "rival_A": rows[rival]["omit_A"],
                "gap": abs(changes[rival]) - abs(changes[top]),
            }
        )
    best = max(trials, key=lambda trial: trial["gap"])
    switch = best["gap"] > 2 * paired.GUARD
    check(not (switch and original["separated"]), "contradictory rank evidence")
    return {
        "leader_A": rows[top]["omit_A"],
        "trials": trials,
        "largest_gap_at_A": best["target_A"],
        "verdict": "reversed" if switch else "separated" if original["separated"] else "unresolved",
    }


def evaluate():
    cfg, data, _ = score.hydrogen_excitation()
    gas_data = score.load_diagnostic(gas.ARCHIVE)
    comparison = score.load_diagnostic(paired.ARCHIVE)
    check(
        comparison["unit"] == "cm3/mol"
        and comparison["guard"] == paired.GUARD
        and comparison["sources"][gas.ARCHIVE] == score.DIAGNOSTICS[gas.ARCHIVE]
        and gas_data["radii_A"] == list(gas.R),
        "different eight-distance comparison",
    )
    values = np.asarray(gas_data["D_K"])
    noise = np.asarray(gas_data["noise_K"])
    knots = np.asarray(cfg["r_A"])
    weights = np.asarray(cfg["orientations"])[:, 3]
    rows = []
    for (t, fields), previous in zip(gas.references(cfg, data), comparison["rows"], strict=True):
        check(t == previous["T_K"], "inconsistent temperatures")
        row = {"T_K": t}
        for name, (_, after) in base.MODELS.items():
            kernel = gas.kernel(knots, fields[after], weights, t, 64)
            row[name] = {
                method: challenge(values, noise, previous[name][method], kernel, t, method)
                for method in gas.METHODS
            }
        rows.append(row)
    check([row["T_K"] for row in rows] == [100, 150, 200, 250, 300, 400], "incomplete temperatures")
    tests = {
        str(row["T_K"]): row["native"]["scaled"]["verdict"] == "reversed" for row in (rows[0], rows[-1])
    }
    return report(
        schema="fchem.h2.exterior-rank.v1",
        numerical_only=True,
        post_reveal=True,
        registered_after_scoring=True,
        writes_to_chemdb=False,
        sources={name: score.DIAGNOSTICS[name] for name in (gas.ARCHIVE, paired.ARCHIVE)},
        scope="Six shared perturbations per comparison. No switch found need not imply a stable ranking.",
        unit="cm3/mol",
        radii_A=gas.R.tolist(),
        omitted_A=gas.R[1:-1].tolist(),
        rows=rows,
        tests=tests,
        passed=all(tests.values()),
    )


if __name__ == "__main__":
    try:
        sys.stdout.buffer.write(tilt.encode(evaluate()))
    except (ValueError, RuntimeError, TypeError, KeyError, IndexError, ArithmeticError, OSError) as exc:
        refusal(exc, "inconsistent rank challenge", "Restore the matched hydrogen and paired intervals.")

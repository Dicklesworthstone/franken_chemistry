"""Propagate a change in the correlation increment on identical paths, then rejoin the exterior."""

import json
import math
import sys
import time
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import angular
import angular_transfer
import coupled
import five_zeta
import five_zeta_check as basis
import forecast
import hydrogen_phase
import matched_tail as tail
import nuclear
import rotor_paths
import score
import well
import well_check as energy
import well_lock as plan
from study import check, refusal, report


def surfaces(lock):
    raw = score.load_diagnostic("H2.well.json")
    test = score.load_diagnostic("H2.well-score.json")
    check(
        test["input_sha256"] == score.DIAGNOSTICS["H2.well.json"]
        and test["integrate"] is True
        and test == energy.evaluate((HERE / "diagnostics/H2.well.json").read_bytes()),
        "unresolved well calculation",
        "Recheck repeats, stock contractions and prior basis controls.",
    )
    old, w, tz, _ = plan.prior()
    prior = np.asarray([row["energies_K"] for row in old["curves"]])
    current = energy.grid(energy.records(raw, lock), "fit", plan.R, range(len(lock["orientations"])))
    qz = energy.increment(current)
    mp2 = basis.validate(score.load_diagnostic("H2.5z.json"), five_zeta.protocol())
    pred = score.load_diagnostic("H2.well-prediction.json")
    triples = (current[..., 3] - current[..., 2]) - (prior[..., 3] - prior[..., 2])
    grids = {
        "tz": mp2 + tz,
        "inverse": mp2 + lock["inverse_cube_K"],
        "sparse": mp2 + pred["predicted_K"],
        "qz": mp2 + qz,
        "ccsd_only": mp2 + (qz - triples),
        "triples_only": mp2 + (tz + triples),
    }
    return w, grids


def split(values):
    """Split the finite difference equally between the two switch orders."""
    lo, hi = values["tz"], values["qz"]
    a, b = values["ccsd_only"], values["triples_only"]
    lower = ((a - lo) + (hi - b)) / 2
    triples = ((b - lo) + (hi - a)) / 2
    check(np.all(np.abs(lower + triples - (hi - lo)) < 1e-10), "incomplete correlation decomposition")
    return {"ccsd": lower, "triples": triples, "total": hi - lo}


def contributions(blocks):
    terms = split(blocks)
    last = {k: coupled.summary(x[:, -1]) for k, x in terms.items()}
    # The signs of the sample means fix the linear contrast for |triples| - |ccsd|.
    # Require both signs to resolve as well before claiming dominance.
    gap = sum(sign * np.sign(last[k]["mean"]) * terms[k][:, -1] for sign, k in [(1, "triples"), (-1, "ccsd")])
    diff = coupled.summary(gap)
    resolved = all(abs(last[k]["mean"]) > 3 * last[k]["SE"] for k in ("ccsd", "triples"))
    return {**last, "absolute_gap": diff, "triples_larger": resolved and diff["mean"] > 3 * diff["SE"]}


def estimates(values, lock):
    quantum = isinstance(values["qz"], np.ndarray)

    def mean(x):
        return float(x.mean()) if quantum else x

    direct = values["qz"]
    return {
        k: basis.assess(
            mean(x), mean(direct), coupled.summary(x - direct)["SE"] if quantum else 0.0, lock["B2_tolerance"]
        )
        for k, x in values.items()
        if k in ("tz", "inverse", "sparse")
    }


def slices(blocks, limit):
    stats = coupled.summary(blocks[:, -1] - blocks[:, -2])
    return {**stats, "within": abs(stats["mean"]) + 3 * stats["SE"] <= limit}


def matched(inner, coeff, row, previous, sigma, bridge, deadline):
    """Pair the changes within each separate simulation before combining their uncertainties."""
    check(previous["T_K"] == row["T_K"], "changed outer temperature")
    prior = {
        "T_K": row["T_K"],
        "seeds": row["seeds"],
        "quantum": {"five": row["quantum"]["qz"]},
        "classical": {"five": row["classical"]["qz"]},
    }
    joined = tail.integrate(inner, coeff, prior, previous["seeds"], sigma, bridge, deadline)
    # The tail sign forecast belonged to the previous inner model.
    joined.pop("size_within")
    diffs = np.subtract(joined["quantum_minus_classical"], previous["quantum_minus_classical"])
    outer = coupled.summary(diffs[:, 0, -1])
    outer["mean"] += math.fsum(joined["classical_terms"][0].values()) - math.fsum(
        previous["classical_terms"][0].values()
    )
    delta = row["terms"]["total"]
    shift = {"mean": delta["mean"] + outer["mean"], "SE": math.hypot(delta["SE"], outer["SE"])}
    check(
        abs(shift["mean"] - (joined["quantum"]["mean"] - previous["quantum"]["mean"])) < 1e-10,
        "inconsistent joined shift",
    )
    return {**joined, "outer_shift": outer, "shift": shift}


def angular_changes(t, mesh, classical, quantum):
    rule = score.load_diagnostic("H2.angular-transfer.json")
    error = mesh["smooth"].classical(t, 8) - classical["smooth"]
    changes = {}
    for name in ("fine", "smooth"):
        shift = coupled.summary(quantum[name] - quantum["qz"])
        changes[name] = {
            **shift,
            "classical": classical[name] - classical["qz"],
            "opposite_sign": bool(quantum[name].mean() * quantum["qz"].mean() < 0),
            "within": abs(shift["mean"]) + 3 * shift["SE"] <= rule["B2_limit"],
        }
    return {**changes, "quadrature": error, "quadrature_within": abs(error) <= rule["quadrature_limit"]}


def thermal(lock, w, grids, mesh, prior, old_tail, coeff, mass, deadline):
    t = prior["T_K"]
    sigma = nuclear.scale(mass, t)
    bridge = rotor_paths.Bridge((sigma / lock["bond_A"]) ** 2, coupled.SLICES)
    seeds = prior["seeds"]
    check(len(set(seeds)) == lock["blocks"], "repeated inner paths")
    draws = []
    for seed in seeds:
        check(time.monotonic() < deadline, "rotor time budget")
        draws.append(coupled.block(seed, t, sigma, bridge, mesh, include_fine=False))
    classical = {k: potential.classical(t) for k, potential in mesh.items() if k != "cells"}
    blocks = {k: np.asarray([draw[k] for draw in draws]) + classical[k] for k in classical}
    check(np.allclose(blocks["tz"], prior["blocks"]["five"], rtol=0, atol=1e-11), "changed inner paths")
    quantum = {k: x[:, -1] for k, x in blocks.items()}
    row = {
        "T_K": t,
        "seeds": seeds,
        "classical": classical,
        "classical_terms": split(classical),
        "quantum": {k: coupled.summary(x) for k, x in quantum.items()},
        "blocks": {k: v.tolist() for k, v in blocks.items()},
        "classical_error": estimates(classical, lock),
        "quantum_error": estimates(quantum, lock),
        "terms": contributions(blocks),
        "angular": angular_changes(t, mesh, classical, quantum),
        "slices": {k: slices(x, lock["slice_tolerance"]) for k, x in blocks.items()},
        "bands": {
            k: basis.bands((plan.R, grids["tz"]), (plan.R, grids[k]), w, t, classical[k] - classical["tz"])
            for k in ("qz", "sparse", "inverse")
        },
    }
    row["matched"] = matched(mesh["qz"], coeff, row, old_tail, sigma, bridge, deadline)
    return row


def phases(inner, coeff, rows):
    records = {}
    sensitivity = {}
    for order in (32, 64):
        for name, pair in hydrogen_phase.curves(inner, coeff, order).items():
            key = name.replace("h2_", "h2_qz_")
            result = forecast.solve(pair, floor=8)
            for row in rows:
                expected = row["classical"]["qz"] if key.endswith("_19") else row["matched"]["classical"]
                check(
                    abs(result["B2_cm3_mol"][str(row["T_K"])] - expected) < 1e-8,
                    "different classical and phase potentials",
                )
            if order == 32:
                records[key] = result
            else:
                sensitivity[key] = (
                    hydrogen_phase.endpoints(result) / hydrogen_phase.endpoints(records[key]) - 1
                ).tolist()
    return {"classical": records, "order_64_over_32_minus_one": sensitivity}


def models():
    """Use the same checked interaction for the phase diagram and the virial calculation."""
    _, paths = score.hydrogen_well()
    _, grids = surfaces(well.protocol())
    inner = angular.Surface(plan.R, grids["qz"], 2, 3)
    _, _, coeff, _ = tail.inputs()
    result = {}
    for name, pair in hydrogen_phase.curves(inner, coeff).items():
        key = name.replace("h2_", "h2_qz_")
        result[key] = pair, paths["classical"][key]
    return result


def evaluate():
    started = time.monotonic()
    lock = well.protocol()
    w, grids = surfaces(lock)
    _, _, coeff, parent = tail.inputs()
    previous, _ = score.hydrogen_tail()
    bond, control = coupled.surfaces()
    rotors = score.load_diagnostic("rotors.json")
    check(
        lock["bond_A"] == bond
        and lock["odd_fraction"] == rotors["odd_fraction"] == 0.75
        and lock["samples"] == coupled.SAMPLES
        and lock["blocks"] == coupled.BLOCKS
        and lock["slices"] == parent["slices"] == previous["slices"] == [16, 32, coupled.SLICES]
        and [r["T_K"] for r in parent["rows"]] == lock["T_K"],
        "changed path or bond inputs",
    )
    mesh = {"cells": control["cells"]} | {k: angular.Surface(plan.R, grid, 2, 3) for k, grid in grids.items()}
    fine = angular_transfer.grid(lock, grids["qz"])
    mesh["fine"] = angular.Surface(plan.R, fine, 3, 4)
    mesh["smooth"] = angular.Surface(plan.R, fine, 3, 4, smooth=True)
    rows = []
    for prior, old in zip(parent["rows"], previous["rows"], strict=True):
        rows.append(thermal(lock, w, grids, mesh, prior, old, coeff, rotors["mass_g_mol"], started + 550))
        print(f"H2 well {prior['T_K']} K in {time.monotonic() - started:.1f}s", file=sys.stderr, flush=True)
    return report(
        schema="fchem.h2.well-paths.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        source=score.DIAGNOSTICS["H2.well-score.json"],
        inner=score.DIAGNOSTICS["H2.5z-score.json"],
        outer=lock["outer"],
        B2_unit="cm3/mol",
        bands_A=basis.BANDS,
        slices=lock["slices"],
        samples=lock["samples"],
        odd_fraction=lock["odd_fraction"],
        rows=rows,
        sparse_within=all(
            row[k]["sparse"]["within"] for row in rows for k in ("classical_error", "quantum_error")
        ),
        slice_within=all(row["slices"][k]["within"] for row in rows for k in grids),
        angular_within=all(
            row["angular"][k]["within"]
            and row["angular"]["quadrature_within"]
            and not row["angular"][k]["opposite_sign"]
            for row in rows
            for k in ("fine", "smooth")
        ),
        decrease_within=-1.0 <= rows[0]["terms"]["total"]["mean"] <= -0.05,
        **phases(mesh["qz"], coeff, rows),
    )


if __name__ == "__main__":
    try:
        print(json.dumps(evaluate(), indent=2, allow_nan=False))
    except (OSError, TypeError, KeyError, ValueError, IndexError, ArithmeticError, RuntimeError) as exc:
        refusal(exc, "unresolved propagation", "Check the QZ controls and paired hydrogen rotor inputs.")

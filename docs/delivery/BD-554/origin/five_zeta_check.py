"""Score the held-out electronic basis at fixed CCSD(T) correction and on paired rotor paths."""

import argparse
import hashlib
import json
import sys
import time
from itertools import pairwise
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import angular
import basis_check
import correlation_check as cc
import coupled
import five_zeta
import quintet_lock as plan
import score
from study import check, number, read_json, refusal, report

MODELS = ("QZ_dTZ", "inverse_cube", "nine", "five")
BANDS = (1.8, 2.95, 3.64, 5.5, 19.0)


def validate(raw, lock, *, anchors=False):
    radii = [lock["calibration_A"]] if anchors else lock["r_A"]
    check(
        isinstance(raw, dict)
        and raw["schema"] == ("fchem.h2.5z-anchors.v1" if anchors else "fchem.h2.5z.v1")
        and raw["lock_sha256"] == score.DIAGNOSTICS["H2.5z-lock.json"]
        and raw["colour"] == "Estimated"
        and raw["admitted"] is False
        and raw["grants"] == []
        and raw["post_reveal"] is True
        and raw["numerical_only"] is True
        and raw["writes_to_chemdb"] is False
        and type(raw["frozen_core_per_H"]) is int
        and raw["frozen_core_per_H"] == 0
        and type(raw["workers"]) is int
        and raw["r_A"] == radii
        and all(raw[k] == lock[k] for k in ("pyscf", "basis", "methods", "workers", "bond_A"))
        and number(raw["peak_worker_MiB"])
        and 0 < raw["peak_worker_MiB"] < lock["max_worker_MiB"]
        and number(raw["elapsed_s"])
        and 0 < raw["elapsed_s"] < lock["time_limit_s"]
        and isinstance(raw["curves"], list)
        and len(raw["curves"]) == 9,
        "incompatible five-zeta surface",
    )
    for row, angle in zip(raw["curves"], lock["orientations"], strict=True):
        basis_check.geometry(row, angle)
        pairs = row["energies_K"]
        check(
            isinstance(pairs, list) and len(pairs) == len(radii) and all(map(basis_check.pair, pairs)),
            "incomplete MP2 surface",
        )
    return np.array([row["energies_K"] for row in raw["curves"]])[:, :, 1]


def energy_errors(estimate, actual, lock):
    delta = estimate - actual
    limit = np.maximum(lock["energy_floor_K"], lock["energy_relative"] * abs(actual))
    reserved = np.array(cc.R) != lock["calibration_A"]

    def stats(mask):
        errors = delta[:, mask]
        return {
            "count": errors.size,
            "within": int(np.sum(abs(errors) <= limit[:, mask])),
            "mean_K": float(errors.mean()),
            "MAE_K": float(abs(errors).mean()),
            "max_abs_K": float(abs(errors).max()),
        }

    # Knots on internal boundaries count only once, in the band to the right.
    bands = np.searchsorted(BANDS[1:-1], cc.R, side="right")
    return {
        "signed_K": delta.tolist(),
        "all": stats(np.ones(len(cc.R), dtype=bool)),
        "reserved": stats(reserved),
        "bands_reserved": [stats(reserved & (bands == j)) for j in range(len(BANDS) - 1)],
    }


def grid_comparison(three, four, five, correction, lock):
    anchors = five[:, cc.R.index(lock["calibration_A"])].copy()
    predicted = {
        "QZ_dTZ": four,
        "inverse_cube": plan.predict(three, four),
        "nine": plan.predict(three, four, anchors),
        "five": five,
    }
    check(np.array_equal(predicted["inverse_cube"], lock["MP2_forecast_K"]), "changed extrapolation")
    return (
        {k: (cc.R, u + correction) for k, u in predicted.items()},
        {k: energy_errors(predicted[k], five, lock) for k in MODELS[:-1]},
    )


def assess(predicted, measured, error_se, limit):
    delta = predicted - measured
    check(
        all(number(x) for x in (predicted, measured, error_se, limit)) and error_se >= 0 and limit > 0,
        "invalid comparison",
    )
    flip = predicted * measured < 0
    return {
        "estimate": predicted,
        "error": delta,
        "paired_SE": error_se,
        "limit": limit,
        "opposite_sign": flip,
        "within": not flip and abs(delta) + 3 * error_se <= limit,
    }


def contrasts(values, quantum, lock):
    direct = values["five"]
    actual = float(np.mean(direct))
    out = {}
    for name, x in values.items():
        if name == "five":
            continue
        se = coupled.summary(x - direct)["SE"] if quantum else 0.0
        out[name] = assess(float(np.mean(x)), actual, se, lock["B2_tolerance"])
    return out


def bands(reference, candidate, weights, t, change):
    intervals = cc.shells(reference, candidate, weights, t)
    indices = [intervals["edges_A"].index(r) for r in BANDS]
    check(abs(sum(intervals["signed"]) - change) < 1e-8, "inconsistent radial decomposition")
    return {key: [sum(intervals[key][a:b]) for a, b in pairwise(indices)] for key in ("signed", "absolute")}


def reduced(blob):
    """Predict the full surface and quantum B₂ without reading a five-zeta validation point."""
    started = time.monotonic()
    lock = five_zeta.protocol()
    anchors = validate(read_json(blob), lock, anchors=True)[:, 0]
    old, _, _, grids, three, four, correction = plan.inputs()
    predicted = plan.predict(three, four, anchors)
    bond, surfaces = coupled.surfaces()
    mesh = {"cells": surfaces["cells"], "nine": angular.Surface(cc.R, predicted + correction, 2, 3)}
    for name in ("TZ_dDZ", "QZ_dDZ"):
        mesh[name] = angular.Surface(*grids[name], 2, 3)
    prior = score.load_diagnostic("rotors.json")
    baseline = score.load_diagnostic("H2.basis.json")
    rows = []
    for i, t in enumerate(cc.TEMPS):
        blocks = cc.paired(mesh, t, prior["rows"][i], baseline["paired"][i], bond, old["mass_g_mol"], started)
        rows.append(
            {
                "T_K": t,
                "classical": mesh["nine"].classical(t),
                "blocks": blocks["nine"].tolist(),
                "quantum": coupled.summary(blocks["nine"][:, -1]),
            }
        )
    return report(
        schema="fchem.h2.5z-reduced.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        input_sha256=hashlib.sha256(blob).hexdigest(),
        lock_sha256=score.DIAGNOSTICS["H2.5z-lock.json"],
        B2_unit="cm3/mol",
        r_A=lock["r_A"],
        MP2_estimate_K=predicted.tolist(),
        rows=rows,
    )


def evaluate(blob):
    started = time.monotonic()
    lock = five_zeta.protocol()
    five = validate(read_json(blob), lock)
    old, _, weights, previous, three, four, correction = plan.inputs()
    grids, errors = grid_comparison(three, four, five, correction, lock)
    # Pair with the original control variate. Replay both original basis controls
    # before scoring the new surfaces from the same free paths.
    all_grids = {k: previous[k] for k in ("TZ_dDZ", "QZ_dDZ", "TZ_direct")} | grids
    bond, surfaces = coupled.surfaces()
    mesh = {"cells": surfaces["cells"]}
    for name, (r, u) in all_grids.items():
        mesh[name] = angular.Surface(r, u, 2, 3)
    prior = score.load_diagnostic("rotors.json")
    baseline = score.load_diagnostic("H2.basis.json")
    check(
        bond == lock["bond_A"] == old["bond_A"]
        and prior["odd_fraction"] == old["odd_fraction"] == 0.75
        and old["slices"] == prior["slices"] == [16, 32, 64]
        and old["mass_g_mol"] == prior["mass_g_mol"],
        "incompatible path controls",
    )
    rows = []
    for i, t in enumerate(cc.TEMPS):
        p = prior["rows"][i]
        replay = old["paired"][i]
        blocks = cc.paired(mesh, t, p, baseline["paired"][i], bond, old["mass_g_mol"], started)
        for k in ("TZ_direct", "QZ_dTZ"):
            check(
                replay["T_K"] == t and np.allclose(blocks[k], replay["blocks"][k], atol=1e-11, rtol=0),
                "different paths or electronic control",
            )
        classical = {k: mesh[k].classical(t) for k in MODELS}
        quantum = {k: blocks[k][:, -1] for k in MODELS}
        # Extrapolate the observable itself as well as the electronic potential.
        classical["scalar"] = lock["classical_forecast"][i]
        quantum["scalar"] = quantum["QZ_dTZ"] + lock["ratio"] * (
            quantum["QZ_dTZ"] - blocks["TZ_direct"][:, -1]
        )
        check(
            abs(quantum["scalar"].mean() - lock["quantum_forecast"][i]) < 1e-11, "changed observable forecast"
        )
        partitions = {
            k: bands(grids["five"], grids[k], weights, t, classical[k] - classical["five"])
            for k in MODELS[:-1]
        }
        rows.append(
            {
                "T_K": t,
                "seeds": p["seeds"],
                "classical": classical,
                "quantum": {k: coupled.summary(a) for k, a in quantum.items()},
                "blocks": {k: blocks[k].tolist() for k in MODELS},
                "slice_64_minus_32": {
                    k: coupled.contrast(blocks[k][:, -1] - blocks[k][:, -2]) for k in MODELS
                },
                "classical_error": contrasts(classical, False, lock),
                "quantum_error": contrasts(quantum, True, lock),
                "classical_error_bands": partitions,
            }
        )
        print(f"H2 5Z paired {t} K in {time.monotonic() - started:.1f}s", file=sys.stderr, flush=True)
    stability = {}
    for mode in ("classical", "quantum"):

        def series(name, mode=mode):
            return [v["mean"] if mode == "quantum" else v for v in (r[mode][name] for r in rows)]

        stability[mode] = cc.compare(series("QZ_dTZ"), series("five"))
        check(
            np.array_equal(
                stability[mode]["limit"],
                np.maximum(lock["stability_floor"], lock["stability_relative"] * np.abs(series("five"))),
            ),
            "changed basis tolerance",
        )
    return report(
        schema="fchem.h2.5z-check.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        input_sha256=hashlib.sha256(blob).hexdigest(),
        lock_sha256=score.DIAGNOSTICS["H2.5z-lock.json"],
        source=lock["source"],
        B2_unit="cm3/mol",
        bands_A=BANDS,
        slices=old["slices"],
        energy=errors,
        rows=rows,
        stability=stability,
        all_B2_within={
            k: all(row[mode][k]["within"] for row in rows for mode in ("classical_error", "quantum_error"))
            for k in rows[0]["quantum_error"]
        },
    )


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("record", type=Path)
    cli.add_argument(
        "--anchors", action="store_true", help="predict from a nine-point record without validation data"
    )
    args = cli.parse_args()
    try:
        run = reduced if args.anchors else evaluate
        print(json.dumps(run(args.record.read_bytes()), allow_nan=False, indent=2))
    except (OSError, TypeError, KeyError, IndexError, ArithmeticError, ValueError, RuntimeError) as exc:
        refusal(exc, "invalid electronic test", "Check the matched 5Z computation, orientations and archive.")

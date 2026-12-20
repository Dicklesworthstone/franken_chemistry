"""Independent NVT test at two issued nitrogen densities. No phase or measured inputs beyond the frozen prediction."""

import argparse
import hashlib
import json
import math
import subprocess
import sys
from pathlib import Path
from typing import NamedTuple

import numpy as np
from scipy.constants import R
from scipy.interpolate import PchipInterpolator

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import fluid
import forecast
import score
import triangle
import virial
from study import check, read_json, refusal, report

WIDTHS = (0.002, 0.004)
VOLUMES = [v for h in WIDTHS for v in (h, -h)]
INSERTIONS = 16


class Protocol(NamedTuple):
    index: int
    seeds: tuple[int, int]
    sides: tuple[int, int]
    steps: int
    burn: int
    block: int


PRESSURE = Protocol(3, (21839, 74513), (4, 5), 2400, 600, 200)
ENERGY = Protocol(2, (32141, 93733), (5, 6), 9600, 2400, 1200)
SAMPLES = {
    "energy": ("8252b456bb730884918e36e1a4148ad3a71427a840b224e751605edab4e85e0e", ENERGY),
    "pressure": ("ad0ac41046552b0abf1311282c71d6dcaf57f65d466583ec246d2393e8750d51", PRESSURE),
}


def read_sample(name):
    digest, protocol = SAMPLES[name]
    blob = (HERE / "diagnostics" / (name + ".json")).read_bytes()
    check(hashlib.sha256(blob).hexdigest() == digest, "changed simulation report")
    data = read_json(blob)
    check(
        data["parent_sha256"] == score.FROZEN["N2"]
        and data["model"] == "cutoff_9A"
        and data["target"] == frozen_case(protocol)[1]
        and len(data["runs"]) == 8,
        "incompatible rotor data",
    )
    return data


def frozen_case(protocol=PRESSURE):
    raw = virial.frozen("N2", "primary")
    frozen = read_json((HERE / "frozen/N2/forecast.json").read_bytes())
    model = forecast.model(raw, stop=-2)
    point = frozen["predictions"]["cutoff_9A"]["coexistence"][protocol.index]
    state = fluid.sat(model, point["T_K"])
    check(
        all(math.isclose(point[key], state[key], rel_tol=1e-8) for key in point), "changed comparison state"
    )
    return raw, point


def grid(raw):
    """Use exactly the *truncated* spline, including its one-sided endpoint derivative."""
    knots = raw["r_A"][:-2]
    check(knots[-1] == 9 and raw["grid"] == "primary", "unexpected cutoff or angular resolution")
    e = np.asarray([row["energies_K"][:-2] for row in raw["curves"]])[:, :, 1]
    return interaction_grid(knots, e)


def interaction_grid(knots, e):
    check(knots[-1] == 9 and e.shape == (24, len(knots)), "invalid 9 Å interaction")
    coeff = PchipInterpolator(knots, e, axis=1).c.transpose(2, 1, 0)
    bins, index = triangle.angular_bins(3, 4)
    return {
        "knots": knots,
        "polynomials": coeff.tolist(),
        "boundaries": bins.tolist(),
        "cells": index.tolist(),
    }


def run(mesh, options):
    output = subprocess.run(
        ["node", "--v8-pool-size=1", HERE / "rotors.mjs"],
        input=json.dumps({"grid": mesh, "options": options}, allow_nan=False).encode(),
        capture_output=True,
        timeout=240,
        check=False,
    )
    check(
        output.returncode == 0,
        "rotor simulation failed",
        "Check Node, box size, initial overlaps and numerical weights.",
    )
    data = read_json(output.stdout)
    rows = np.array(data["trace"], dtype=float)
    check(
        rows.shape == (options["steps"], 4 + len(options["logVolumes"]))
        and np.isfinite(rows).all()
        and 0 <= data["acceptance"] <= 1
        and np.min(rows[:, 1:]) >= 0,
        "bad simulation trace",
    )
    return rows, data["acceptance"]


def correlation_time(samples):
    """Statistical inefficiency in sweeps from paired autocovariances up to the first nonpositive pair."""
    x = samples - samples.mean()
    if x @ x == 0:
        return 1.0
    ac = np.correlate(x, x, mode="full")[len(x) - 1 :] / (x @ x)
    total = 0.0
    for i in range(0, len(ac) - 1, 2):
        pair = ac[i] + ac[i + 1]
        if pair <= 0:
            break
        total += pair
    return max(1.0, 2 * total - 1)


def estimate(value, influence, block):
    """Estimate uncertainty for each nonlinear average by blocking its first-order fluctuations."""
    check(len(influence) % (2 * block) == 0 and len(influence) >= 2 * block, "unresolved block count")
    groups = influence.reshape(-1, block).mean(axis=1)
    half = len(groups) // 2
    return {
        "value": float(value),
        "block_SE": float(groups.std(ddof=1) / math.sqrt(len(groups))),
        "second_minus_first": float(groups[half:].mean() - groups[:half].mean()),
        "inefficiency_sweeps": correlation_time(influence),
    }


def summarize(rows, n, insertions, block=PRESSURE.block):
    """Log of the mean of deformation weights, never the mean of their logarithms."""
    check(
        rows.shape[1] == 4 + len(VOLUMES) and np.all(rows[:, 1:].mean(axis=0) > 0),
        "insufficient volume or insertion overlap",
    )
    energies, weights, square, largest = rows[:, :4].T
    measurements = []
    for (plus, minus), width in zip(rows[:, 4:].T.reshape(-1, 2, len(rows)), WIDTHS, strict=True):
        scale = 2 * n * width
        z = 1 + math.log(plus.mean() / minus.mean()) / scale
        influence = (plus / plus.mean() - minus / minus.mean()) / scale
        fraction = min(x.mean() ** 2 / (x @ x / len(x)) for x in (plus, minus))
        measurements.append(
            {"delta_ln_V": width, "weight_fraction": fraction, **estimate(z, influence, block)}
        )
    return {
        "U_per_particle_K": estimate(energies.mean(), energies, block),
        "mu_ex_over_kT": estimate(-math.log(weights.mean()), -weights / weights.mean(), block),
        "insertion_weight_fraction": weights.mean() ** 2 / square.mean(),
        "max_insertion_share": largest.max() / (insertions * weights.sum()),
        "Z": measurements,
    }


def simulate(mesh, point, phase, side, seed, protocol):
    t = point["T_K"]
    molarity = point[phase + "_mol_L"]
    density = molarity / (1000 * fluid.MOLAR)
    n = side**3
    options = {
        "side": side,
        "length": (n / density) ** (1 / 3),
        "temperature": t,
        "seed": seed,
        "burn": protocol.burn,
        "steps": protocol.steps,
        "insertions": INSERTIONS,
        "shift": 1.6 if phase == "vapor" else 0.65,
        "logVolumes": VOLUMES,
    }
    rows, accepted = run(mesh, options)
    result = summarize(rows, n, INSERTIONS, protocol.block)
    pressure_scale = density * fluid.PA_PER_K_A3 * t
    z_ref = point["pressure_Pa"] / pressure_scale
    for z in result["Z"]:
        z["pressure_Pa"] = z["value"] * pressure_scale
        z["pressure_SE_Pa"] = z["block_SE"] * pressure_scale
        z["residual"] = z["value"] - z_ref
    return dict(
        phase=phase,
        particles=n,
        seed=seed,
        length_A=options["length"],
        shift_A=options["shift"],
        mol_L=molarity,
        acceptance=accepted,
        closure_Z=z_ref,
        **result,
    )


def compare(vapor, liquid, t):
    check(vapor["particles"] == liquid["particles"], "different particle counts")
    gas, liq = (x["mu_ex_over_kT"] for x in (vapor, liquid))
    # At equal N and T the (N+1)/N finite-size ideal insertion term cancels.
    gap = math.log(liquid["mol_L"] / vapor["mol_L"]) + liq["value"] - gas["value"]
    contrasts = []
    for g, l in zip(vapor["Z"], liquid["Z"], strict=True):
        pv = vapor["U_per_particle_K"]["value"] + t * g["value"]
        pl = liquid["U_per_particle_K"]["value"] + t * l["value"]
        contrasts.append(
            {
                "delta_ln_V": g["delta_ln_V"],
                "liquid_minus_vapor_Pa": l["pressure_Pa"] - g["pressure_Pa"],
                "gap_SE_Pa": math.hypot(g["pressure_SE_Pa"], l["pressure_SE_Pa"]),
                "vapor_minus_liquid_H_J_mol": R * (pv - pl),
            }
        )
    return {
        "particles": vapor["particles"],
        "vapor_seed": vapor["seed"],
        "liquid_seed": liquid["seed"],
        "liquid_minus_vapor_mu_over_kT": gap,
        "mu_gap_SE": math.hypot(gas["block_SE"], liq["block_SE"]),
        "contrasts": contrasts,
    }


def discrepancy(values, key, error):
    return all(row[key] > 3 * row[error] for row in values) or all(
        row[key] < -3 * row[error] for row in values
    )


def energy_test(point, vapor, liquid):
    # In J/mol: mol/L to mol/m^3. At one temperature all isolated rotor terms cancel.
    work = point["pressure_Pa"] * 1e-3 * (1 / point["vapor_mol_L"] - 1 / point["liquid_mol_L"])
    target = point["heat_J_mol"] - work
    g, l = vapor["U_per_particle_K"], liquid["U_per_particle_K"]
    actual = R * (g["value"] - l["value"])
    err = R * math.hypot(g["block_SE"], l["block_SE"])
    return {
        "closure_delta_U_J_mol": target,
        "delta_U_J_mol": actual,
        "SE_J_mol": err,
        "difference_J_mol": actual - target,
        "ten_percent_and_three_SE": actual <= 0.90 * target and target - actual > 3 * err,
    }


def internal(pair, t, molarity):
    """Differentiate each part of the residual Helmholtz energy at constant number density."""
    z = pair.u / t
    pos, neg = np.maximum(z, 0), np.minimum(z, 0)
    db = -np.sum(pair.volume * pos * np.exp(-pos)) / 4
    dD = np.sum(pair.volume * neg * np.exp(-neg))
    b = pair.state(t).volume
    rho = molarity / (1000 * fluid.MOLAR)
    repulsive = -R * t * (fluid.zhs(b * rho) - 1) * db / b
    attraction = R * t * rho * dD
    return {"repulsion": repulsive, "attraction": attraction, "sum": repulsive + attraction}


def balance():
    cases = []
    for name, (_, protocol) in SAMPLES.items():
        raw, point = frozen_case(protocol)
        pair = forecast.model(raw, stop=-2)
        runs = read_sample(name)["runs"]
        result = {}
        for phase in ("vapor", "liquid"):
            model = internal(pair, point["T_K"], point[phase + "_mol_L"])
            estimates = [R * x["U_per_particle_K"]["value"] for x in runs if x["phase"] == phase]
            result[phase] = {
                "closure": model,
                "sampled": estimates,
                "sampled_minus_closure": [u - model["sum"] for u in estimates],
            }
        expected = energy_test(point, runs[0], runs[1])["closure_delta_U_J_mol"]
        check(
            math.isclose(
                result["vapor"]["closure"]["sum"] - result["liquid"]["closure"]["sum"], expected, rel_tol=1e-8
            ),
            "inconsistent heat and internal energy",
        )
        cases.append({"T_K": point["T_K"], **result})
    return report(
        schema="fchem.n2.balance.v1", post_reveal=True, writes_to_chemdb=False, units="J/mol", cases=cases
    )


def experiment(protocol=PRESSURE):
    raw, point = frozen_case(protocol)
    mesh = grid(raw)
    runs, pairs = [], []
    for side in protocol.sides:
        for seed in protocol.seeds:
            for j, phase in enumerate(("vapor", "liquid")):
                item = simulate(mesh, point, phase, side, seed + side * 1000 + j, protocol)
                runs.append(item)
                print(f"NVT {len(runs)}/8", file=sys.stderr, flush=True)
            pairs.append(compare(*runs[-2:], point["T_K"]))
            if protocol == ENERGY:
                pairs[-1]["energy_test"] = energy_test(point, *runs[-2:])
    flags = {
        p: discrepancy([z for item in runs if item["phase"] == p for z in item["Z"]], "residual", "block_SE")
        for p in ("liquid", "vapor")
    }
    flags["pressure_gap"] = discrepancy(
        [row for item in pairs for row in item["contrasts"]], "liquid_minus_vapor_Pa", "gap_SE_Pa"
    )
    return report(
        schema="fchem.n2.pressure.v1",
        post_reveal=True,
        writes_to_chemdb=False,
        parent_sha256=score.FROZEN["N2"],
        model="cutoff_9A",
        target=point,
        burn_sweeps=protocol.burn,
        sample_sweeps=protocol.steps,
        insertions_per_sweep=INSERTIONS,
        block_sweeps=protocol.block,
        runs=runs,
        comparisons=pairs,
        same_direction_over_three_block_SE=flags,
    )


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    mode = cli.add_mutually_exclusive_group()
    mode.add_argument("--energy", action="store_true", help="run the independent 0.90 Tc energy contrast")
    mode.add_argument(
        "--balance", action="store_true", help="compare the two energy terms with the archived simulations"
    )
    args = cli.parse_args()
    try:
        result = balance() if args.balance else experiment(ENERGY if args.energy else PRESSURE)
        print(json.dumps(result, allow_nan=False, indent=2))
    except (
        ValueError,
        KeyError,
        TypeError,
        ArithmeticError,
        RuntimeError,
        OSError,
        subprocess.SubprocessError,
    ) as exc:
        refusal(
            exc,
            "unresolved pressure simulation",
            "Check the mesh, installation, sampling overlap and time budget.",
        )

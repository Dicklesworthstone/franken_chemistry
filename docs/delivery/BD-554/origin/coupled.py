"""Post-reveal H₂ second virial from simultaneous translation and two quantum rotor paths."""

import argparse
import hashlib
import json
import math
import sys
import time
from pathlib import Path

import numpy as np
from scipy.special import logsumexp

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import angular
import fluid
import hydrogen
import increment
import nuclear
import rotor_paths
import score
import virial
from study import check, refusal, report

R = hydrogen.RADII
SLICES = 64
BATCH = 512
BLOCKS = 8
SAMPLES = 8192


def surfaces():
    matched = increment.fixed_inputs()[0]
    virial.validate(matched)
    fine, coarse = (virial.grid(matched, grid)[0]["composite"] for grid in ("fine", "coarse"))
    return matched["bond_A"], {
        "cells": angular.Surface(R, fine, 3, 4),
        "coarse": angular.Surface(R, coarse, 2, 3),
        "smooth": angular.Surface(R, fine, 3, 4, smooth=True),
    }


def separation(rng, count, sigma, *, cutoff=R[-1]):
    # Stratify the anchor radius and oversample the short-range wall.
    edges = [0, 1.6, 5.0, 8.0, cutoff + 4 * sigma]
    anchors, weights = [], []
    for start, stop, k in zip(edges[:-1], edges[1:], (1, 11, 2, 2), strict=True):
        n = k * count // 16
        a = start + (stop - start) * (np.arange(n) + rng.random(n)) / n
        anchors.append(a)
        weights.append(2 * math.pi * (stop - start) * a * a / n / fluid.MOLAR)
    return bridge_positions(rng, sigma, np.concatenate(anchors), np.concatenate(weights))


def bridge_positions(rng, sigma, anchors, weights):
    """Draw the free relative-coordinate bridge at each weighted radial anchor."""
    count = len(anchors)
    delta = rng.standard_normal((count, SLICES, 3))
    delta -= delta.mean(axis=1, keepdims=True)
    xyz = delta.cumsum(axis=1)[:, ::-1] * (sigma / math.sqrt(SLICES))
    xyz[:, 0] = 0
    xyz[:, :, 2] += anchors[:, None]
    r = np.linalg.norm(xyz, axis=2)
    return r, (xyz / r[:, :, None]).reshape(-1, 3), weights


def gap(action):
    """Single-slice classical control minus path Boltzmann factor. Infinite cores are allowed."""
    return np.stack(
        [
            np.exp(-action[:, ::step]).mean(axis=1) - np.exp(-action[:, ::step].mean(axis=1))
            for step in (4, 2, 1)
        ],
        axis=1,
    )


def block(seed, temp, sigma, bridge, mesh, *, include_fine=True, spin_key=None):
    rng = np.random.default_rng(seed)
    grid = np.linspace(R[0], R[-1], 8193)
    central = -logsumexp(-mesh["cells"].spline(grid) / temp, b=mesh["cells"].w[:, None], axis=0)
    rows = []
    for _ in range(SAMPLES // BATCH):
        r, direction, w = separation(rng, BATCH, sigma)
        a, sa = bridge.draw(BATCH, rng)
        b, sb = bridge.draw(BATCH, rng)
        args = (r.ravel(), a.reshape(-1, 3), b.reshape(-1, 3), direction)
        iso = gap(np.interp(r, grid, central, left=np.inf, right=0.0))
        result = {"translation": w @ iso}
        normal = bridge.weight(sa, 0.75) * bridge.weight(sb, 0.75)
        for name, potential in mesh.items():
            if not include_fine and name == "cells":
                continue
            action = potential.energy(*args).reshape(r.shape) / temp
            delta = gap(action) - iso
            # The central control does not depend on either sign. Its known
            # parity normalization is one, reducing the variance of the signed part.
            result[name] = (w * normal) @ delta + result["translation"]
            if name == spin_key:
                # Explicit cross term, averaged over which rotor is odd. The
                # same isotropic control has expectation independent of parity.
                left, right = bridge.weight(sa, 1.0), bridge.weight(sb, 1.0)
                result["spin_pairs"] = (
                    np.stack([w @ delta, (w * (left + right) / 2) @ delta, (w * left * right) @ delta])
                    + result["translation"]
                )
            if name == "cells":
                result["even"] = w @ delta + result["translation"]
                result["odd"] = (w * bridge.weight(sa, 1.0) * bridge.weight(sb, 1.0)) @ delta + result[
                    "translation"
                ]
                result["clamped"] = w @ gap(
                    potential.energy(
                        args[0],
                        np.repeat(a[:, 0], SLICES, axis=0),
                        np.repeat(b[:, 0], SLICES, axis=0),
                        direction,
                    ).reshape(r.shape)
                    / temp
                )
        rows.append(result)
    return {k: np.mean([r[k] for r in rows], axis=0) for k in rows[0]}


def summary(x):
    check(len(x) == BLOCKS and np.isfinite(x).all(), "invalid path blocks")
    return {"mean": float(x.mean()), "SE": float(x.std(ddof=1) / math.sqrt(len(x)))}


def contrast(x):
    result = summary(x)
    result["resolved_change"] = abs(result["mean"]) > max(0.1, 3 * result["SE"])
    return result


def evaluate(i, t, mesh, bond, mass, old, started):
    sigma = nuclear.scale(mass, t)
    # For two equal nuclei I = m_molecule * bond**2 / 4.
    tau = (sigma / bond) ** 2
    bridge = rotor_paths.Bridge(tau, SLICES)
    check(
        old["T_K"] == t and old["slices"] == [16, 32, 64] and old["mass_g_mol"] == mass,
        "incompatible central comparison",
    )
    raw = []
    seeds = [20413 + 100 * i + j for j in range(BLOCKS)]
    for seed in seeds:
        check(
            time.monotonic() - started < 2350,
            "rotor path time budget",
            "Inspect sample count and convergence.",
        )
        raw.append(block(seed, t, sigma, bridge, mesh))
    paths = {key: np.array([row[key] for row in raw]) for key in raw[0]}
    classical = {name: potential.classical(t) for name, potential in mesh.items()}
    check(abs(classical["cells"] - old["classical"]) < 1e-10, "angular normalization changed")
    smooth_error = mesh["smooth"].classical(t, 8) - classical["smooth"]
    values = {name: x + classical.get(name, classical["cells"]) for name, x in paths.items()}
    fine = values["cells"][:, -1]
    checks = {
        "slice_64_minus_32": contrast(fine - values["cells"][:, -2]),
        "coarse_minus_cells": contrast(values["coarse"][:, -1] - fine),
        "smooth_minus_cells": contrast(values["smooth"][:, -1] - fine),
    }
    delta = summary(values["translation"][:, -1])
    old_shift = delta["mean"] - old["translation_only"]
    se = math.hypot(delta["SE"], old["SE"][-1])
    stable = abs(old_shift) <= 3 * se and all(not row["resolved_change"] for row in checks.values())
    return {
        "T_K": t,
        "sigma_A": sigma,
        "rotational_time": tau,
        "mean_sign": bridge.mean_sign,
        "classical": classical,
        "smooth_quadrature_change": smooth_error,
        "B2": {k: [summary(x[:, j]) for j in range(3)] for k, x in values.items()},
        "checks": checks,
        "central_replay": {"difference": old_shift, "combined_SE": se},
        "numerical_screens_met": bool(stable),
        "normal_minus_central": contrast(fine - values["translation"][:, -1]),
        "normal_minus_clamped": contrast(fine - values["clamped"][:, -1]),
        "normal_minus_even": contrast(fine - values["even"][:, -1]),
        "seeds": seeds,
        "delta_blocks": {k: x.tolist() for k, x in paths.items()},
    }


def diagnose():
    start = time.monotonic()
    bond, mesh = surfaces()
    mass = virial.molecular_mass("H2")
    old = score.load_diagnostic("virial.json")["H2"]["composite"]["translation"]
    rows = []
    for i, t in enumerate(virial.TEMPERATURES):
        rows.append(evaluate(i, t, mesh, bond, mass, old[i], start))
        print(f"H2 paths {i + 1}/6 in {time.monotonic() - start:.2f}s", file=sys.stderr, flush=True)
    return report(
        schema="fchem.h2.rotors.v1",
        post_reveal=True,
        writes_to_chemdb=False,
        parent_sha256=score.FROZEN["H2"],
        input_sha256=hashlib.sha256((HERE / "diagnostics/H2.matched.json").read_bytes()).hexdigest(),
        virial_sha256=score.DIAGNOSTICS["virial.json"],
        bond_A=bond,
        mass_g_mol=mass,
        B2_unit="cm3/mol",
        samples=SAMPLES,
        blocks=BLOCKS,
        slices=[16, 32, 64],
        odd_fraction=0.75,
        intermolecular_exchange=False,
        rows=rows,
    )


if __name__ == "__main__":
    argparse.ArgumentParser(description=__doc__).parse_args()
    try:
        print(json.dumps(diagnose(), allow_nan=False, indent=2))
    except (ValueError, TypeError, ArithmeticError, KeyError, IndexError, OSError, RuntimeError) as exc:
        refusal(
            exc, "coupled quantum integral unresolved", "Check the electronic surface and free-rotor paths."
        )

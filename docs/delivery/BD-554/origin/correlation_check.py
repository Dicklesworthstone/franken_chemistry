"""Hydrogen at fixed geometry. Compare direct TZ correlation, triples, MP2 basis and radial spacing."""

import argparse
import hashlib
import json
import sys
import time
from pathlib import Path

import numpy as np
from scipy.interpolate import PchipInterpolator

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import angular
import basis_check
import coupled
import fluid
import forecast
import hydrogen
import hydrogen_cc
import hydrogen_check
import increment
import nuclear
import rotor_paths
import score
import surface
import virial
from study import check, number, read_json, refusal, report

R = hydrogen.RADII
EXTRA = hydrogen.RESERVED
TEMPS = virial.TEMPERATURES
# Each contrast gives the change from the first named surface to the second.
TESTS = {
    "correlation_TZ": ("TZ_dDZ", "TZ_direct"),
    "correlation_QZ": ("QZ_dDZ", "QZ_dTZ"),
    "mp2_basis": ("TZ_direct", "QZ_dTZ"),
    "triples": ("TZ_ccsd", "TZ_direct"),
    "radial": ("TZ_direct", "TZ_refined"),
}


def validate(raw, parent):
    check(
        isinstance(raw, dict)
        and raw["schema"] == "fchem.h2.cc-tz.v1"
        and raw["parent_sha256"] == score.FROZEN["H2"]
        and raw["admitted"] is False
        and raw["post_reveal"] is True
        and raw["colour"] == "Estimated"
        and raw["grants"] == []
        and raw["writes_to_chemdb"] is False
        and raw["basis"] == hydrogen_cc.BASIS
        and type(raw["frozen_core_per_H"]) is int
        and raw["frozen_core_per_H"] == 0
        and raw["bond_A"] == parent["bond_A"]
        and raw["pyscf"] == parent["pyscf"]
        and raw["methods"] == hydrogen_cc.METHODS
        and raw["r_A"] == list(R)
        and raw["reserved_A"] == list(EXTRA)
        and isinstance(raw["curves"], list)
        and len(raw["curves"]) == 9,
        "wrong hydrogen coupled-cluster surface",
        "Use the full nine-angle H2 TZ grid with both ghost fragments.",
    )
    for row, angle in zip(raw["curves"], surface.orientations(2, 3), strict=True):
        basis_check.geometry(row, angle)
        for key, radii in (("energies_K", R), ("reserved_K", EXTRA)):
            data = row[key]
            check(
                isinstance(data, list)
                and len(data) == len(radii)
                and all(isinstance(e, list) and len(e) == 4 and all(map(number, e)) for e in data),
                "incomplete counterpoise results",
            )


def radial(knots, actual):
    predicted = PchipInterpolator(R, knots, axis=1)(EXTRA)
    rows = []
    for i, j in np.ndindex(actual.shape):
        direct = float(actual[i, j])
        error = float(predicted[i, j] - direct)
        tol = max(0.2, 0.1 * abs(direct))
        rows.append(
            {
                "index": i,
                "r_A": EXTRA[j],
                "direct_K": direct,
                "interpolated_K": float(predicted[i, j]),
                "signed_error_K": error,
                "limit_K": tol,
                "within": abs(error) <= tol,
            }
        )
    return rows


def prepare(raw):
    parent = hydrogen.parent()
    validate(raw, parent)
    h2 = increment.fixed_inputs()[0]
    virial.validate(h2)
    levels, weights = virial.grid(h2, "coarse")
    old = score.load_diagnostic("H2.basis.json")
    qz_blob = (HERE / "diagnostics/H2.qz.json").read_bytes()
    check(hashlib.sha256(qz_blob).hexdigest() == old["input_sha256"], "changed QZ control")
    qz = read_json(qz_blob)
    hydrogen_check.validate(qz, parent)
    mp2_qz = increment.mesh(qz)[1]
    direct = np.asarray([r["energies_K"] for r in raw["curves"]])
    replay = np.abs(direct[:, :, 1] - levels["MP2_TZ"])
    check(
        np.max(replay) < 0.01,
        "unmatched triple-zeta MP2 energies",
        "Check all 234 same-bond geometries and the counterpoise convention.",
    )
    dz = levels["CCSD(T)_DZ"] - levels["MP2_DZ"]
    tz = direct[:, :, 3] - direct[:, :, 1]
    grids = {
        "TZ_dDZ": (R, levels["composite"]),
        "QZ_dDZ": (R, mp2_qz + dz),
        "TZ_ccsd": (R, direct[:, :, 2]),
        "TZ_direct": (R, direct[:, :, 3]),
        "QZ_dTZ": (R, mp2_qz + tz),
    }
    # No reserved sample enters the five surfaces above.
    held = np.asarray([r["reserved_K"] for r in raw["curves"]])[:, :, 3]
    checks = radial(direct[:, :, 3], held)
    order = np.argsort(R + EXTRA)
    refined = np.concatenate([direct[:, :, 3], held], axis=1)[:, order]
    grids["TZ_refined"] = (tuple(sorted(R + EXTRA)), refined)
    return weights, grids, float(replay.max()), checks


def classical(weights, grids):
    return {k: forecast.solve(fluid.PairFluid(r, u, weights), floor=8) for k, (r, u) in grids.items()}


def paired(mesh, t, prior, baseline, bond, mass, start):
    check(
        prior["T_K"] == baseline["T_K"] == t and len(prior["seeds"]) == coupled.BLOCKS,
        "different thermal anchors",
    )
    sigma = nuclear.scale(mass, t)
    bridge = rotor_paths.Bridge((sigma / bond) ** 2, coupled.SLICES)
    rows = []
    for seed in prior["seeds"]:
        check(time.monotonic() - start < 800, "path time budget")
        rows.append(coupled.block(seed, t, sigma, bridge, mesh, include_fine=False))
    # Verify all three nested resolutions, not just the final means.
    for key, ref in [
        ("TZ_dDZ", prior["delta_blocks"]["coarse"]),
        ("QZ_dDZ", baseline["QZ_delta_blocks"]),
        ("translation", prior["delta_blocks"]["translation"]),
    ]:
        check(
            np.allclose([r[key] for r in rows], ref, atol=1e-11, rtol=1e-11),
            "different samples or electronic parent",
            "Check the earlier H2 quantum replay.",
        )
    blocks = {}
    for key, s in mesh.items():
        if key == "cells":
            continue
        values = np.array([r[key] for r in rows]) + s.classical(t)
        blocks[key] = values
    return blocks


def compare(old, new):
    change = np.subtract(new, old)
    limits = np.maximum(1.0, 0.05 * np.abs(new))
    return {
        "new_minus_old": change.tolist(),
        "limit": limits.tolist(),
        "opposite_sign_K": [t for t, x, y in zip(TEMPS, old, new, strict=True) if x * y < 0],
        "within": bool(np.all(abs(change) <= limits)),
    }


def shells(previous, current, weights, t):
    """Resolve classical B₂ changes in radius, with a common grid even for the knot control."""
    edges = np.union1d(previous[0], current[0])
    x, w = np.polynomial.legendre.leggauss(32)
    half = np.diff(edges)[:, None] / 2
    r = edges[:-1, None] + half * (1 + x)
    volume = 2 * np.pi * weights[:, None, None] * half * w * r**2 / fluid.MOLAR

    def boltzmann(grid):
        knots, values = grid
        return np.exp(-PchipInterpolator(knots, values, axis=1)(r) / t)

    # The impenetrable inner core and zero tail cancel.
    terms = (boltzmann(previous) - boltzmann(current)) * volume
    return {
        "edges_A": edges.tolist(),
        "signed": terms.sum(axis=(0, 2)).tolist(),
        "absolute": np.abs(terms).sum(axis=(0, 2)).tolist(),
    }


def diagnose(blob):
    start = time.monotonic()
    raw = read_json(blob)
    weights, grids, mp2_error, held = prepare(raw)
    states = classical(weights, grids)
    for key in ("TZ_dDZ", "QZ_dDZ"):
        original = score.load_diagnostic("H2.basis.json")["classical"]["composite"][key[:2]]
        check(states[key] == original, "changed classical control")
    prior = score.load_diagnostic("rotors.json")
    earlier = score.load_diagnostic("H2.basis.json")
    bond = raw["bond_A"]
    mass = virial.molecular_mass("H2")
    check(
        prior["mass_g_mol"] == mass
        and prior["bond_A"] == bond
        and earlier["rotors_sha256"] == score.DIAGNOSTICS["rotors.json"],
        "different path parameters",
    )
    # Use exactly the same isotropic variance control in every difference.
    mesh = {"cells": coupled.surfaces()[1]["cells"]}
    for k, (r, u) in grids.items():
        mesh[k] = angular.Surface(r, u, *hydrogen.ANGLES["coarse"])
    rows = []
    for t, p, b in zip(TEMPS, prior["rows"], earlier["paired"], strict=True):
        blocks = paired(mesh, t, p, b, bond, mass, start)
        rows.append(
            {
                "T_K": t,
                "B2": {k: [coupled.summary(a) for a in x.T] for k, x in blocks.items()},
                "blocks": {k: x.tolist() for k, x in blocks.items()},
                "slice_64_minus_32": {k: coupled.contrast(x[:, -1] - x[:, -2]) for k, x in blocks.items()},
                "changes": {
                    k: coupled.contrast(blocks[new][:, -1] - blocks[old][:, -1])
                    for k, (old, new) in TESTS.items()
                },
            }
        )
        print(f"H2 correlation {t} K at {time.monotonic() - start:.1f}s", file=sys.stderr, flush=True)
    tests = {}
    for key, (old, new) in TESTS.items():
        tests[key] = {
            "old": old,
            "new": new,
            "classical_shells": [shells(grids[old], grids[new], weights, t) for t in TEMPS],
            "classical": compare(*[[states[k]["B2_cm3_mol"][str(t)] for t in TEMPS] for k in (old, new)]),
            "coupled": compare(*[[r["B2"][k][-1]["mean"] for r in rows] for k in (old, new)]),
        }
    return report(
        schema="fchem.h2.cc-check.v1",
        post_reveal=True,
        writes_to_chemdb=False,
        parent_sha256=score.FROZEN["H2"],
        input_sha256=hashlib.sha256(blob).hexdigest(),
        basis_sha256=score.DIAGNOSTICS["H2.basis.json"],
        rotors_sha256=score.DIAGNOSTICS["rotors.json"],
        bond_A=bond,
        mass_g_mol=mass,
        odd_fraction=prior["odd_fraction"],
        slices=prior["slices"],
        T_K=list(TEMPS),
        B2_unit="cm3/mol",
        max_MP2_replay_K=mp2_error,
        held_out=held,
        classical=states,
        sensitivity=virial.sensitivity(*grids["TZ_direct"], weights),
        paired=rows,
        tests=tests,
    )


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("record", type=Path)
    args = cli.parse_args()
    try:
        print(json.dumps(diagnose(args.record.read_bytes()), allow_nan=False, indent=2))
    except (ArithmeticError, IndexError, OSError, ValueError, KeyError, RuntimeError, TypeError) as exc:
        refusal(exc, "unresolved direct correlation", "Check all electronic poses and paired nuclear paths.")

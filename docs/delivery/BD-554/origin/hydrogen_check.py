"""Paired hydrogen basis control at the original geometry, compositional and nuclear assumptions."""

import argparse
import hashlib
import json
import sys
import time
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import angular
import basis
import basis_check
import coupled
import fluid
import forecast
import hydrogen
import increment
import nuclear
import rotor_paths
import score
import surface
import virial
from study import check, read_json, refusal, report


def validate(raw, parent):
    check(
        isinstance(raw, dict)
        and raw["schema"] == "fchem.h2.qz.v1"
        and raw["parent_sha256"] == score.FROZEN["H2"]
        and raw["admitted"] is False
        and raw["post_reveal"] is True
        and raw["colour"] == "Estimated"
        and raw["grants"] == []
        and raw["writes_to_chemdb"] is False
        and raw["basis"] == basis.BASIS
        and type(raw["frozen_core_per_H"]) is int
        and raw["frozen_core_per_H"] == 0
        and raw["bond_A"] == parent["bond_A"]
        and raw["pyscf"] == parent["pyscf"]
        and raw["methods"] == parent["methods"]
        and raw["r_A"] == list(hydrogen.RADII)
        and isinstance(raw["curves"], list)
        and len(raw["curves"]) == 9,
        "wrong fixed hydrogen surface",
    )
    for row, angle in zip(raw["curves"], surface.orientations(2, 3), strict=True):
        basis_check.geometry(row, angle)
        check(
            len(row["energies_K"]) == len(hydrogen.RADII) and all(map(basis_check.pair, row["energies_K"])),
            "missing CP energy",
        )


def quantum(mesh, t, old, bond, mass, start):
    check(old["T_K"] == t, "incorrect rotor temperature")
    tau = (nuclear.scale(mass, t) / bond) ** 2
    bridge = rotor_paths.Bridge(tau, coupled.SLICES)
    raw = []
    for seed in old["seeds"]:
        check(time.monotonic() - start < 500, "path budget", "Inspect the paired replay time.")
        raw.append(coupled.block(seed, t, nuclear.scale(mass, t), bridge, mesh, include_fine=False))
    for name in ("coarse", "translation"):
        check(
            np.allclose([r[name] for r in raw], old["delta_blocks"][name], rtol=1e-11, atol=1e-11),
            "different quantum samples",
            "Check the pair geometry, random streams and quadrature.",
        )
    new_delta = np.array([row["QZ"] for row in raw])
    tz = old["classical"]["coarse"] + np.array(old["delta_blocks"]["coarse"])[:, -1]
    qz = mesh["QZ"].classical(t) + new_delta[:, -1]
    return {
        "T_K": t,
        "TZ": coupled.summary(tz),
        "QZ": coupled.summary(qz),
        "TZ_minus_QZ": coupled.summary(tz - qz),
        "slice_64_minus_32": coupled.contrast(new_delta[:, -1] - new_delta[:, -2]),
        "QZ_delta_blocks": new_delta.tolist(),
    }


def diagnose(blob):
    start = time.monotonic()
    raw = read_json(blob)
    parent = hydrogen.parent()
    validate(raw, parent)
    matched = increment.fixed_inputs()[0]
    virial.validate(matched)
    levels, w = virial.grid(matched, "coarse")
    qz = increment.mesh(raw)[1]
    tz = levels["MP2_TZ"]
    cc = levels["CCSD(T)_DZ"] - levels["MP2_DZ"]
    old = score.load_diagnostic("rotors.json")
    bond = parent["bond_A"]
    mass = virial.molecular_mass("H2")
    check(old["mass_g_mol"] == mass and old["bond_A"] == bond, "different free path parameters")

    def solve(x):
        return forecast.solve(fluid.PairFluid(hydrogen.RADII, x, w), floor=8)

    classical = {}
    for name, shift in (("MP2", 0), ("composite", cc)):
        a, b = solve(tz + shift), solve(qz + shift)
        classical[name] = {
            "TZ": a,
            "QZ": b,
            "TZ_minus_QZ": increment.contrast(
                [b["B2_cm3_mol"][str(t)] for t in virial.TEMPERATURES],
                [a["B2_cm3_mol"][str(t)] for t in virial.TEMPERATURES],
            ),
        }
    _, mesh = coupled.surfaces()
    paired = {
        "cells": mesh["cells"],
        "coarse": mesh["coarse"],
        "QZ": angular.Surface(hydrogen.RADII, qz + cc, 2, 3),
    }
    rows = []
    for t, prior in zip(virial.TEMPERATURES, old["rows"], strict=True):
        rows.append(quantum(paired, t, prior, bond, mass, start))
        print(f"Paired H2 at {t} K in {time.monotonic() - start:.1f}s", file=sys.stderr, flush=True)
    return report(
        schema="fchem.h2.basis-check.v1",
        post_reveal=True,
        writes_to_chemdb=False,
        input_sha256=hashlib.sha256(blob).hexdigest(),
        parent_sha256=score.FROZEN["H2"],
        rotors_sha256=score.DIAGNOSTICS["rotors.json"],
        T_K=list(virial.TEMPERATURES),
        angular_count=9,
        B2_unit="cm3/mol",
        classical=classical,
        paired=rows,
        TZ_minus_QZ=increment.contrast(
            [row["QZ"]["mean"] for row in rows], [row["TZ"]["mean"] for row in rows]
        ),
    )


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("record", type=Path)
    args = cli.parse_args()
    try:
        print(json.dumps(diagnose(args.record.read_bytes()), allow_nan=False, indent=2))
    except (OSError, TypeError, ArithmeticError, ValueError, IndexError, KeyError, RuntimeError) as exc:
        refusal(exc, "unresolved hydrogen basis diagnostic", "Check the matched geometry and frozen paths.")

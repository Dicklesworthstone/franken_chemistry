"""Isolate the bond dependence of a transferred N2 correlation correction (#1899)."""

import argparse
import hashlib
import json
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import basis
import basis_check
import fluid
import forecast
import increment
import nitrogen
import score
import virial
from study import check, number, read_json, refusal, report

R = increment.RADII
DATA = HERE / "diagnostics"


def matched_surfaces():
    """Rebuild both corrected interactions with the same fixed bond and angular mesh."""
    study = score.load_diagnostic("bond.json")
    check(study["basis_sha256"] == score.DIAGNOSTICS["basis.json"], "changed prior QZ control")
    grid = (DATA / "N2.grid.json").read_bytes()
    check(
        hashlib.sha256(grid).hexdigest() == score.load_diagnostic("basis.json")["input_sha256"][1],
        "incompatible QZ grid",
    )
    primary = virial.frozen("N2", "primary")
    angles, _ = increment.mesh(primary)
    for label, raw in (("TZ", primary), ("QZ", read_json(grid))):
        check(raw["bond_A"] == study["matched_bond_A"], "different bonds")
        current, u = increment.mesh(raw)
        check(np.array_equal(current, angles), "different angular samples")
        yield label, u + study["delta_K"], angles[:, -1], study["models"][label]["matched"]


def validate(raw, reference):
    check(
        isinstance(raw, dict)
        and raw["schema"] == "fchem.n2.fixed-bond.v1"
        and raw["post_reveal"] is True
        and raw["admitted"] is False
        and raw["grants"] == []
        and raw["colour"] == "Estimated"
        and raw["writes_to_chemdb"] is False
        and raw["parent_sha256"] == score.FROZEN["N2"]
        and raw["pyscf"] == reference["pyscf"]
        and raw["basis"] == reference["basis"]
        and raw["bond_A"] == reference["bond_A"]
        and type(raw["frozen_core_per_N"]) is int
        and raw["frozen_core_per_N"] == 1
        and raw["methods"] == nitrogen.METHODS
        and isinstance(raw["rows"], list)
        and len(raw["rows"]) == len(basis.TRAIN) + len(nitrogen.RESERVED),
        "wrong fixed-bond inputs",
        "Use nitrogen.py --fixed-bond with both ghost fragments.",
    )
    replay = []
    for row, (rule, i, r, angle) in zip(raw["rows"], basis.poses(), strict=True):
        basis_check.geometry(row, angle)
        energies = row["energies_K"]
        check(
            row["rule"] == rule
            and type(row["index"]) is int
            and row["index"] == i
            and row["r_A"] == r
            and isinstance(energies, list)
            and len(energies) == 4
            and all(map(number, energies)),
            "invalid fixed-bond sample",
        )
        if rule == "primary":
            anchor = reference["curves"][i]["energies_K"][R.index(r)]
            replay.extend(abs(np.subtract(energies[:2], anchor)))
    check(len(replay) == 42 and max(replay) < 0.01, "fixed-bond RHF or MP2 changed")
    return float(max(replay))


def fit(raw):
    rows = raw["rows"][: len(basis.TRAIN)]
    poses = [(row["orientation"], row["r_A"]) for row in rows]
    shifts = [row["energies_K"][3] - row["energies_K"][1] for row in rows]
    length = raw["bond_A"]
    coeff, condition = increment.fit(length, poses, shifts)
    deletions = []
    for i in range(len(rows)):
        reduced, _ = increment.fit(length, poses[:i] + poses[i + 1 :], shifts[:i] + shifts[i + 1 :])
        deletions.append(reduced)
    return coeff, condition, deletions


def compare(surface, weights, prior, delta, omissions):
    matched = forecast.solve(fluid.PairFluid(R, surface + delta, weights))
    reference = [matched["B2_cm3_mol"][str(t)] for t in virial.TEMPERATURES]
    old = increment.contrast(reference, [prior["B2_cm3_mol"][str(t)] for t in virial.TEMPERATURES])
    leave = [increment.contrast(reference, virial.b2(R, surface + change, weights)) for change in omissions]
    return {
        "matched": matched,
        "prior_minus_matched": old,
        "delete_one": leave,
        "stable_delete_one": all(d["within"] and not d["opposite_sign_K"] for d in leave),
    }


def diagnose(blob):
    raw = read_json(blob)
    original = score.load_diagnostic("increment.json")
    electronic = score.load_diagnostic("basis.json")
    _, _, reference = increment.fixed_inputs()
    replay = validate(raw, reference)
    base = virial.frozen("N2", "primary")
    length = base["bond_A"]
    check(length == raw["bond_A"], "different primary bond")
    # The old fits were trained at the DZ equilibrium bond and evaluated at the TZ bond.
    previous = (DATA / "N2.sparse.json").read_bytes()
    qz = (DATA / "N2.grid.json").read_bytes()
    check(
        hashlib.sha256(previous).hexdigest() == original["input_sha256"]
        and hashlib.sha256(qz).hexdigest() == electronic["input_sha256"][1],
        "prior data changed",
    )
    old = read_json(previous)
    prior_bond, poses, shifts = increment.study(old)
    for row, (angle, r) in zip(raw["rows"][: len(shifts)], poses, strict=True):
        basis_check.geometry(row, angle)
        check(row["r_A"] == r, "unmatched training distances")
    shifts.extend(row["direct_K"] for row in original["reserved"])
    coeff, condition, delete = fit(raw)
    held = raw["rows"][len(basis.TRAIN) :]
    matched = increment.residuals(length, coeff, held)
    transferred = increment.residuals(length, original["coefficients_K"], held)
    variation = []
    for old_delta, row in zip(shifts, raw["rows"], strict=True):
        actual = row["energies_K"][3] - row["energies_K"][1]
        variation.append(
            {
                "grid": row["rule"],
                "index": row["index"],
                "r_A": row["r_A"],
                "prior_K": old_delta,
                "direct_K": actual,
                "matched_minus_prior_K": actual - old_delta,
            }
        )
    angles, tz = increment.mesh(base)
    design = increment.features(length, angles, R)[0]
    delta = design @ coeff
    omissions = [design @ d for d in delete]
    grid = increment.mesh(read_json(qz))[1]
    models = {
        key: compare(matrix, angles[:, -1], electronic["composite"]["phase"][key], delta, omissions)
        for key, matrix in (("TZ", tz), ("QZ", grid))
    }
    return report(
        schema="fchem.n2.bond-check.v1",
        post_reveal=True,
        writes_to_chemdb=False,
        input_sha256=hashlib.sha256(blob).hexdigest(),
        parent_sha256=score.FROZEN["N2"],
        basis_sha256=score.DIAGNOSTICS["basis.json"],
        T_K=list(virial.TEMPERATURES),
        B2_unit="cm3/mol",
        prior_bond_A=prior_bond,
        matched_bond_A=length,
        max_replay_K=replay,
        coefficients_K=coeff.tolist(),
        condition=condition,
        direct=variation,
        delta_K=delta.tolist(),
        held_out={"transferred": transferred, "matched": matched},
        models=models,
        basis_change=increment.contrast(
            [models["QZ"]["matched"]["B2_cm3_mol"][str(t)] for t in virial.TEMPERATURES],
            [models["TZ"]["matched"]["B2_cm3_mol"][str(t)] for t in virial.TEMPERATURES],
        ),
    )


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("record", type=Path)
    args = cli.parse_args()
    try:
        print(json.dumps(diagnose(args.record.read_bytes()), allow_nan=False, indent=2))
    except (OSError, TypeError, ArithmeticError, ValueError, KeyError, IndexError, RuntimeError) as exc:
        refusal(exc, "unresolved fixed-bond comparison", "Check the original and matched CP samples.")

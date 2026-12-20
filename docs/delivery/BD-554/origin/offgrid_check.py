"""Score the independent H2 angular rule and keep local energy tests separate from path replay."""

import argparse
import hashlib
import json
import math
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import fluid
import offgrid
import score
import stretch_angles as angles
import stretch_basis as plan
import stretch_basis_check as basis
import stretch_mesh as mesh
import stretch_witness as witness
from study import check, read_json, refusal, report


def controls(lock, data):
    old = basis.records(score.load_diagnostic(plan.RAW), plan.protocol())
    tests = []
    for (tag, i, r, j, k), values in data.items():
        if tag == "control":
            ref = old["train", 4, r, j, k]
            limit = lock["rigid_K"]
        elif tag == "repeat":
            ref = data["hold", i, r, j, k]
            limit = lock["repeat_K"]
        else:
            continue
        error = {key: float(max(abs(values[key] - ref[key]))) for key in ref}
        tests.append(
            {
                "job": [tag, i, r, j, k],
                "errors_K": error,
                "limit_K": limit,
                "within": max(error.values()) <= limit,
            }
        )
    check(len(tests) == 4, "missing independent controls")
    return tests


def responses(data, lock, r, indices):
    """Subtract the recomputed rigid dimer at the *same* pose, before averaging the bonds."""
    energies = {key: basis.parts(val["five"], val["qz"]) for key, val in data.items()}
    fixed = np.array([energies["rigid", i, r, 0, 0] for i in indices])
    pairs = np.array([basis.field(energies, lock, "hold", i, r) for i in indices])
    change = basis.project(pairs - fixed[:, None, None, :], np.array(lock["weights"]))
    return fixed.sum(axis=-1), change


def compare(lock, j, direct):
    w = np.array(lock["orientations"][:12])[:, 3]
    old = np.asarray(lock["mean_K"][j])
    projected = np.asarray(lock["transferred_K"])[:, j]
    check(np.max(abs(np.einsum("i,itc->tc", w, projected) - old)) < 1e-10, "changed transfer mean")
    coarse = angles.compare(np.broadcast_to(old, direct.shape), direct, w, lock)
    transfer = angles.compare(projected, direct, w, lock)
    return {"r_A": lock["radii_A"][j], "coarse": coarse, "transfer": transfer, "direct_K": direct.tolist()}


def hidden_change(lock, row):
    """Test the particular missing mode, independently of the angular mean pass limits."""
    # Integral of squared P4 on [0,1] is 1/9. The original rule saw exactly zero.
    factor = witness.shell(row["r_A"]) * np.asarray(lock["factors"]) / 9
    observed = -np.array(row["coarse"]["error_K"])[:, 2]
    return {
        "direct_minus_predicted_K": observed.tolist(),
        "plus_four_K": (4 * factor).tolist(),
        "plus_eight_K": (8 * factor).tolist(),
    }


def probe(lock, direct):
    actual = direct[0, :, 2]
    predicted = np.asarray(lock["pole_K"])
    discrepancy = actual - predicted
    amplitude = discrepancy / np.asarray(lock["factors"])
    check(np.isfinite(amplitude).all(), "unresolved polar response")
    return {
        "r_A": lock["probe_A"],
        "direct_K": actual.tolist(),
        "predicted_K": predicted.tolist(),
        "direct_minus_predicted_K": discrepancy.tolist(),
        "equivalent_K": amplitude.tolist(),
        "within": bool(abs(amplitude[-1]) < lock["amplitude_limit_K"]),
    }


def trace(r, temperatures, weights, fixed, response):
    """Classical dB2/dr and the change on rotation. No radial continuation of the holdout."""
    t = np.array(temperatures)
    static = -(fixed + response[:, 0])[:, None] / t
    scale = 2 * math.pi * r**2 / fluid.MOLAR
    base = -scale * (weights @ np.expm1(static))
    spin = -scale * (weights @ (np.exp(static) * np.expm1(-response[:, 1:] / t)))
    check(np.isfinite([base, spin]).all(), "nonfinite fixed-radius trace")
    return {"ground": base.tolist(), "rotation": spin.tolist()}


def local_traces(lock, measured):
    ctx = angles.inputs()
    coarse, shifts, fine, transferred = mesh.mesh_inputs(ctx)
    result = []
    for r, (fixed, changes) in zip(lock["radii_A"], measured, strict=True):
        idx = ctx.design["r_A"].index(r)
        row = {"r_A": r}
        for key, rule, base, response in (
            ("coarse", ctx.bond["coarse"], coarse[:, idx], shifts[:, idx]),
            ("fine", ctx.bond["fine"], fine[:, idx], transferred[:, idx]),
            ("direct", lock["orientations"][:12], fixed, changes[:, :, 2]),
        ):
            row[key] = trace(r, lock["T_K"], np.array(rule)[:, 3], base, response)
        result.append(row)
    return result


def evaluate(blob):
    lock = offgrid.protocol()
    raw = read_json(blob)
    data = basis.records(raw, dict(lock, _digest=score.DIAGNOSTICS[offgrid.LOCK]), schema=offgrid.SCHEMA)
    tests = controls(lock, data)
    ok = all(z["within"] for z in tests)
    measured = [responses(data, lock, r, range(12)) for r in lock["radii_A"]]
    rows = [compare(lock, j, values) for j, (_, values) in enumerate(measured)]
    _, axial = responses(data, lock, lock["probe_A"], [11])
    return report(
        schema="fchem.h2.offgrid-score.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        lock=raw["lock"],
        input_sha256=hashlib.sha256(blob).hexdigest(),
        T_K=lock["T_K"],
        terms=list(basis.TERMS),
        controls=tests,
        numerics=ok,
        rows=rows,
        hidden_mean=[hidden_change(lock, row) for row in rows],
        probe=probe(lock, axial),
        classical_cm3_per_mol_A=local_traces(lock, measured) if ok else [],
        replay=ok and all(row[key]["within"] for row in rows for key in ("coarse", "transfer")),
    )


def replay(result):
    check(
        result["replay"] is True
        and result["numerics"] is True
        and len(result["rows"]) == 2
        and all(row[k]["hits"] == 21 for row in result["rows"] for k in ("coarse", "transfer"))
        and result == score.load_diagnostic(offgrid.SCORE),
        "independent angular controls unresolved",
        "Check the held-out mean errors and numerical controls before reusing gas paths.",
    )
    check(mesh.evaluate() == score.hydrogen_mesh()[1], "different angular paths")
    print("Reproduced all three archived path calculations at all six temperatures.", file=sys.stderr)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("ledger", type=Path)
    parser.add_argument("--replay", action="store_true", help="also check the paired paths if qualified")
    args = parser.parse_args()
    try:
        result = evaluate(args.ledger.read_bytes())
        if args.replay:
            replay(result)
        print(json.dumps(result, allow_nan=False, indent=2))
    except (ValueError, TypeError, IndexError, KeyError, ArithmeticError, OSError, RuntimeError) as exc:
        refusal(
            exc, "unsupported angular ledger", "Restore the paired basis rows, controls and angular lock."
        )

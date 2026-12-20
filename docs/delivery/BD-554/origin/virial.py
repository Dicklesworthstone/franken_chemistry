"""Post-reveal pair error separation. No fitted phase or experimental inputs."""

import argparse
import hashlib
import json
import sys
from pathlib import Path

import numpy as np
from scipy.interpolate import PchipInterpolator

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import fluid
import forecast
import hydrogen
import nuclear
import score
import surface
from study import check, number, read_json, refusal, report

TEMPERATURES = (100, 150, 200, 250, 300, 400)


def frozen(name, grid):
    folder = HERE / "frozen" / name
    lock = (folder / "forecast.json").read_bytes()
    data = (folder / (grid + ".cp.json")).read_bytes()
    check(
        hashlib.sha256(lock).hexdigest() == score.FROZEN[name]
        and hashlib.sha256(data).hexdigest() == read_json(lock)["input_sha256"][grid],
        "wrong parent study",
        "Restore the original graph and electronic surfaces.",
    )
    raw = read_json(data)
    forecast.model(raw)
    return raw


def validate(record):
    parent = hydrogen.parent()
    check(
        isinstance(record, dict)
        and record.get("schema") == "fchem.h2.correlation.v1"
        and record["colour"] == "Estimated"
        and record["admitted"] is False
        and record["grants"] == []
        and record["post_reveal"] is True
        and record["writes_to_chemdb"] is False
        and record["parent_sha256"] == score.FROZEN["H2"]
        and record["pyscf"] == parent["pyscf"]
        and record["bond_A"] == parent["bond_A"]
        and record["methods"] == hydrogen.METHODS
        and record["r_A"] == list(hydrogen.RADII)
        and record["reserved_A"] == list(hydrogen.RESERVED),
        "unmatched electronic surfaces",
        "Use the full output of hydrogen.py.",
    )
    expected = [
        (grid, i, angle)
        for grid, counts in hydrogen.ANGLES.items()
        for i, angle in enumerate(surface.orientations(*counts))
    ]
    check(
        isinstance(record["curves"], list) and len(record["curves"]) == len(expected),
        "incomplete matched grid",
    )
    for row, (grid, i, angle) in zip(record["curves"], expected, strict=True):
        check(
            isinstance(row, dict)
            and row["grid"] == grid
            and type(row["index"]) is int
            and row["index"] == i
            and len(row["orientation"]) == 4
            and all(map(number, row["orientation"]))
            and np.allclose(row["orientation"], angle, atol=1.0e-13, rtol=0),
            "incorrect angle or weight",
        )
        for field, length in (
            ("energies_K", len(hydrogen.RADII)),
            ("reserved_K", len(hydrogen.RESERVED) if grid == "fine" else 0),
        ):
            check(
                isinstance(row[field], list)
                and len(row[field]) == length
                and all(isinstance(u, list) and len(u) == 4 and all(map(number, u)) for u in row[field]),
                "incomplete matched energies",
            )
        if grid == "fine":
            original = np.array(parent["curves"][i]["energies_K"])[:, 1]
            check(
                np.max(abs(original - np.array(row["energies_K"])[3:-2, 0])) < 0.01,
                "mismatched MP2 samples",
                "Check the original H2 bond, basis and ghost fragments.",
            )


def levels(points):
    """The composite is a prediction from a DZ difference, not a direct TZ coupled-cluster result."""
    return {
        **{key: points[:, :, i] for i, key in enumerate(hydrogen.METHODS)},
        "composite": points[:, :, 3] + (points[:, :, 2] - points[:, :, 0]),
    }


def grid(record, key):
    rows = [row for row in record["curves"] if row["grid"] == key]
    return levels(np.array([row["energies_K"] for row in rows])), np.array(
        [row["orientation"][-1] for row in rows]
    )


def held_out(record, fine, weights):
    # These values are read only after constructing each complete interpolation grid.
    rows = [row["reserved_K"] for row in record["curves"] if row["grid"] == "fine"]
    actual = levels(np.array(rows))
    out = {}
    for label, u in fine.items():
        error = PchipInterpolator(hydrogen.RADII, u, axis=1)(hydrogen.RESERVED) - actual[label]
        out[label] = {
            "mean_signed_K": (weights @ error).tolist(),
            "MAE_K": (weights @ abs(error)).tolist(),
            "max_abs_K": np.max(abs(error), axis=0).tolist(),
        }
    return out


def b2(radii, energies, weights, order=16):
    pair = fluid.PairFluid(radii, energies, weights, order=order)
    return [pair.state(t).b2 / fluid.MOLAR for t in TEMPERATURES]


def molecular_mass(name):
    # Graph interval center is a mass assumption for this translation-only control.
    mass = frozen(name, "primary")["molecule"]["graph"]["molar_mass"]
    check(mass["unit"] == "g/mol" and 0 < mass["lo_f64"] <= mass["hi_f64"], "invalid graph mass")
    return (mass["lo_f64"] + mass["hi_f64"]) / 2


def sensitivity(radii, energies, weights):
    out = {"full": b2(radii, energies, weights), "order32": b2(radii, energies, weights, 32)}
    for cutoff in (9.0, 14.0, 16.0):
        if cutoff < radii[-1]:
            k = radii.index(cutoff) + 1
            out[f"end_{int(cutoff)}A"] = b2(radii[:k], energies[:, :k], weights)
    if radii[0] < 2.4:
        k = radii.index(2.4)
        out["start_2.4A"] = b2(radii[k:], energies[:, k:], weights)
        k = radii.index(14.0) + 1
        out["original_bounds"] = b2(radii[radii.index(2.4) : k], energies[:, radii.index(2.4) : k], weights)
    return out


def diagnose(blob):
    record = read_json(blob)
    check(isinstance(record, dict), "missing matched study")
    validate(record)
    fine, w = grid(record, "fine")
    coarse, wc = grid(record, "coarse")
    radii = hydrogen.RADII
    h2 = {}
    for key, u in fine.items():
        pair = fluid.PairFluid(radii, u, w)
        h2[key] = {
            **sensitivity(radii, u, w),
            "coarse": b2(radii, coarse[key], wc),
            "fluid": forecast.solve(pair, floor=8),
        }
    h2["MP2_TZ"]["original_bond"] = b2(
        surface.RADII, np.array([c["energies_K"] for c in frozen("H2", "primary")["curves"]])[:, :, 1], w
    )
    n2 = {}
    for g in ("primary", "angular", "basis"):
        curves = frozen("N2", g)["curves"]
        u = np.array([c["energies_K"] for c in curves])[:, :, 1]
        ww = np.array([c["orientation"][-1] for c in curves])
        n2[g] = sensitivity(surface.RADII, u, ww)
        if g == "primary":
            n2[g]["translation"] = [
                nuclear.translation(surface.RADII, u, ww, molecular_mass("N2"), t) for t in TEMPERATURES
            ]
    for key in ("CCSD(T)_DZ", "composite"):
        h2[key]["translation"] = [
            nuclear.translation(radii, fine[key], w, molecular_mass("H2"), t) for t in TEMPERATURES
        ]
    return report(
        schema="fchem.virial.comparison.v1",
        post_reveal=True,
        writes_to_chemdb=False,
        input_sha256=hashlib.sha256(blob).hexdigest(),
        T_K=TEMPERATURES,
        B2_unit="cm3/mol",
        reserved_A=hydrogen.RESERVED,
        interpolation=held_out(record, fine, w),
        H2=h2,
        N2=n2,
        fluid_is_classical=True,
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("matched", type=Path)
    args = parser.parse_args()
    try:
        print(json.dumps(diagnose(args.matched.read_bytes()), allow_nan=False, indent=2))
    except (OSError, TypeError, KeyError, ValueError, ArithmeticError, IndexError, RuntimeError) as exc:
        refusal(exc, "cannot evaluate matched energies", "Check the energy grids, parent files and units.")

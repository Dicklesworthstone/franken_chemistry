"""Symmetric sparse correction to MP2 dimer energies. Post-reveal, no experimental input.

fit() sees only the designated electronic training values. The fluid calculation
is evaluated even on a failed screen to expose the size of each discrepancy.
"""

import argparse
import hashlib
import json
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import correlation
import fluid
import forecast
import hydrogen
import nitrogen
import nuclear
import score
import surface
import virial
from study import check, number, read_json, refusal, report

DATA = HERE / "diagnostics"
RADII = surface.RADII
TEMPS = virial.TEMPERATURES
PRIOR = "f719571c525993a84f0a6df1067c5943288a12a2ea2886b21296fb687a990e15"


def features(bond, angles, radii):
    """Return (angle, radius, term) basis and row scale. Angles use the dimer axis as z."""
    angles = np.asarray(angles, dtype=float)
    radii = np.asarray(radii, dtype=float)
    check(
        angles.ndim == 2
        and angles.shape[1] == 4
        and len(angles) > 0
        and np.isfinite(angles).all()
        and np.max(abs(angles[:, :2])) <= 1
        and radii.ndim == 1
        and len(radii) > 0
        and np.isfinite(radii).all()
        and number(bond)
        and 0 < bond < np.min(radii),
        "invalid pose geometry",
    )
    a, b, phi = angles[:, :3].T[:, :, None]
    r = radii[None, :]
    c = a * b + np.sqrt((1 - a * a) * (1 - b * b)) * np.cos(phi)
    axial = a * a + b * b
    quad = 1 - 5 * axial + 35 * (a * b) ** 2 + 2 * c * c - 20 * a * b * c
    # Intermolecular atom-atom distances for all four choices of axis sign.
    sites = np.array(
        [
            np.sqrt(r * r + r * bond * (j * b - i * a) + bond * bond / 2 * (1 - i * j * c))
            for i in (-1, 1)
            for j in (-1, 1)
        ]
    )
    x = 4.0 / r
    overlap = np.exp(-3 * (sites - 3.5)).mean(axis=0)
    terms = np.stack(
        [
            quad * x**5,
            np.broadcast_to(x**6, c.shape[:1] + (len(radii),)),
            axial * x**6,
            (3 * a * b - c) ** 2 * x**6,
            ((4 / sites) ** 8).mean(axis=0),
            overlap,
            np.exp(-4.5 * (sites - 3.5)).mean(axis=0),
            axial * overlap,
        ],
        axis=2,
    )
    return terms, x**6 + overlap


def fit(bond, poses, values):
    """Fit kelvin residuals without regularization or a target-dependent model choice."""
    check(
        len(poses) == len(values) and len(poses) > 8 and np.isfinite(values).all(), "incomplete training data"
    )
    design = [features(bond, [angle], [r]) for angle, r in poses]
    matrix = np.array([x[0, 0] for x, _ in design])
    scale = np.array([s[0, 0] for _, s in design])
    coeff, _, rank, singular = np.linalg.lstsq(
        matrix / scale[:, None], np.asarray(values) / scale, rcond=None
    )
    check(
        rank == 8 and singular[0] < 1e8 * singular[-1],
        "unresolved electronic fit",
        "Inspect angular and radial coverage.",
    )
    return coeff, float(singular[0] / singular[-1])


def check_inputs(record, base):
    check(
        isinstance(record, dict)
        and record["schema"] == "fchem.n2.sparse.v1"
        and record["post_reveal"] is True
        and record["admitted"] is False
        and record["grants"] == []
        and record["colour"] == "Estimated"
        and record["writes_to_chemdb"] is False
        and record["parent_sha256"] == score.FROZEN["N2"]
        and record["pyscf"] == base["pyscf"]
        and record["basis"] == base["basis"]
        and record["bond_A"] == base["bond_A"]
        and type(record["frozen_core_per_N"]) is int
        and record["frozen_core_per_N"] == 1
        and record["methods"] == nitrogen.METHODS
        and isinstance(record["rows"], list)
        and len(record["rows"]) == len(nitrogen.TRAIN) + len(nitrogen.RESERVED),
        "mismatched correction study",
        "Use the complete nitrogen.py result with the original counterpoise setup.",
    )
    for row, (rule, i, radius, angle) in zip(record["rows"], nitrogen.tasks(), strict=True):
        check(
            row["rule"] == rule
            and type(row["index"]) is int
            and row["index"] == i
            and row["r_A"] == radius
            and len(row["orientation"]) == 4
            and all(map(number, row["orientation"]))
            and np.allclose(row["orientation"], angle, rtol=0, atol=1e-13)
            and isinstance(row["energies_K"], list)
            and len(row["energies_K"]) == 4
            and all(map(number, row["energies_K"])),
            "pose, method or energy mismatch",
        )
        if rule == "basis":
            anchor = base["curves"][i]["energies_K"][RADII.index(radius)]
            check(np.max(abs(np.subtract(row["energies_K"][:2], anchor))) < 0.01, "MP2 counterpoise mismatch")


def study(record):
    base = virial.frozen("N2", "basis")
    check_inputs(record, base)
    prior = (DATA / "N2.cc.json").read_bytes()
    check(hashlib.sha256(prior).hexdigest() == PRIOR, "prior points changed")
    rows = read_json(prior)["rows"]
    poses, values = [], []
    for row, (rank, i, j) in zip(rows, correlation.selected(base), strict=True):
        check((row["rank"], row["angle_index"], row["r_A"]) == (rank, i, RADII[j]), "prior pose mismatch")
        poses.append((base["curves"][i]["orientation"], RADII[j]))
        values.append(row["shift_K"])
    for row in record["rows"][: len(nitrogen.TRAIN)]:
        poses.append((row["orientation"], row["r_A"]))
        values.append(row["energies_K"][3] - row["energies_K"][1])
    return base["bond_A"], poses, values


def residuals(bond, coeff, rows):
    out = []
    for row in rows:
        matrix, _ = features(bond, [row["orientation"]], [row["r_A"]])
        estimate = float(matrix[0, 0] @ coeff)
        actual = row["energies_K"][3] - row["energies_K"][1]
        tolerance = max(0.2, 0.10 * abs(actual))
        out.append(
            {
                "angle_index": row["index"],
                "r_A": row["r_A"],
                "direct_K": actual,
                "estimated_K": estimate,
                "signed_error_K": estimate - actual,
                "limit_K": tolerance,
                "within": abs(estimate - actual) <= tolerance,
            }
        )
    return out


def mesh(raw):
    angles = np.array([row["orientation"] for row in raw["curves"]])
    mp2 = np.array([row["energies_K"] for row in raw["curves"]])[:, :, 1]
    return angles, mp2


def fixed_inputs():
    # Bind the earlier, independent MP2/DZ at the TZ bond and the two TZ extension radii.
    lock = (DATA / "comparison.json").read_bytes()
    check(hashlib.sha256(lock).hexdigest() == score.DIAGNOSTICS["comparison.json"], "changed comparison")
    blobs = [(DATA / name).read_bytes() for name in ("H2.matched.json", "probes.json", "N2.geometry.json")]
    check(
        [hashlib.sha256(x).hexdigest() for x in blobs] == read_json(lock)["input_sha256"],
        "changed control surfaces",
    )
    matched, probes, geom = map(read_json, blobs)
    check(probes["N2_r_A"][-2:] == [16, 19], "wrong long-range poses")
    tail = np.array(probes["N2_RHF_MP2_K"])[:, 1].reshape(24, 5)[:, -2:]
    return matched, tail, geom


def contrast(reference, control):
    diff = np.array(control) - reference
    tolerance = np.maximum(1.0, 0.05 * abs(np.asarray(reference)))
    return {
        "delta": diff.tolist(),
        "opposite_sign_K": [t for t, a, b in zip(TEMPS, reference, control, strict=True) if a * b < 0],
        "max_abs": float(np.max(abs(diff))),
        "within": bool(np.all(abs(diff) <= tolerance)),
    }


def h2_stress(matched):
    """Retrospective stress test on the complete H2 grid. No H2 parameters enter N2."""
    virial.validate(matched)
    fine, w = virial.grid(matched, "fine")
    shift = fine["CCSD(T)_DZ"] - fine["MP2_DZ"]
    angles = list(surface.orientations(3, 4))
    h = matched["bond_A"]
    indices = [(i, hydrogen.RADII.index(r)) for i, r in nitrogen.TRAIN]
    coeff, condition = fit(
        h, [(angles[i], hydrogen.RADII[j]) for i, j in indices], [shift[i, j] for i, j in indices]
    )
    pred = features(h, angles, RADII)[0] @ coeff
    mask = np.ones_like(pred, dtype=bool)
    for i, r in nitrogen.TRAIN:
        mask[i, RADII.index(r)] = False
    # Restrict to the radial domain represented by the nitrogen grid.
    discrepancy = (pred - shift[:, 3:-2])[mask]
    direct = virial.b2(RADII, fine["composite"][:, 3:-2], w)
    sparse = virial.b2(RADII, fine["MP2_TZ"][:, 3:-2] + pred, w)
    return {
        "test_points": int(mask.sum()),
        "condition": condition,
        "MAE_K": float(abs(discrepancy).mean()),
        "max_abs_K": float(abs(discrepancy).max()),
        "direct": direct,
        "sparse": sparse,
        "comparison": contrast(direct, sparse),
    }


def diagnose(blob):
    record = read_json(blob)
    bond, poses, values = study(record)
    coeff, condition = fit(bond, poses, values)
    holdout = residuals(bond, coeff, record["rows"][len(nitrogen.TRAIN) :])
    matched, tail, geom = fixed_inputs()
    primary = virial.frozen("N2", "primary")
    length = primary["bond_A"]
    angles, u = mesh(primary)
    w = angles[:, -1]
    design = features(length, angles, RADII)[0]
    du = design @ coeff
    corrected = u + du
    ref = virial.b2(RADII, corrected, w)
    controls = {}
    for key, raw in (
        ("angular", virial.frozen("N2", "angular")),
        ("DZ_fixed_bond", geom),
        ("DZ_own_bond", virial.frozen("N2", "basis")),
    ):
        a, mp2 = mesh(raw)
        new = mp2 + features(raw["bond_A"], a, RADII)[0] @ coeff
        controls[key] = virial.b2(RADII, new, a[:, -1])
    long = np.column_stack((corrected, tail + features(length, angles, [16.0, 19.0])[0] @ coeff))
    controls["tail_19A"] = virial.b2((*RADII, 16.0, 19.0), long, w)
    controls["order32"] = virial.b2(RADII, corrected, w, 32)
    controls["cutoff_9A"] = virial.b2(RADII[:-2], corrected[:, :-2], w)
    deletions = []
    for i in range(len(poses)):
        other, _ = fit(bond, poses[:i] + poses[i + 1 :], values[:i] + values[i + 1 :])
        trial = virial.b2(RADII, u + design @ other, w)
        deletions.append({"omit": i, **contrast(ref, trial)})
    mass = virial.molecular_mass("N2")
    paths = [nuclear.translation(RADII, corrected, w, mass, t) for t in TEMPS]
    controls["translation"] = [row["translation_only"] for row in paths]
    differences = {k: contrast(ref, control) for k, control in controls.items()}
    # Only the 14 -> 19 A extension is screened. A deliberately shortened cutoff is descriptive.
    gates = {k: v["within"] for k, v in differences.items() if k != "cutoff_9A"}
    gates["delete_one"] = all(row["within"] for row in deletions)
    gates["reserved"] = all(row["within"] for row in holdout)
    return report(
        schema="fchem.n2.increment.v1",
        post_reveal=True,
        writes_to_chemdb=False,
        input_sha256=hashlib.sha256(blob).hexdigest(),
        T_K=TEMPS,
        B2_unit="cm3/mol",
        coefficients_K=coeff.tolist(),
        condition=condition,
        training_count=len(poses),
        reserved=holdout,
        delta_K=du.tolist(),
        B2=ref,
        controls=controls,
        changes=differences,
        delete_one=deletions,
        translation=paths,
        screens=gates,
        passes_declared_screens=all(gates.values()),
        classical=forecast.solve(fluid.PairFluid(RADII, corrected, w)),
        H2_stress=h2_stress(matched),
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("electronic", type=Path)
    args = parser.parse_args()
    try:
        print(json.dumps(diagnose(args.electronic.read_bytes()), allow_nan=False, indent=2))
    except (ArithmeticError, ValueError, TypeError, OSError, RuntimeError, IndexError, KeyError) as exc:
        refusal(
            exc,
            "unresolved nitrogen correction",
            "Check electronic inputs, design rank and thermodynamic stability.",
        )

"""Independent electronic probes for interpolation and basis transfer (post-reveal)."""

import argparse
import hashlib
import json
import os
import sys
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

import numpy as np
from scipy.interpolate import PchipInterpolator

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import correlation
import fluid
import forecast
import hydrogen
import score
import surface
import virial
from study import check, number, read_json, refusal, report

H_POSES = (8, 20, 3)
H_RADII = (2.95, 3.64, 4.8, 7.7)
N_RADII = (3.40, 4.22, 5.75, 16.0, 19.0)


def compute(task):
    atom, geometry, angle, r = task
    method = correlation.point if atom == "H" else surface.electronic
    energy = correlation.interaction(atom, geometry, angle, r, "aug-cc-pvtz", method)
    return energy.tolist()


def tasks():
    for atom, poses, radii in (("H", H_POSES, H_RADII), ("N", range(24), N_RADII)):
        parent = virial.frozen(atom + "2", "basis" if atom == "H" else "primary")
        for i in poses:
            for r in radii:
                yield atom, parent["bond_A"], parent["curves"][i]["orientation"], r


def generate(workers):
    import pyscf

    check(pyscf.__version__ == hydrogen.parent()["pyscf"], "PySCF mismatch")
    rows = []
    with ProcessPoolExecutor(max_workers=workers) as pool:
        for values in pool.map(compute, tasks()):
            rows.append(values)
            if len(rows) % 4 == 0:
                print(f"electronic probes {len(rows)}/132", file=sys.stderr, flush=True)
    return report(
        schema="fchem.pair.probes.v1",
        pyscf=pyscf.__version__,
        post_reveal=True,
        writes_to_chemdb=False,
        basis="aug-cc-pvtz",
        H2_indices=H_POSES,
        H2_r_A=H_RADII,
        N2_r_A=N_RADII,
        H2_RHF_MP2_CCSD_CCSDT_K=rows[:12],
        N2_RHF_MP2_K=rows[12:],
    )


def nitrogen(workers):
    """Hold the optimized TZ bond fixed when changing just the electronic basis."""
    import pyscf

    original = virial.frozen("N2", "primary")
    template = virial.frozen("N2", "basis")
    check(original["pyscf"] == template["pyscf"] == pyscf.__version__, "PySCF mismatch")
    length = original["bond_A"]
    configs = [("N", template["basis"], length, c["orientation"]) for c in original["curves"]]
    with ProcessPoolExecutor(max_workers=workers) as pool:
        rows = list(pool.map(surface.curve, configs))
    return report(
        schema="fchem.pair.geometry.v1",
        post_reveal=True,
        writes_to_chemdb=False,
        parent_sha256=score.FROZEN["N2"],
        pyscf=pyscf.__version__,
        basis=template["basis"],
        methods=template["methods"],
        frozen_core_per_N=1,
        bond_A=length,
        r_A=surface.RADII,
        curves=rows,
    )


def fixed_geometry(record, parent):
    template = virial.frozen("N2", "basis")
    check(
        isinstance(record, dict)
        and record["schema"] == "fchem.pair.geometry.v1"
        and record["parent_sha256"] == score.FROZEN["N2"]
        and record["post_reveal"] is True
        and record["bond_A"] == parent["bond_A"]
        and record["pyscf"] == parent["pyscf"],
        "mismatched nitrogen control",
    )
    pair = forecast.model(
        {**record, "schema": template["schema"], "grid": "basis", "molecule": parent["molecule"]}
    )
    return [pair.state(t).b2 / fluid.MOLAR for t in virial.TEMPERATURES]


def compare(matched, probes, geometry):
    virial.validate(matched)
    check(
        isinstance(probes, dict)
        and probes["schema"] == "fchem.pair.probes.v1"
        and probes["pyscf"] == matched["pyscf"]
        and probes["post_reveal"] is True
        and probes["admitted"] is False
        and probes["grants"] == []
        and probes["colour"] == "Estimated"
        and probes["writes_to_chemdb"] is False
        and probes["basis"] == "aug-cc-pvtz"
        and all(type(i) is int for i in probes["H2_indices"])
        and tuple(probes["H2_indices"]) == H_POSES
        and tuple(probes["H2_r_A"]) == H_RADII
        and tuple(probes["N2_r_A"]) == N_RADII,
        "mismatched electronic probes",
    )
    fine, _ = virial.grid(matched, "fine")
    for field in ("H2_RHF_MP2_CCSD_CCSDT_K", "N2_RHF_MP2_K"):
        check(
            isinstance(probes[field], list)
            and all(isinstance(row, list) and all(map(number, row)) for row in probes[field]),
            "invalid probe energies",
        )
    h = np.asarray(probes["H2_RHF_MP2_CCSD_CCSDT_K"])
    n = np.asarray(probes["N2_RHF_MP2_K"])
    check(
        h.shape == (12, 4) and n.shape == (120, 2) and np.isfinite(h).all() and np.isfinite(n).all(),
        "incomplete probes",
    )
    selection = np.ix_(H_POSES, [hydrogen.RADII.index(r) for r in H_RADII])
    check(np.max(abs(fine["MP2_TZ"][selection].ravel() - h[:, 1])) < 0.01, "probe geometry mismatch")
    discrepancy = fine["composite"][selection] - h[:, 3].reshape(3, 4)
    parent = virial.frozen("N2", "primary")
    weights = np.array([c["orientation"][-1] for c in parent["curves"]])
    u = np.array([c["energies_K"] for c in parent["curves"]])[:, :, 1]
    actual = n[:, 1].reshape(24, 5)
    err = PchipInterpolator(surface.RADII, u, axis=1)(N_RADII[:3]) - actual[:, :3]
    return report(
        schema="fchem.pair.probes.comparison.v1",
        post_reveal=True,
        writes_to_chemdb=False,
        H2_composite_minus_direct_K=discrepancy.tolist(),
        N2_MP2_interpolation_MAE_K=(weights @ abs(err)).tolist(),
        N2_MP2_interpolation_mean_signed_K=(weights @ err).tolist(),
        N2_B2_cm3_mol_DZ_at_TZ_bond=fixed_geometry(geometry, parent),
        N2_B2_cm3_mol_19A=virial.b2(
            (*surface.RADII, *N_RADII[-2:]), np.column_stack((u, actual[:, 3:])), weights
        ),
        T_K=virial.TEMPERATURES,
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--compute", action="store_true")
    group.add_argument("--geometry", action="store_true")
    group.add_argument("--compare", nargs=3, metavar=("MATCHED", "PROBES", "GEOMETRY"), type=Path)
    parser.add_argument("--workers", choices=(1, 2, 3), type=int, default=1)
    args = parser.parse_args()
    try:
        if args.compute or args.geometry:
            check(
                os.getenv("PYSCF_TMPDIR") and Path(os.environ["PYSCF_TMPDIR"]).is_dir(),
                "set an existing scratch directory",
            )
            result = generate(args.workers) if args.compute else nitrogen(args.workers)
        else:
            blobs = [path.read_bytes() for path in args.compare]
            result = compare(*(read_json(blob) for blob in blobs))
            result["input_sha256"] = [hashlib.sha256(blob).hexdigest() for blob in blobs]
        print(json.dumps(result, allow_nan=False, indent=2))
    except (
        OSError,
        ImportError,
        RuntimeError,
        KeyError,
        IndexError,
        ArithmeticError,
        ValueError,
        TypeError,
    ) as exc:
        refusal(
            exc,
            "unresolved probes",
            "Check the frozen configurations, electronic state, dependencies and scratch.",
        )

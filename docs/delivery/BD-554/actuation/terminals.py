"""Acquire Q17 two-terminal scans, including all MMFF and alternative charge moments."""
import argparse
import json
from math import cos, radians
from pathlib import Path
import runpy
import sys

import numpy as np
import rdkit
from rdkit.Chem import AllChem

HERE = Path(__file__).resolve().parent
packing = runpy.run_path(str(HERE/"packing.py"))
relax, rotors, check = [packing[k] for k in ("relax", "rotors", "check")]
DIGEST = "d1320fc1facdf64a6447c8291b243f9b9e6fd8aaff93c7ce6dfe52d6a5db79a0"
PLANAR = "4637dc2a01bff184b1c88ed5a23c3e5c4444f1366ea86459d0644fcafcd6fbba"


def prepare(item):
    mol, first, atoms, _, meta = rotors["structures"]["monomer"](item)
    core = item["name"] == "N1-core"
    torsion = (4, 5, 6, 7) if core else (6, 7, 8, 9)
    positions = item["name"].split("-")[-1]
    ends = [] if core else [int(positions[0]), 17 if positions[1] == "4" else 18]
    for k in ends:
        check(atoms[k] == "C" and mol.GetBondBetweenAtoms(k-1, k).GetBondTypeAsDouble() == 3 and
              mol.GetAtomWithIdx(k).GetTotalNumHs(includeNeighbors=True) == 1, "wrong ethynyl endpoint")
    start = relax["angle"](mol, first, torsion)
    other = min((i for i in range(mol.GetNumConformers()) if i != first),
                key=lambda i: cos(radians(relax["angle"](mol, i, torsion) - start)))
    props = AllChem.MMFFGetMoleculeProperties(mol)
    primary = [props.GetMMFFPartialCharge(i) for i in range(len(atoms))]
    AllChem.ComputeGasteigerCharges(mol, nIter=12, throwOnParamFailure=True)
    charges = np.array([primary, [float(a.GetProp("_GasteigerCharge")) for a in mol.GetAtoms()]])
    check(np.isfinite(charges).all() and max(abs(charges.sum(axis=1))) < 1.e-7, "invalid charges")
    return mol, dict(name=item["name"], id=item["id"], torsion=torsion, ends=ends, **meta,
                     second=other, start_deg=start), charges


def point(mol, ref, charges, target, *, coordinates=False):
    trials = [relax["relaxed"](mol, i, target, ref["mmff_kcal_mol"], coordinates=True,
                               torsion=ref["torsion"]) for i in (ref["conformer"], ref["second"])]
    valid = [r for r in trials if r["converged"] and r["error_deg"] <= .15]
    check(valid, f"no accepted start at {target} on {ref['name']}")
    best = min(valid, key=lambda r: r["dU_kJ_mol"])
    check(best["dU_kJ_mol"] >= -.05, f"unresolved lower minimum at {target} on {ref['name']}")
    xyz = packing["align"](best["xyz"], ref["torsion"])
    v = xyz[ref["torsion"][-1]]
    check(abs(np.rad2deg(np.arctan2(v[2], v[1]))-target) <= .15, "frame error")
    moments = (charges @ xyz)*4.803204713
    result = dict(deg=target, energy_kJ_mol=best["dU_kJ_mol"],
                error_deg=best["error_deg"], successes=len(valid),
                gap_kJ_mol=max(r["dU_kJ_mol"] for r in valid)-best["dU_kJ_mol"],
                ends_A=xyz[ref["ends"]].round(8).tolist(),
                mu_D=moments[0].round(8).tolist(), alternate_D=moments[1].round(8).tolist())
    if coordinates:
        result["xyz_A"] = xyz.tolist()
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--planar", action="store_true", help="Q34 in-plane end pairs")
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    traces = []
    file, digest = ("planar_identities.json", PLANAR) if args.planar else ("anchor_identities.json", DIGEST)
    for item in relax["read"](file, digest):
        mol, ref, charges = prepare(item)
        grids = []
        for n in (48, 96):
            h = 360./n
            samples = [point(mol, ref, charges, (i+.5)*h) for i in range(n//2)]
            grids.append(dict(bins=n, samples=samples))
            print(ref["name"], n, "ok", flush=True)
        traces.append(dict(**ref, grids=grids))
    output = dict(schema="quiet.terminals.v1", status="Estimated", grants=[], admitted=False,
                  inventory_sha256=digest, rdkit=rdkit.__version__, numpy=np.__version__, records=traces)
    with args.output.open("x", encoding="utf8") as out:
        print(json.dumps(output, allow_nan=False, separators=(",", ":")), file=out)


if __name__ == "__main__":
    try:
        main()
    except (ValueError, KeyError, RuntimeError, OSError, IndexError) as exc:
        print(json.dumps(dict(status="Refused", code="FCHEM-RUNG-OUT-OF-DOMAIN", reason=str(exc), grants=[],
                              next="Inspect the first attachment, reference minimum or relaxation error.")),
              file=sys.stderr)
        sys.exit(2)

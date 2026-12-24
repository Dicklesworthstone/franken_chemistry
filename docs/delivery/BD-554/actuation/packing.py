"""Acquire Q9 angular interactions. RDKit MMFF94 dimer minus identical monomers.

Pairs are translated copies with fixed stators. Neither fragment relaxes after
placement. Intramolecular and intermolecular electrostatics are kept separate.
"""
import argparse
import json
from math import cos, radians
from pathlib import Path
import runpy
import sys

import numpy as np
import rdkit
from rdkit import Chem
from rdkit.Chem import AllChem

HERE = Path(__file__).resolve().parent
relax = runpy.run_path(str(HERE / "relax.py"))
rotors = relax["ROTORS"]
check = rotors["check"]


def align(xyz, torsion=(4, 5, 6, 7)):
    a, b, c, d = torsion
    x = rotors["unit"](xyz[c] - xyz[b])
    arm = xyz[a] - xyz[b]
    u = rotors["unit"](arm - (arm @ x)*x)
    frame = np.column_stack((x, u, np.cross(x, u)))
    aligned = (xyz - (xyz[b]+xyz[c])/2) @ frame
    if aligned[d, 2] < 0.:
        aligned[:, 2] *= -1
    return aligned


def poses(record, n):
    mol, idx, _, _, meta = rotors["structures"]["monomer"](record)
    props = AllChem.MMFFGetMoleculeProperties(mol)
    charges = np.array([props.GetMMFFPartialCharge(i) for i in range(mol.GetNumAtoms())])
    check(abs(charges.sum()) < 1.e-8, "non-neutral in pair")
    start = relax["angle"](mol, idx)
    second = min((i for i in range(mol.GetNumConformers()) if i != idx),
                 key=lambda i: cos(radians(relax["angle"](mol, i) - start)))
    points, energy, error = [], [], []
    for target in (np.arange(n//2)+.5)*180/n:
        trials = [relax["relaxed"](mol, i, target, meta["mmff_kcal_mol"], coordinates=True)
                  for i in (idx, second)]
        best = min((r for r in trials if r["converged"] and r["error_deg"] <= .15),
                   key=lambda r: r["dU_kJ_mol"])
        p = align(best["xyz"])
        check(abs(np.rad2deg(np.arctan2(p[7, 2], p[7, 1]))-target) <= .15, "plane mismatch")
        check(best["dU_kJ_mol"] > -.05, "invalid relaxed reference")
        points.append(p)
        energy.append(best["dU_kJ_mol"])
        error.append(best["error_deg"])
    xyz = np.concatenate((np.asarray(points)[::-1]*[1., 1., -1.], points))
    dipoles = (charges @ xyz) * 4.803204713
    single = Chem.Mol(mol, False, idx)
    check(single.GetNumConformers() == 1, "need exactly one template")
    single.GetConformer().SetId(0)
    return single, xyz, dict(name=record["name"], id=record["id"], states=n, max_error_deg=max(error),
                             marker_A=xyz[:, 7, :].tolist(), moments_D=dipoles.tolist(),
                             U_kJ_mol=energy[::-1]+energy)


def potential(mol, medium, electric):
    props = AllChem.MMFFGetMoleculeProperties(mol, mmffVariant="MMFF94")
    props.SetMMFFDielectricConstant(medium)
    props.SetMMFFEleTerm(electric)
    return AllChem.MMFFGetMoleculeForceField(mol, props, nonBondedThresh=100.,
                                             ignoreInterfragInteractions=False)


def pair(mol, points, axis, spacing):
    dr = np.eye(3)[1 if axis == "u" else 2] * spacing
    dimer = Chem.CombineMols(mol, mol)
    Chem.SanitizeMol(dimer)
    sep = np.array([[np.linalg.norm(x[:, None]-y[None, :]-dr, axis=2).min()
                     for y in points] for x in points])
    check(sep.min() > .35, "unresolved interpenetrating nuclei")

    def table(medium, electric):
        single, both = potential(mol, medium, electric), potential(dimer, medium, electric)
        e = np.array([single.CalcEnergy(tuple(x.ravel())) for x in points])
        full = np.array([[both.CalcEnergy(tuple(np.concatenate((x, y+dr)).ravel()))
                          for y in points] for x in points])
        return (full - e[:, None] - e[None, :])*4.184

    vdW = table(3., False)
    combined = table(3., True)
    extra = table(6., True)
    error = abs(.5*(combined + vdW)-extra).max()
    check(error < 1.e-6 and np.isfinite(combined).all(), "nonlinear dielectric interpolation")
    # Under reflection in the stator, a v pair also swaps ends.
    reflected = combined[::-1, ::-1]
    check(abs((reflected.T if axis == "v" else reflected)-combined).max() < 1.e-5, "pair symmetry error")
    return dict(axis=axis, spacing_A=spacing, distance_A=sep.round(6).tolist(),
                vdw_kJ_mol=vdW.round(8).tolist(), full_kJ_mol=combined.round(8).tolist(),
                medium_check_kJ_mol=float(error))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    inputs = (relax["read"]("rotor_identities.json", rotors["IDENTITIES"]) +
              relax["read"]("substitutions.json", relax["SUBSTITUTIONS"]))
    roster = {r["name"]: r for r in inputs}
    scans = []
    for name, n in (("N2-2,3-CN", 12), ("3-CN", 12), ("N2-2,3-CN", 24)):
        mol, points, meta = poses(roster[name], n)
        spacing = (8., 10., 12.) if n == 12 else (10.,)
        pairs = [pair(mol, points, axis, gap) for gap in spacing for axis in ("u", "v")]
        scans.append(dict(**meta, pairs=pairs))
        print(name, n, "states", flush=True)
    out = dict(schema="quiet.packing.v1", status="Estimated", admitted=False, grants=[],
               rdkit=rdkit.__version__, numpy=np.__version__, records=scans)
    with args.output.open("x", encoding="utf8") as output:
        print(json.dumps(out, allow_nan=False, separators=(",", ":")), file=output)


if __name__ == "__main__":
    try:
        main()
    except (OSError, RuntimeError, ValueError) as error:
        print(json.dumps(dict(refusal="FCHEM-RUNG-OUT-OF-DOMAIN", reason=str(error), grants=[],
                              next="Resolve molecular identity, orientation and interfragment contact.")),
              file=sys.stderr)
        sys.exit(2)

"""Acquire the off-graph biaryl scans. Each structure uses its own frozen MMFF94 geometry."""
import argparse
import hashlib
import json
import runpy
import sys
from pathlib import Path

import numpy as np
import rdkit
from rdkit import Chem
from rdkit.Chem import AllChem

HERE = Path(__file__).resolve().parent
IDENTITIES = "485d7ef72b7dffe61230e9a49562f41f82309772745a6100ac5d9ba4638d98fa"
structures = runpy.run_path(str(HERE / "structures.py"))
check = structures["check"]


def unit(x):
    check(np.linalg.norm(x) > 1.e-6, "degenerate axis or marker")
    return x / np.linalg.norm(x)


def acquire(record, count=120):
    mol, index, _, xyz, meta = structures["monomer"](record)
    geometry = mol.GetConformer(index).GetPositions()
    props = AllChem.MMFFGetMoleculeProperties(mol, mmffVariant="MMFF94")
    ff = AllChem.MMFFGetMoleculeForceField(mol, props, confId=index, nonBondedThresh=100.)
    charges = np.array([props.GetMMFFPartialCharge(i) for i in range(len(xyz))])
    AllChem.ComputeGasteigerCharges(mol, nIter=12, throwOnParamFailure=True)
    alt = np.array([float(a.GetProp("_GasteigerCharge")) for a in mol.GetAtoms()])
    check(max(abs(charges.sum()), abs(alt.sum())) < 1.e-7 and np.all(np.isfinite(alt)), "invalid charges")
    # The hashed input indexing is explicit: fixed 0..5, axle 5-6, marker 7.
    split = Chem.RWMol(mol)
    split.RemoveBond(5, 6)
    parts = Chem.GetMolFrags(split)
    check(len(parts) == 2 and {0, 1, 2, 3, 4, 5} <= set(parts[0]) and {6, 7} <= set(parts[1]),
          "unexpected mobile ring")
    mobile = list(parts[1])
    x = unit(xyz[6] - xyz[5])
    arm = xyz[4] - xyz[5]
    y = unit(arm - (arm @ x)*x)
    z = np.cross(x, y)
    frame = np.column_stack((x, y, z))
    local = (xyz - xyz[6]) @ frame
    original = np.arctan2(local[7, 2], local[7, 1])
    radius = np.linalg.norm(local[7, 1:])

    def coordinates(phi):
        delta = phi - original
        c, s = np.cos(delta), np.sin(delta)
        updated = local.copy()
        updated[mobile, 1:] = local[mobile, 1:] @ np.array([[c, s], [-s, c]])
        return updated

    def energy(phi):
        points = coordinates(phi) @ frame.T + geometry[6]
        return ff.CalcEnergy(tuple(points.ravel()))

    check(abs(energy(original)-meta["mmff_kcal_mol"]) < 1.e-5, "force field origin mismatch")
    flat = coordinates(0.)
    mu = charges[mobile] @ flat[mobile, 1:] * 4.803204713
    other = alt[mobile] @ flat[mobile, 1:] * 4.803204713
    # The axial charge partition is irrelevant to changes under rigid axial rotation.
    check(abs(flat[7, 2]) < 1.e-9, "marker misregistration")
    angles = 2*np.pi * (np.arange(count) + .5) / count
    raw = np.array([energy(phi) for phi in angles])
    check(np.isfinite(raw).all(), "unresolved torsional energy")
    return dict(name=record["name"], id=record["id"], **meta, radius_A=float(radius),
                start_deg=float(np.rad2deg(original)), radial_D=float(mu[0]), normal_D=float(mu[1]),
                alternate_radial_D=float(other[0]), alternate_normal_D=float(other[1]),
                U_kJ_mol=np.round((raw - raw.min())*4.184, 9).tolist())


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    raw = (HERE / "rotor_identities.json").read_bytes()
    check(hashlib.sha256(raw).hexdigest() == IDENTITIES, "rotor identity file changed")
    records = [acquire(r) for r in json.loads(raw)["molecules"]]
    out = dict(schema="quiet.rotors.v1", status="Estimated", admitted=False, grants=[],
               inventory_sha256=IDENTITIES, rdkit=rdkit.__version__, numpy=np.__version__, records=records)
    with args.output.open("x", encoding="utf8") as destination:
        print(json.dumps(out, allow_nan=False, indent=2), file=destination)


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, RuntimeError) as error:
        print(json.dumps(dict(refusal="FCHEM-RUNG-OUT-OF-DOMAIN", reason=str(error), grants=[],
                              next="Resolve the identity, geometry, charge or torsion discrepancy.")), file=sys.stderr)
        sys.exit(2)

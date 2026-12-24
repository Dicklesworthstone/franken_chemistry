"""Q6. Local, restrained MMFF94 geometry comparisons. Never treat an endpoint as a kinetic barrier."""
import argparse
import hashlib
import json
import runpy
import sys
from math import cos, radians
from pathlib import Path

import numpy as np
import rdkit
from rdkit import Chem
from rdkit.Chem import AllChem, rdMolTransforms

HERE = Path(__file__).resolve().parent
ROTORS = runpy.run_path(str(HERE / "rotors.py"))
check = ROTORS["check"]
SUBSTITUTIONS = "50d90814306c5272c24f774f950b52085743b0ce7313d944b4fa1d69c442f018"
TORSION = (4, 5, 6, 7)


def angle(mol, idx, torsion=TORSION):
    return rdMolTransforms.GetDihedralDeg(mol.GetConformer(idx), *torsion)


def relaxed(mol, idx, target, reference, *, coordinates=False, torsion=TORSION):
    work = Chem.Mol(mol)
    props = AllChem.MMFFGetMoleculeProperties(work, mmffVariant="MMFF94")
    conf = work.GetConformer(idx)
    rdMolTransforms.SetDihedralDeg(conf, *torsion, float(target))
    for stiffness in (1., 10.):
        ff = AllChem.MMFFGetMoleculeForceField(work, props, confId=idx)
        ff.MMFFAddTorsionConstraint(*torsion, False, float(target), float(target), stiffness)
        ff.Initialize()
        status = ff.Minimize(maxIts=1500, forceTol=1.e-4, energyTol=1.e-7)
    actual = angle(work, idx, torsion)
    error = abs((actual - target + 180) % 360 - 180)
    # Rebuild without the restraint. No spring energy enters the comparison.
    energy = AllChem.MMFFGetMoleculeForceField(work, props, confId=idx).CalcEnergy()
    result = dict(start=idx, dU_kJ_mol=(energy - reference)*4.184, error_deg=error, converged=status == 0)
    if coordinates:
        result["xyz"] = conf.GetPositions()
    return result


def scan(record):
    mol, idx, _, _, meta = ROTORS["structures"]["monomer"](record)
    start = angle(mol, idx)
    second = min((i for i in range(mol.GetNumConformers()) if i != idx),
                 key=lambda i: cos(radians(angle(mol, i) - start)))
    rigid = ROTORS["acquire"](record)
    check(idx == rigid["conformer"], "conformer choice drifted")
    points = []
    for target in range(0, 181, 15):
        trials = [relaxed(mol, i, target, meta["mmff_kcal_mol"]) for i in (idx, second)]
        points.append(dict(target_deg=target, trials=trials))
    return dict(name=record["name"], id=record["id"], **meta, start_deg=start,
                radial_D=rigid["radial_D"], alternate_D=rigid["alternate_radial_D"],
                radius_A=rigid["radius_A"], points=points)


def read(file, digest):
    raw = (HERE / file).read_bytes()
    check(hashlib.sha256(raw).hexdigest() == digest, "fixed inventory changed")
    return json.loads(raw)["molecules"]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    items = read("rotor_identities.json", ROTORS["IDENTITIES"]) + read("substitutions.json", SUBSTITUTIONS)
    scans = []
    for record in items:
        scans.append(scan(record))
        print(record["name"], flush=True)
    out = dict(schema="quiet.relax.v1", status="Estimated", admitted=False, grants=[],
               inputs_sha256=[ROTORS["IDENTITIES"], SUBSTITUTIONS], rdkit=rdkit.__version__,
               numpy=np.__version__, records=scans)
    with args.output.open("x", encoding="utf8") as destination:
        print(json.dumps(out, allow_nan=False, indent=2), file=destination)


if __name__ == "__main__":
    try:
        main()
    except (ValueError, RuntimeError, OSError) as error:
        print(json.dumps(dict(refusal="FCHEM-RUNG-OUT-OF-DOMAIN", reason=str(error), grants=[],
                              next="Check graph, ordered torsion, start geometry and force field.")), file=sys.stderr)
        sys.exit(2)

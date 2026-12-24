"""Q149. Short bridgehead substituents, Rust identity and two-spaced supported Cartesian solves."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import runpy
import subprocess
import sys

import numpy as np

D = Path(__file__).resolve().parent
tr = runpy.run_path(str(D/"tripod_scan.py"))
ev, mes, check, scan, AllChem, K = (tr[t] for t in ("ev", "mes", "check", "scan", "AllChem", "K"))
rdkit, Chem = mes["rdkit"], mes["Chem"]
ARMS = [[2, 1], [6, 5], [10, 9]]
ENDS = [16, 13]
SEED = 524287
INPUTS = ["AXIAL_FORECAST.md", "axial_identities.json"]


def prepare(identity):
    mol = scan["structures"]["graph"](identity)
    info = mes["native"]["invoke"](["structure", "inspect", identity["smiles"]])
    structure = info.pop("payload")
    check(info["claim_class"] == "NoClaim" and structure["formula"] == mes["rdMolDescriptors"].CalcMolFormula(mol)
          and structure["molecule"] == identity["id"] and structure["charge"] == 0
          and mol.GetBondBetweenAtoms(*ENDS).GetBondTypeAsDouble() == 1.
          and all(mol.GetBondBetweenAtoms(*t).GetBondTypeAsDouble() == 3. for t in ARMS)
          and all(mol.GetAtomWithIdx(t[0]).GetTotalNumHs(includeNeighbors=True) == 1 for t in ARMS),
          "unexpected molecular graph")
    check(AllChem.MMFFHasAllMoleculeParams(mol), "missing MMFF parameters")
    props = AllChem.MMFFGetMoleculeProperties(mol, mmffVariant="MMFF94")
    AllChem.ComputeGasteigerCharges(mol, nIter=12, throwOnParamFailure=True)
    q = np.array([[props.GetMMFFPartialCharge(i) for i in range(mol.GetNumAtoms())],
                  [float(a.GetProp("_GasteigerCharge")) for a in mol.GetAtoms()]])
    check(np.isfinite(q).all() and max(abs(q.sum(axis=1))) < 1.e-8, "invalid charges")
    return mol, props, dict(name=identity["name"], id=identity["id"], formula=structure["formula"],
                            mass=structure["molar_mass"], **info, ends=ENDS,
                            atoms=[a.GetSymbol() for a in mol.GetAtoms()], charges_e=q.tolist())


def outputs(x, record):
    # Rotate the short head bond. The long mesogen had a separate >9 Å admission check.
    i, j = ENDS
    vec = x[j]-x[i]
    length = np.linalg.norm(vec)
    check(1.1 < length < 1.9, "wrong head bond")
    n = vec/length
    a = np.cross(n, np.eye(3)[np.argmin(abs(n))])
    a /= np.linalg.norm(a)
    axis = np.column_stack((a, np.cross(n, a)))
    b = np.zeros((*x.shape, 2))
    b[j], b[i] = axis/length, -axis/length
    mid = np.zeros((3, len(x)))
    delta = np.zeros_like(mid)
    for i, (first, last) in enumerate(ARMS):
        mid[i, [first, last]] = .5
        delta[i, first], delta[i, last] = 1., -1.
    return np.vstack([np.kron(mid, np.eye(3)), b.reshape(-1, 2).T, np.kron(record["charges_e"], np.eye(3)),
                      np.kron(delta, np.eye(3))])


def family(identity):
    mol, props, jd = prepare(identity)
    param = AllChem.ETKDGv3()
    param.randomSeed = SEED
    param.numThreads = 1
    param.clearConfs = True
    param.pruneRmsThresh = -1.
    ids = list(AllChem.EmbedMultipleConfs(mol, numConfs=24, params=param))
    check(ids == list(range(24)), "incomplete embedding attempts")
    opt = AllChem.MMFFOptimizeMoleculeConfs(mol, numThreads=1, maxIters=2000, mmffVariant="MMFF94")
    rows = []
    for i, (code, initial) in zip(ids, opt, strict=True):
        item = dict(seed=SEED, index=i, code=code, initial=initial)
        try:
            check(code == 0, "MMFF optimization did not converge")
            ff = AllChem.MMFFGetMoleculeForceField(mol, props, confId=i)
            ff.Initialize()
            ff.Minimize(maxIts=3000, forceTol=1.e-7, energyTol=1.e-12)
            xyz, _ = scan["equilibrium"](ff, mol.GetConformer(i).GetPositions())
            ff, xyz, residual, owner = tr["fs"]["field_free"](mol, dict(geometry=xyz), jd)
            energy = ff.CalcEnergy(tuple(xyz.ravel().tolist()))
            check(abs(initial-energy) < .0001, "different minimum")
            data = outputs(xyz, jd)
            grids = [tr["solve"](ff, xyz, data, step) for step in (2.e-4, 1.e-4)]
            item.update(**residual, energy=energy, grids=grids, xyz=xyz.tolist())
        except (ValueError, ArithmeticError, RuntimeError, np.linalg.LinAlgError) as error:
            item["failure"] = dict(code="FCHEM-RUNG-OUT-OF-DOMAIN", reason=str(error),
                                   next="Resolve the stationary geometry and internal curvature.")
        rows.append(item)
    print(jd["name"], len(rows), "attempts", sum("failure" in t for t in rows), "unresolved", flush=True)
    return dict(record=jd, arms=ARMS, rows=rows)


def acquire(dest):
    check(dest.resolve().is_relative_to(Path(os.environ["BUILD_SSD"]).resolve()) and not dest.exists(),
          "choose a fresh SSD destination")
    ids = json.loads((D/INPUTS[1]).read_bytes())
    with mes["native"]["CLI"].open("rb") as f:
        digest = hashlib.file_digest(f, "sha256").hexdigest()
    result = ev["report"]("axial-scan", INPUTS, families=[family(t) for t in ids["molecules"]], spring=K,
                          executable_sha256=digest, rdkit=rdkit.__version__, numpy=np.__version__)
    with dest.open("x", encoding="utf8") as f:
        print(json.dumps(result, allow_nan=False, separators=(",", ":")), file=f)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    try:
        acquire(args.output)
    except (OSError, KeyError, ValueError, TypeError, RuntimeError, ArithmeticError, subprocess.SubprocessError) as error:
        print(json.dumps(dict(status="Refused", code="FCHEM-RUNG-OUT-OF-DOMAIN", reason=str(error),
                              next="Check the molecular connectivity and solver.", admitted=False, grants=[])),
              file=sys.stderr)
        sys.exit(2)

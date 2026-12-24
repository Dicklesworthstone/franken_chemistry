"""Q30–31 acquisition. Independent graph and mass checks and equal start budgets for flexible tails."""
import argparse
import hashlib
import json
import math
from pathlib import Path
import runpy
import subprocess
import sys

import numpy as np
import rdkit
from rdkit import Chem
from rdkit.Chem import AllChem, rdMolDescriptors

D = Path(__file__).resolve().parent
s = runpy.run_path(str(D/"structures.py"))
check = s["check"]
native = runpy.run_path(str(D/"pull.py"))
DIGEST = "792acc3ab3ca9c1d414086d4b631536e224e5c40f66bc4b817986b4d3e76f634"


def batch(mol, ends, q, seed):
    params = AllChem.ETKDGv3()
    params.randomSeed = seed
    params.numThreads = 1
    params.clearConfs = True
    params.pruneRmsThresh = -1.
    ids = list(AllChem.EmbedMultipleConfs(mol, numConfs=24, params=params))
    check(len(ids) == 24, "incomplete set of embeddings")
    energies = AllChem.MMFFOptimizeMoleculeConfs(mol, numThreads=1, maxIters=2000, mmffVariant="MMFF94")
    results = []
    for i, (code, energy) in zip(ids, energies, strict=True):
        row = dict(index=i, code=code)
        if code == 0 and math.isfinite(energy):
            xyz = mol.GetConformer(i).GetPositions()
            v = xyz[ends[1]]-xyz[ends[0]]
            length = np.linalg.norm(v)
            check(length > 9., "mesogen axis collapsed")
            mu = q@xyz*4.803204713
            row.update(E_kcal_mol=energy, length_A=length, norm_D=np.linalg.norm(mu, axis=1).tolist(),
                       signed_D=(mu@v/length).tolist(), end_to_end_A=float(np.linalg.norm(xyz[ends[0]]-xyz[0])))
        results.append(row)
    valid = [r for r in results if "E_kcal_mol" in r]
    check(len(valid) >= 20, "fewer than twenty resolved starts")
    best = min(valid, key=lambda r: r["E_kcal_mol"])
    return dict(seed=seed, outcomes=results, lowest=best["index"],
                xyz_A=mol.GetConformer(best["index"]).GetPositions().round(9).tolist())


def prepare(item, *, batch_seeds=(8191, 65537)):
    mol = s["graph"](item)
    info = native["invoke"](["structure", "inspect", item["smiles"]])
    structure = info.pop("payload")
    check(info["claim_class"] == "NoClaim" and structure["formula"] == rdMolDescriptors.CalcMolFormula(mol)
          and structure["molecule"] == item["id"] and structure["charge"] == 0, "identity mismatch")
    out = dict(name=item["name"], id=item["id"], formula=structure["formula"], mass=structure["molar_mass"],
               **info)
    if item["name"] in ("HDDA", "PETA"):
        return out
    ends = []
    for atom in mol.GetAtoms():
        if not atom.GetIsAromatic():
            continue
        adjacent_f = sum(any(b.GetSymbol() == "F" for b in a.GetNeighbors())
                         for a in atom.GetNeighbors() if a.GetIsAromatic())
        if adjacent_f == 2:
            ends.append(atom.GetIdx())
    # Two rings have symmetric ortho fluorines. Their flanked atoms attach to nitrile and carbonyl.
    check(len(ends) == 2, "wrong flanking atoms")
    origin = max(ends)
    group = [a for a in mol.GetAtomWithIdx(origin).GetNeighbors() if not a.GetIsAromatic()]
    check(len(group) == 1 and ((group[0].GetAtomicNum() == 1 and item["name"] == "no-CN") or
          any(b.GetSymbol() == "N" for b in group[0].GetNeighbors())), "wrong nitrile endpoint")
    target = next(a.GetIdx() for a in mol.GetAtoms() if a.GetIsAromatic())
    check(len(Chem.GetShortestPath(mol, min(ends), target)) == 4, "wrong benzyl endpoint")
    ends = [origin, target]
    check(AllChem.MMFFHasAllMoleculeParams(mol), "missing force field parameters")
    props = AllChem.MMFFGetMoleculeProperties(mol, mmffVariant="MMFF94")
    AllChem.ComputeGasteigerCharges(mol, nIter=12, throwOnParamFailure=True)
    q = np.array([[props.GetMMFFPartialCharge(i) for i in range(mol.GetNumAtoms())],
                  [float(a.GetProp("_GasteigerCharge")) for a in mol.GetAtoms()]])
    check(np.isfinite(q).all() and max(abs(q.sum(axis=1))) < 1.e-7, "charge did not close")
    return dict(**out, ends=ends, atoms=[a.GetSymbol() for a in mol.GetAtoms()], charges_e=q.tolist(),
                batches=[batch(mol, ends, q, seed) for seed in batch_seeds])


def acquire(junctions=False):
    digest = "8be12a770801e86ea8da2799a6bc4e30c2d11ae60f64f793bdeaf5f4bb1a636f" if junctions else DIGEST
    raw = (D/("junction_identities.json" if junctions else "mesogen_identities.json")).read_bytes()
    check(hashlib.sha256(raw).hexdigest() == digest, "inventory mismatch")
    rows = []
    for item in json.loads(raw)["molecules"]:
        rows.append(prepare(item))
        print(item["name"], "ok", flush=True)
    with native["CLI"].open("rb") as f:
        binary = hashlib.file_digest(f, "sha256").hexdigest()
    return dict(schema="quiet.junctions.v1" if junctions else "quiet.mesogens.v1",
                status="Estimated", grants=[], admitted=False,
                rdkit=rdkit.__version__, numpy=np.__version__, inventory_sha256=digest,
                executable_sha256=binary, rows=rows)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--junctions", action="store_true", help="Q55 paired junction probes")
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    try:
        record = acquire(args.junctions)
        with args.output.open("x", encoding="utf8") as out:
            print(json.dumps(record, allow_nan=False, separators=(",", ":")), file=out)
    except (KeyError, ValueError, OSError, TypeError, StopIteration, RuntimeError, subprocess.SubprocessError) as exc:
        print(json.dumps(dict(status="Refused", code="FCHEM-RUNG-OUT-OF-DOMAIN", reason=str(exc), grants=[],
                              next="Check the native parser, chemical graph, charge and conformer coverage.")),
              file=sys.stderr)
        sys.exit(2)

"""Q99–100 acquisition. Every new start remains in the denominator, also when an eigenmode fails."""
import argparse
import json
import os
from pathlib import Path
import runpy
import sys

import numpy as np
import rdkit
from rdkit.Chem import AllChem

D = Path(__file__).resolve().parent
sup = runpy.run_path(str(D/"support_scan.py"))
ev, scan, p, check = (sup[k] for k in ("ev", "scan", "p", "check"))
mes = ev["model"]("mesogens")


def relax(mol, idx, ends, q):
    props = AllChem.MMFFGetMoleculeProperties(mol, mmffVariant="MMFF94")
    ff = AllChem.MMFFGetMoleculeForceField(mol, props, confId=idx)
    ff.Initialize()
    ef = ff.CalcEnergy()
    code = ff.Minimize(maxIts=3000, forceTol=1.e-7, energyTol=1.e-12)
    xyz, trace = scan["equilibrium"](ff, mol.GetConformer(idx).GetPositions())
    gradient = max(abs(scan["gradient"](ff, xyz)))
    check(gradient < 1.e-7, "unresolved stationarity")
    n = scan["frame"](xyz, ends)[0]
    arms = [list(t[:3]) for t in mol.GetSubstructMatches(scan["PATTERN"])]
    check(len(arms) == 3, "incomplete support")
    grids = []
    for h in (2.e-4, 1.e-4):
        grid = sup["matrix"](ff, xyz, h, ends, q, arms)
        # Keep a full independent Cartesian solution at the strongest Q63 isotropic control.
        grid["reference"] = grid["reference"][-1]
        grids.append(grid)
    return dict(initial=ef, tightened=code, geometry=xyz.tolist(), arms=arms, grad=gradient, trace=trace,
                axis=(q@xyz@n).tolist(), grids=grids)


def acquire(dest):
    check(dest.resolve().is_relative_to(Path(os.environ["BUILD_SSD"]).resolve()) and not dest.exists(),
          "use a new SSD output")
    graph = next(g for g in json.loads((D/"junction_identities.json").read_bytes())["molecules"]
                 if g["name"] == "J3")
    jd = p["junction"]["read"]()["J3"]
    q = np.array(jd["charges_e"])
    rows = []
    for seed in (104729, 130363):
        mol = scan["structures"]["graph"](graph)
        check([a.GetSymbol() for a in mol.GetAtoms()] == jd["atoms"], "atom order changed")
        props = AllChem.MMFFGetMoleculeProperties(mol, mmffVariant="MMFF94")
        AllChem.ComputeGasteigerCharges(mol, nIter=12, throwOnParamFailure=True)
        now = np.array([[props.GetMMFFPartialCharge(i) for i in range(mol.GetNumAtoms())],
                        [float(a.GetProp("_GasteigerCharge")) for a in mol.GetAtoms()]])
        check(np.max(abs(now-q)) < 1.e-7, "different charge convention")
        batch = mes["batch"](mol, jd["ends"], q, seed)
        for item in batch["outcomes"]:
            row = dict(seed=seed, trial=item, best=item["index"] == batch["lowest"])
            try:
                check(item["code"] == 0, "minimization failed")
                detail = relax(mol, item["index"], jd["ends"], q)
                check(abs(detail["initial"]-item["E_kcal_mol"]) < .0001, "wrong conformer")
                row["minimum"] = detail
            except (ValueError, ArithmeticError, np.linalg.LinAlgError) as error:
                row["failure"] = dict(code="FCHEM-RUNG-OUT-OF-DOMAIN", reason=str(error),
                                      next="Inspect this original conformer for an unresolved stationary point.")
            print(seed, item["index"], row.get("failure", "ok"), flush=True)
            rows.append(row)
    result = ev["report"]("transfer-scan", ["TRANSFER_FORECAST.md", "junctions.json", "junction_identities.json"],
                          rows=rows, rdkit=rdkit.__version__, numpy=np.__version__)
    with dest.open("x", encoding="utf8") as out:
        print(json.dumps(result, separators=(",", ":"), allow_nan=False), file=out)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    try:
        acquire(args.output)
    except (ValueError, OSError, RuntimeError, ArithmeticError, KeyError, MemoryError) as error:
        print(json.dumps(dict(status="Refused", code="FCHEM-RUNG-OUT-OF-DOMAIN", grants=[], admitted=False,
                              reason=str(error), next="Check the structure, force field and unused SSD path.")),
              file=sys.stderr)
        sys.exit(2)

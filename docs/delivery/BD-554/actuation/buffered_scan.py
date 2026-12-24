"""Q168. Atom-specific radial terms and a separate RDKit two-fragment energy and force test."""
import argparse
import json
import os
from pathlib import Path
import runpy
import sys

import numpy as np

D = Path(__file__).resolve().parent
ac = runpy.run_path(str(D/"axial_scan.py"))
ev, Chem, A, check = (ac[k] for k in ("ev", "Chem", "AllChem", "check"))
cr = ev["model"]("crystal")
INPUTS = ["NEIGHBORHOOD_FORECAST.md", "axial_identities.json", "axial_scan.json", "strips.json"]


def acquire(dest):
    check(dest.resolve().is_relative_to(Path(os.environ["BUILD_SSD"]).resolve()) and not dest.exists(),
          "new SSD destination required")
    raw = json.loads((D/INPUTS[1]).read_bytes())
    graph = next(x for x in raw["molecules"] if x["name"] == "CN")
    mol = ac["scan"]["structures"]["graph"](graph)
    item = cr["fill"]["selected"]()
    root = cr["st"]["build"](item)
    n = mol.GetNumAtoms()
    check(n == len(root["body"]["xyz"]) and item["family"]["record"]["id"] == graph["id"], "changed CN")
    dimer = Chem.CombineMols(mol, mol)
    Chem.SanitizeMol(dimer)
    xyz = np.vstack([root["body"]["xyz"]]*2)
    conf = Chem.Conformer(2*n)
    for i, p in enumerate(xyz):
        conf.SetAtomPosition(i, (p+[12.*int(i >= n), 0., 0.]).tolist())
    idx = dimer.AddConformer(conf, assignId=True)
    jd = A.MMFFGetMoleculeProperties(dimer, mmffVariant="MMFF94")
    jd.SetMMFFEleTerm(False)
    compact = np.array([jd.GetMMFFVdWParams(i, j+n)[2:] for i in range(n) for j in range(n)]).reshape(n, n, 2)
    kinds = [jd.GetMMFFAtomType(i) for i in range(n)]
    types = sorted(set(kinds))
    select = [kinds.index(t) for t in types]
    rows = compact[np.ix_(select, select)]
    ids = [types.index(t) for t in kinds]
    check(np.min(rows) > 0. and np.array_equal(compact, rows[np.ix_(ids, ids)])
          and np.max(abs(rows-rows.swapaxes(0, 1))) < 1.e-12, "radial law changes within type")
    ff = [A.MMFFGetMoleculeForceField(dimer, jd, nonBondedThresh=100., confId=idx, ignoreInterfragInteractions=v)
          for v in (False, True)]
    tests = []
    for d in ([8.3, 2.1, 1.3], [3.12, 7.1, -1.2], [-4.1, .24, 6.72]):
        active = xyz.copy()
        active[n:] += d
        x = tuple(active.ravel().tolist())
        e = [f.CalcEnergy(x) for f in ff]
        g = [np.array(f.CalcGrad(x)).reshape(2*n, 3) for f in ff]
        tests.append(dict(offset=d, energy=e[0]-e[1], gradient=(g[0]-g[1])[n:].sum(axis=0).tolist()))
    data = ev["report"]("buffered-scan", INPUTS, id=graph["id"], rdkit=ac["rdkit"].__version__, types=types,
                        ids=ids, mixed=rows.tolist(), tests=tests)
    with dest.open("x", encoding="utf8") as out:
        print(json.dumps(data, allow_nan=False, indent=2), file=out)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    try:
        acquire(parser.parse_args().output)
    except (ValueError, KeyError, ArithmeticError, TypeError, RuntimeError, IndexError, OSError) as error:
        print(json.dumps(dict(status="Refused", code="FCHEM-RUNG-OUT-OF-DOMAIN", reason=str(error),
                              next="Recheck CN type assignment, graph and the two-fragment field.",
                              admitted=False, grants=[])), file=sys.stderr)
        sys.exit(2)

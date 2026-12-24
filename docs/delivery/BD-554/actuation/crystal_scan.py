"""Recover both Cartesian MMFF94 curvatures on the original CN geometry for Q164–165."""
import argparse
import json
import os
from pathlib import Path
import runpy
import sys

import numpy as np

D = Path(__file__).resolve().parent
ac = runpy.run_path(str(D/"axial_scan.py"))
ev, tr, scan, check = (ac[t] for t in ("ev", "tr", "scan", "check"))
INPUTS = ["CRYSTAL_FORECAST.md", "axial_identities.json", "axial_scan.json", "axial.json"]


def acquire(dest):
    check(dest.resolve().is_relative_to(Path(os.environ["BUILD_SSD"]).resolve()) and not dest.exists(),
          "choose a fresh SSD destination")
    load = tr["load"]
    saved = load("axial.json")["Q149"]["groups"]["CN"]
    family = next(x for x in load("axial_scan.json")["families"] if x["record"]["name"] == "CN")
    graph = next(g for g in json.loads((D/INPUTS[1]).read_bytes())["molecules"] if g["name"] == "CN")
    jd, row = family["record"], family["rows"][saved["index"]]
    check(row["index"] == 0 and row["seed"] == 524287 and graph["id"] == jd["id"]
          and family["arms"] == ac["ARMS"], "different CN selection")
    mol = scan["structures"]["graph"](graph)
    ff, xyz, residual, owner = tr["fs"]["field_free"](mol, {"geometry": row["xyz"]}, jd)
    check(abs(ff.CalcEnergy(tuple(xyz.ravel()))-row["energy"]) < 1.e-7, "different stationary energy")
    grids = []
    for step in (2.e-4, 1.e-4):
        raw, asym = scan["curvature"](ff, xyz.ravel(), step)
        check(asym < .001 and np.max(abs(raw-raw.T)) < 1.e-10, "unresolved CN curvature")
        grids.append(dict(step=step, asym=asym, raw=raw[np.triu_indices(xyz.size)].tolist()))
    record = ev["report"]("crystal-scan", INPUTS, id=jd["id"], seed=row["seed"], index=row["index"],
                          rdkit=ac["rdkit"].__version__, xyz=xyz.tolist(), grids=grids, **residual)
    with dest.open("x", encoding="utf8") as out:
        print(json.dumps(record, allow_nan=False, separators=(",", ":")), file=out)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    try:
        acquire(parser.parse_args().output)
    except (ValueError, ArithmeticError, RuntimeError, OSError, IndexError, KeyError, TypeError) as error:
        print(json.dumps(dict(status="Refused", code="FCHEM-RUNG-OUT-OF-DOMAIN", grants=[], admitted=False,
                              reason=str(error), next="Recheck the selected CN ordering, energy and Hessian.")),
              file=sys.stderr)
        sys.exit(2)

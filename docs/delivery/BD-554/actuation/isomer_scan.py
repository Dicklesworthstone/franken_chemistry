"""Q101–104 acquisition. The same 48 starts and three supports on each constitutional isomer."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import runpy
import sys

import numpy as np
import rdkit

D = Path(__file__).resolve().parent
tr = runpy.run_path(str(D/"transfer_scan.py"))
ev, check, mes, scan = (tr[k] for k in ("ev", "check", "mes", "scan"))
INPUTS = ["ISOMER_FORECAST.md", "isomer_identities.json"]


def acquire(dest, *, caps=False):
    check(dest.resolve().is_relative_to(Path(os.environ["BUILD_SSD"]).resolve()) and not dest.exists(),
          "use a new SSD output")
    inputs = ["CAP_FORECAST.md", "cap_identities.json"] if caps else INPUTS
    inventory = json.loads((D/inputs[1]).read_bytes())
    families = []
    for graph in inventory["molecules"]:
        jd = mes["prepare"](graph, batch_seeds=())
        q = np.array(jd["charges_e"])
        rows = []
        for seed in ((196613, 262147) if caps else (104729, 130363)):
            mol = scan["structures"]["graph"](graph)
            check([a.GetSymbol() for a in mol.GetAtoms()] == jd["atoms"], "atom order changed")
            batch = mes["batch"](mol, jd["ends"], q, seed)
            for item in batch["outcomes"]:
                row = dict(seed=seed, trial=item, best=item["index"] == batch["lowest"])
                try:
                    check(item["code"] == 0, "minimization failed")
                    detail = tr["relax"](mol, item["index"], jd["ends"], q)
                    check(abs(detail["initial"]-item["E_kcal_mol"]) < .0001, "wrong conformer")
                    row["minimum"] = detail
                except (ValueError, ArithmeticError, np.linalg.LinAlgError) as error:
                    row["failure"] = dict(code="FCHEM-RUNG-OUT-OF-DOMAIN", reason=str(error),
                                          next="Inspect this conformer for a flat or unstable direction.")
                rows.append(row)
            print(jd["name"], seed, "starts", len(batch["outcomes"]), "failed so far",
                  sum("failure" in r for r in rows), flush=True)
        families.append(dict(record=jd, rows=rows))
    with mes["native"]["CLI"].open("rb") as f:
        binary = hashlib.file_digest(f, "sha256").hexdigest()
    result = ev["report"]("cap-scan" if caps else "isomer-scan", inputs, families=families, executable_sha256=binary,
                          rdkit=rdkit.__version__, numpy=np.__version__)
    with dest.open("x", encoding="utf8") as out:
        print(json.dumps(result, separators=(",", ":"), allow_nan=False), file=out)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--caps", action="store_true", help="Q106–107 repeat and shorter end groups")
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    try:
        acquire(args.output, caps=args.caps)
    except (ValueError, OSError, RuntimeError, ArithmeticError, KeyError, MemoryError) as error:
        print(json.dumps(dict(status="Refused", code="FCHEM-RUNG-OUT-OF-DOMAIN", grants=[], admitted=False,
                              reason=str(error), next="Check the structure, force field and unused SSD path.")),
              file=sys.stderr)
        sys.exit(2)

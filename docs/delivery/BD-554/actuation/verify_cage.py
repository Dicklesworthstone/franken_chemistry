"""Independent force and energy checks on the 64 Cartesian witnesses at finite common load."""
import json
from pathlib import Path
import runpy
import sys

import numpy as np

D = Path(__file__).resolve().parent
scan = runpy.run_path(str(D/"cage_scan.py"))
cage, verify, check = (scan[k] for k in ("cage", "verify", "CHECK"))


def audit():
    stats = []
    density = scan["sample"]()[3][0][1]["density"]
    for sample in ("control", "primary"):
        raw = (D/("cage_"+sample+".jsonl")).read_bytes()
        cage["analyze"](sample, raw, density)
        for row in [json.loads(t) for t in raw.splitlines()[1:]]:
            i = cage["MODELS"].index(row["model"])
            for w in row["witnesses"]:
                a = list(scan["assemble"](w["start"], i, row["n"]))[w["j"]]
                pos = np.array(w["xyz"])
                direct, grad, slope = verify["direct"](a, pos, *row["control"], cage["K"])
                stats.append([max(abs(direct-w["parts"][:3])), grad, slope])
    check(len(stats) == 64 and np.max(stats) < 2.e-6, "witness residual or derivative mismatch")
    print("64 six-contact checks. Max energy/derivative error, force, directional derivative", np.max(stats, axis=0))


if __name__ == "__main__":
    try:
        audit()
    except (ValueError, ArithmeticError, OSError, KeyError, TypeError, IndexError, RuntimeError) as error:
        print(json.dumps(dict(status="Refused", code="FCHEM-RUNG-OUT-OF-DOMAIN", reason=str(error),
                              admitted=False, grants=[], next="Recheck the saved Cartesian equilibria and grip forces.")),
              file=sys.stderr)
        sys.exit(2)

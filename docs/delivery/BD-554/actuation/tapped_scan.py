"""Acquire independently refined mounted CN pulse histories on the SSD. Signed energy in and out."""
import argparse
from concurrent.futures import ProcessPoolExecutor
import json
import os
from pathlib import Path
import runpy
import sys
from time import monotonic

import numpy as np
import scipy

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
t = ev["model"]("tapped")
check = t["check"]
CONTROLS = (("bare", 0., 0.), ("A", .1, 0.), ("B", .1, 0.), ("B", 1., 0.),
            ("B", .1, .025), ("B", .1, .25), ("B", .1, 1.))


def failed(error):
    return dict(code="FCHEM-RUNG-OUT-OF-DOMAIN", reason=str(error),
                next="Repeat the specified pulse with a resolved time step, force residual and charge-work closure.")


def one(index):
    try:
        return dict(index=index, **t["tune"](index))
    except (ValueError, ArithmeticError, np.linalg.LinAlgError) as error:
        return dict(index=index, failure=failed(error))


def choice(rows):
    valid = [r for r in rows if "tuned" in r]
    check(len(valid) > 0, "no complete solution in a design")
    eligible = [r for r in valid if r["tuned"]["match"]]
    return min(eligible or valid, key=lambda r: r["tuned"]["source95_W" if eligible else "mismatch"])


def extra(item):
    index, levels, (name, frac, branch) = item
    try:
        return t["resolved"](index, levels, branch, name, frac)
    except (ValueError, ArithmeticError, np.linalg.LinAlgError) as error:
        return dict(index=index, levels=list(levels), law=name, fraction=frac, branch_MPa=branch, failure=failed(error))


def acquire(dest, jobs):
    check(dest.resolve().is_relative_to(Path(os.environ["BUILD_SSD"]).resolve()) and not dest.exists(),
          "use a new SSD output file")
    start = monotonic()
    with dest.open("x", encoding="utf8") as out, ProcessPoolExecutor(max_workers=jobs) as pool:
        def emit(row):
            print(json.dumps(ev["replay"]["canonical"](row), allow_nan=False, separators=(",", ":")), file=out, flush=True)
        emit(ev["report"]("tapped-scan", t["INPUTS"], numpy=np.__version__, scipy=scipy.__version__))
        rows = []
        for row in pool.map(one, range(8)):
            rows.append(row)
            emit(row)
            print(row["index"], row.get("failure", {}).get("reason", "ok"), round(monotonic()-start, 1), "s", flush=True)
        selected = (choice(rows[:4]), choice(rows[4:]))
        plan = [(r["index"], r["tuned"]["levels"], control) for r in selected for control in CONTROLS]
        for row in pool.map(extra, plan):
            emit(row)
            print(row["index"], row["law"], row["fraction"], row["branch_MPa"], row.get("failure", {}).get("reason", "ok"),
                  round(monotonic()-start, 1), "s", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("-j", type=int, default=1, choices=(1, 2, 3, 4))
    args = parser.parse_args()
    try:
        acquire(args.output, args.j)
    except (KeyError, ValueError, RuntimeError, OSError, ArithmeticError, TypeError, MemoryError) as error:
        print(json.dumps(dict(status="Refused", code="FCHEM-RUNG-OUT-OF-DOMAIN", reason=str(error),
                              next="Check input hashes and restart bounds for these contact tests.", grants=[], admitted=False)),
              file=sys.stderr)
        sys.exit(2)

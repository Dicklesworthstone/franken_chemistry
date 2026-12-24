"""Q124. Matched electronic moments on the minimum-energy cage representatives."""
import argparse
import gc
import json
import os
from pathlib import Path
import runpy
import sys

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
tr = ev["model"]("tripods")
check = tr["check"]
INPUTS = ["GRIP_FORECAST.md", "tripod_identities.json", "tripod_scan.json"]


def controls():
    for name, family in tr["families"]():
        if name in ("A3", "A2", "A1"):
            record = family["record"]
            best = min((r for r in family["rows"] if "failure" not in r), key=lambda r: r["energy"])
            yield family, best, dict(name=name, seed=best["seed"], conformer=best["index"],
                                     atoms=record["atoms"], ends=record["ends"], xyz_A=best["xyz"])


def acquire(dest):
    scan = ev["model"]("dipole_scan")
    lib = scan["lib"]
    lib.num_threads(1)
    ssd = Path(os.environ["BUILD_SSD"]).resolve()
    check(dest.resolve().is_relative_to(ssd) and not dest.exists() and lib.num_threads() == 1
          and Path(lib.param.TMPDIR).resolve().is_relative_to(ssd), "use a new SSD path, SSD scratch and one thread")
    with dest.open("x", encoding="utf8") as out:
        def write(obj):
            print(json.dumps(obj, allow_nan=False, separators=(",", ":")), file=out, flush=True)
        write(ev["report"]("tripod-dipoles", INPUTS, pyscf=scan["pyscf"].__version__,
                           numpy=scan["np"].__version__, basis=scan["BASIS"], aux=scan["AUX"]))
        for _, _, geom in controls():
            print(geom["name"], "starting", flush=True)
            row = scan["electronic"](geom, cap=820)
            write(row)
            print(geom["name"], row["nao"], row["cycles"], "converged", flush=True)
            gc.collect()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    try:
        acquire(args.output)
    except (OSError, ValueError, RuntimeError, KeyError, MemoryError, ArithmeticError, TypeError) as error:
        print(json.dumps(dict(status="Refused", code="FCHEM-RUNG-OUT-OF-DOMAIN", grants=[], admitted=False,
                              reason=str(error), next="Check the pose, basis, charge, scratch and orbital count.")),
              file=sys.stderr)
        sys.exit(2)

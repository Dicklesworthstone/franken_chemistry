"""Q55. Same neutral electronic protocol as Q32 on the two selected larger precursors."""
import argparse
import gc
import json
import os
from pathlib import Path
import runpy
import sys

D = Path(__file__).resolve().parent
scan = runpy.run_path(str(D/"dipole_scan.py"))
lib, check = scan["lib"], scan["check"]
junction = runpy.run_path(str(D/"junction.py"))


def acquire(dest):
    ssd = Path(os.environ["BUILD_SSD"]).resolve()
    lib.num_threads(1)
    check(dest.resolve().is_relative_to(ssd) and Path(lib.param.TMPDIR).resolve().is_relative_to(ssd)
          and lib.num_threads() == 1, "use one thread and new SSD output and scratch")
    with dest.open("x", encoding="utf8") as output:
        def write(obj):
            print(json.dumps(obj, allow_nan=False, separators=(",", ":")), file=output, flush=True)
        write(dict(schema="quiet.junction-scan.v1", status="Estimated", admitted=False, grants=[],
                   reference=junction["DIGEST"], pyscf=scan["pyscf"].__version__, numpy=scan["np"].__version__,
                   basis=scan["BASIS"], aux=scan["AUX"]))
        for geom in junction["geometries"]():
            print(geom["name"], "starting", flush=True)
            row = scan["electronic"](geom, cap=820)
            write(row)
            print(geom["name"], row["nao"], row["cycles"], "RHF iterations", flush=True)
            gc.collect()
    junction["analyze"](dest.read_bytes())


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    try:
        acquire(args.output)
    except (OSError, RuntimeError, MemoryError, KeyError, ValueError, ArithmeticError) as error:
        print(json.dumps(dict(status="Refused", code="FCHEM-RUNG-OUT-OF-DOMAIN", reason=str(error),
                              grants=[], admitted=False, next="Check the receipt, convergence and resource limits.")),
              file=sys.stderr)
        sys.exit(2)

"""Q150–151. Fixed-geometry electronic calculations or independent lateral packing searches."""
import argparse
import gc
import json
import os
from pathlib import Path
import runpy
import sys

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
INPUTS = ["AXIAL_FORECAST.md", "axial_identities.json", "axial_scan.json"]


def selection():
    for family in json.loads((D/"axial_scan.json").read_bytes())["families"]:
        valid = [r for r in family["rows"] if "failure" not in r]
        if valid:
            row = min(valid, key=lambda t: t["energy"])
            jd = family["record"]
            compact = dict(name=jd["name"], seed=row["seed"], conformer=row["index"],
                           atoms=jd["atoms"], ends=jd["ends"], xyz_A=row["xyz"])
            yield family, row, compact


def acquire(dest, phase):
    if not dest.resolve().is_relative_to(Path(os.environ["BUILD_SSD"]).resolve()) or dest.exists():
        raise ValueError("need a fresh SSD destination")
    qm = phase == "charges"
    if qm:
        module = ev["model"]("dipole_scan")
        module["lib"].num_threads(1)
        if not Path(module["lib"].param.TMPDIR).resolve().is_relative_to(Path(os.environ["BUILD_SSD"]).resolve()):
            raise ValueError("unqualified electronic scratch")
        info = dict(pyscf=module["pyscf"].__version__, numpy=module["np"].__version__,
                    basis=module["BASIS"], aux=module["AUX"])
    else:
        module, study = ev["model"]("room_scan"), ev["model"]("axial")
        info = dict(stretch=module["STRETCH"], n=module["N"])
    with dest.open("x", encoding="utf8") as out:
        def write(row):
            print(json.dumps(ev["replay"]["canonical"](row), allow_nan=False, separators=(",", ":")),
                  file=out, flush=True)
        write(ev["report"]("axial-"+phase, INPUTS, **info))
        for family, row, compact in selection():
            if qm:
                print(compact["name"], "starting", flush=True)
                result = module["electronic"](compact, cap=551)
                write(result)
                print(compact["name"], result["nao"], result["cycles"], "converged", flush=True)
                gc.collect()
            else:
                _, geom = study["setup"](family, row)
                write(dict(name=compact["name"], **module["find"](geom)))
                print(compact["name"], "packed", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("phase", choices=("charges", "room"))
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    try:
        acquire(args.output, args.phase)
    except (OSError, KeyError, ValueError, RuntimeError, ArithmeticError, MemoryError, TypeError) as error:
        print(json.dumps(dict(status="Refused", code="FCHEM-RUNG-OUT-OF-DOMAIN", reason=str(error),
                              grants=[], admitted=False, next="Review the selected shapes, charges and basis.")),
              file=sys.stderr)
        sys.exit(2)

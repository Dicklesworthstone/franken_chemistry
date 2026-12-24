"""Q103 acquisition. Use the original minimum-energy ordering and the tightened geometries."""
import argparse
import gc
import json
import os
from pathlib import Path
import runpy
import sys

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
check = ev["model"]("inventory")["check"]


def geometries():
    raw = ev["replay"]["envelope"]("isomer_scan.json")
    check(raw["inputs"] == {name: ev["sha"](name) for name in ("ISOMER_FORECAST.md", "isomer_identities.json")},
          "different isomers")
    for label, fam in zip(("Near", "Middle", "Far"), raw["families"], strict=True):
        group = fam["record"]
        check(group["name"] == label and len(fam["rows"]) == 48, "incorrect search")
        best = min(fam["rows"], key=lambda r: r["trial"].get("E_kcal_mol", float("inf")))
        check(best["best"] and best["minimum"]["grad"] < 1.e-7, "missing lowest minimum")
        yield dict(name=label, seed=best["seed"], conformer=best["trial"]["index"], atoms=group["atoms"],
                   ends=group["ends"], xyz_A=best["minimum"]["geometry"])


def selected():
    for name, seed, index in (("isomer_scan", 104729, 3), ("cap_scan", 196613, 4)):
        fam = ev["replay"]["envelope"](name+".json")["families"][0]
        group = fam["record"]
        check(group["name"] == "Near" and group["ends"] == [33, 9], "wrong branch")
        item = next(r for r in fam["rows"] if r["seed"] == seed and r["trial"]["index"] == index)
        yield dict(name="Near", seed=seed, conformer=index, atoms=group["atoms"],
                   ends=group["ends"], xyz_A=item["minimum"]["geometry"])


def acquire(dest, excursion=False):
    scan = ev["model"]("dipole_scan")
    lib = scan["lib"]
    ssd = Path(os.environ["BUILD_SSD"]).resolve()
    lib.num_threads(1)
    check(dest.resolve().is_relative_to(ssd) and Path(lib.param.TMPDIR).resolve().is_relative_to(ssd)
          and lib.num_threads() == 1, "require one thread and SSD output plus scratch")
    with dest.open("x", encoding="utf8") as output:
        def write(obj):
            print(json.dumps(obj, allow_nan=False, separators=(",", ":")), file=output, flush=True)
        digest = ({k:ev["sha"](k) for k in ("EXCURSION_FORECAST.md", "isomer_scan.json", "cap_scan.json")}
                  if excursion else ev["sha"]("isomer_scan.json"))
        write(dict(schema="quiet.selected-dipoles.v1" if excursion else "quiet.isomer-dipoles.v1",
                   status="Estimated", admitted=False, grants=[],
                   reference=digest, pyscf=scan["pyscf"].__version__,
                   numpy=scan["np"].__version__, basis=scan["BASIS"], aux=scan["AUX"]))
        for geom in (selected() if excursion else geometries()):
            print(geom["name"], "starting", flush=True)
            row = scan["electronic"](geom, cap=820)
            write(row)
            print(geom["name"], row["nao"], row["cycles"], "iterations", flush=True)
            gc.collect()


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--excursion", action="store_true", help="Q110 selected finite-response controls")
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    try:
        acquire(args.output, args.excursion)
    except (ValueError, OSError, KeyError, RuntimeError, MemoryError, ArithmeticError) as error:
        print(json.dumps(dict(status="Refused", code="FCHEM-RUNG-OUT-OF-DOMAIN", reason=str(error),
                              admitted=False, grants=[], next="Check geometry provenance and SCF convergence.")),
              file=sys.stderr)
        sys.exit(2)

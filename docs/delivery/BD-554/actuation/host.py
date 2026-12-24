"""Native Rust controls for Q23. All host inputs are illustrative and independent of the fragment."""
import argparse
import hashlib
import json
from pathlib import Path
import runpy
import subprocess
import sys

HERE = Path(__file__).resolve().parent
pull = runpy.run_path(str(HERE/"pull.py"))


def settings():
    item = json.loads((HERE/"anchor_identities.json").read_bytes())["molecules"][3]
    if item["name"] != "N2-45":
        raise ValueError("unexpected structural inventory")
    yield "fragment", ["structure", "inspect", item["smiles"]]
    for tc in ("270", "320"):
        for p in ("17/20", "19/20", "1"):
            yield "tg", ["network", "cure-tg", "--uncured-tg-k", "220", "220", "illustrative",
                         "hypothetical precursor", "DSC midpoint", "synthetic phase",
                         "--fully-cured-tg-k", tc, tc, "illustrative", "hypothetical host", "DSC midpoint",
                         "synthetic phase", "--lambda", "1/2", "1/2", "illustrative", "synthetic family",
                         "--validity", "single-phase-thermoset", "0", "1", "illustrative validity",
                         "--conversion", p, p, "illustrative", "declared conversion"]
    yield "heat", ["meso", "thermal", "conductivity", "--phase1-k", "0.2", "0.2", "illustrative",
                   "synthetic matrix", "--phase2-k", "0.5", "0.5", "illustrative", "synthetic inclusion",
                   "--phase2-volume-fraction", "0.3", "0.3", "illustrative", "synthetic volume"]


def acquire():
    rows = []
    for key, args in settings():
        result = pull["invoke"](args)
        record = result.pop("payload")
        if key == "fragment":
            keep = ("formula", "molar_mass", "molecule", "charge", "heavy_atoms", "groups")
        else:
            if record["authority"] != "unadmitted" or record["grants"] or record["model_status"] != "Estimated":
                raise ValueError("unrecognized host result")
            keep = ("predicted_tg", "normalized_shift") if key == "tg" else ("conductivity",)
        rows.append(dict(key=key, args=args, **result, values={k: record[k] for k in keep}))
    with pull["CLI"].open("rb") as f:
        digest = hashlib.file_digest(f, "sha256").hexdigest()
    return dict(schema="quiet.host.v1", status="Estimated", admitted=False, grants=[],
                executable_sha256=digest, rows=rows)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    try:
        obj = acquire()
        with args.output.open("x", encoding="utf8") as out:
            print(json.dumps(obj, allow_nan=False, indent=2), file=out)
    except (OSError, ValueError, subprocess.SubprocessError, KeyError) as exc:
        print(json.dumps(dict(status="Refused", code="FCHEM-RUNG-OUT-OF-DOMAIN", reason=str(exc), grants=[],
                              next="Check the staged binary, geometry or illustrative domain.")),
              file=sys.stderr)
        sys.exit(2)

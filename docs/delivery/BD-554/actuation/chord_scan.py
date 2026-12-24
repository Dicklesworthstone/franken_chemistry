"""Q18 or Q35. Twelve electronic calculations. Each line is a separate geometry."""
import argparse
import json
from pathlib import Path
import runpy
import sys

import numpy as np
import pyscf
import rdkit
from pyscf.data import nist

HERE = Path(__file__).resolve().parent
terminal = runpy.run_path(str(HERE/"terminals.py"))
electronic = runpy.run_path(str(HERE/"electronic.py"))["electronic"]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--planar", action="store_true", help="Q35 terminal placement and in-plane projection")
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    file, key, name = ("planar_identities.json", "PLANAR", "N2-35") if args.planar else (
        "anchor_identities.json", "DIGEST", "N2-45")
    inventory = terminal["relax"]["read"](file, terminal[key])
    item = next(r for r in inventory if r["name"] == name)
    mol, ref, charges = terminal["prepare"](item)
    atoms = [a.GetSymbol() for a in mol.GetAtoms()]
    with args.output.open("x", encoding="utf8") as out:
        def write(obj):
            print(json.dumps(obj, allow_nan=False, separators=(",", ":")), file=out, flush=True)
        write(dict(schema="quiet.chord_scan.v1", status="Estimated", admitted=False, grants=[], reference=ref,
                   inventory_sha256=terminal[key], atoms=atoms, charges_e=charges.tolist(),
                   pyscf=pyscf.__version__, numpy=np.__version__, rdkit=rdkit.__version__,
                   hartree_kJ_mol=nist.HARTREE2J*6.02214076e20))
        for index in range(12):
            target = 7.5+15.*index
            p = terminal["point"](mol, ref, charges, target, coordinates=True)
            theory = electronic(atoms, np.asarray(p["xyz_A"]), terminals=True)
            write(dict(**p, **theory))
            print(target, "degrees", theory["cycles"], "SCF cycles", flush=True)


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, RuntimeError, KeyError, MemoryError) as exc:
        print(json.dumps(dict(status="Refused", code="FCHEM-RUNG-OUT-OF-DOMAIN", reason=str(exc), grants=[],
                              next="Resolve the first two-terminal geometry or electronic solver failure.")),
              file=sys.stderr)
        sys.exit(2)

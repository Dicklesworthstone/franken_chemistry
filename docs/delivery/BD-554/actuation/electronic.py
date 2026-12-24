"""Q14. Isolated-molecule electronic challenge to the force-field rotor assumptions.

Fixed positions only. This separate calculation was selected after the loaded-cycle tests.
"""
import argparse
import hashlib
import json
import math
from pathlib import Path
import runpy
import sys

import numpy as np
import pyscf
import rdkit
from pyscf import gto, mp, scf
from pyscf.data import nist

HERE = Path(__file__).resolve().parent
packing = runpy.run_path(str(HERE / "packing.py"))
relax, rotors, check = (packing[k] for k in ("relax", "rotors", "check"))
BASE = "8025afa962e5df8c90bb46e862f8c280524299a993f8432fecd05b358c9b2dc7"
LEAD = "N2-2,3-CN"


def geometry(item, reference, target):
    mol, idx, atoms, xyz, meta = rotors["structures"]["monomer"](item)
    check(idx == reference["conformer"] and reference["id"] == item["id"], "MMFF start changed")
    if target is not None:
        point = next(p for p in reference["points"] if p["target_deg"] == target)
        best = min((r for r in point["trials"] if r["converged"] and r["error_deg"] <= .15),
                   key=lambda r: r["dU_kJ_mol"])
        r = relax["relaxed"](mol, best["start"], target, meta["mmff_kcal_mol"], coordinates=True)
        check(r["converged"] and abs(r["dU_kJ_mol"] - best["dU_kJ_mol"]) < 1.e-6,
              "reference geometry drifted")
        xyz = r["xyz"]
    return atoms, packing["align"](xyz)


def electronic(atoms, xyz, *, terminals=False):
    mol = gto.M(atom=list(zip(atoms, xyz, strict=True)), unit="Angstrom", basis="6-31g*",
                charge=0, spin=0, verbose=0, max_memory=1600)
    orbitals, count = (300, 26) if terminals else (275, 25)
    check(mol.nao_nr() <= orbitals and len(atoms) <= count, "outside molecular budget")
    mf = scf.RHF(mol).density_fit(auxbasis="def2-universal-jkfit")
    mf.chkfile = None
    mf.conv_tol, mf.conv_tol_grad, mf.max_cycle = 1.e-10, 3.e-6, 80
    total = float(mf.kernel())
    check(mf.converged and math.isfinite(total), "unconverged RHF")
    mu = mf.dip_moment(unit="Debye", verbose=0)
    frozen = sum(a in ("C", "N") for a in atoms)
    correlated = mp.MP2(mf, frozen=frozen).density_fit(auxbasis="def2-svp-ri")
    correlated.max_memory = 1600
    corr = float(correlated.kernel(with_t2=False)[0])
    check(math.isfinite(corr) and corr < 0 and np.isfinite(mu).all(), "unresolved energy or moment")
    return dict(Eh=total, corr_Eh=corr, dipole_D=mu.tolist(), nao=mol.nao_nr(), core=frozen, cycles=mf.cycles)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    raw = (HERE / "relax.json").read_bytes()
    check(hashlib.sha256(raw).hexdigest() == BASE, "relaxed geometry receipt changed")
    refs = {r["name"]: r for r in json.loads(raw)["records"]}
    items = (relax["read"]("rotor_identities.json", rotors["IDENTITIES"]) +
             relax["read"]("substitutions.json", relax["SUBSTITUTIONS"]))
    inventory = {r["name"]: r for r in items}
    with args.output.open("x", encoding="utf8") as out:
        def write(item):
            print(json.dumps(item, allow_nan=False, separators=(",", ":")), file=out, flush=True)
        write(dict(schema="quiet.electronic.v1", status="Estimated", admitted=False, grants=[], reference=BASE,
                   pyscf=pyscf.__version__, numpy=np.__version__, rdkit=rdkit.__version__,
                   hartree_kJ_mol=nist.HARTREE2J*6.02214076e20))
        for name, target in ((LEAD, None), (LEAD, 0), (LEAD, 90), ("2,3-CN", None), ("3-CN", None)):
            atoms, xyz = geometry(inventory[name], refs[name], target)
            result = electronic(atoms, xyz)
            write(dict(name=name, id=refs[name]["id"], target_deg=target, atoms=atoms, xyz_A=xyz.tolist(), **result))
            print(name, target, result["cycles"], flush=True)


if __name__ == "__main__":
    try:
        main()
    except (ValueError, OSError, RuntimeError, MemoryError) as error:
        print(json.dumps(dict(status="Refused", code="FCHEM-RUNG-OUT-OF-DOMAIN", reason=str(error),
                              next="Resolve the first geometry, solver or basis failure.", grants=[])),
              file=sys.stderr)
        sys.exit(2)

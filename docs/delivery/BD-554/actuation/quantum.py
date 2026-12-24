"""Q1. Frozen, gas-phase dimer contrasts. Run separately from the offline analysis.

No relaxation scans, binding energies, material identities or predictions of a barrier.
Coordinates are in Angstrom, field is in atomic units, dipole is in debye.
"""
import argparse
import hashlib
import json
import math
import runpy
import sys
from pathlib import Path

import numpy as np
import pyscf
import rdkit
from pyscf import gto, scf
from pyscf.data import nist

HERE = Path(__file__).resolve().parent
IDENTITIES = "23fde034a8c0d1ab084533a630659857e20a2a580b56e58a869737f1af23790b"
PRIMARY = "6-31g*"
SECOND = "6-31+g*"
AUXILIARY = "def2-universal-jkfit"
TURN = np.array([[1., 0., 0.], [0., 0., -1.], [0., 1., 0.]])
structures = runpy.run_path(str(HERE / "structures.py"))
check = structures["check"]


def solve(symbols, xyz, basis, field=0.0, *, fit=True):
    mol = gto.M(atom=list(zip(symbols, xyz, strict=True)), unit="Angstrom", basis=basis,
                charge=0, spin=0, verbose=0, max_memory=1500)
    check(mol.nao_nr() <= 330 and len(symbols) <= 26, "out of small dimer scope")
    solver = scf.RHF(mol)
    if fit:
        solver = solver.density_fit(auxbasis=AUXILIARY)
    solver.chkfile = None
    solver.conv_tol = 1e-11
    solver.conv_tol_grad = 2e-6
    solver.max_cycle = 75
    if field:
        h = solver.get_hcore() + field * mol.intor_symmetric("int1e_r", comp=3)[2]
        solver.get_hcore = lambda *args: h
    energy = solver.kernel() - field * np.dot(mol.atom_charges(), mol.atom_coords()[:, 2])
    mu = solver.dip_moment(unit="Debye", verbose=0)
    check(solver.converged and np.all(np.isfinite(mu)) and math.isfinite(energy), "SCF failure")
    return {"Eh": float(energy), "dipole_D": mu.tolist(), "cycles": solver.cycles, "nao": mol.nao_nr()}


def unit(v):
    check(np.linalg.norm(v) > 1.e-8, "undefined frame")
    return v / np.linalg.norm(v)


def orient(symbols, xyz):
    """A reproducible right-handed frame. For ethane, z follows the CC axis."""
    single = solve(symbols, xyz, PRIMARY)
    n = sum(el != "H" for el in symbols)
    z = unit(xyz[1] - xyz[0]) if n == 2 else unit(np.array(single["dipole_D"]))
    if n <= 3:
        normal = xyz[n] - xyz[0]
    else:
        normal = np.linalg.svd(xyz[:n], full_matrices=False)[2][-1]
        if np.dot(normal, xyz[n]) < 0:
            normal = -normal
    y = unit(normal - np.dot(normal, z) * z)
    frame = np.column_stack((np.cross(y, z), y, z))
    check(abs(np.linalg.det(frame) - 1) < 1.e-10, "invalid frame")
    return xyz @ frame, float(np.linalg.norm(single["dipole_D"]))


def poses(xyz, basis):
    for gap in (4, 5):
        for shift in ((0, 2.5, 5, -5) if basis == PRIMARY else (0, 5)):
            yield shift, gap, 0, xyz + [shift, gap, 0]
        yield 5, gap, 90, xyz @ TURN.T + [5, gap, 0]


def scan(record):
    _, _, symbols, coords, init = structures["monomer"](record)
    xyz, mu = orient(symbols, coords)
    yield {"kind": "geometry", **init, "elements": symbols, "xyz_A": xyz.tolist(), "mu_norm_D": mu,
           "id": record["id"]}
    for basis in (PRIMARY, SECOND):
        for x, y, angle, partner in poses(xyz, basis):
            atoms = symbols * 2
            points = np.vstack((xyz, partner))
            contact = float(np.linalg.norm(xyz[:, None, :] - partner[None, :, :], axis=2).min())
            meta = {"kind": "pair", "x_A": x, "y_A": y, "turn_deg": angle, "basis": basis, "min_A": contact}
            if contact < 1.2:
                yield dict(meta, refusal="FCHEM-RUNG-OUT-OF-DOMAIN", next="Resolve close contact geometry.")
                continue
            result = solve(atoms, points, basis)
            yield dict(meta, **result)
            if record["name"] == "acetonitrile" and basis == PRIMARY and (x, y, angle) == (5, 4, 0):
                h = 1.e-5
                energies = [solve(atoms, points, basis, s*h)["Eh"] for s in (-1, 1)]
                yield {"kind": "audit", "h_au": h, "field_Eh": energies,
                       "derivative_D": -nist.AU2DEBYE * (energies[1] - energies[0]) / (2*h),
                       "exchange": solve(atoms, np.vstack((xyz, xyz - [x, y, 0])), basis),
                       "direct": solve(atoms, points, basis, fit=False)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path, help="New file only. Interrupted or refused runs are incomplete.")
    args = parser.parse_args()
    raw = (HERE / "identities.json").read_bytes()
    check(hashlib.sha256(raw).hexdigest() == IDENTITIES, "identity file changed")
    with args.output.open("x", encoding="utf8") as out:
        def emit(value):
            print(json.dumps(value, allow_nan=False, separators=(",", ":")), file=out, flush=True)
        emit({"schema": "quiet.dimer.v1", "status": "Estimated", "grants": [], "admitted": False,
              "inventory_sha256": IDENTITIES, "auxbasis": AUXILIARY, "pyscf": pyscf.__version__,
              "rdkit": rdkit.__version__, "numpy": np.__version__,
              "hartree_kJ_mol": nist.HARTREE2J * 6.02214076e20, "au_D": nist.AU2DEBYE})
        for record in json.loads(raw)["molecules"]:
            for row in scan(record):
                emit({"name": record["name"], **row})
                print(record["name"], row["kind"], row.get("x_A", ""), row.get("y_A", ""),
                      row.get("turn_deg", ""), row.get("basis", ""), flush=True)


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, RuntimeError) as exc:
        print(json.dumps({"refusal": "FCHEM-RUNG-OUT-OF-DOMAIN", "reason": str(exc), "grants": [],
                          "next": "Resolve geometry, identity, file or SCF failure before scoring."}), file=sys.stderr)
        sys.exit(2)

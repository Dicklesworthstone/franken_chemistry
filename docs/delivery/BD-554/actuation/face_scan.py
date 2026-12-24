"""Q114–116. Full supported response of three contacts and both Cartesian molecular dipoles."""
import argparse
import json
import os
from pathlib import Path
import runpy
import sys

import numpy as np
import rdkit

D = Path(__file__).resolve().parent
scan = runpy.run_path(str(D/"pinned_scan.py"))
ev, Chem, AllChem, check = (scan[k] for k in ("ev", "Chem", "AllChem", "check"))
ex = ev["model"]("excursion")
SPRING = ex["SPRING"]
INPUTS = ["FACE_FORECAST.md", "isomer_scan.json", "cap_scan.json", "isomer_identities.json", "caps.json"]


def field_free(mol, row, jd):
    xyz = np.array(row["geometry"])
    check([a.GetSymbol() for a in mol.GetAtoms()] == jd["atoms"] and len(xyz) == mol.GetNumAtoms(),
          "molecule coordinates or atom order changed")
    sample = Chem.Mol(mol)
    conf = Chem.Conformer(len(xyz))
    for i, a in enumerate(xyz):
        conf.SetAtomPosition(i, a.tolist())
    idx = sample.AddConformer(conf, assignId=True)
    props = AllChem.MMFFGetMoleculeProperties(sample, mmffVariant="MMFF94")
    ff = AllChem.MMFFGetMoleculeForceField(sample, props, confId=idx)
    ff.Initialize()
    raw = max(abs(scan["gradient"](ff, xyz)))
    exact, _ = scan["equilibrium"](ff, xyz)
    grad = max(abs(scan["gradient"](ff, exact)))
    delta = np.max(abs(exact-xyz))
    check(grad < 1.e-8 and delta < 1.e-7, "cannot recover stationary coordinates from storage")
    # Retain the conformer owner for the lifetime of the force field.
    return ff, exact, dict(raw_grad=raw, grad=grad, movement=delta), sample


def jacobian(xyz, ends, charges, arms):
    _, _, b = scan["frame"](xyz, ends)
    a = np.zeros((3, len(xyz)))
    for i, arm in enumerate(arms):
        a[i, arm[:2]] = .5
    check(np.linalg.matrix_rank(a) == 3 and np.max(abs(charges.sum(axis=1))) < 1.e-8, "invalid contact or charge")
    return np.vstack((np.kron(a, np.eye(3)), b.reshape(-1, 2).T, np.kron(charges, np.eye(3))))


def matrix(ff, xyz, step, outputs):
    raw, asym = scan["curvature"](ff, xyz.ravel(), step)
    r = xyz-xyz.mean(axis=0)
    modes = np.column_stack([v.ravel() for e in np.eye(3) for v in (np.broadcast_to(e, r.shape), np.cross(e, r))])
    z = np.linalg.qr(modes, mode="complete")[0][:, 6:]
    inner = z.T@raw@z
    c = outputs[:9]
    hess = z@inner@z.T+SPRING*c.T@c
    y = np.linalg.solve(hess, outputs.T)
    h = outputs@y
    # Equivalent solve by diagonalizing the complete restrained molecule in Cartesian coordinates.
    values, vectors = np.linalg.eigh(hess)
    check(values[0] > 1.e-9 and np.linalg.eigvalsh(inner)[0] > 0., "nonpositive supported reference")
    w = outputs@vectors
    delta = np.max(abs((w/values)@w.T-h))
    d = np.linalg.norm(hess@y-outputs.T)/np.linalg.norm(outputs)
    check(d < 1.e-8 and asym < .001 and delta < 1.e-6 and np.max(abs(h-h.T)) < 1.e-7,
          "supported compliance did not resolve")
    # Energy stiffness as an independent check against cancellation in k I − k² Hcc.
    contacts = y[:, :9]*SPRING
    strain = z.T@contacts
    stretch = c@contacts-np.eye(9)
    k = strain.T@inner@strain+SPRING*stretch.T@stretch
    error = np.max(abs(k-SPRING*(np.eye(9)-SPRING*h[:9, :9])))
    check(error < 1.e-7, "inconsistent contact stiffness")
    return dict(step=step, low=values[0], asym=asym, residual=d, delta=delta, energy_error=error,
                h=(.5*(h+h.T))[np.triu_indices(len(h))].tolist(), k=k[np.triu_indices(9)].tolist())


def analyze(mol, jd, entry, arms=None):
    row = entry["minimum"]
    ff, xyz, residual, sample = field_free(mol, row, jd)
    outputs = jacobian(xyz, jd["ends"], np.array(jd["charges_e"]), row["arms"] if arms is None else arms)
    return dict(seed=entry["seed"], index=entry["trial"]["index"], **residual,
                grids=[matrix(ff, xyz, step, outputs) for step in (2.e-4, 1.e-4)])


def acquire(dest):
    check(dest.resolve().is_relative_to(Path(os.environ["BUILD_SSD"]).resolve()) and not dest.exists(),
          "use a fresh SSD output")
    identity = json.loads((D/INPUTS[3]).read_bytes())["molecules"][0]
    molecule = scan["structures"]["graph"](identity)
    rows = []
    for name in INPUTS[1:3]:
        fam = ex["load"](name)["families"][0]
        jd = fam["record"]
        check(jd["name"] == "Near" and jd["id"] == identity["id"], "changed graph")
        for entry in fam["rows"]:
            rows.append(analyze(molecule, jd, entry))
        print(name, len(fam["rows"]), "completed", flush=True)
    result = ev["report"]("face-scan", INPUTS, rows=rows, spring=SPRING,
                          rdkit=rdkit.__version__, numpy=np.__version__)
    with dest.open("x", encoding="utf8") as out:
        print(json.dumps(result, separators=(",", ":"), allow_nan=False), file=out)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    options = parser.parse_args()
    try:
        acquire(options.output)
    except (ValueError, RuntimeError, ArithmeticError, OSError, KeyError, MemoryError, TypeError) as error:
        print(json.dumps(dict(status="Refused", code="FCHEM-RUNG-OUT-OF-DOMAIN", reason=str(error),
                              grants=[], admitted=False, next="Check the molecule, curvature and SSD destination.")),
              file=sys.stderr)
        sys.exit(2)

"""Q63–64 acquisition. Free intramolecular response and independent full supported Cartesian solves."""
import argparse
import json
import os
from pathlib import Path
import runpy
import sys

D = Path(__file__).resolve().parent
scan = runpy.run_path(str(D/"pinned_scan.py"))
ev, Chem, AllChem, check = (scan[k] for k in ("ev", "Chem", "AllChem", "check"))
p = ev["model"]("pinned")
import numpy as np
import rdkit


def matrix(ff, xyz, spacing, ends, charges, arms):
    n, u, b = scan["frame"](xyz, ends)
    x = xyz.ravel()
    h, asym = scan["curvature"](ff, x, spacing)
    r = xyz-xyz.mean(axis=0)
    rigid = np.column_stack([v.ravel() for e in np.eye(3) for v in (np.broadcast_to(e, r.shape), np.cross(e, r))])
    basis = np.linalg.qr(rigid, mode="complete")[0]
    z = basis[:, 6:]
    rotation = basis[:, :6]
    internal = z.T@h@z
    lower = np.linalg.eigvalsh(internal)[0]
    check(lower > 0., "unstable internal deformation")
    a = np.zeros((3, len(xyz)))
    for j, group in enumerate(arms):
        a[j, group[:2]] = .5
    c = np.kron(a, np.eye(3))
    q = np.column_stack([v.reshape(-1, 2) for v in (b, *(row[:, None, None]*u for row in charges))])
    s = np.column_stack((c.T, q))
    internal_ports = z.T@s
    d = internal_ports.T@np.linalg.solve(internal, internal_ports)
    projected = s.T@rotation
    centers = a@r
    target = np.column_stack([np.outer(centers@direction, shift).ravel()
                              for forward in (True, False) for v in u.T
                              for shift, direction in [(n, v) if forward else (v, n)]])
    # Retain reference answers from the full supported Cartesian solve. The replay uses only D and U.
    corrected = z@internal@z.T
    reference = []
    for ratio in (.1, 1., 10., 100.):
        spring = ratio*3.*p["RT"]/100./4.184
        m = corrected+spring*c.T@c
        rhs = np.column_stack((spring*c.T@target, q))
        y = np.linalg.solve(m, rhs)
        effective = s.T@y
        floor = np.linalg.eigvalsh(m)[0]
        imbalance = np.linalg.norm(m@y-rhs)/np.linalg.norm(rhs)
        delta = c@y[:, :4]-target
        work = (z.T@y[:, :4]).T@internal@(z.T@y[:, :4])+spring*delta.T@delta
        reference.append(dict(ratio=ratio, min_eig=floor, imbalance=imbalance, response=effective.tolist(),
                              energy_curvature=work.tolist()))
    return dict(spacing=spacing, asym=asym, min_eig=lower, residual_rigid=np.max(abs(h@rotation)),
                projected=projected.tolist(), relaxed=d.tolist(), target=target.tolist(), reference=reference)


def acquire(dest):
    check(dest.resolve().is_relative_to(Path(os.environ["BUILD_SSD"]).resolve()) and not dest.exists(),
          "use a new SSD output")
    graph = next(g for g in json.loads((D/"junction_identities.json").read_bytes())["molecules"]
                 if g["name"] == "J3")
    record = p["junction"]["read"]()["J3"]
    rows = []
    for row in p["load"]("pins.json")["rows"]:
        if row["name"] != "J3":
            continue
        mol = scan["structures"]["graph"](graph)
        check([a.GetSymbol() for a in mol.GetAtoms()] == record["atoms"], "atom order mismatch")
        conf = Chem.Conformer(mol.GetNumAtoms())
        xyz = np.array(row["xyz_A"])
        for i, pos in enumerate(xyz):
            conf.SetAtomPosition(i, pos.tolist())
        mol.AddConformer(conf, assignId=True)
        props = AllChem.MMFFGetMoleculeProperties(mol, mmffVariant="MMFF94")
        ff = AllChem.MMFFGetMoleculeForceField(mol, props)
        ff.Initialize()
        grad = max(abs(scan["gradient"](ff, xyz)))
        check(grad < 1.e-7, "stationary geometry changed")
        grid = [matrix(ff, xyz, h, record["ends"], np.array(record["charges_e"]), row["arms"])
                for h in (2.e-4, 1.e-4)]
        rows.append(dict(seed=row["seed"], grad=grad, grid=grid))
    result = ev["report"]("support-scan", ["SUPPORT_FORECAST.md", "pins.json", "junctions.json",
                                         "junction_identities.json"], rows=rows, numpy=np.__version__,
                          rdkit=rdkit.__version__)
    with dest.open("x", encoding="utf8") as output:
        print(json.dumps(result, allow_nan=False, separators=(",", ":")), file=output)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    try:
        acquire(args.output)
    except (OSError, RuntimeError, MemoryError, KeyError, ValueError, ArithmeticError) as error:
        print(json.dumps(dict(status="Refused", code="FCHEM-RUNG-OUT-OF-DOMAIN", reason=str(error),
                              grants=[], admitted=False, next="Check the molecular minimum and contact coordinates.")),
              file=sys.stderr)
        sys.exit(2)

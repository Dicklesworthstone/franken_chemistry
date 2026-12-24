"""Q61–62 acquisition. Field and torque response with selected acrylate carbons fixed."""
import argparse
import json
import os
from pathlib import Path
import runpy
import sys

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
junction = ev["model"]("junction")
inv, check = junction["inv"], junction["check"]
structures = ev["model"]("structures")

import numpy as np
import rdkit
from rdkit import Chem
from rdkit.Chem import AllChem

NAMES = (*inv["NAMES"][:-1], "J2", "J3")
SOURCES = ["PIN_FORECAST.md", "mesogens.json", "mesogen_identities.json", "junctions.json",
           "junction_identities.json"]
PATTERN = Chem.MolFromSmarts("[CH2]=[CH]-[C](=O)-[O]")


def frame(x, ends):
    i, j = ends
    v = x[j]-x[i]
    length = np.linalg.norm(v)
    check(length > 9., "short core")
    n = v/length
    a = np.cross(n, np.eye(3)[np.argmin(abs(n))])
    a /= np.linalg.norm(a)
    u = np.column_stack((a, np.cross(n, a)))
    b = np.zeros((*x.shape, 2))
    b[j], b[i] = u/length, -u/length
    return n, u, b


def gradient(ff, x):
    xyz = tuple(x.ravel().tolist())
    ff.CalcEnergy(xyz)
    return np.array(ff.CalcGrad(xyz))


def curvature(ff, x, h):
    displaced = np.eye(x.size)*h
    a = np.array([(gradient(ff, x+d)-gradient(ff, x-d))/(2*h) for d in displaced])
    return (a+a.T)*.5, np.max(abs(a-a.T))


def equilibrium(ff, xyz):
    """Drive the actual gradient down, excluding the six rigid motions at each Newton step."""
    x = xyz.ravel()
    log = []
    for _ in range(9):
        g = gradient(ff, x)
        energy = ff.CalcEnergy(tuple(x.tolist()))
        log.append(dict(max_grad=max(abs(g)), energy=energy))
        if log[-1]["max_grad"] < 5.e-9:
            break
        r = x.reshape(-1, 3)
        r = r-r.mean(axis=0)
        rigid = np.column_stack([v.ravel() for u in np.eye(3)
                                 for v in (np.broadcast_to(u, r.shape), np.cross(u, r))])
        z = np.linalg.qr(rigid, mode="complete")[0][:, 6:]
        a = z.T@curvature(ff, x, 1.e-4)[0]@z
        log[-1]["least_nonrigid"] = np.linalg.eigvalsh(a)[0]
        if log[-1]["least_nonrigid"] <= 0.:
            break
        step = z@np.linalg.solve(a, -z.T@g)
        check(max(abs(step)) < .05, "would leave the selected minimum")
        x = x+step
    return x.reshape(-1, 3), log


def independent(ff, x, ends, basis, charges, hess, free, v, reference):
    """Direct finite-energy, field-work and actual angle tests in all six solved directions."""
    i, j = ends
    mode = np.zeros(x.size)
    tests = []
    for k in range(6):
        scale = 2.e-4/max(abs(v[:, k]))
        mode[free] = v[:, k]*scale
        def observe(pos):
            e = ff.CalcEnergy(tuple(pos.tolist()))
            z = pos.reshape(-1, 3)
            axis = z[j]-z[i]
            theta = axis/np.linalg.norm(axis)@basis
            return e, np.r_[theta, (charges@z@basis).ravel()]
        plus, a = observe(x+mode)
        minus, b = observe(x-mode)
        # Signed change in core direction and actual dipoles along two laboratory axes.
        slope = (a-b)*.5
        linear = scale*reference[:, k]
        d2 = plus+minus-2*ff.CalcEnergy(tuple(x.tolist()))
        budget = mode@hess@mode
        tests.append([scale, d2, budget, linear[k]*scale, np.linalg.norm(slope-linear)/np.linalg.norm(linear),
                      abs(slope[k]/linear[k]-1)])
    return np.asarray(tests)


def project(ff, x, ends, u, q, s, hess, grad, held):
    free = np.repeat(~np.isin(np.arange(x.size//3), held), 3)
    a = hess[np.ix_(free, free)]
    l, r = np.linalg.eigvalsh(a)[[0, -1]]
    out = dict(held=list(held), min_eig=l, max_eig=r)
    if l <= 0.:
        return out
    v = np.linalg.solve(a, s[free])
    m = s[free].T@v
    tests = independent(ff, x, ends, u, q, hess, free, v, m)
    return dict(**out, transfer=m.tolist(), newton_max_A=max(abs(np.linalg.solve(a, grad[free]))),
                error=np.linalg.norm(a@v-s[free])/np.linalg.norm(s[free]), tests=tests.tolist())


def acquire_minimum(g, row, batch):
    mol = structures["graph"](g)
    check([a.GetSymbol() for a in mol.GetAtoms()] == row["atoms"], "atom order mismatch")
    conf = Chem.Conformer(mol.GetNumAtoms())
    for i, xyz in enumerate(batch["xyz_A"]):
        conf.SetAtomPosition(i, xyz)
    mol.AddConformer(conf, assignId=True)
    props = AllChem.MMFFGetMoleculeProperties(mol, mmffVariant="MMFF94")
    q = np.asarray(row["charges_e"])
    check(np.max(abs(q[0]-[props.GetMMFFPartialCharge(i) for i in range(mol.GetNumAtoms())])) < 1.e-7,
          "different charge convention")
    ff = AllChem.MMFFGetMoleculeForceField(mol, props)
    ff.Initialize()
    initial = ff.CalcEnergy()
    code = ff.Minimize(maxIts=3000, forceTol=1.e-7, energyTol=1.e-12)
    reported = ff.CalcEnergy()
    xyz, log = equilibrium(ff, mol.GetConformer().GetPositions())
    energy = ff.CalcEnergy(tuple(xyz.ravel().tolist()))
    step = np.max(np.linalg.norm(xyz-np.asarray(batch["xyz_A"]), axis=1))
    x = xyz.ravel()
    ends = row["ends"]
    n, u, b = frame(xyz, ends)
    axial = q@xyz@n
    s = np.column_stack([a.reshape(-1, 2) for a in (b, *(c[:, None, None]*u for c in q))])
    arms = [list(t[:3]) for t in mol.GetSubstructMatches(PATTERN)]
    groups = [sum(arms, [])] + (arms if len(arms) > 1 else [])
    grad = gradient(ff, x)
    grid = []
    for h in (2.e-4, 1.e-4):
        hess, asym = curvature(ff, x, h)
        modes = [project(ff, x, ends, u, q, s, hess, grad, held) for held in groups]
        grid.append(dict(h_A=h, asym=asym, cases=modes))
    return dict(name=g["name"], seed=batch["seed"], conformer=batch["lowest"], initial=initial, energy=energy,
                tightened=code, reported=reported, refinement=log, step_A=step, max_grad=max(abs(grad)),
                xyz_A=xyz.tolist(), axial_eA=axial.tolist(),
                arms=arms, grid=grid)


def acquire(dest):
    check(dest.resolve().is_relative_to(Path(os.environ["BUILD_SSD"]).resolve()) and not dest.exists(),
          "use a new SSD output")
    graphs = {g["name"]: g for f in SOURCES if f.endswith("_identities.json")
              for g in json.loads((D/f).read_bytes())["molecules"]}
    records = inv["read"]() | junction["read"]()
    results = []
    for name in NAMES:
        row = records[name]
        inv["inspect"](row)
        for batch in row["batches"]:
            r = acquire_minimum(graphs[name], row, batch)
            print(name, r["seed"], r["tightened"], r["max_grad"], r["step_A"],
                  r["grid"][1]["asym"], [a["min_eig"] for a in r["grid"][1]["cases"]], flush=True)
            results.append(r)
    result = ev["report"]("pins", SOURCES, rdkit=rdkit.__version__, numpy=np.__version__, rows=results)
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
                              grants=[], admitted=False, next="Check graph order, held coordinates and curvature.")),
              file=sys.stderr)
        sys.exit(2)

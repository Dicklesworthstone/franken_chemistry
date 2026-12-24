"""Q117–120. Three equal midpoint springs and an independent solve for six atomic restraints."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import runpy
import sys

import numpy as np
import rdkit

D = Path(__file__).resolve().parent
fs = runpy.run_path(str(D/"face_scan.py"))
ev, scan, check, AllChem = (fs[k] for k in ("ev", "scan", "check", "AllChem"))
load = fs["ex"]["load"]
mes = ev["model"]("mesogens")
K = fs["SPRING"]
SEEDS = (327673, 393241)
INPUTS = ["TRIPOD_FORECAST.md", "tripod_identities.json", "isomer_identities.json", "isomer_scan.json",
          "cap_scan.json", "face_scan.json", "caps.json"]


def links(mol, name, ends):
    # Pick only terminal two-carbon bonds on the three legs, in the same order for all systems.
    groups = []
    for atom in mol.GetAtoms():
        if atom.GetAtomicNum() != 6 or atom.GetIsAromatic():
            continue
        neighbors = [x for x in atom.GetNeighbors() if x.GetAtomicNum() > 1]
        if len(neighbors) == 1 and neighbors[0].GetAtomicNum() == 6:
            groups.append([atom.GetIdx(), neighbors[0].GetIdx()])
    idx = ends[1]
    root = [x.GetIdx() for x in mol.GetAtomWithIdx(idx).GetNeighbors() if not x.GetIsAromatic()]
    order = 3 if name in ("C3", "A3") else 1 if name == "A1" else 2
    check(len(groups) == 3 and len(root) == 1 and len(set(sum(groups, []))) == 6 and
          all(mol.GetBondBetweenAtoms(*pair).GetBondTypeAsDouble() == order for pair in groups),
          "wrong branch or terminal carbon order")
    return groups, root[0]


def solve(ff, xyz, output, step):
    raw, asym = scan["curvature"](ff, xyz.ravel(), step)
    x = xyz-xyz.mean(axis=0)
    rigid = np.column_stack([v.ravel() for e in np.eye(3) for v in (np.broadcast_to(e, x.shape), np.cross(e, x))])
    z = np.linalg.qr(rigid, mode="complete")[0][:, 6:]
    r = z.T@raw@z
    minimum = np.linalg.eigvalsh(r)[0]
    check(minimum > 0. and asym < .001, "unresolved internal curvature")
    molecular = z@r@z.T
    c, d = output[:9], output[-9:]
    h0 = molecular+K*c.T@c
    state = np.linalg.solve(h0, output.T)
    h = output@state
    # Independently assemble a spring of half strength on each atom. d is a full difference.
    sites = np.vstack((c+.5*d, c-.5*d))
    h1 = molecular+.5*K*sites.T@sites
    ref = np.linalg.solve(h1, output.T)
    full = output@ref
    stepdown = h[:, -9:]@np.linalg.solve(np.eye(9)*(4./K)+h[-9:, -9:], h[-9:])
    difference = np.max(abs(full-h+stepdown))
    residual = max(np.max(abs(m@s-output.T)) for m, s in ((h0, state), (h1, ref)))
    lower = min(np.linalg.eigvalsh(t)[0] for t in (h0, h1))
    check(difference < 1.e-7 and residual < 1.e-8 and lower > 1.e-9 and np.max(abs(h-h.T)) < 1.e-7,
          "split bond solve unresolved")
    return dict(step=step, minimum=minimum, asym=asym, difference=difference, residual=residual, lower=lower,
                h=(.5*(h+h.T))[np.triu_indices(26)].tolist())


def sample(mol, jd, groups, xyz):
    ff, xyz, residual, owner = fs["field_free"](mol, {"geometry": xyz}, jd)
    c = fs["jacobian"](xyz, jd["ends"], np.array(jd["charges_e"]), groups)
    d = np.zeros((3, len(xyz)))
    for i, (u, v) in enumerate(groups):
        d[i, u], d[i, v] = 1., -1.
    output = np.vstack((c, np.kron(d, np.eye(3))))
    return dict(**residual, energy=ff.CalcEnergy(tuple(xyz.ravel().tolist())), xyz=xyz.tolist(),
                grids=[solve(ff, xyz, output, step) for step in (2.e-4, 1.e-4)])


def new(identity):
    jd = mes["prepare"](identity, batch_seeds=())
    mol = scan["structures"]["graph"](identity)
    groups, root = links(mol, jd["name"], jd["ends"])
    q = np.array(jd["charges_e"])
    out = []
    for seed in SEEDS:
        batch = mes["batch"](mol, jd["ends"], q, seed)
        for item in batch["outcomes"]:
            i = item["index"]
            row = dict(seed=seed, index=i, code=item["code"], initial=item.get("E_kcal_mol"))
            try:
                check(item["code"] == 0, "MMFF94 minimization failed")
                props = AllChem.MMFFGetMoleculeProperties(mol, mmffVariant="MMFF94")
                ff = AllChem.MMFFGetMoleculeForceField(mol, props, confId=i)
                ff.Initialize()
                check(abs(ff.CalcEnergy()-row["initial"]) < .0001, "different geometry")
                ff.Minimize(maxIts=3000, forceTol=1.e-7, energyTol=1.e-12)
                xyz, _ = scan["equilibrium"](ff, mol.GetConformer(i).GetPositions())
                row.update(sample(mol, jd, groups, xyz))
                check(abs(row["energy"]-row["initial"]) < .0001, "changed stationary point")
            except (ValueError, ArithmeticError, np.linalg.LinAlgError) as error:
                row["failure"] = dict(code="FCHEM-RUNG-OUT-OF-DOMAIN", reason=str(error),
                                      next="Check the stationary point, atom order and support eigenvalues.")
            out.append(row)
        print(jd["name"], seed, len(out), "attempted,", sum("failure" in t for t in out), "unresolved", flush=True)
    return dict(record=jd, arms=groups, root=root, rows=out)


def control():
    identity = json.loads((D/"isomer_identities.json").read_bytes())["molecules"][0]
    mol = scan["structures"]["graph"](identity)
    out = []
    for source in ("isomer_scan", "cap_scan"):
        fam = load(source+".json")["families"][0]
        jd = fam["record"]
        groups, root = links(mol, jd["name"], jd["ends"])
        check(jd["id"] == identity["id"], "different Near geometry")
        for trial in fam["rows"]:
            start = trial["minimum"]
            check(groups == [a[:2] for a in start["arms"]], "wrong Near atom indices")
            row = sample(mol, jd, groups, start["geometry"])
            out.append(dict(seed=trial["seed"], index=trial["trial"]["index"], **row))
    print("Near", len(out), "previous attempts", flush=True)
    return dict(record=jd, arms=groups, root=root, rows=out)


def acquire(dest):
    check(dest.resolve().is_relative_to(Path(os.environ["BUILD_SSD"]).resolve()) and not dest.exists(),
          "use a new SSD output")
    controls = control()
    identities = json.loads((D/INPUTS[1]).read_bytes())["molecules"]
    families = [new(i) for i in identities]
    with mes["native"]["CLI"].open("rb") as f:
        binary = hashlib.file_digest(f, "sha256").hexdigest()
    result = ev["report"]("tripod-scan", INPUTS, control=controls, families=families, spring=K,
                          executable_sha256=binary, rdkit=rdkit.__version__, numpy=np.__version__)
    with dest.open("x", encoding="utf8") as out:
        print(json.dumps(result, separators=(",", ":"), allow_nan=False), file=out)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    try:
        acquire(args.output)
    except (ValueError, OSError, RuntimeError, ArithmeticError, KeyError, MemoryError, TypeError) as error:
        print(json.dumps(dict(status="Refused", code="FCHEM-RUNG-OUT-OF-DOMAIN", reason=str(error),
                              grants=[], admitted=False, next="Check graph, force constants and SSD path.")),
              file=sys.stderr)
        sys.exit(2)

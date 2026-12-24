"""Q184–185. Follow the unstable cells, then reverse the second site of each doubled CN cell."""
from pathlib import Path
import json
import runpy
import sys

import numpy as np
from scipy.optimize import linear_sum_assignment, minimize
from scipy.spatial.distance import cdist

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
fc = ev["model"]("free_crystal")
nh = fc["wv"]["nh"]
cr, st, pr, ps, check, SIZES, MODELS, I = (fc[k] for k in ("cr", "st", "pr", "ps", "check", "SIZES", "MODELS", "I"))
INPUTS = [*fc["INPUTS"], "free_cell.json", "DOMAINS_CN_FORECAST.md"]


def free(item, root, code, charge, size):
    return pr["system"](item, root, st["array"](root, code), "buffered", charge, size, hold=0.)


def anchored(code, charge):
    row = next(t for t in cr["load"]("free_cell.json")["Q181"]["rows"]
               if (t["code"], t["model"]) == (code, MODELS[charge]))
    return row["fine"]["free"]


def a_cell(item, root, charge, size):
    sys0 = free(item, root, "A43", charge, size)
    return fc["place"](sys0, np.array(anchored("A43", charge)["cell"]))


def refusal(error):
    return dict(code="FCHEM-RUNG-OUT-OF-DOMAIN", reason=str(error),
                next="Resolve the first nonpositive curvature or search bound with a larger family of cells.")


def direction(eigen, u):
    # A symmetry-related doublet has no unique first eigenvector.
    # Project the first appreciably coupled component into the whole eigenspace.
    selected = u[:, eigen-eigen[0] < 1.e-5]
    p = selected@selected.T
    j = np.flatnonzero(np.diag(p) > .0025)[0]
    return p[:, j].reshape(3, 3)/np.sqrt(p[j, j]), selected.shape[1]


def follow(item, root, code, charge):
    sys0 = free(item, root, code, charge, SIZES[1])
    def fun(u):
        y, g = fc["value"](sys0, I+u.reshape(3, 3))
        return y, g.ravel()
    step = minimize(fun, np.zeros(9), method="BFGS", jac=True, options={
        "hess_inv0": np.eye(9)*.00035, "maxiter": 120, "gtol": 3.e-6})
    saddle = fc["place"](sys0, sys0["cell"]@(I+step.x.reshape(3, 3)).T)
    value, g = fc["value"](saddle, I)
    h, err = fc["curvature"](saddle, 1.e-5)
    eigen, u = np.linalg.eigh(h)
    vector, rank = direction(eigen, u)
    check(np.max(abs(g)) < 1.e-4 and eigen[0] < -1.e-6 and
          np.linalg.norm(h@vector.ravel()-eigen[0]*vector.ravel()) < 1.e-5,
          "cannot identify the original saddle mode")
    branches = []
    for sign in (-1, 1):
        trial = fc["place"](saddle, saddle["cell"]@(I+sign*.02*vector).T)
        y, _ = fc["value"](trial, I)
        row = dict(sign=sign, change=y-value)
        try:
            solution, _, _, data = fc["uniform_search"](trial)
            data.update(contact=cr["nearest"](solution["x"], root["body"]["radii"], solution["cell"]),
                        relative=data["final"]-anchored("A43", charge)["final"], loss=value-data["final"])
            row["minimum"] = data
        except (ValueError, ArithmeticError, np.linalg.LinAlgError) as error:
            row["failure"] = refusal(error)
        branches.append(row)
    return dict(code=code, model=MODELS[charge], energy=value, iterations=step.nit, cell=saddle["cell"].tolist(),
                residual=np.max(abs(g)), curvature=eigen.tolist(), asymmetry=err, vector=vector.tolist(),
                multiplicity=rank, branches=branches)


def inversion(item, root):
    record = item["family"]["record"]
    ids = json.loads((D/"axial_identities.json").read_bytes())
    check(ids["schema"] == "quiet.identities.v1" and ids["admitted"] is False and ids["grants"] == [],
          "unexpected identity source")
    ident = next(m for m in ids["molecules"] if m["name"] == record["name"])
    elements = np.array(record["atoms"])
    x = root["body"]["xyz"]
    x = x-x.mean(axis=0)
    # Estimate the C_s plane through the nitrile and one arm. Reflected relabeling
    # followed by inversion is a proper rotation. Refine using orthogonal Procrustes.
    check(np.sum(elements == "N") == 1, "expected one nitrile nitrogen")
    axis = np.cross(x[np.flatnonzero(elements == "N")[0]], x[item["family"]["arms"][0][0]])
    axis /= np.linalg.norm(axis)
    initial = 2.*np.outer(axis, axis)-I
    cost = cdist(x@initial.T, -x)
    cost[elements[:, None] != elements] = 1.e6
    _, p = linear_sum_assignment(cost)
    u, _, vh = np.linalg.svd(-x.T@x[p])
    transform = u@vh
    deviation = np.linalg.norm(x@transform+x[p], axis=1)
    n = len(ident["atoms"])
    bonds = np.zeros((len(x), len(x)), dtype=int)
    for b in ident["bonds"]:
        bonds[b["a"], b["b"]] = bonds[b["b"], b["a"]] = b["o"]
    attach = cdist(x[n:], x[:n])
    close = attach < 1.25
    bonds[n:, :n], bonds[:n, n:] = close, close.T
    check((close.sum(axis=1) == 1).all() and (close.sum(axis=0) == [z["h"] for z in ident["atoms"]]).all()
          and list(elements[:n]) == [z["el"] for z in ident["atoms"]] and (elements[n:] == "H").all(),
          "molecular graph did not match")
    check(np.array_equal(bonds[np.ix_(p, p)], bonds) and (elements[p] == elements).all()
          and np.linalg.det(transform) > .999999 and np.max(abs(root["charge"][:, p]-root["charge"])) < 1.e-9,
          "no graph-preserving inverse")
    return dict(permutation=p.tolist(), rotation=transform.T.tolist(), maximum=np.max(deviation),
                rms=np.sqrt(np.mean(deviation**2)), charge_error=np.max(abs(root["charge"][:, p]-root["charge"])),
                bonds=np.count_nonzero(bonds)//2)


def repeat(model, key):
    power = np.rint(2.*pr["ZONES"][key]).astype(int)
    check(power.any(), "cannot alternate across the origin")
    pivot = np.flatnonzero(power)[0]
    basis = np.eye(3, dtype=int)
    basis[:, pivot] -= power
    basis[pivot, pivot] = 2
    check(round(np.linalg.det(basis)) == 2 and not (basis@power % 2).any(), "not a parity cell")
    return basis@model["cell"], model["cell"][pivot].copy(), power


def geometry(model, offset, sign=-1):
    x = model["x"]-model["x"].mean(axis=0)
    return np.stack((x, offset+sign*x))


def direct(model, xyz, cell):
    electro = pr["ew"]["periodic"](xyz, np.array([model["q"]]*2), cell, .30, 6.3)
    van = nh["mechanical"](xyz, cell, model)
    return dict(electrical=electro["conducting"], dispersion=van, total=van+electro["conducting"],
                moment=np.linalg.norm(electro["cell_moment_eA"]))


def contact(xyz, radii, cell):
    # Each same-sublattice nearest contact bounds the cross search.
    reference = cr["nearest"](xyz[0], radii, cell)
    ratio = reference["ratio"]
    reach = 2.*radii.max()*ratio+np.linalg.norm(np.ptp(np.vstack(xyz), axis=0))
    offsets = ps["images"](cell, reach)
    scale = radii[:, None]+radii
    for shift in np.vstack((np.zeros(3), offsets, -offsets)):
        ratio = min(ratio, np.min(cdist(xyz[0], xyz[1]+shift)/scale))
    return ratio


def compare(model, root, key):
    cell, offset, power = repeat(model, key)
    initial = pr["evaluate"](model, fc["ZERO"])["y"]
    same = direct(model, geometry(model, offset, 1), cell)
    inverted = geometry(model, offset)
    reverse = direct(model, inverted, cell)
    check(abs(initial-same["total"]) < 1.e-7 and reverse["moment"] < 1.e-8, "inconsistent doubled geometry")
    return dict(key=key, power=power.tolist(), same=same, error=abs(initial-same["total"]),
                inverted=reverse, cost=reverse["total"]-initial, contact=contact(inverted, root["body"]["radii"], cell),
                model=MODELS[model["charge"]])


def study():
    item = cr["fill"]["selected"]()
    root = st["build"](item)
    rows = [follow(item, root, code, k) for code in ("B81", "B80") for k in (0, 1)]
    minima = [b["minimum"] for t in rows for b in t["branches"] if "minimum" in b]
    a = dict(negative=all(t["curvature"][0] < -1. for t in rows),
             descent=all(b["change"] < 0. for t in rows for b in t["branches"]), successes=len(minima) >= 6,
             different=any(abs(m["relative"]) > .01 for m in minima), change=any(m["loss"] > .5 for m in minima))
    inv = inversion(item, root)
    check(inv["maximum"] < .001, "inverse is not a rigid orientation within the matching tolerance")
    tests, best = [], []
    for k in (0, 1):
        model = a_cell(item, root, k, SIZES[1])
        trials = [compare(model, root, j) for j in range(1, 8)]
        tests.extend(trials)
        best.append(min(trials, key=lambda t: t["cost"])["key"])
    b = dict(geometry=inv["maximum"] < .001, large=any(t["cost"] > 10. for t in tests),
             raised=all(t["cost"] >= 0. for t in tests), short=any(t["contact"] < .8 for t in tests),
             same=best[0] == best[1])
    return ev["report"]("inversion", INPUTS, Q184=dict(score=a, rows=rows), Q185=dict(score=b, inverse=inv, rows=tests))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "inversion.json"))

"""Matched 15-coordinate, zero-pressure searches for two identical CN molecules in arbitrary orientations."""
import argparse
from concurrent.futures import ProcessPoolExecutor
from functools import lru_cache
from itertools import product
import json
import os
from pathlib import Path
import runpy
import sys
from time import monotonic

import numpy as np
from scipy.spatial.transform import Rotation

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
db = ev["model"]("doubled")
iv, check, pr, ps, fc, cr, st, MODELS, SIZES = (db[k] for k in ("iv", "check", "pr", "ps", "fc", "cr", "st", "MODELS", "SIZES"))
INPUTS = [*db["INPUTS"], "competition.json", "FAIR_FORECAST.md"]
I = np.eye(3)
SLIDE, SPIN = db["STEP"], 2.
MOTION = .14*np.array([1., 2., -2.])/3.
TILT = .17*np.array([2., -1., 2.])/3.
ZERO = np.zeros(15)
LAWS = ("buffered", "lj")
PLAN = tuple(product(LAWS, (0, 1), range(1, 10), (1, -1)))


@lru_cache(maxsize=1)
def inputs():
    item = cr["fill"]["selected"]()
    return item, st["build"](item)


@lru_cache(maxsize=4)
def factory(law, charge):
    item, root = inputs()
    original = pr["system"](item, root, st["array"](root, "A43"), law, charge, SIZES[1], hold=0.)
    return fc["place"](original, np.array(iv["anchored"]("A43", charge)["cell"]))


def seed(model, key):
    if key < 8:
        cell, offset, _ = iv["repeat"](model, key)
        return cell, offset
    check(key in (8, 9), "seed index")
    row = next(t["relaxed"] for t in cr["load"]("competition.json")["Q186"]["rows"]
               if (t["model"], t["key"]) == (MODELS[model["charge"]], (3, 6)[key-8]))
    return np.array(row["cell"]), np.array(row["offset"])


def rotation_gradient(w):
    """SO(3) left Jacobian: a change in rotation vector gives a small extrinsic turn."""
    theta = np.linalg.norm(w)
    k = np.cross(w, I).T
    if theta < 1.e-4:
        return I+(.5-theta**2/24.)*k+(1./6.-theta**2/120.)*(k@k)
    return I+(1.-np.cos(theta))/theta**2*k+(theta-np.sin(theta))/theta**3*(k@k)


def positions(model, sign, offset, rotation):
    x = model["x"]-model["x"].mean(axis=0)
    return np.stack((x, offset+sign*x@rotation.T))


def potential(model, cell, offset, sign, rotation):
    basis = db["reduce_basis"](cell)
    x = positions(model, sign, offset, rotation)
    a, b = x[0], x[1]-offset
    check(np.linalg.norm(offset) < 30., "offset outside search")
    extent = model["cutoff"]+2.*np.max(np.linalg.norm(a, axis=1))
    grid = ps["images"](basis, extent)
    ya, ta, a1, a2 = db["real"](model, a, a, grid)
    yb, tb, b1, b2 = db["real"](model, b, b, grid)
    all_images = ps["images"](basis, extent+np.linalg.norm(offset))
    shifts = np.vstack((np.zeros(3), all_images, -all_images))
    full = shifts[np.sum((shifts+offset)**2, axis=1) <= extent**2+1.e-7]
    yc, tc, a3, b3 = db["real"](model, a, x[1], full)
    el, virial, rec = db["reciprocal"](model, basis, x)
    stress = .5*(ta+tb+tc)+virial
    ga, gb = .5*(a1+a2+a3)+rec[0], .5*(b1+b2+b3)+rec[1]
    torque_a, torque_b = np.cross(a, ga).sum(axis=0), np.cross(b, gb).sum(axis=0)
    force = np.sum(gb, axis=0)
    balance = np.cross(offset, force)+torque_a+torque_b+fc["TURN"].T@stress.ravel()
    y = .5*(ya+yb+yc)+el
    err = max(np.max(abs(ga.sum(axis=0)+force)), np.max(abs(balance)))
    check(err < 1.e-7*max(1., abs(y)), "torque imbalance")
    return y, stress, force, torque_b


def pose(initial, v):
    cell, offset, rot = initial
    return (cell@(I+v[:9].reshape(3, 3)).T, offset+SLIDE*v[9:12],
            Rotation.from_rotvec(SPIN*v[12:]).as_matrix()@rot)


def value(model, initial, sign, v):
    cell, offset, rotation = pose(initial, v)
    y, t, g, torque = potential(model, cell, offset, sign, rotation)
    f = I+v[:9].reshape(3, 3)
    grad = np.r_[(t@np.linalg.inv(f).T).ravel(), SLIDE*g, SPIN*rotation_gradient(SPIN*v[12:]).T@torque]
    return y, grad


def curvature(model, state, sign, h):
    matrix = np.empty((15, 15))
    for j, unit in enumerate(np.eye(15)):
        a, b = (value(model, state, sign, v*h*unit)[1] for v in (1., -1.))
        matrix[:, j] = (a-b)*(.5/h)
    asymmetry = np.max(abs(matrix-matrix.T))
    check(asymmetry < .01, "asymmetric two-site curvature")
    return .5*(matrix+matrix.T), asymmetry


def search(model, start, sign):
    """Armijo backtracking with finite deformation bounds and BFGS inverse updates."""
    u = ZERO.copy()
    chart = start
    original, g = value(model, chart, sign, u)
    y, count, resets = original, 1, 0
    unit = np.eye(15)
    h = unit*.00035
    history = [y]
    for k in range(300):
        if np.max(abs(g)) < 1.e-6:
            break
        step = -h@g
        step *= min(1., .07/max(1.e-20, np.linalg.norm(step)))
        slope = step@g
        check(slope < 0., "no descent direction")
        for _ in range(26):
            count += 1
            try:
                trial, grad = value(model, chart, sign, u+step)
            except (ValueError, np.linalg.LinAlgError) as error:
                if str(error) not in ("cell outside search", "near-coincident atom pair",
                                      "reciprocal search too large", "offset outside search"):
                    raise
            else:
                if trial <= y+1.e-4*slope+2.e-13*max(1., abs(y)):
                    break
            step *= .5
            slope *= .5
        else:
            raise ValueError("no bounded two-site step")
        delta = grad-g
        denom = step@delta
        if denom > 1.e-15:
            update = unit-np.outer(step, delta)/denom
            h = update@h@update.T+np.outer(step, step)/denom
            h = .5*(h+h.T)
        u, y, g = u+step, trial, grad
        if np.linalg.norm(SPIN*u[12:]) > 2.8:
            chart = pose(chart, u)
            u, h = ZERO.copy(), unit*.00035
            y, g = value(model, chart, sign, u)
            count, resets = count+1, resets+1
        if (k+1) % 10 == 0:
            history.append(y)
    else:
        raise ValueError("two-site iteration bound")
    final = pose(chart, u)
    y, g = value(model, final, sign, ZERO)
    check(y < original and np.max(abs(g)) < 1.e-5, "unresolved equilibrium")
    return final, dict(steps=k, evaluations=count, resets=resets, history=history, initial=original,
                       final=y, residual=np.max(abs(g)))


def record(case):
    law, charge, key, sign = case
    model = factory(law, charge)
    cell, offset = seed(model, key)
    start = cell, offset+MOTION, Rotation.from_rotvec(TILT).as_matrix()
    data = dict(law=law, model=MODELS[charge], seed=key, sign=sign)
    try:
        final, stats = search(model, start, sign)
        b, p, r = final
        h, err = curvature(model, final, sign, 1.e-5)
        h2, err2 = curvature(model, final, sign, .5e-5)
        change = np.max(abs(h-h2))
        eig = np.linalg.eigvalsh(h2)
        check(change < .01 and min(eig[0], np.linalg.eigvalsh(h)[0]) > 1.e-5, "nonpositive or unresolved curvature")
        xyz = positions(model, sign, p, r)
        direct = iv["direct"](model, xyz, db["reduce_basis"](b))
        check(abs(stats["final"]-direct["total"]) < 1.e-7, "two-site independent energy")
        data.update(point=dict(**stats, cell=b.tolist(), offset=p.tolist(), rotation=r.tolist(),
                               curvature=eig.tolist(), asymmetry=max(err, err2), change=change, direct=direct))
    except (ValueError, ArithmeticError, np.linalg.LinAlgError) as error:
        data["failure"] = iv["refusal"](error)
    return data


def acquire(dest, jobs):
    check(dest.resolve().is_relative_to(Path(os.environ["BUILD_SSD"]).resolve()) and not dest.exists(),
          "use a new SSD path")
    start = monotonic()
    header = ev["report"]("fair-scan", INPUTS, numpy=np.__version__, trials=len(PLAN))
    with dest.open("x", encoding="utf8") as out, ProcessPoolExecutor(max_workers=jobs) as pool:
        def emit(t):
            print(json.dumps(ev["replay"]["canonical"](t), allow_nan=False, separators=(",", ":")), file=out, flush=True)
        emit(header)
        for i, t in enumerate(pool.map(record, PLAN), 1):
            emit(t)
            if "failure" in t or i % 6 == 0:
                print(i, t["law"], t["model"], t["seed"], t["sign"], t.get("failure", {}).get("reason", "ok"),
                      round(monotonic()-start, 1), "s", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("-j", type=int, default=1, choices=(1, 2, 3, 4))
    args = parser.parse_args()
    try:
        acquire(args.output, args.j)
    except (KeyError, ValueError, RuntimeError, OSError, ArithmeticError, TypeError, MemoryError) as error:
        print(json.dumps(dict(status="Refused", code="FCHEM-RUNG-OUT-OF-DOMAIN", reason=str(error),
                              next="Check the cell limits, gradients and row identity.", grants=[], admitted=False)),
              file=sys.stderr)
        sys.exit(2)

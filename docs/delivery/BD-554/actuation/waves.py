"""Q172–173. Rigid collective perturbations of CN on successively larger periodic grids."""
from itertools import product
from pathlib import Path
import runpy
import sys

import numpy as np

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
nh = ev["model"]("neighborhood")
pr, cr, st, check, ps, SIZES, MODELS = (nh[k] for k in ("pr", "cr", "st", "check", "ps", "SIZES", "MODELS"))
INPUTS = [*pr["INPUTS"], "neighborhood.json", "WAVES_FORECAST.md"]
BLOCKS = (2, 4, 6, 8)


def reload(item, root, row):
    code = row["code"]
    system = pr["system"](item, root, st["array"](root, code), row["law"], MODELS.index(row["model"]), SIZES[1])
    stored = row["fine"]
    pose = np.array(stored["turn"]), np.array(stored["translation"])
    point = pr["evaluate"](system, pose)
    check(abs(point["y"]-stored["energy"]) < 1.e-7 and np.linalg.norm(point["g"]) < 1.e-6,
          "lost equilibrium in new wave test")
    return system, pose, point, pr["parts"](system, point)


def blocks(indices, matrices, gap, jac):
    i, j = gap["pair"]
    delta = np.array(gap["vector"])
    axis = delta/np.linalg.norm(delta)
    inverse = np.linalg.inv(matrices)
    n = len(matrices)
    single = inverse.mean(axis=0)
    adjacent = np.einsum("n,nij->ij", np.exp(-2.j*np.pi*(indices@gap["image"])), inverse)/n
    check(max(np.max(abs(t.imag)) for t in (single, adjacent)) < 1.e-7, "nonreal spatial covariance")
    a, b = jac[[i, j]]
    contact = a@single.real@a.T+b@single.real@b.T
    cross = a@adjacent.real@b.T
    relative = contact-cross-cross.T
    check(min(np.linalg.eigvalsh(relative)) > 0., "zero pair variance")
    sphere = cr["sphere"](delta, gap["radius"], relative, 96)
    return dict(width_A=np.sqrt(axis@relative@axis), unshared_A=np.sqrt(axis@contact@axis), sphere=sphere,
                turn=np.sqrt(np.linalg.eigvalsh(single.real[3:, 3:])[-1])/pr["SCALE"])


def matrix_grid(sys0, point, packed, size, cache):
    indices = np.indices([size]*3).reshape(3, -1).T
    reduced = np.where(indices > size//2, indices-size, indices)
    values = []
    for row in reduced:
        key = tuple((24//size)*row)
        reverse = tuple((-k if k != 12 else 12) for k in key)
        if key not in cache:
            a = pr["wave"](sys0, point, packed, row/size)
            cache[key] = a
            if key == reverse:
                check(np.max(abs(a.imag)) < 1.e-7, "zone-edge asymmetry")
            else:
                cache[reverse] = a.conj()
        values.append(cache[key])
    return reduced/size, np.array(values)


def calculate(item, root, row):
    sys0, _, point, packed = reload(item, root, row)
    gap = row["fine"]["contact"]
    cache, trials = {}, []
    for size in BLOCKS:
        indices, h = matrix_grid(sys0, point, packed, size, cache)
        eigen = np.linalg.eigvalsh(h)[:, 0]
        pos = int(np.argmin(eigen))
        low = eigen[pos]
        check(abs(low) > 1.e-6, "unresolved minimum")
        direct = pr["wave"](sys0, point, packed, -indices[pos])
        check(np.max(abs(direct-h[pos].conj())) < 1.e-7, "conjugate wave does not invert")
        interior = np.all(abs(indices) < .5, axis=1)
        trial = dict(n=size, minimum=low, index=indices[pos].tolist(), negative=np.sum(eigen < 0.),
                     inner=min(eigen[interior]))
        if low > 0.:
            trial["thermal"] = blocks(indices, h, gap, point["jac"])
        else:
            trial["failure"] = dict(code="FCHEM-RUNG-OUT-OF-DOMAIN", reason="negative periodic mode",
                                    next="Release the unstable spatial mode before estimating a thermal covariance.")
        trials.append(trial)
        if size == 2:
            check(np.allclose(eigen, row["fine"]["lowest"], rtol=1.e-6, atol=1.e-7),
                  "two-cell eigenvalues changed")
            if low > 0.:
                check(abs(trial["thermal"]["width_A"]-row["fine"]["thermal"]["width_A"]) < 1.e-7,
                      "two-cell covariance changed")
    return dict(code=row["code"], model=row["model"], law=row["law"], grids=trials,
                stable=min(t["minimum"] for t in trials) > 0.)


def study():
    item = cr["fill"]["selected"]()
    root = st["build"](item)
    rows = [calculate(item, root, row) for row in cr["load"]("neighborhood.json")["Q168"]["rows"]]
    stable = [t for t in rows if t["stable"]]
    thermal = [[z["thermal"] for z in v["grids"]] for v in stable]
    modes = dict(new=any(t["grids"][0]["minimum"] > 0. and not t["stable"] for t in rows),
                 buffered=sum(x["law"] == "buffered" for x in stable) >= 6,
                 simple=not any(x["law"] == "lj" for x in stable),
                 dispersion=any(x["grids"][0]["minimum"]-x["grids"][-1]["minimum"] > 1. for x in rows),
                 inside=any(t["grids"][-1]["inner"] < 0. for t in rows))
    keep = bool(thermal)
    width = dict(change=any(abs(t[-1]["width_A"]/t[0]["width_A"]-1.) > .1 for t in thermal),
                 converged=keep and all(abs(t[-1]["width_A"]/t[-2]["width_A"]-1.) < .05 for t in thermal),
                 small=any(t[-1]["width_A"] < .20 for t in thermal),
                 contact=keep and all(t[-1]["sphere"] > .2 for t in thermal),
                 correlated=keep and all(t[-1]["width_A"] < t[-1]["unshared_A"] for t in thermal))
    return ev["report"]("waves", INPUTS, Q172=dict(score=modes, cases=rows), Q173=dict(score=width))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "waves.json"))

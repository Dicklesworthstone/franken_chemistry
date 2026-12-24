"""Zero-pressure, one-molecule crystal cells. Matrices deform row lattice vectors as A -> A Fᵀ."""
from pathlib import Path
import runpy

import numpy as np
from scipy.optimize import minimize

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
wv = ev["model"]("waves")
pr, cr, st, check, ps, SIZES, MODELS = (wv[k] for k in ("pr", "cr", "st", "check", "ps", "SIZES", "MODELS"))
INPUTS = [*wv["INPUTS"], "waves.json", "strain_path.json", "center.json", "FREE_CELL_FORECAST.md"]
I = np.eye(3)
AXIS = np.diag([-1., 0., 1.])
TURN = np.stack([np.cross(a, I).T.ravel() for a in I], axis=1)
ZERO = pr["origin"]()


def place(model, cell):
    volume = np.linalg.det(cell)
    check(160. < volume < 950. and np.linalg.cond(cell) < 9., "cell outside molecular search")
    reach = model["cutoff"]+np.max(np.linalg.norm(model["x"][:, None]-model["x"][None, :], axis=-1))
    offsets = ps["images"](cell, reach)
    indices = np.rint(offsets@np.linalg.inv(cell)).astype(int)
    rec = pr["wavegrid"](cell, *model["size"][2:], pr["ZONES"][0])
    return dict(model, cell=cell, volume=volume, grid=offsets, units=indices, rec=rec)


def virial(sys0, point):
    """Derivative of the per-site energy w.r.t. F at I. Leave molecular coordinates in the body frame."""
    d = point["detail"]
    force = d["f"][:, None]*d["d"]
    real = force.T@sys0["grid"][d["a"]]
    k, w = sys0["rec"]
    norm = np.sum(k*k, axis=1)
    power = abs(point["amp"].sum(axis=1))**2
    alpha = sys0["size"][2]
    log_slope = -2.*(1./norm+.25/alpha**2)
    derivative = (power*log_slope)[:, None]*k-2.*point["weight"].imag@point["x"]
    reciprocal = -(w@power)*I-k.T@(w[:, None]*derivative)
    return real+reciprocal


def torque_error(sys0, pose, point):
    """Rigid rotation of both the lattice and molecule leaves all interactions invariant."""
    moment = pr["SCALE"]*point["g"][3:]
    shift = point["x"]+pose[1]-sys0["x"]
    grip = sys0["idx"]
    forces = (sys0["K"]@shift[grip].ravel()).reshape(-1, 3)
    support = np.sum(np.cross(point["x"][grip], forces), axis=0)
    return np.linalg.norm(moment-support+TURN.T@virial(sys0, point).ravel())


def value(sys0, f):
    deformed = place(sys0, sys0["cell"]@f.T)
    point = pr["evaluate"](deformed, ZERO)
    grad = virial(deformed, point)@np.linalg.inv(f).T
    return point["y"], grad


def curvature(sys0, h):
    matrix = np.empty((9, 9))
    for i, e in enumerate(np.eye(9).reshape(9, 3, 3)):
        plus, minus = (value(sys0, I+sign*h*e)[1] for sign in (1., -1.))
        matrix[:, i] = ((plus-minus)*(.5/h)).ravel()
    asym = np.max(abs(matrix-matrix.T))
    check(asym < .01, "asymmetric lattice curvature")
    return (matrix+matrix.T)*.5, asym


def uniform_search(sys0):
    """Damped quasi-Newton descent on the nine independent lattice components, then local Newton refinement."""
    check(np.max(abs(sys0["K"])) == 0., "supports must be released before finding the free cell")
    def fun(u):
        y, g = value(sys0, I+u.reshape(3, 3))
        return y, g.ravel()
    init = pr["evaluate"](sys0, ZERO)
    result = minimize(fun, np.zeros(9), method="BFGS", jac=True, options={
        "hess_inv0": np.eye(9)*.00035, "maxiter": 120, "gtol": 3.e-6})
    now = place(sys0, sys0["cell"]@(I+result.x.reshape(3, 3)).T)
    for j in range(8):
        pt = pr["evaluate"](now, ZERO)
        gradient = virial(now, pt)
        h, err = curvature(now, 1.e-5)
        least = np.linalg.eigvalsh(h)[0]
        check(least > 1.e-5, "nonpositive homogeneous cell curvature")
        if np.max(abs(gradient)) < 5.e-7:
            break
        delta = np.linalg.solve(h, gradient.ravel()).reshape(3, 3)
        check(np.linalg.norm(delta) < .02, "incomplete initial relaxation")
        now = place(now, now["cell"]@(I-delta).T)
    else:
        raise ValueError("unresolved crystal forces")
    h2, err2 = curvature(now, .5e-5)
    check(np.max(abs(h-h2)) < .01 and np.linalg.eigvalsh(h2)[0] > 1.e-5
          and pt["y"] <= init["y"]+1.e-7 and torque_error(now, ZERO, pt) < 1.e-7, "unstable final cell")
    relative = np.linalg.solve(sys0["cell"], now["cell"]).T
    return now, pt, h2, dict(original=init["y"], final=pt["y"], decrease=init["y"]-pt["y"],
                             initial_volume=sys0["volume"], volume=now["volume"], cell=now["cell"].tolist(),
                             residual=np.max(abs(gradient)), torque_error=torque_error(now, ZERO, pt),
                             symmetry=max(err, err2), change=np.max(abs(h-h2)), curvature=np.linalg.eigvalsh(h2).tolist(),
                             stretches=np.linalg.svd(relative, compute_uv=False).tolist(), bfgs=int(result.nit),
                             newton=j, status=int(result.status))


def axial_cost(cell, h, point, model):
    """Local second derivatives per interior volume after relaxing successively larger subspaces."""
    scale = ps["KTA"]/np.linalg.det(cell)
    vec = AXIS.ravel()
    clamped = vec@h@vec
    coupling = TURN.T@h@vec
    spin = TURN.T@h@TURN
    angular = pr["uniform"](model, point)[3:, 3:]*pr["SCALE"]**2
    check(np.max(abs(spin-angular)) < .002, "molecular and cell rotation curvature differ")
    released = clamped-coupling@np.linalg.solve(spin, coupling)
    free = 4./(vec@np.linalg.solve(h, vec))
    check(clamped+1.e-6 >= released >= free-1.e-6 and free > 0., "wrong hierarchy of strain energies")
    tilt = np.rad2deg(np.arccos(np.clip(abs(cell[0, 0])/np.linalg.norm(cell[0]), 0., 1.)))
    return dict(tilt=tilt, fixed=clamped*scale, rotated=released*scale, free=free*scale)


def perturbations(model, point):
    packed = pr["parts"](model, point)
    data, cache = {}, {}
    for size in (2, 4, 6):
        indices, h = wv["matrix_grid"](model, point, packed, size, cache)
        origin = h[0]
        check(np.max(abs(origin[:3])) < 1.e-6, "translation acquired stiffness")
        eigen = np.linalg.eigvalsh(h)[:, 0]
        eigen[0] = np.linalg.eigvalsh(origin[3:, 3:])[0]
        best = np.argmin(eigen)
        check(abs(eigen[best]) > 1.e-6, "unresolved harmonic mode")
        data[str(size)] = dict(minimum=eigen[best], zone=indices[best].tolist(), negative=np.sum(eigen < 0.))
    return data

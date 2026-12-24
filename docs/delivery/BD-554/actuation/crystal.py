"""Q164–165. Is the independent isolated-molecule thermal motion consistent with CN contact geometry?"""
from itertools import product
from pathlib import Path
import runpy
import sys

import numpy as np
from scipy.spatial.distance import cdist
from scipy.special import ndtr, roots_legendre

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
st = ev["model"]("strips")
ax, fill, check, load = (st[k] for k in ("ax", "fill", "check", "load"))
so, fa = ax["so"], ax["fa"]
KT = so["g"]["KT"]
INPUTS = [*st["INPUTS"], "strips.json", "CRYSTAL_FORECAST.md", "crystal_scan.json"]


def basis(root, strip, strain=0.):
    """Rows are generator translations in the body frame. Strain denotes ln(λ)."""
    p, y, z = strip["p"], strip["dy"], strip["dz"]
    check(min(p, y, z) > 0. and abs(strain) < .05, "invalid lattice dimensions")
    a, b = np.asarray(root["phase"])*p/12.
    return np.array([[p, 0., 0.], [a, y, z/2.], [b, 0., z]])*[np.exp(-strain), 1., np.exp(strain)]


def rigid_frame(xyz):
    x = xyz-xyz.mean(axis=0)
    v = np.column_stack([q.ravel() for e in np.eye(3) for q in (np.broadcast_to(e, x.shape), np.cross(e, x))])
    check(np.linalg.matrix_rank(v) == 6, "undefined rotation")
    q = np.linalg.qr(v, mode="complete")[0]
    return q[:, :6], q[:, 6:]


def selected_covariance(item, root):
    raw, row = load("crystal_scan.json"), item["row"]
    jd = item["family"]["record"]
    arms = np.asarray(item["family"]["arms"])
    xyz = np.asarray(raw["xyz"])
    check(raw["schema"] == "quiet.crystal-scan.v1" and raw["inputs"] ==
          {k: ev["sha"](k) for k in ("CRYSTAL_FORECAST.md", "axial_identities.json", "axial_scan.json", "axial.json")}
          and raw["id"] == jd["id"] and raw["seed"] == row["seed"] and raw["index"] == row["index"]
          and raw["movement"] < 1.e-7 and raw["grad"] < 1.e-8 and np.max(abs(xyz-row["xyz"])) < 1.e-7
          and [x["step"] for x in raw["grids"]] == [2.e-4, 1.e-4], "changed thermal sample")
    u, z = rigid_frame(xyz)
    indices = arms.T.ravel()
    grips = np.eye(xyz.size).reshape(len(xyz), 3, -1)[indices].reshape(18, -1)
    b = item["body"]
    _, pos, _, matrices, shell = so["prepare"](row, b)
    check(np.max(abs(xyz[indices]-xyz[indices].mean(axis=0)-pos)) < 1.e-7, "grip ordering error")
    k = 500.*so["spring"](1.5)*shell[1.5]
    hold = grips.T@k@grips
    turn = np.linalg.lstsq(xyz-xyz[indices].mean(axis=0), root["body"]["xyz"], rcond=None)[0]
    check(abs(np.linalg.det(turn)-1.) < 1.e-7 and np.max(abs(turn.T@turn-np.eye(3))) < 1.e-7,
          "atom order not related by a proper rotation")
    left, _, right = np.linalg.svd(turn)
    turn = left@right
    pair = np.zeros((2, len(xyz)))
    pair[0, jd["ends"]] = [-1., 1.]
    length = np.linalg.norm(pair[0]@xyz)
    projection = np.eye(3)-np.outer(b["core"], b["core"])
    head = projection@np.kron(pair[:1], np.eye(3))/length
    outputs = []
    for h, matrix in zip(raw["grids"], matrices, strict=True):
        raw_h = fa["symmetric"](h["raw"], xyz.size)
        internal = z.T@raw_h@z
        check(h["asym"] < .001 and np.linalg.eigvalsh(internal)[0] > 0., "unresolved CN curvature")
        stiffness = z@internal@z.T+hold
        check(np.linalg.eigvalsh(stiffness)[0] > 0., "missing restraint")
        full = np.linalg.inv(stiffness)
        rigid = u@np.linalg.solve(u.T@hold@u, u.T)
        fixed = z@np.linalg.solve(z.T@stiffness@z, z.T)
        conditional = full-full@u@np.linalg.solve(u.T@full@u, u.T@full)
        reduced = so["replace"](matrix, so["K"]*so["I"], k)
        values = grips@full@grips.T
        test = so["widths"](values, head@full@head.T)
        delta = max(abs(test[:2]-[item["ref"]["core"], item["ref"]["drift"]]))
        check(np.max(abs(values-reduced[np.ix_(so["ENDS"], so["ENDS"])])) < 1.e-6 and delta < 2.e-5
              and np.max(abs(fixed-conditional)) < 1.e-7 and np.linalg.eigvalsh(full-rigid)[0] > -1.e-8,
              "projected thermal response differs")
        def blocks(mat):
            i = np.arange(len(xyz))
            diagonal = mat.reshape(len(xyz), 3, len(xyz), 3)[i, :, i, :]
            return KT*turn.T@diagonal@turn
        outputs.append(np.array([blocks(c) for c in (full, rigid, fixed)]))
    diff = np.max(abs(outputs[0]-outputs[1]))
    cov = outputs[-1]
    check(diff < 1.e-5 and np.min(np.linalg.eigvalsh(cov)) > 0., "unresolved displacement covariance")
    free = np.setdiff1d(np.arange(len(xyz)), indices)
    widths = np.sqrt(np.linalg.eigvalsh(cov[0])[:, -1])
    return cov, dict(spacing_error_A2=diff, max_free_A=max(widths[free]), widths_A=widths.tolist())


def nearest(xyz, radii, cell):
    """Enumerate each ± image pair once. Bound both the gap winner and the ratio winner."""
    r = radii[:, None]+radii[None, :]
    check(min(radii) > 0. and np.linalg.cond(cell) < 20., "bad contact input")
    trial = cdist(xyz, xyz+cell[0])
    cut = r.max()*max(np.min(trial/r), 1.+np.min(trial-r)/r.max())
    reach = np.ptp(xyz, axis=0)+cut
    limit = np.floor(reach@abs(np.linalg.inv(cell))+1.e-7).astype(int)
    check(max(limit) <= 12, "contact cell search too large")
    best, ratio = None, np.inf
    for lattice in product(*(range(-n, n+1) for n in limit)):
        if lattice <= (0, 0, 0):
            continue
        offset = lattice@cell
        if np.any(abs(offset) > reach+1.e-7):
            continue
        dist = cdist(xyz, xyz+offset)
        gap = dist-r
        ratio = min(ratio, np.min(dist/r))
        i, j = np.unravel_index(np.argmin(gap), gap.shape)
        key = (gap[i, j], lattice, int(i), int(j))
        if best is None or key < best:
            best = key
    check(best is not None, "no contact")
    gap, lattice, i, j = best
    v = xyz[j]+lattice@cell-xyz[i]
    return dict(gap_A=gap, ratio=ratio, gap_ratio=1.+gap/r[i, j], image=list(lattice),
                pair=[i, j], vector=v.tolist(), radius=r[i, j])


def sphere(vector, radius, cov, n=64):
    """Condition on two transverse normal variables. Integrate in whitened polar coordinates."""
    length = np.linalg.norm(vector)
    check(length > 0. and radius > 0. and n >= 12 and cov.shape == (3, 3)
          and np.max(abs(cov-cov.T)) < 1.e-9 and np.linalg.eigvalsh(cov)[0] > 0.,
          "invalid contact distribution")
    axis = vector/length
    y = fa["around"](axis, 8)[0]
    frame = np.stack([y, np.cross(axis, y), axis])
    chol = np.linalg.cholesky(frame@cov@frame.T)
    angles = np.arange(2*n)*np.pi/n
    vec = chol[:, :2]@np.stack([np.cos(angles), np.sin(angles)])
    scale = np.linalg.norm(vec[:2], axis=0)
    # Keep the integration smooth at the sphere equator by using a sine map.
    # The discarded Rayleigh tail above 10 standard deviations is below 2e-22.
    lim = np.arcsin(np.minimum(10.*scale/radius, 1.))
    points, weights = roots_legendre(n)
    theta = .5*(1.+points[:, None])*lim
    rho = (radius/scale)*np.sin(theta)
    dr = .5*lim*(radius/scale)*np.cos(theta)
    height = radius*np.cos(theta)
    center = length+vec[2]*rho
    p = ndtr((height-center)/chol[2, 2])-ndtr((-height-center)/chol[2, 2])
    result = np.mean(weights@(rho*np.exp(-.5*rho*rho)*dr*p))
    check(0. <= result <= 1.+2.e-12, "invalid Gaussian mass")
    return float(result)


def conflict(t, cov, rng):
    i, j = t["pair"]
    v = np.array(t["vector"])
    gap = t["gap_A"]
    axis = v/np.linalg.norm(v)
    t["thermal"] = {}
    for mat, name in zip(cov, ("full", "rigid", "clamped"), strict=True):
        c = mat[i]+mat[j]
        sig = np.sqrt(axis@c@axis)
        mass = sphere(v, t["radius"], c, 96)
        delta = abs(mass-sphere(v, t["radius"], c, 48))
        plane = ndtr(-gap/sig)
        check(delta < 1.e-6 and mass <= plane+1.e-7, "sphere integral unresolved")
        t["thermal"][name] = dict(sigma_A=sig, projected=plane, sphere=mass, delta=delta)
        if name == "full":
            sample = rng.standard_normal((131072, 3))@np.linalg.cholesky(c).T+v
            mean = np.mean(np.sum(sample*sample, axis=1) < t["radius"]**2)
            check(abs(mean-mass) < .008, "sphere sample error")
            t["thermal"][name].update(sample=mean, half=sphere(v, t["radius"], .25*c, 96))
    return t


def study():
    item = fill["selected"]()
    root = st["build"](item)
    cov, summary = selected_covariance(item, root)
    data = root["body"]
    rng = np.random.Generator(np.random.PCG64(196613))
    rows = []
    for source in load("strips.json")["Q156"]["rows"]:
        strip = st["array"](root, source["code"])
        for name in (("rest", "loaded") if strip["first"] else ("rest",)):
            stretch = 1. if name == "rest" else st["room"]["STRETCH"]
            t = nearest(data["xyz"], data["radii"], basis(root, strip, np.log(stretch)))
            check(0. < t["gap_A"] and abs(t["ratio"]-source[name]) < 1.e-8, "different periodic contact")
            t.update(code=strip["code"], stretch=stretch, atoms=[item["family"]["record"]["atoms"][i]
                                                              for i in t["pair"]])
            rows.append(conflict(t, cov, rng))
    full = [t["thermal"]["full"] for t in rows]
    fixed = [t["thermal"]["clamped"] for t in rows]
    test = dict(narrow=all(t["gap_A"] < .08 for t in rows), loose=all(x["sigma_A"] > .30 for x in full),
                relative=sum(t["thermal"]["full"]["sigma_A"] > 10.*t["gap_A"] for t in rows) >= 4,
                rigid=all(t["thermal"]["rigid"]["sigma_A"] > 2.*t["gap_A"] for t in rows),
                exposed=summary["max_free_A"] > .70)
    exact = dict(contacts=sum(x["sphere"] > .25 for x in full) >= 4,
                 plane=any(x["projected"]-x["sphere"] > .05 for x in full),
                 residual=any(x["sphere"] > .1 for x in fixed),
                 lower=all(y["sphere"] < x["sphere"] for x, y in zip(full, fixed, strict=True)),
                 half=any(x["half"] > x["sphere"] for x in full))
    return ev["report"]("crystal", INPUTS, Q164=dict(score=test, **summary, seed=196613, contacts=rows),
                        Q165=dict(score=exact))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "crystal.json"))

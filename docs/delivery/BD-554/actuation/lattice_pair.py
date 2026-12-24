"""Rigid 12-component Bloch force matrix. One cell holds two neutral molecules. kBT, Å and 3 Å/radian."""
import json
from pathlib import Path
import runpy

import numpy as np
from scipy.spatial.distance import cdist
from scipy.spatial.transform import Rotation

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
fair = ev["model"]("fair")
sc, db, iv, check, cr, ps, MODELS, LAWS = (fair[k] for k in ("scan", "db", "iv", "check", "cr", "ps", "MODELS", "LAWS"))
pr, scale = sc["pr"], sc["pr"]["SCALE"]
INPUTS = [*fair["INPUTS"], "fair.json", "VIBRATION_FORECAST.md"]
I = np.eye(3)
# Project out a common displacement. Remaining columns are relative shift, and both rigid rotations.
B = np.zeros((12, 9))
B[:3, :3], B[6:9, :3] = -I/np.sqrt(2.), I/np.sqrt(2.)
B[3:6, 3:6], B[9:12, 6:9] = I, I


def selected():
    raw = [json.loads(t) for t in (D/"fair_scan.jsonl").read_bytes().splitlines()[1:]]
    for key in ("Q190", "Q191"):
        for t in cr["load"]("fair.json")[key]["results"]:
            for label in ("polar", "compensating"):
                wanted = t[label]
                row = next(s for s in raw if (s["law"], s["model"], s["seed"], s["sign"]) ==
                           (t["law"], t["model"], wanted["seed"], wanted["sign"]))
                sol = row["point"]
                model = sc["factory"](t["law"], MODELS.index(t["model"]))
                b = db["reduce_basis"](np.array(sol["cell"]))
                p = np.array(sol["offset"])
                p -= np.rint(p@np.linalg.inv(b))@b
                r = np.array(sol["rotation"])
                xyz = sc["positions"](model, row["sign"], p, r)
                check(abs(sol["final"]-wanted["energy"]) < 1.e-9, "mismatched stationary example")
                yield dict(model=model, law=t["law"], name=t["model"], label=label, cell=b, p=p, r=r,
                           sign=row["sign"], seed=row["seed"], xyz=xyz, energy=sol["final"], order=wanted["alignment"])


def short(model, x, jac, first, second, offsets):
    n = x.shape[1]
    delta = x[second][None, :]-x[first][:, None]
    a, z = np.nonzero(cdist(offsets, -delta.reshape(-1, 3), "sqeuclidean") <= model["cutoff"]**2)
    i, j = z//n, z % n
    d = delta[i, j]+offsets[a]
    r = np.linalg.norm(d, axis=1)
    check(len(r) > 0 and min(r) > .1, "coincident molecules")
    y, f, h = pr["interaction"](d, r, i, j, model)
    force = f[:, None]*d
    pair = h[:, None, None]*d[:, :, None]*d[:, None, :]+f[:, None, None]*I
    def end(s, index, sign):
        matrices = np.array([np.bincount(index, weights=v, minlength=n)
                             for v in pair.reshape(-1, 9).T]).T.reshape(n, 3, 3)
        grad = sign*np.array([np.bincount(index, weights=v, minlength=n) for v in force.T]).T
        return (jac[s].transpose(0, 2, 1)@matrices@jac[s]).sum(axis=0), grad
    left, right = end(first, i, -1.), end(second, j, 1.)
    ids, group = np.unique(a, return_inverse=True)
    blocks = np.zeros((len(ids), 36))
    for k in range(0, len(i), 2048):
        t = slice(k, k+2048)
        m = jac[first, i[t]].transpose(0, 2, 1)@pair[t]@jac[second, j[t]]
        for l, v in enumerate(m.reshape(-1, 36).T):
            blocks[:, l] += np.bincount(group[t], weights=v, minlength=len(ids))
    return y.sum(), left, right, offsets[ids], blocks


def fixed(sample):
    x, model, cell = (sample[k] for k in ("xyz", "model", "cell"))
    relative = x-x.mean(axis=1, keepdims=True)
    jac = np.array([pr["rigidity"](a) for a in relative])
    h = np.zeros((2, 6, 6))
    grad = np.zeros_like(x)
    coupling = []
    reach = model["cutoff"]+2.*np.max(np.linalg.norm(relative, axis=-1))
    grid = ps["images"](cell, reach)
    shifts = ps["images"](cell, reach+np.linalg.norm(sample["p"]))
    shifts = np.vstack((np.zeros(3), shifts, -shifts))
    shifts = shifts[np.sum((shifts+sample["p"])**2, axis=1) <= reach**2+1.e-7]
    total = 0.
    for a, b, offsets in ((0, 0, grid), (1, 1, grid), (0, 1, shifts)):
        energy, left, right, vectors, blocks = short(model, x, jac, a, b, offsets)
        total += energy
        for s, (matrix, linear) in ((a, left), (b, right)):
            h[s] += matrix
            grad[s] += linear
        coupling.append((a, b, np.rint(vectors@np.linalg.inv(cell)).astype(int), blocks))
    k, w = pr["wavegrid"](cell, *model["size"][2:], np.zeros(3))
    amp = np.tile(model["q"], 2)*np.exp(1.j*(k@x.reshape(-1, 3).T))
    total += w@abs(amp.sum(axis=1))**2-2.*model["isolated"]
    weighted = amp*amp.sum(axis=1).conj()[:, None]
    z = -2.*w[:, None]*weighted
    grad += (z.imag.T@k).reshape(x.shape)
    atoms = (z.real.T@(k[:, :, None]*k[:, None, :]).reshape(-1, 9)).reshape(2, -1, 3, 3)
    h += (jac.transpose(0, 1, 3, 2)@atoms@jac).sum(axis=1)
    for s in (0, 1):
        h[s, 3:, 3:] += pr["spatial"](relative[s], grad[s])
    residual = np.max(abs(np.einsum("snij,sni->sj", jac, grad)))
    check(residual < 2.e-5 and abs(.5*total-sample["energy"]) < 1.e-7, "incorrect stationary point")
    return dict(relative=relative, jac=jac, h=h, transfer=coupling, residual=residual)


def wave(sample, data, fraction):
    q = np.array(fraction)
    check(q.shape == (3,) and np.max(abs(q)) <= .5, "outside periodic grid")
    h = np.zeros((12, 12), dtype=complex)
    for a, b, units, blocks in data["transfer"]:
        t = (np.exp(2.j*np.pi*(units@q))@blocks).reshape(6, 6)
        h[a*6:a*6+6, b*6:b*6+6] -= t
        h[b*6:b*6+6, a*6:a*6+6] -= t.T.conj()
    x, model, cell = (sample[k] for k in ("xyz", "model", "cell"))
    k, w = pr["wavegrid"](cell, *model["size"][2:], q)
    modes = []
    for i, body in enumerate(x):
        h[i*6:i*6+6, i*6:i*6+6] += data["h"][i]
        amp = model["q"]*np.exp(1.j*(k@body.T))
        modes.extend((amp.sum(axis=1)[:, None]*k, np.cross(amp@data["relative"][i], k)/scale))
    factors = np.hstack(modes)
    h += factors.T@((2.*w)[:, None]*factors.conj())
    check(np.max(abs(h-h.T.conj())) < 1.e-7, "broken Hermitian symmetry")
    return .5*(h+h.T.conj())


def projected(sample, data):
    h = wave(sample, data, np.zeros(3))
    check(np.max(abs(h.imag)) < 1.e-7 and np.max(abs(h-B@(B.T@h@B)@B.T)) < 1.e-7,
          "common translation is not null")
    return B.T@h.real@B


def projected_dipole(sample, data):
    model = sample["model"]
    gradient = np.hstack([np.einsum("n,nij->ij", model["q"], jac) for jac in data["jac"]])
    check(np.max(abs((gradient@B)[:, :3])) < 1.e-8, "non-neutral site acquires translational dipole")
    return gradient@B


def four_sites(sample, data):
    """Real checkerboard wave along row 1 of the two-site cell. Independent four-body energy."""
    zone = np.array([.5, 0., 0.])
    h = wave(sample, data, zone)
    check(np.max(abs(h.imag)) < 1.e-7, "nonreal alternating mode")
    values, axes = np.linalg.eigh(h.real)
    v = axes[:, 0].reshape(2, 6)
    model, cell, xyz = sample["model"], sample["cell"], sample["xyz"]
    b = np.diag([2., 1., 1.])@cell
    lo, hi = model["size"][:2]
    def energy(t):
        copies = []
        for j, sign in enumerate((1., -1.)):
            for site, row in enumerate(v):
                rot = Rotation.from_rotvec(sign*t*row[3:]/scale).as_matrix()
                x = data["relative"][site]@rot.T+xyz[site].mean(axis=0)+sign*t*row[:3]
                copies.append(x+j*cell[0])
        x = np.array(copies)
        n = len(model["q"])
        all_x = x.reshape(-1, 3)
        reach = hi+np.linalg.norm(np.ptp(all_x, axis=0))
        grid = np.vstack([np.zeros(3), ps["images"](b, reach)])
        van = 0.
        for index, u in enumerate(grid):
            dist = cdist(all_x, all_x+u)
            i, j = np.nonzero(dist < hi)
            if not index:
                keep = i//n < j//n
                i, j = i[keep], j[keep]
            if len(i):
                d = dist[i, j]
                pairs = pr["radial"](d, model["s"][i % n, j % n], model["e"][i % n, j % n], model["law"] == "buffered")
                van += pairs[0]@pr["switches"](d, lo, hi)[0]
        el = pr["ew"]["periodic"](x, np.array([model["q"]]*4), b, .30, 6.3)
        return van*.5+2.*el["conducting"]
    step = .001
    f = ps["five"]([energy(i*step) for i in range(-2, 3)], step)
    check(abs(f[0]-2.*sample["energy"]) < 1.e-7 and abs(f[1]) < 1.e-6 and abs(f[2]-values[0]) < .0001,
          "explicit four-site discrepancy")
    return dict(reference=f.tolist(), expected=values[0], error=abs(f[2]-values[0]))

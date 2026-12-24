"""Q84. Coulomb energy at independently selected, atomically resolved geometric witnesses."""
from functools import lru_cache
from itertools import product
from math import ceil, pi, sqrt
from pathlib import Path
import runpy
import sys

import numpy as np
from scipy.spatial.distance import cdist
from scipy.special import erf, erfc

ev = runpy.run_path(str(Path(__file__).resolve().with_name("evaluate.py")))
cell = ev["model"]("cell")
wd, P, check = (cell[k] for k in ("wd", "P", "check"))
st = wd["t"]["st"]
C = st["C"]
D = 8.
BASIS = np.array([[P, 0., 0.], [0., D, D], [0., D, -D]])


@lru_cache(maxsize=8)
def waves(basis, alpha, cut):
    a = np.array(basis).reshape(3, 3)
    reciprocal = 2*pi*np.linalg.inv(a).T
    kmax = 2.*alpha*cut
    limits = np.ceil(np.linalg.norm(a, axis=1)*kmax/(2*pi)).astype(int)
    check(all(limits <= 48), "reciprocal basis too large")
    waves = np.asarray(list(product(*(range(-n, n+1) for n in limits))))@reciprocal
    kk = np.sum(waves*waves, axis=1)
    keep = (kk > 0.) & (kk <= kmax*kmax)
    return waves[keep], np.exp(-kk[keep]/(4.*alpha**2))/kk[keep]


def periodic(points, charges, basis=BASIS, alpha=.24, cut=5.4):
    """Ewald energy per molecule, omitting every same-molecule term, in thermal units."""
    check(points.ndim == 3 and points.shape[:2] == charges.shape and points.shape[2] == 3
          and 1 <= points.shape[0] <= 4 and 2 <= points.shape[1] <= 100 and basis.shape == (3, 3)
          and .18 <= alpha <= .35 and 5. <= cut <= 7. and np.isfinite(points).all()
          and np.isfinite(basis).all() and np.max(abs(charges)) < 2. and np.max(abs(charges.sum(axis=1))) < 1.e-9,
          "nonneutral or invalid periodic example")
    volume = abs(np.linalg.det(basis))
    check(volume > 100. and np.linalg.cond(basis) <= 10., "invalid cell geometry")
    n, count = charges.shape
    xyz = points.reshape((-1, 3))
    q = charges.ravel()
    real_cut = cut/alpha
    center = np.mean(xyz, axis=0)
    reach = real_cut+2.*np.max(np.linalg.norm(xyz-center, axis=1))
    limits = np.ceil(reach*np.linalg.norm(np.linalg.inv(basis), axis=0)).astype(int)
    check(max(limits) <= 16, "unbounded real-space image search")
    grid = np.asarray(list(product(*(range(-m, m+1) for m in limits))))@basis
    offsets = grid[np.linalg.norm(grid, axis=1) <= reach]
    direct = 0.
    pairs = q[:, None]*q
    same = np.repeat(np.arange(n), count)
    remove = same[:, None] == same
    used = 0
    for v in offsets:
        radius = cdist(xyz, xyz+v)
        keep = radius <= real_cut
        if not v.any():
            # Subtract the isolated Coulomb interaction analytically. The diagonal
            # limit also includes the self correction. Coincident projections are allowed.
            r = radius[remove]
            term = np.divide(erf(alpha*r), r, out=np.full_like(r, 2.*alpha/sqrt(pi)), where=r != 0.)
            direct -= pairs[remove]@term
            keep &= ~remove
        if np.any(keep):
            r = radius[keep]
            check(min(r) > 1.e-7, "intermolecular charge coincidence")
            direct += pairs[keep]@(erfc(alpha*r)/r)
            used += len(r)
    k, w = waves(tuple(basis.ravel()), alpha, cut)
    reciprocal = 0.
    for j in range(0, len(k), 512):
        f = np.exp(1j*(k[j:j+512]@xyz.T))@q
        reciprocal += w[j:j+512]@abs(f)**2
    reciprocal *= 2*pi/volume
    tin = C*(.5*direct+reciprocal)/n
    dipole = q@xyz
    extra = 2*pi*C*(dipole@dipole)/(3.*volume*n)
    check(np.isfinite(tin) and np.isfinite(extra), "nonfinite electrical energy")
    return dict(conducting=tin, spherical=tin+extra, additional=extra, cell_moment_eA=dipole.tolist(),
                reciprocal_waves=len(w), real_terms=used)


def independent(profile, p, a):
    """Line contrast for parallel and antiparallel columns at their own relative axial positions."""
    z, q = profile
    i, j, w, k, kernel = st["radial"](P, D, 64, 64)
    odd = (i+j) % 2 == 1
    coeff = .5*(w[odd]@kernel[odd])
    f = np.exp(1j*np.outer(k, z))@q
    return coeff@(f**2*np.exp(-1j*k*a)-abs(f)**2*np.exp(-1j*k*p)).real


def placements(geom, row):
    for name, opposite in (("parallel", False), ("opposite", True)):
        r = row[name]
        check(r["d_A"] == D and abs(r["period_A"]-P) < 1.e-8, "changed spacing")
        x, y = cell["coordinates"](geom, cell["center"](r), opposite)
        offset = [r["shift_A"], D, 0.]
        line = np.array([x, y])
        line[..., 1:] = 0.
        line[1] += offset
        yield name, (np.array([x, y+offset]), line)


def energies(geom, row, q):
    out, delta = {}, []
    for name, (points, line) in placements(geom, row):
        charges = np.vstack([q, q])
        for key, xyz in ((name, points), (name+"_line", line)):
            first = periodic(xyz, charges)
            second = periodic(xyz, charges, alpha=.29, cut=6.2)
            other = periodic(xyz[::-1]+[3., -5., 4.], -charges[::-1], basis=BASIS[[2, 0, 1]])
            for method in ("conducting", "spherical"):
                delta.extend([abs(second[method]-y[method]) for y in (first, other)])
            out[key] = second
    def gap(method, suffix=""):
        return out["opposite"+suffix][method]-out["parallel"+suffix][method]
    exact = independent((geom[0], q), row["parallel"]["shift_A"], row["opposite"]["shift_A"])
    error = abs(exact-gap("conducting", "_line"))
    check(max(delta) < 1.e-7 and error < 1.e-7, "basis, splitting or collapsed-line disagreement")
    return dict(seed=row["seed"], clear=min(row[n]["low"] for n in ("parallel", "opposite")) >= .80,
                conducting=gap("conducting"), line=gap("conducting", "_line"), sphere=gap("spherical"),
                line_error=error, invariance=max(delta), records=out)


def study():
    record = ev["replay"]["envelope"]("cell.json")["Q83"]
    inv = wd["t"]["nb"]["inv"]["read"]()["RFM-5"]
    results = []
    for (geom, atoms, old), row in zip(cell["source"](), record["cases"], strict=True):
        check(old["seed"] == row["seed"], "different steric witnesses")
        for name, reverse in (("parallel", False), ("opposite", True)):
            trial = row[name]
            value = cell["explicit"](geom, cell["center"](trial), reverse, D, atoms)[0]
            check(abs(value-trial["low"]) < 1.e-8, "different contact geometry")
        for j, q in enumerate(inv["charges_e"]):
            results.append(dict(charge=j, **energies(geom, row, np.array(q))))
    good = [r for r in results if r["clear"]]
    scores = dict(parallel=any(r["charge"] == 0 and r["conducting"] > 0. for r in good),
                  opposite=any(r["conducting"] < 0. for r in good),
                  model=any(r["seed"] == y["seed"] and r["conducting"]*y["conducting"] < 0.
                            for r in good for y in good),
                  lines=any(r["conducting"]*r["line"] < 0. for r in good),
                  surface=any(r["conducting"]*r["sphere"] < 0. for r in good),
                  size=any(abs(r["conducting"]-r["line"]) > 1. for r in good))
    return ev["report"]("ewald", ["CELL_FORECAST.md", "cell.json", "width.json", "mesogens.json",
                                  "mesogen_identities.json", "inventory.json", "coupled.json"],
                        Q84=dict(score=scores, cases=results, unresolved=len(results)-len(good)))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "ewald.json"))

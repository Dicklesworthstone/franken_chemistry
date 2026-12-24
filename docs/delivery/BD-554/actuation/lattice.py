"""Q134–136. Modes of an anisotropic elastic lattice, and relative motion of polarized layers."""
from functools import lru_cache
from itertools import product
from pathlib import Path
import runpy
import sys

import numpy as np

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
fr = ev["model"]("frame")
ca, so, MODELS, load, check, EPS = (fr[k] for k in ("ca", "so", "MODELS", "load", "check", "EPS"))
NA = 6.02214076e23
KT = ca["fa"]["g"]["KT"]*4184./NA
N = 65
SIZES = (17, 33, N, 129)
PITCH = (2., 4., 8., 16., 32.)
INPUTS = [*fr["INPUTS"], "frame.json", "LATTICE_FORECAST.md"]


def sums(n, shear, axial):
    """Spatial means of inverse force entries and their weighted gradient equivalents, MPa⁻¹."""
    check(3 <= n <= 129 and n % 2 == 1 and min(shear, axial) > 0., "invalid lattice")
    j = np.arange(n//2+1)
    q, w = 2.*np.sin(np.pi*j/n), np.where(j == 0, 1., 2.)
    # Only even products remain. Integrate the positive octant with axis multiplicities.
    x, y, z = q[:, None, None], q[None, :, None], q[None, None, :]
    weights = w[:, None, None]*w[None, :, None]*w[None, None, :]
    weights[0, 0, 0] = 0.
    weights /= n**3
    stiff = axial/2.
    a = axial*x**2+stiff*y**2+shear*z**2
    b = stiff*x**2+axial*y**2+stiff*z**2
    c = shear*x**2+stiff*y**2+axial*z**2
    h, k, l = stiff*x*y, shear*x*z, stiff*y*z
    det = a*(b*c-l*l)-h*(h*c-l*k)+k*(h*l-b*k)
    det[0, 0, 0] = 1.
    check(np.min(det) > 0. and np.min((a*b-h*h)[weights > 0.]) > 0., "soft nontranslation mode")
    wx, wy, wxy = (b*c-l*l)/det, (a*c-k*k)/det, (l*k-h*c)/det
    compliance = np.array([np.sum(r*weights) for r in (wx, wy, z*z*wx, y*y*wx, x*x*wy, x*y*wxy)])
    check(np.all(compliance[:5] > 0.) and compliance[3]*compliance[4] >= compliance[5]**2,
          "nonpositive variance")
    return compliance


def direct(n, shear, axial):
    """Dense position-space cross-check including a projector to remove all uniform motions."""
    check(n in (3, 5), "dense cross-check is limited to small lattices")
    sites = np.arange(n)
    frequencies = np.fft.fftfreq(n)
    q = 2.*np.sin(np.pi*frequencies)
    fourier = np.exp(-2.j*np.pi*np.outer(frequencies, sites))/np.sqrt(n)
    derivative = (fourier.conj().T@((1.j*q)[:, None]*fourier)).real
    eye = np.eye(n)
    dx, dy, dz = (np.kron(np.kron(*t[:2]), t[2]) for t in
                  ((derivative, eye, eye), (eye, derivative, eye), (eye, eye, derivative)))
    n3 = n**3
    block = np.eye(3*n3).reshape(3, n3, 3*n3)
    strain = np.vstack([np.sqrt(k)*r for k, r in
                        ((axial, dx@block[0]), (axial, dy@block[1]), (axial, dz@block[2]),
                         (.5*axial, dx@block[1]+dy@block[0]), (.5*axial, dz@block[1]+dy@block[2]),
                         (shear, dz@block[0]+dx@block[2]))])
    zero = np.kron(np.eye(3), np.ones((n3, n3))/n3)
    inverse = np.linalg.inv(strain.T@strain+axial*zero)-zero/axial
    check(np.max(abs(inverse@zero)) < 1.e-8, "translation not removed")
    line = np.vstack([block[0, 0], block[1, 0], dz[0]@block[0], dy[0]@block[0], dx[0]@block[1]])
    cov = line@inverse@line.T
    check(np.max(abs(cov[:2, 2:])) < 1.e-8, "translation and slope do not decouple")
    return np.r_[cov.diagonal(), cov[3, 4]]


def distort(grad):
    """Surface-normal projection of each unit dipole under an arbitrary displacement gradient."""
    dx, dy, _ = np.eye(3)
    left = (np.eye(3)-np.outer(dx, dx))@grad.T@dx
    right = (np.eye(3)-np.outer(dx, dx))@grad@dx
    normal = -(np.eye(3)-np.outer(dy, dy))@grad.T@dy
    return np.array([left@dy-dx@normal, right@dy+dx@normal])


def scatter(contacts):
    material, far = [], []
    for _, b in ca["population"]()[2]:
        _, test = ca["directions"](b, 32)
        material.append(np.mean((test@b["dipole"].T)**2, axis=0)*(b["density"]*so["g"]["charge"])**2)
        far.append(np.max(np.linalg.norm(so["grips"](b), axis=1)))
    density = b["density"]*NA
    fixed = np.sqrt(np.mean(material, axis=0))
    harmonic = np.sqrt([KT*density*contacts[m]["ct"]*1.e-6 for m in MODELS])
    return dict(max_A=max(far), number=density, fixed=fixed.tolist(), harmonic=harmonic.tolist())


def metrics(vector, pitch, audit, radius):
    u, v, tilt, line, side, cross = vector
    scale = KT*1.e-6/(pitch*1.e-9)**3
    turn = np.sqrt(scale*max(tilt, line, side, (line+side-2.*cross)*.25))
    relative = np.sqrt(scale*(line+side+2.*cross))
    lateral = 10.*pitch*np.sqrt(scale*u)
    trans = 10.*pitch*np.sqrt(scale*max(u, v))
    core = np.hypot(audit["core"], turn)
    def total(length):
        return np.sqrt(audit["drift"]**2+trans**2+(length*turn)**2)
    short, long = total(radius), total(radius+5.*pitch)
    return dict(slope=np.sqrt(scale*tilt), xy=relative, turn=turn, lateral_A=lateral, translation_A=trans,
                core=core, short=short, long=long, centered=core <= .3 and short <= 1.,
                lever=core <= .3 and long <= 1.)


def fields(contacts, scatter, pitch, v, xy):
    groups = int(.5*v*scatter["number"]*(pitch*1.e-9)**3)
    check(groups >= 1, "less than one dipole per population")
    rows = {}
    for i, name in enumerate(MODELS):
        u = contacts[name]
        eps = 3.*EPS+v*u["ct"]
        factor = v/eps
        strain = .5*factor*xy*u["p"]
        frozen, harmonic = [factor*scatter[k][i]/np.sqrt(2.*groups) for k in ("fixed", "harmonic")]
        rows[name] = dict(structural=strain, frozen=frozen, local=harmonic,
                          total=np.linalg.norm([strain, frozen, harmonic]))
    return dict(groups=groups, **rows, passes=all(t["total"] <= 10. for t in rows.values()))


def study():
    source = load("frame.json")
    good = [v for v in source["Q131"]["grid"] if v["passes"]]
    check(len(good) == 52, "static cases changed")
    orig = source["Q130"]
    audit, contacts = orig["audit"], orig["contacts"]
    spread = scatter(contacts)
    verification = [np.max(abs(direct(n, s, b)-sums(n, s, b))) for n, s, b in ((3, .5, 100.), (5, .1, 2000.))]
    check(max(verification) < 1.e-8, "inverse does not match position space")
    grid, sizes = [], []
    ratios = []
    for s, b in sorted({(r["G"], r["B"]) for r in good}):
        vect = {n: sums(n, s, b) for n in SIZES}
        ratios.append(np.sqrt(vect[N][2]/vect[17][2]))
        sizes.append(dict(G=s, B=b, by_size={str(n): r.tolist() for n, r in vect.items()}))
        for a in PITCH:
            bounds = metrics(vect[N], a, audit, spread["max_A"])
            fields_by_volume = []
            for row in good:
                if row["G"] != s or row["B"] != b:
                    continue
                f = fields(contacts, spread, a, row["v"], bounds["xy"])
                fields_by_volume.append(dict(v=row["v"], **f, joint=f["passes"] and bounds["lever"]))
            grid.append(dict(a=a, G=s, B=b, **bounds, fields=fields_by_volume))
    small = [x for x in grid if x["a"] == 2.]
    mid = [x for x in grid if x["a"] == 8.]
    valid = [x for x in grid if x["a"] == 16. and x["lever"]]
    q134 = dict(tight=all(x["slope"] < .30 for x in mid), loose=any(x["slope"] > .30 for x in small),
                slow=min(ratios) < .5, correlated=all(r["by_size"][str(N)][2] < 1./r["G"] for r in sizes),
                shift=any(x["lateral_A"] > 1. for x in mid))
    q135 = dict(near=any(x["centered"] and x["a"] <= 8. for x in grid), far=not any(x["lever"] for x in small),
                grows=any(x["lever"] and x["a"] <= 16. for x in grid),
                distance=any(x["centered"] and not x["lever"] for x in mid),
                minimum=bool(valid) and min(x["B"] for x in valid) >= 50.)
    shear = np.outer(np.eye(3)[0], np.eye(3)[1])
    jumps = [distort(t).tolist() for t in (shear, shear.T, shear-shear.T)]
    q136 = dict(relative=jumps == [[1., 0.], [1., 0.], [0., 0.]],
                scatter=all(max(t[m]["frozen"] for m in MODELS) > 10. for x in small for t in x["fields"]),
                field=any(t["passes"] for x in grid if x["a"] == 16. for t in x["fields"]),
                local=all(x > y for x, y in zip(spread["harmonic"], spread["fixed"], strict=True)),
                joint=any(t["joint"] for x in grid if x["a"] <= 16. for t in x["fields"]))
    return ev["report"]("lattice", INPUTS, Q134=dict(score=q134, dense_error=verification, sizes=sizes),
                        Q135=dict(score=q135, grid=grid), Q136=dict(score=q136, jumps=jumps, scatter=spread))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "lattice.json"))

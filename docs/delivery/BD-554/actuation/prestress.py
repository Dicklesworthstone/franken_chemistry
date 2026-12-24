"""Q166–167. Missing constrained prestress in the periodic CN parent cells, at fixed body geometry."""
from pathlib import Path
import runpy
import sys

import numpy as np

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
cr, ew = (ev["model"](k) for k in ("crystal", "ewald"))
st, basis, fill, KT, check = (cr[k] for k in ("st", "basis", "fill", "KT", "check"))
KTA = 1.380649e-23*298.15*1.e24  # kBT / Å³, in MPa
LIMITS = (56., 80., 112.)
GAMMA = .08
INPUTS = [*st["INPUTS"], "strips.json", "CRYSTAL_FORECAST.md"]


def images(cell, cutoff):
    """One member of each +/- pair. Keep this set fixed when differentiating."""
    check(0. < cutoff <= 140. and np.linalg.cond(cell) < 15., "bad real-space cell")
    n = np.floor(cutoff*np.linalg.norm(np.linalg.inv(cell), axis=0)+1.e-7).astype(int)
    check(max(n) <= 32, "image cutoff outside budget")
    a = np.indices(2*n+1).reshape(3, -1).T-n
    v = a[len(a)//2+1:]@cell
    return v[np.sum(v*v, axis=1) <= cutoff**2+1.e-9]


def pair_sum(v, delta, radius):
    """Sum the two powers and their first and second derivatives wrt q = ln λ."""
    d = v[:, None, :]+delta
    r2 = np.sum(d*d, axis=-1)
    check(np.min(r2) > 1.e-4, "coincident intermolecular sites")
    x, z = v[:, :1], v[:, 2:]
    a = (-d[:, :, 0]*x+d[:, :, 2]*z)/r2
    b = (x*x+z*z+d[:, :, 0]*x+d[:, :, 2]*z)/r2
    six = (radius**2/r2)**3
    ds = -6.*six*a
    d2s = 6.*six*(8.*a*a-b)
    result = [six*(six-2.), 2.*(six-1.)*ds, 2.*(ds*ds+(six-1.)*d2s)]
    return .05/KT*np.stack([np.sum(q, axis=1) for q in result], axis=-1)


def cohesive(body, grid, q):
    """Three nominal center cutoffs. The potential includes all atom pairs for each center."""
    xyz, r = body["xyz"], body["radii"]
    delta = (xyz[None, :, :]-xyz[:, None, :]).reshape(-1, 3)
    radius = (r[:, None]+r[None, :]).ravel()
    answers = []
    for lo in range(0, len(grid), 96):
        v = grid[lo:lo+96]*[np.exp(-q), 1., np.exp(q)]
        answers.append(pair_sum(v, delta, radius))
    u = np.vstack(answers)
    length = np.linalg.norm(grid, axis=1)
    return np.stack([np.sum(u[length <= l+1.e-8], axis=0) for l in LIMITS])


def five(values, h):
    """Energy, force and curvature of a scalar along a logarithmic lattice strain."""
    a, b, c, d, e = values
    return np.array([c, ((a-e)+8.*(d-b))/(12.*h), (16.*(b+d-2.*c)-(a+e-2.*c))/(12.*h*h)])


def electrical(root, strip, charges, q):
    data = []
    xyz = root["body"]["xyz"][None, :, :]
    for h, alpha, cutoff in ((.001, .22, 6.), (.0005, .31, 6.6)):
        values = []
        for j in range(-2, 3):
            cell = basis(root, strip, q+j*h)
            values.append(ew["periodic"](xyz, charges[None, :], cell, alpha, cutoff)["conducting"])
        data.append(five(values, h))
    check(np.max(abs(data[0]-data[1])) < .001, "unresolved Ewald derivatives")
    return np.array(data)


def one(root, ref):
    strip = st["array"](root, ref["code"])
    cell = basis(root, strip)
    grid = images(cell, LIMITS[-1])
    volume = np.linalg.det(cell)
    check(volume > 0. and len(grid) > 1000, "insufficient periodic volume")
    density = KTA/volume
    q = .5*np.log1p(GAMMA**2)
    strains = (0., q) if strip["first"] else (0.,)
    contact = np.stack([cohesive(root["body"], grid, x) for x in strains])
    check(np.max(abs(contact[:, -1, 1:]-contact[:, -2, 1:]))*density < .2,
          "real-space derivative cutoffs disagree")
    second, rows = [], {}
    factor = .5*root["case"]["v"]*KTA/root["body"]["volume"]
    for name, charges in zip(axial_models(), root["charge"], strict=True):
        electric = np.stack([electrical(root, strip, charges, x) for x in strains])
        combined = electric[:, -1]+contact[:, -1]
        local = density*combined[0]
        result = dict(potential_kT=combined[0, 0], T=local[1], C=local[2], electric_T=density*electric[0, -1, 1],
                      half_T=local[1]-.5*density*contact[0, -1, 1],
                      spacing_error=np.max(abs(electric[:, 0]-electric[:, 1]), axis=0).tolist())
        rows[name] = result
        if strip["first"]:
            initial, loaded = factor*combined[:, 1]
            tan = [float(st["pv"]["mechanics"](np.array(0.), root["case"], k)[2])
                   for k in (0., 1.e13)]
            scale = GAMMA/(1.+GAMMA**2)
            second.append(dict(code=strip["code"], model=name, shift=initial, fixed=tan, net=[t+initial for t in tan],
                               C=factor*combined[0, 2], global_T08=loaded, stress_kPa=1000.*loaded*scale,
                               residual_kPa=1000.*(loaded-initial)*scale,
                               coarse_residual_kPa=1000.*factor*scale*np.diff(
                                   electric[:, 0, 1]+contact[:, -2, 1])[0],
                               flipped=bool(result["half_T"]*result["T"] < 0.)))
    return dict(code=strip["code"], volume_A3=volume, centers=len(grid), mechanical=contact.tolist(),
                contact_T=density*contact[0, -1, 1], contact_C=density*contact[0, -1, 2],
                **rows), second


def axial_models():
    return ("mmff", "alternate")


def study():
    root = st["build"](fill["selected"]())
    a, b = [], []
    for t in st["load"]("strips.json")["Q156"]["rows"]:
        row, cases = one(root, t)
        a.append(row)
        b.extend(cases)
    check(len(a) == 4 and len(b) == 4 and max(abs(x["residual_kPa"]-x["coarse_residual_kPa"])
                                               for x in b) < .2, "unresolved preload correction")
    results = [t[k] for t in a for k in axial_models()]
    test = dict(all=all(abs(x["T"]) > 1. for x in results), large=any(abs(x["T"]) > 10. for x in results),
                curvature=all(max(t[k]["C"] for t in a) > 100. for k in axial_models()),
                signs=all(t["mmff"]["T"]*t["alternate"]["T"] > 0. for t in a),
                cost=all(abs(t["contact_T"]) > abs(t[k]["electric_T"]) for k in axial_models() for t in a))
    sensitivity = dict(dominant=sum(abs(x["shift"]) > x["fixed"][0] for x in b) >= 3,
                       negative=any(min(x["net"]) < 0. for x in b), positive=any(max(x["net"]) > 2. for x in b),
                       balanced=any(abs(x["residual_kPa"]) > 25. for x in b),
                       change=any(x["flipped"] for x in b))
    return ev["report"]("prestress", INPUTS, Q166=dict(score=test, center_cutoffs_A=list(LIMITS), cells=a),
                        Q167=dict(score=sensitivity, gamma=GAMMA, cases=b))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "prestress.json"))

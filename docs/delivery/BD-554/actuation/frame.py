"""Q130–133. Equal and opposite molecular populations with distinct attachment kinematics."""
from functools import lru_cache
from itertools import product
from pathlib import Path
import runpy
import sys

import numpy as np
from scipy.optimize import brentq

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
so = ev["model"]("solid")
ca, g, check, fa, MODELS, load = (so[k] for k in ("ca", "g", "check", "fa", "MODELS", "load"))
ex, STEP, Z, PRESSURE = (ca[k] for k in ("ex", "SHEAR", "Z", "PRESSURE"))
H, EPS, RETURN = ex["H"]*1.e6, ex["EPS"], ex["R"]*1.e-6
VOLUME, SHEAR = (.25, .40, .50, .60, .75, .90), (.10, .25, .5, 1., 2.)
AXIAL = (10., 50., 100., 250., 500., 1000., 2000.)
INPUTS = [*ca["INPUTS"], "FRAME_FORECAST.md", "solid.json"]


def rotate(b, r, rule, h, k):
    """Test the pure rotation in the six-contact Cartesian system, including all charge relaxation."""
    axis, test = rule
    t = ((test@r.T)[:, :, None]*axis[:, None, :]-(axis@r.T)[:, :, None]*test[:, None, :]).reshape(len(test), 18)
    loads = t@k
    motion = loads@h[so["ENDS"]]
    residue = t-motion[:, so["ENDS"]]
    m = np.mean(np.sum(loads*residue, axis=1))*b["density"]*4184.
    check(np.max(abs(residue)) < 1.e-6, "rigid target did not rotate as a unit")
    scale = b["density"]*g["charge"]
    out = []
    for i, dip in enumerate(b["dipole"]):
        q = slice(11+3*i, 14+3*i)
        factor = scale*g["field"]
        p = scale*np.mean(axis@dip)
        slope = -scale*np.sum(test*motion[:, q])/len(test)
        chi_l, chi_t = [factor*np.sum(u*(u@h[q, q]))/len(test) for u in (axis, test)]
        check(abs(slope-p) < 1.e-7 and p > 0. and min(chi_l, chi_t) >= 0., "rotation identity lost")
        out.append([p, slope, chi_t, chi_l])
    return m, np.array(out)


def units():
    quality, values, affine = [], [], []
    for raw, body in ca["population"]()[2]:
        b, r, rule, matrices, shell = so["prepare"](raw, body)
        k = 500.*so["spring"](1.5)*shell[1.5]
        one, work, tests = [], [], []
        for base in matrices:
            h = so["replace"](base, so["K"]*so["I"], k)
            width, coefficients = so["response"](b, r, h, k, rule)
            m, point = rotate(b, r, rule, h, k)
            check(np.max(abs((coefficients[:, 2]-3.*g["EPS"])*1.e6-point[:, 2])) < 1.e-12 and
                  np.max(abs(coefficients[:, 3]-point[:, 0])) < 1.e-10, "permittivity or dipole mismatch")
            tests.append([abs(m), *width[:2]])
            one.append(point)
            work.append(coefficients)
        check(np.max(abs(one[1]-one[0])) < 1.e-5 and np.max(abs(np.subtract(tests[0][1:], tests[1][1:]))) < .002,
              "unresolved width or response")
        quality.extend(tests)
        values.append(one[1])
        affine.append(work[1])
    max_m, core, drift = np.max(quality, axis=0)
    pair, alt = np.mean(values, axis=0), np.mean(affine, axis=0)
    base = next(v for v in load("solid.json")["Q127"]["grid"] if v["a"] == 1.5 and v["G"] == 500.)
    check(abs(alt[0, 0]*1.e-6-base["M"]) < .0001 and abs(core-base["core"]) < .0001 and
          abs(drift-base["absolute"]) < .0001, "changed local contacts")
    details = {}
    for name, (p, e, ct, cl), a in zip(MODELS, pair, alt, strict=True):
        details[name] = dict(p=p, e=e, ct=ct, cl=cl, affine_M=a[0]*1.e-6, affine_e=-a[1])
    return details, dict(residual_Pa=max_m, core=core, drift=drift, starts=len(values))


def coefficients(u, v, sign=1., portion=.5):
    check(0. <= v <= 1. and abs(sign) <= 1. and 0. <= portion <= 1., "invalid active fraction")
    return (v*portion*u["p"]*sign, 3.*EPS+v*u["ct"], v*portion*(u["cl"]-u["ct"]))


def point(law, shear, axial, x, field):
    """Return enthalpy, derivatives and voltage-controlled incremental response. MPa and MV/m."""
    p, e0, de = law
    length = np.sqrt(1.+x*x)
    t, dt, d2t = x/length, 1./length**3, -3.*x/length**5
    eps = e0+de*t*t
    ed, ed2 = 2.*de*t*dt, 2.*de*(dt*dt+t*d2t)
    value = .5*shear*x*x+.5*axial*(length-1.)**2-p*t*field-.5*eps*field**2
    stress = shear*x+axial*x*(1.-1./length)-p*dt*field-.5*ed*field**2
    d = p*t+eps*field
    voltage = H*(field+Z*d)
    m = shear+axial*(1.-dt)-p*d2t*field-.5*ed2*field**2
    active = p*dt+ed*field
    mult = 1./(1.+Z*eps)
    return dict(value=value, stress=stress, D=d, V=voltage, M=m+Z*active*active*mult, slope=active*mult,
                cap=eps*mult, energy=value+field*d+.5*Z*d*d)


def preload(law, shear, axial):
    check(shear > 0. and axial >= 0., "nonpositive stiffness")
    p, e0, de = law
    def solve(x):
        t = x/np.sqrt(1.+x*x)
        field = -Z*p*t/(1.+Z*(e0+de*t*t))
        return point(law, shear, axial, x, field)["stress"]+PRESSURE
    return brentq(solve, -max(1., 2.*PRESSURE/shear), 0., xtol=1.e-14)


@lru_cache(maxsize=8)
def load_path(n):
    rows = [ex["loading"](0., j/n, 1.) for j in range(n+1)]
    return np.array(rows).T


def trace(law, shear, axial, n=64):
    pressure, spring, travel = load_path(n)
    mount = preload(law, shear, axial)
    x = mount+np.linspace(0., STEP, n+1)
    p, _, de = law
    length = np.sqrt(1.+x*x)
    c = (shear*x+axial*x*(1.-1./length)+pressure)*length**3
    disc = p*p+4.*de*x*c/length
    check(p > 0. and np.min(disc) > 0., "no continuous inverse")
    field = 2.*c/(p+np.sqrt(disc))
    terms = point(law, shear, axial, x, field)
    v = terms["V"]
    check(abs(v[0]) < 1.e-7 and np.max(abs(terms["stress"]+pressure)) < 1.e-8
          and abs(travel[-1]-1.5) < 1.e-7 and np.min(terms["cap"]) > 0.
          and np.min(terms["slope"]) > 0., "inverse stress or voltage mismatch")
    return dict(x=x, field=field, spring=spring, travel=travel, **terms)


def summary(law, shear, axial):
    path = trace(law, shear, axial)
    x, field, v = (path[k] for k in ("x", "field", "V"))
    minimum = np.min(path["M"]+path["spring"])
    stable = minimum > 0. and path["M"][0] > 0.
    check(not stable or np.min(np.diff(v)) > 0., "nonmonotone stable inverse")
    passed = (stable and max(abs(x)) <= .1 and STEP <= .05 and max(abs(field)) <= 10.
              and min(v) >= -1.e-7 and max(v) <= 50.)
    return dict(mount=x[0], field=max(abs(field)), voltage=v[-1], minimum=minimum, allowed=bool(passed))


def reports(data, v, shear, axial, sign=1., portion=.5):
    records = {m: summary(coefficients(data[m], v, sign, portion), shear, axial) for m in MODELS}
    mismatch = abs(1.-2.*portion)*abs(sign)
    return dict(v=v, G=shear, B=axial, **records, rest=mismatch,
                passes=mismatch <= .05+1.e-12 and all(t["allowed"] for t in records.values()))


def tangent(data, v, shear, affine):
    model = {}
    for m, u in data.items():
        p, eps, _ = coefficients(u, v)
        e = .5*v*u["affine_e"] if affine else p
        charge = e/(1.+Z*eps)
        stiffness = shear+Z*e*charge+(.5*v*u["affine_M"] if affine else 0.)
        supply = (fa["PRESSURE"]+stiffness*STEP)*H/charge
        field = (supply/H-Z*e*STEP)/(1.+Z*eps)
        left = 50.*charge/H-(stiffness+RETURN)*STEP
        model[m] = dict(e=charge*1.e3, M=stiffness, voltage=supply, field=field, available=left,
                        allowed=0. <= supply <= 50. and abs(field) <= 10.)
    return dict(**model, passes=all(v["allowed"] for v in model.values()))


def crossing(data, v, angle):
    # Pure bank volumes, uniform tangential E = 0, equal and opposite normal fields.
    q = np.sin(np.deg2rad(angle))
    out = {}
    for name, u in data.items():
        _, et, de = coefficients(u, v, 1., 1.)
        out[name] = v*u["p"]*q/(et+de*q*q)
    return out


def study():
    data, audit = units()
    a, b = [.3*data[m]["p"]*1.e3 for m in MODELS]
    q130 = dict(motion=audit["core"] <= .3 and audit["drift"] <= 1., cost=audit["residual_Pa"] < 100.,
                charge=12. <= a <= 16. and 5. <= b <= 8., transverse=all(u["cl"] < u["ct"] for u in data.values()),
                symmetry=all(abs(x["p"]-x["e"])*1.e3 < .001 and .5*(x["p"]-x["p"]) == 0. for x in data.values()))
    grid = [reports(data, v, s, b) for v, s, b in product(VOLUME, SHEAR, AXIAL)]
    series = [reports(data, v, s, 0.) for v, s in product(VOLUME, SHEAR)]
    passed = [t for t in grid if t["passes"]]
    usable = lambda t: (t["v"], t["G"])
    zero = {usable(t) for t in series if t["passes"]}
    q131 = dict(middle=any(t["v"] <= .75 and t["G"] >= .25 and t["B"] >= 100. for t in passed),
                dilute=not any(t["v"] <= .4 for t in passed), stiff=not any(t["G"] >= 2. for t in passed),
                axial=any(t["B"] >= 500. for t in passed),
                loss=any(not t["passes"] and usable(t) in zero for t in grid),
                gain=any(usable(t) not in zero for t in passed))
    table = [dict(v=v, G=s, rigid=tangent(data, v, s, False), affine=tangent(data, v, s, True))
             for v, s in product(VOLUME, SHEAR)]
    def at(v):
        return next(t for t in table if t["v"] == v and t["G"] == .5)
    def voltage(kind):
        return max(at(.6)[kind][m]["voltage"] for m in MODELS)
    q132 = dict(free=sum(v["rigid"]["passes"] for v in table) >= 4, affine=not any(v["affine"]["passes"] for v in table),
                slope=all(abs(x["affine_e"]/x["p"]-1.) < .10 for x in data.values()),
                cost=voltage("affine") > 4.*voltage("rigid"),
                available=at(.75)["rigid"]["alternate"]["available"] > 0. > at(.75)["affine"]["alternate"]["available"])
    changes = []
    for t in passed:
        def passes(sign=1., portion=.5):
            return reports(data, t["v"], t["G"], t["B"], sign, portion)["passes"]
        changes.append(dict(v=t["v"], G=t["G"], B=t["B"], five=passes(.90), twenty=passes(.60),
                            drift=passes(portion=.475), across=crossing(data, t["v"], 90.), two=crossing(data, t["v"], 2.)))
    q133 = dict(five=any(t["five"] for t in changes), twenty=bool(changes) and not any(t["twenty"] for t in changes),
                transfer=any(t["drift"] for t in changes),
                across=bool(changes) and all(min(t["across"].values()) > 10. for t in changes),
                two=bool(changes) and all(max(t["two"].values()) > 10. for t in changes))
    return ev["report"]("frame", INPUTS, Q130=dict(score=q130, contacts=data, audit=audit),
                        Q131=dict(score=q131, grid=grid, waived=series), Q132=dict(score=q132, grid=table),
                        Q133=dict(score=q133, effects=changes))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "frame.json"))

"""Q90. Nonlinear loaded, mounted equilibrium of two components with one frozen assignment."""
from math import cos, sin
from pathlib import Path
import runpy
import sys

import numpy as np

ev = runpy.run_path(str(Path(__file__).resolve().with_name("evaluate.py")))
m, app = (ev["model"](k) for k in ("pair", "domain_pad"))
G, K, Z, EPS, check = (m[k] for k in ("G", "K", "Z", "EPS", "check"))
L, V, AREA, H, PRE, RETURN = (app[k] for k in ("L", "V", "AREA", "H", "P", "K"))


def material(lock, scale=1., shape="pair", signs="opposite"):
    check(0. <= lock <= 100. and .25 <= scale <= 1. and shape in m["RATIOS"] and signs in m["SIGNS"],
          "invalid angular assignment")
    r = np.array(m["RATIOS"][shape])
    p = m["base"]["P"]*scale*np.array(m["SIGNS"][signs])
    return r, (r-1.)/r, p, lock*1.e6


def film(material, x, u):
    """Voltage-controlled enthalpy, gradient and Hessian. Coordinates are gamma, theta1, theta2."""
    r, a, p, lock = material
    g, t, w = x
    s, c = np.sin(x[1:]), np.cos(x[1:])
    sc, co = s*c, c*c-s*s
    y = 1.-a*c*c
    b = a*sc
    substrate = .25*np.sum(G*((y*g-2*b)*g+a*(r-1.)*s*s)+K*s*s)
    polarization = .5*(p@s)
    eps = EPS*(3.+2.5*(s@s))
    div = 1.+Z*eps
    f = (u-Z*polarization)/div
    charge = polarization+eps*f
    energy = substrate+.25*lock*(1.-cos(t-w))+(.5*Z*polarization**2-u*polarization-.5*eps*u*u)/div
    dp, de = .5*p*c, 5.*EPS*sc
    grad = np.empty(3)
    grad[0] = .5*G*np.sum(y*g-b)
    grad[1:] = .5*(G*a*((r-1.+g*g)*sc-g*co)+K*sc)-f*dp-.5*f*f*de
    grad[1:] += .25*lock*sin(t-w)*np.array([1., -1.])
    h = np.empty((3, 3))
    h[0, 0] = .5*G*np.sum(y)
    h[0, 1:] = h[1:, 0] = .5*G*a*(2.*g*sc-co)
    diag = .5*(G*a*((r-1.+g*g)*co+4.*g*sc)+K*co+f*p*s-5.*EPS*f*f*co)
    h[1:, 1:] = np.diag(diag)+Z/div*np.outer(dp+f*de, dp+f*de)
    h[1:, 1:] += .25*lock*cos(t-w)*np.array([[1., -1.], [-1., 1.]])
    return energy, grad, h, f, charge


def audit(mat, x, u):
    vectors = np.eye(3)*1.e-6
    plus, minus = [[film(mat, x+sign*v, u) for v in vectors] for sign in (1, -1)]
    _, grad, h, _, charge = film(mat, x, u)
    g2 = np.array([(a[0]-b[0])/.000002 for a, b in zip(plus, minus, strict=True)])
    h2 = np.array([(a[1]-b[1])/.000002 for a, b in zip(plus, minus, strict=True)])
    dv = (film(mat, x, u+100.)[0]-film(mat, x, u-100.)[0])/200.
    error = max(np.max(abs(g2-grad))/1.e6, np.max(abs(h2-h))/1.e6, abs(dv+charge)/.01)
    check(error < 1.e-7, "energy, tangent or charge error")
    return error


def equilibrium(mat, start, mount, u):
    x = start.copy()
    for _ in range(20):
        energy, grad, h, field, charge = film(mat, x, u)
        g = x[0]
        if mount is None:
            force, derivative, y, travel = 0., 0., 0., 0.
        else:
            travel = L*(g-mount)
            force, df, y = app["reaction"](travel)
            derivative = RETURN+df*L/AREA
        grad[0] += PRE+RETURN*travel/L+force/AREA
        h[0, 0] += derivative
        eig = np.linalg.eigvalsh(h)[0]
        check(eig > 0. and max(abs(x)) < .5, "unstable or out-of-range paired response")
        error = max(abs(grad))
        if error < 1.e-5:
            check(abs(field+Z*charge-u) < .001, "unclosed field equation")
            return x, dict(shear=g, angles=x[1:].tolist(), voltage=u*H, field_MVm=field*1.e-6, energy=energy,
                           charge=charge, minimum_MPa=eig*1.e-6, residual=error, receiver_mm=y*1.e3,
                           force_N=force, travel_mm=travel*1.e3, audit=audit(mat, x, u))
        x -= np.linalg.solve(h, grad)
    raise ValueError("paired equilibrium unresolved")


def path(mat, n, voltage=50.):
    check(n in (8, 16, 32) and 0. < voltage <= 50., "outside registered drive")
    x, first = equilibrium(mat, np.zeros(3), None, 0.)
    rows = [first]
    for u in np.linspace(0., voltage/H, n+1)[1:]:
        x, entry = equilibrium(mat, x, first["shear"], u)
        rows.append(entry)
    return rows


def solve(lock, scale=1., shape="pair", signs="opposite"):
    mat = material(lock, scale, shape, signs)
    a, b = (path(mat, n) for n in (8, 16))
    diff = max(abs(x["receiver_mm"]-y["receiver_mm"]) for x, y in zip(a, b[::2], strict=True))
    check(diff < .001, "pair continuation changed travel")
    return dict(lock=lock, scale=scale, mm=b[-1]["receiver_mm"], difference=diff, path=b)


def study():
    load = ev["replay"]["envelope"]
    candidate = load("dipoles.json")["Q32"]["rows"][0]["axial_D"]/11.8
    variants = [("primary", 1.), ("axial", candidate), ("dilute", 9./16.)]
    groups = {key: [solve(l, scale) for l in m["LOCKS"][:5]] for key, scale in variants}
    single = solve(0., shape="identical", signs="same")
    zero = solve(0., shape="identical")
    control = load("domain_pad.json")["Q67"]["deterministic"]
    check(abs(single["mm"]-control["mm"]) < 1.e-6, "different reference motion")
    nominal = groups["primary"][0]["mm"]
    score = dict(stroke=nominal >= 1.5, lock=groups["primary"][2]["mm"] < 1.5,
                 axial=groups["axial"][0]["mm"] >= 1.5, dilution=groups["dilute"][0]["mm"] < 1.5,
                 identical=zero["mm"] < .05, relative=nominal <= .85*control["mm"])
    return ev["report"]("pair-pad", ["PAIR_FORECAST.md", "pair.json", "domain_pad.json", "dipoles.json",
                                    "coupled.json", "inventory.json", "ordinary.json"],
                        Q90=dict(score=score, groups=groups, reference=single, identical=zero))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "pair_pad.json"))

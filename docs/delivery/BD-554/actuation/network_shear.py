"""Q44. Trace energy for an incompressible network in constrained simple shear."""
from math import cos, pi, sin
from pathlib import Path
import runpy
import sys

import numpy as np
from scipy.optimize import brentq, minimize_scalar

ev = runpy.run_path(str(Path(__file__).resolve().with_name("evaluate.py")))
shear = ev["model"]("shear")
p, check = shear["p"], shear["check"]
AMP, PRE, RETURN, K, EPS = (p[k] for k in ("AMP", "PRE", "RETURN", "K", "EPS"))
strip = p["tasks"]["strip"]
GAPS = (.03, .06, .10, .15, .20, .25, .32)
RATIOS = (1., 1.1, 1.2, 1.5, 2.)


def energy(theta, gamma, r, modulus):
    """Trace energy, derivative in strain and derivative in angle. SI throughout."""
    s, c = sin(theta), cos(theta)
    a = (r-1.)/r
    b = 1.-a*c*c
    h = a*c*s
    w = .5*modulus*(b*gamma*gamma-2*h*gamma+a*(r-1.)*s*s)
    slope = modulus*(b*gamma-h)
    torque = modulus*a*((r-1.+gamma*gamma)*s*c-gamma*(c*c-s*s))
    return w, slope, torque


def trace(theta, gamma, r, modulus):
    x, n = np.array([1., 0., 0.]), np.array([cos(theta), 0., sin(theta)])
    ident = np.eye(3)
    deform = ident.copy()
    deform[0, 2] = gamma
    first, last = [ident+(r-1.)*np.outer(v, v) for v in (x, n)]
    return .5*modulus*np.trace(deform@first@deform.T@np.linalg.inv(last)-ident)


def state(modulus, polar, r, ratio, applied, stress, n=180):
    check(1. <= r <= 3. and 1.e5 <= modulus <= 1.e7 and abs(applied) <= AMP
          and 0 <= polar <= .06 and 0. <= ratio <= .02 and 0. <= stress <= 2.e6 and n in (180, 360, 720),
          "trace model outside domain")
    a = (r-1.)/r

    def gamma(t):
        return (a*sin(t)*cos(t)-stress/modulus)/(1.-a*cos(t)**2)

    def gradient(t):
        return p["director_state"](t, applied, ratio, polar, shear=True)[-1]+energy(t, gamma(t), r, modulus)[2]

    points = np.linspace(-pi/2., pi/2., n+1)
    s, c = np.sin(points), np.cos(points)
    g = (a*s*c-stress/modulus)/(1.-a*c*c)
    field = (applied-ratio*polar*s/EPS)/(1.+ratio*(3.+5.*s*s))
    grad = K*s*c-polar*field*c-5*EPS*field*field*s*c
    grad += modulus*a*((r-1.+g*g)*s*c-g*(c*c-s*s))
    slots = np.flatnonzero((grad[:-1] <= 0.) & (grad[1:] > 0.))
    check(len(slots) == 1, "unresolved stationary branches")
    i = slots[0]
    t = brentq(gradient, points[i]-1.e-10, points[i+1]+1.e-10, xtol=1.e-14)
    g = gamma(t)
    f, d = p["director_state"](t, applied, ratio, polar, shear=True)[:2]
    curvature = (gradient(t+1.e-5)-gradient(t-1.e-5))/.00002
    check(abs(energy(t, g, r, modulus)[1]+stress) < .001 and abs(gradient(t)) < .001 and curvature > 10.
          and abs(t) < pi/2-1.e-5 and abs(f+ratio*d/EPS-applied) < .001, "unstable or unresolved reference")
    return dict(theta_rad=t, shear=g, field_MVm=f*1.e-6, D_C_m2=d, stress_kPa=stress*.001,
                relaxed_curvature_MPa=curvature*1.e-6)


def specimen(row, r, order=1., d_nm=0.):
    check(0 < order <= 1., "order out of range")
    return dict(modulus=row["Y_MPa"]*1.e6/3., polar=order*row["P_C_m2"], r=r, ratio=p["series"](d_nm))


def rating(row, r, *, order=1., d_nm=0., n=180):
    params = specimen(row, r, order, d_nm)
    low, high = (state(**params, applied=v, stress=PRE, n=n) for v in (-AMP, AMP))
    free = high["shear"]-low["shear"]
    result = dict(f=row["f"], r=r, G_MPa=params["modulus"]*1.e-6, polar=params["polar"], order=order,
                  d_nm=d_nm, low=low, high=high, free=free, large=max(abs(q["shear"]) for q in (low, high)) > .25)
    if r == 1.:
        check(abs(free) < 1.e-12, "isotropic network has spurious shear")
        return dict(**result, capacity_J_m3=0., min_cm3=None, fixed_peak_mm=0.)
    check(free > 0., "no positive driven increment")

    def stroke(stress):
        return state(**params, applied=AMP, stress=PRE+stress, n=n)["shear"]-low["shear"]

    # For fixed director the tangent modulus is G(1-a cos²θ) <= G.
    # Letting it relax can only increase compliance on a stable branch.
    top = params["modulus"]*free*1.001
    block = brentq(stroke, 0., top)

    def capacity(stress):
        e = stroke(stress)
        return (stress-RETURN*e)*e
    best = minimize_scalar(lambda q: -capacity(q), bounds=(0., block), method="bounded")
    points = [stroke(q) for q in np.linspace(0., block, 41)]
    check(best.success and -best.fun > 0. and np.all(np.diff(points) < 0.) and
          -best.fun >= max(capacity(q) for q in np.linspace(0., block, 21)), "nonmonotone or missed optimum")
    e = stroke(best.x)
    force = strip["LOADED"]*strip["TARGET"]
    travel = strip["TARGET"]+force/strip["SERIES"]
    length = travel/e
    area = force/(strip["ETA"]*(best.x-RETURN*e))
    load_slope = RETURN*travel/strip["TARGET"]/.05+strip["LOADED"]*.05/(5.e-6*strip["ETA"])
    tip = brentq(lambda x: x*travel/strip["TARGET"]/.05-stroke(x*load_slope), 0., block/load_slope)
    return dict(**result, capacity_J_m3=-best.fun, min_cm3=length*area*1.e6, length_mm=length*1.e3,
                area_mm2=area*1.e6, fixed_peak_mm=tip*1.e3, rated_kPa=best.x*.001, block_kPa=block*.001,
                rated_shear=e, layers=shear["geometry"](length*1.e3, length*area*1.e6, d_nm)["layers"])


def source():
    return {q["f"]: q for q in ev["replay"]["envelope"]("coupled.json")["Q33"]["sweep"]}


def study():
    source_rows = source()
    table = [rating(source_rows[f], r) for r in RATIOS for f in GAPS]
    iso, small, heavy = [next(q for q in table if q["f"] == f and q["r"] == r)
                         for f, r in ((.03, 1.2), (.03, 1.5), (.32, 1.2))]
    best = min((q for q in table if q["r"] == 1.5), key=lambda q: q["min_cm3"])
    adverse = rating(source_rows[best["f"]], 1.5, order=.8, d_nm=5.)
    controls = [rating(source_rows[best["f"]], 1.5, **kw) for kw in (dict(order=.8), dict(d_nm=5.))]
    original = ev["replay"]["envelope"]("shear.json")["Q36"]["shear"][0]
    errors, mesh = [], []
    for row in table+[adverse]+controls:
        for key in ("low", "high"):
            s = row[key]
            t, g, r, m = s["theta_rad"], s["shear"], row["r"], row["G_MPa"]*1.e6
            w, dg, dt = energy(t, g, r, m)
            err = [abs(trace(t, g, r, m)-w)]
            h = 1.e-5
            for i, j, a in ((0., h, dg), (h, 0., dt)):
                numeric = (trace(t+i, g+j, r, m)-trace(t-i, g-j, r, m))/(2.*h)
                err.append(abs(numeric-a))
            errors.append(max(err))
        ref = rating(source_rows[row["f"]], row["r"], order=row["order"], d_nm=row["d_nm"], n=360)
        mesh.append(abs(ref["fixed_peak_mm"]-row["fixed_peak_mm"]))
        if row["min_cm3"] is not None:
            mesh.append(abs(ref["min_cm3"]/row["min_cm3"]-1.))
    check(max(errors) < .01 and max(mesh) < .00001, "trace or resolution mismatch")
    score = dict(slope=abs(heavy["free"]/original["free"]-1.) < .1,
                 volume=heavy["min_cm3"] >= 1.1*original["pad"]["min_cm3"], light=iso["min_cm3"] > 5.,
                 reach=small["min_cm3"] < 5. and small["fixed_peak_mm"] < 1.5,
                 optimum=best["f"] < .32, exposure=adverse["min_cm3"] > 1.5*best["min_cm3"])
    return ev["report"]("network_shear", ["TRACE_FORECAST.md", "shear.json", "coupled.json"],
                        Q44=dict(score=score, table=table, best=best, adverse=adverse, controls=controls,
                                 max_trace_error_Pa=max(errors), max_mesh_difference=max(mesh)))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "network_shear.json"))

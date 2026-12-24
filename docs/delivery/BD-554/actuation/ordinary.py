"""Q57. Ideal dry dielectric stack offered the same gap, series element and receiving spring."""
from math import ceil, sqrt
from pathlib import Path
import runpy
import sys

import numpy as np
from numpy.polynomial import Polynomial
from scipy.optimize import brentq

ev = runpy.run_path(str(Path(__file__).resolve().with_name("evaluate.py")))
zero = ev["model"]("zero")
pad, check = zero["graded"]["pad"], zero["check"]
KP, KL, SERIES, PRE, EPS, RETURN = (pad[k] for k in ("KP", "KL", "SERIES", "PRE", "EPS", "RETURN"))
GAP, VOLUME, LENGTH, H = .00025, 4.20e-6, .045, 5.e-6
MODULI = (.2, .5, 1.2, 4., 12.62)


def force_point(y):
    check(0. < y < .003, "outside target travel")
    reaction = KL*y
    delta = .00025*(reaction/5.)**(2./3.)
    x = y+GAP+delta
    force = KP*x+reaction
    travel = x+force/SERIES
    check(abs(5.*((x-y-GAP)/.00025)**1.5-reaction) < 1.e-8, "Hertz force mismatch")
    return dict(load_mm=y*1000., reaction_N=reaction, compression_um=delta*1.e6,
                pad_mm=x*1000., required_N=force, travel_m=travel, work_scale_Pa=force*travel/VOLUME)


def specimen(y_mpa=.50, k=3., preload=PRE):
    check(.2 <= y_mpa <= 15. and 1. <= k <= 30. and 0. <= preload <= PRE, "unknown ordinary film")
    g = y_mpa*1.e6/3.
    lam = brentq(lambda q: g*(q-q**-2)-preload, 1., 1.35, xtol=1.e-14)
    eps = EPS/(1./k+(2.*50.e-9/H)/30.)
    return dict(G=g, k=k, pre=preload, stretch=lam, eps=eps, installed_mm=1000*LENGTH*lam)


def pressure(c, lam, s, field):
    """Positive actuator pressure per reference area for shortening s and voltage per rest thickness."""
    return c["eps"]*field**2/lam**3+c["G"]*(lam-lam**-2)-c["pre"]-RETURN*s


def tangent(c, lam, field):
    return c["G"]*(1.+2.*lam**-3)+RETURN-3.*c["eps"]*field**2/lam**4


def potential(c, s, field):
    lam = c["stretch"]-s
    return (.5*c["G"]*(lam**2+2./lam-3.)+c["pre"]*s+.5*RETURN*s**2
            -.5*c["eps"]*field**2/lam**2)


def target_field(c, task, s):
    lam = c["stretch"]-s
    work = task["work_scale_Pa"]
    return np.sqrt(lam**3*(work/s-pressure(c, lam, s, 0.))/c["eps"])


def target(c, task, length):
    check(.010-1.e-12 <= length <= .200+1.e-12, "outside stack height")
    s = task["travel_m"]/length
    check(0. < s <= .25, "large reference strain")
    lam = c["stretch"]-s
    val = float(target_field(c, task, s))
    force = pressure(c, lam, s, val)*VOLUME/length
    h = 1.e-6
    grad = (potential(c, s+h, val)-potential(c, s-h, val))/(2*h)
    check(abs(force-task["required_N"]) < 1.e-8 and abs(grad+force*length/VOLUME) < .005,
          "energy or load line mismatch")
    # Tangent times lambda^4 increases monotonically with lambda. Testing the thinnest point
    # at maximum drive suffices for the sign over this prescribed approach.
    T = tangent(c, lam, val)
    return dict(reference_mm=length*1000., installed_mm=length*c["stretch"]*1000., compression=s,
                applied_MVm=val*1.e-6, active_MVm=val*c["eps"]/(c["k"]*EPS*lam)*1.e-6,
                rail_V=H*val, area_mm2=1.e6*VOLUME/length,
                continuous_layers=length/H, endpoint_kPa=T*.001, stable_path=T > 0.)


def comparison(c, task):
    first = task["travel_m"]/.2
    last = min(.25, task["travel_m"]/.01)
    s = Polynomial([0., 1.])
    lam = c["stretch"]-s
    # s*epsilon*E^2 is a polynomial. Evaluate both endpoints and every interior real stationary point.
    p = ((c["pre"]*s+RETURN*s*s+task["work_scale_Pa"])*lam**3
         +c["G"]*s*(lam-lam**4))
    roots = (s*p.deriv()-p).roots()
    options = [first, last]+[float(z.real) for z in roots if abs(z.imag) < 1.e-8 and first < z.real < last]
    best = min(options, key=lambda q: target_field(c, task, q))
    static = target(c, task, task["travel_m"]/best)
    bulk = target(c, task, LENGTH)
    grid = np.linspace(first, last, 2001)
    field = target_field(c, task, grid)
    # Compressing from the tensile reference never decreases the restoring stress.
    lower = sqrt(.75**3*2.*sqrt(RETURN*task["work_scale_Pa"])/c["eps"])
    check(lower <= static["applied_MVm"]*1.e6 and
          abs(np.min(field)/(static["applied_MVm"]*1.e6)-1.) < 1.e-5 and
          np.allclose(field**2*c["eps"]*grid, p(grid), rtol=1.e-10), "stationary sizing unresolved")
    actual = target(c, task, min(40000, ceil(static["continuous_layers"]))*H)
    return dict(**c, fixed=bulk, best=static, rounded_up=actual, lower_MVm=lower*1.e-6)


def study():
    task = force_point(.0015)
    rows = [comparison(specimen(y, k, pre), task) for pre in (PRE, 0.) for k in (3., 8.) for y in MODULI]
    a, b, other = rows[0], rows[1], rows[6]
    score = dict(same=all(r["fixed"]["rail_V"] > 50. for r in rows),
                 field=b["fixed"]["applied_MVm"] > 40.,
                 length=b["best"]["applied_MVm"] < .9*b["fixed"]["applied_MVm"],
                 all_heights=min(r["best"]["applied_MVm"] for r in rows) > 10.,
                 soft=a["fixed"]["applied_MVm"] > b["fixed"]["applied_MVm"],
                 stable=other["fixed"]["stable_path"])
    return ev["report"]("ordinary", ["ORDINARY_FORECAST.md", "zero.json"],
                        Q57=dict(score=score, target=task, cases=rows,
                                 dynamic=[target(specimen(k=k), force_point(.00165), LENGTH) for k in (3., 8.)]))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "ordinary.json"))

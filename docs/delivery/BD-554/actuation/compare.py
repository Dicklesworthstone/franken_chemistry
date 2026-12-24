"""Q27. Same field convention and rising load, with self-consistent interfacial capacitance."""
from math import cos, pi, sin
from pathlib import Path
import runpy
import sys

import numpy as np
from scipy.optimize import brentq
from scipy.special import softmax

HERE = Path(__file__).resolve().parent
ev = runpy.run_path(str(HERE/"evaluate.py"))
film, chord, director = [ev["model"](key) for key in ("film", "chord", "director")]
anchor, tasks, KT, CELL = [film[k] for k in ("anchor", "tasks", "KT", "CELL")]
EPS, K = director["EPS"], director["K"]
PRE, RETURN = tasks["PRELOAD"], tasks["RETURN"]
AMP = 1.e7
Y = 10742294.251335755  # fixed Q23 scale in Pa, checked against the live mass inventory in study()
TILT = pi/4.


def series(d_nm):
    """E_applied = E + ratio * D / epsilon0, per active thickness."""
    if not 0. <= d_nm <= 100:
        raise ValueError("interlayer outside study")
    return 2*d_nm/(3*5000.)


def director_state(theta, applied, ratio, polar, *, shear=False):
    s, c = sin(theta), cos(theta)
    er = 3.+5.*s*s
    field = (applied-ratio*polar*s/EPS)/(1.+ratio*er)
    displacement = EPS*er*field+polar*s
    e = .1*sin(2.*theta) if shear else .1*(s*s-.5)
    de = .2*cos(2.*theta) if shear else .2*s*c
    # At fixed external V take partial derivative at fixed displacement,
    # after eliminating the massless electrical coordinate.
    g = .5*K*sin(2.*(theta-(0. if shear else TILT)))-polar*field*c-5*EPS*field*field*s*c
    return field, displacement, e, de, g


def tilted(polar, ratio, applied, stress, *, shear=False):
    def grad(theta):
        _, _, _, de, g = director_state(theta, applied, ratio, polar, shear=shear)
        return g+stress*de
    tilt = 0. if shear else TILT
    theta = np.linspace(tilt-pi/2, tilt+pi/2, 181)
    s, c = np.sin(theta), np.cos(theta)
    f = (applied-ratio*polar*s/EPS)/(1.+ratio*(3.+5.*s*s))
    gradient = .5*K*np.sin(2.*(theta-tilt))-polar*f*c-5*EPS*f*f*s*c
    gradient += .2*stress*np.cos(2.*theta) if shear else .2*stress*s*c
    # Screen for branch coexistence on a one-degree search grid, then refine locally.
    slots = np.flatnonzero((gradient[:-1] <= 0) & (gradient[1:] > 0))
    if len(slots) != 1:
        raise ValueError("unresolved director branch")
    i = int(slots[0])
    t = brentq(grad, theta[i]-.000001, theta[i+1]+.000001, xtol=1.e-14)
    field, displacement, e, _, _ = director_state(t, applied, ratio, polar, shear=shear)
    curvature = (grad(t+.00001)-grad(t-.00001))/.00002
    if curvature < 100. or abs(grad(t)) > .01 or abs(field+ratio*displacement/EPS-applied) > .01:
        raise ValueError("director curvature, field or torque unresolved")
    return dict(strain=e, field_MVm=field/1.e6, D_C_m2=displacement, theta_deg=t*180/pi,
                curvature_MPa=curvature/1.e6)


def rotor(g, span, ratio, applied, stress):
    _, u, e, mu = anchor["coordinates"](g, 3., span=span)

    def state(field):
        p = softmax(-u+(field*mu-stress*CELL*e)/KT)
        return float(p@e), float(3.*EPS*field+p@mu/CELL)

    field = applied if ratio == 0 else brentq(lambda f: f+ratio*state(f)[1]/EPS-applied, -2.e8, 2.e8)
    strain, d = state(field)
    if abs(field+ratio*d/EPS-applied) > .01:
        raise ValueError("molecular field unresolved")
    return dict(strain=strain, field_MVm=field/1.e6, D_C_m2=d)


def endpoint(d_nm, *, polar=.05, grid=None, name="tilted", modulus=Y, shear=False):
    if shear and grid is not None:
        raise ValueError("no shear model for this rotor")
    ratio = series(d_nm)
    span = film["mean_span"](grid) if grid is not None else None

    def state(applied, stress):
        if grid is not None:
            return rotor(grid, span, ratio, applied, stress)
        return tilted(polar, ratio, applied, stress, shear=shear)
    low = state(-AMP, PRE)
    high = state(AMP, PRE)

    def stroke(q):
        return state(AMP, PRE+q)["strain"]-low["strain"]-q/modulus
    free = stroke(0.)
    rating = None
    peak = None
    if free > 1.e-10:
        if not np.all(np.diff([stroke(q) for q in np.linspace(0., modulus*free*1.01, 51)]) < 0):
            raise ValueError("nonmonotone rising load")
        rating = tasks["sizing"](stroke, modulus)
        peak = state(AMP, PRE+rating["rated_kPa"]*1000)
    return dict(name=name, span_A=span, P_C_m2=None if grid is not None else polar, d_nm=d_nm,
                Y_MPa=modulus*1.e-6, low=low, high=high, signed_free=free, rated=peak, rating=rating)


def grids():
    samples, factor = chord["read"]((HERE/"chord_scan.jsonl").read_bytes())
    mp2 = chord["profiles"](samples, factor)["MP2"]
    return dict(MMFF=anchor["load"]()["N2-45"]["grids"][0],
                MP2=chord["law"](samples, mp2, "dipole_D")["grids"][0])


def study():
    if abs(Y-film["material"]()["network"]["phantom_scale_MPa"]*1.e6) > .001:
        raise ValueError("Q23 reference modulus changed")
    sources = grids()
    trials = [endpoint(d, grid=g, name=k) for d in (0., 5., 20., 50.)
              for k, g in (*sources.items(), ("tilted", None))]
    weaker = [endpoint(d, polar=.005) for d in (0., 5., 20., 50.)]
    if any(x["rating"] is None for x in trials+weaker):
        raise ValueError("no positive equilibrium stroke")
    a, b, c = [x["rating"]["pad"]["min_cm3"] for x in trials[:3]]
    score = dict(large=min(a, b) > 20., penalty=b > a, compact=c < 5.,
                 fixed_miss=trials[2]["rating"]["pad"]["fixed_peak_mm"] < 1.5,
                 interlayer=trials[-1]["rating"]["pad"]["min_cm3"] > 2*c,
                 attenuated=weaker[0]["rating"]["pad"]["min_cm3"] > 5.)
    result = dict(score=score, cases=trials, attenuated=weaker)
    return ev["report"]("compare", ["COMPARISON_FORECAST.md", "chord.json", "film.json", "alternatives.json"],
                        Q27=result)


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "comparison.json"))

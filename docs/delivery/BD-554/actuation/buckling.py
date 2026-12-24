"""Q212–214. A clamped test in the passive part of the film, with a separate prestretched control."""
from functools import lru_cache
from pathlib import Path
import runpy
import sys

import numpy as np
from scipy.integrate import solve_bvp
from scipy.linalg import eigh
from scipy.optimize import brentq
from scipy.special import roots_legendre

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
m = ev["model"]("annulus")
check, RATIO, stresses = (m[k] for k in ("check", "RATIO", "stresses"))
load = ev["replay"]["envelope"]
INPUTS = [*m["INPUTS"], "frame_test.json", "BUCKLE_FORECAST.md"]
A = .004
T = 1./RATIO
DEPTH = 66.e-6
MODES = (1, 4, 8, 16, 24, 32, 48)


@lru_cache(maxsize=6)
def quadrature(n):
    x, w = roots_legendre(n)
    return 1.+.5*(x+1.)*(T-1.), .5*(T-1.)*w


def profile(alpha, n=128):
    check(1. <= alpha <= 1.25, "unregistered expansion")
    h0 = m["shoot"](alpha, RATIO, True)[2][0]
    _, interpolate = m["advance"]([alpha], [h0], RATIO, True, True)
    R, w = quadrature(n)
    k, h = interpolate(np.log(R))[:2]
    return dict(alpha=alpha, R=R, w=w, k=k, h=h, y=R*k, cy=w*h, N=stresses(h, k)[0]/k)


def shape(y, alpha, size):
    """Clamped trial basis in current radial coordinates, including derivatives."""
    scale = 2./(T-alpha)
    t = (y-alpha)*scale-1.
    check(max(abs(t)) <= 1.+1.e-9 and 1 <= size <= 64, "wrong clamped basis")
    v = np.polynomial.legendre.legvander(t, size-1)
    dv, ddv = np.zeros_like(v), np.zeros_like(v)
    for j in range(1, size):
        dv[:, j] = (2*j-1)*v[:, j-1]
        ddv[:, j] = (2*j-1)*dv[:, j-1]
        if j > 1:
            dv[:, j] += dv[:, j-2]
            ddv[:, j] += ddv[:, j-2]
    z = t[:, None]
    f, g, h = (1.-z*z)**2, 4.*z*(z*z-1.), 12.*z*z-4.
    return f*v, scale*(g*v+f*dv), scale**2*(h*v+2.*g*dv+f*ddv)


def blocks(p, d, size, current=False):
    """Energy matrices divided by 2πGd A². Test displacement is A times an expansion in the basis."""
    y = p["y"]
    f, g, h = shape(y, p["alpha"], size)
    w = y*p["cy"]
    def gram(x, weights=w):
        return x.T@(x*weights[:, None])
    # For nu=1/2, (w''^2 + w'' w'/r + (w'/r)^2) = .5[(w''+w'/r)^2 + w''^2 + (w'/r)^2].
    angular = g/y[:, None]
    ww = w*(d/A)**2/3.
    if current:
        ww = ww/(p["h"]*p["k"])**3
    bend = .5*(gram(h+angular, ww)+gram(h, ww)+gram(angular, ww))
    geo = gram(g, w*p["N"])
    return bend, geo, gram(g), gram(f)


def direct(p, eps):
    """Finite transverse perturbation. Integrate exactly the change of membrane energy per G."""
    R, y, w, h, k = (p[z] for z in ("R", "y", "w", "h", "k"))
    grad = shape(y, p["alpha"], 1)[1][:, 0]
    def difference(a):
        new = np.sqrt(h*h+(a*h*grad)**2)
        return .5*(new*new-h*h+(new*k)**-2-(h*k)**-2)
    return (R*w)@(difference(eps)+difference(-eps))/eps**2


def terms(alpha, depth, n):
    p = profile(alpha, n)
    cost, geo, _, _ = [q[0, 0] for q in blocks(p, depth, 1)]
    variable = blocks(p, depth, 1, True)[0][0, 0]
    trials = [direct(p, e) for e in (.001, .0005)]
    test = (4.*trials[1]-trials[0])/3.
    check(abs(test-geo) < 1.e-7 and min(cost, variable) > 0. and geo < 0., "transverse variation check failed")
    return dict(stretch=alpha, nominal=cost, variable=variable, geometric=geo, check=abs(test-geo),
                ratio=-geo/cost, deformed=-geo/variable, critical_um=depth*1.e6*np.sqrt(-geo/cost))


def quotient(left, right, count):
    a, b = (x[:count, :count] for x in (left, right))
    vals, modes = eigh(a, b, check_finite=True)
    value, v = vals[-1], modes[:, -1]
    check(abs((v@a@v)/(v@b@v)-value) < 1.e-6*(1.+abs(value)), "unstable generalized eigenvalue")
    return float(value)


def support(size, n):
    def instability(alpha):
        B, N, _, _ = blocks(profile(alpha, n), DEPTH, size)
        return quotient(-N, B, size)-1.
    threshold = brentq(instability, 1., 1.121, xtol=5.e-13)
    check(abs(instability(threshold)) < 1.e-5, "critical stretch unresolved")
    return threshold-1.


def stiffeners(g, n):
    B, N, T0, K = blocks(profile(1.121, n), DEPTH, MODES[-1])
    rows = []
    for count in MODES:
        ratio = quotient(-N, B, count)
        tension = quotient(-N-B, T0, count)*g*DEPTH
        foundation = quotient(-N-B, K, count)*g*DEPTH/A**2
        rows.append(dict(modes=count, ratio=ratio, tension_N_m=tension, foundation_N_m3=foundation))
    for key in ("ratio", "tension_N_m", "foundation_N_m3"):
        check(min(np.diff([r[key] for r in rows])) >= -1.e-6, "trial spaces lost nesting")
    return rows


def stretched(alpha, p):
    """Specified expansion relative to a flat pre-stretch p, both stretches relative to virgin length."""
    check(1. <= p <= 1.40, "unsupported prestretch")
    def boundary(h):
        result, _ = m["advance"]([alpha*p], [h], RATIO, True)
        return result[0, 0]-p
    h = brentq(boundary, .15, 2., xtol=1.e-13)
    return stresses(h, p*alpha)[0], h


def verify_stretch(alpha, p):
    """Solve using the mounted reference and ordinary radial coordinate, independently of shooting."""
    def derivative(r, state):
        pos, h = state
        k = pos/r
        top = 1.+3./(p**6*(h*k)**3)
        bot = 1.+3./(p**6*h**4*k**2)
        return np.array([h, (k-h)/r*top/bot])
    nodes = np.linspace(1., T, 51)
    init = np.array([nodes+(alpha-1.)*(T-nodes)/(T-1.), np.full_like(nodes, 1.-(alpha-1.)/(T-1.))])
    sol = solve_bvp(derivative, lambda a, b: np.array([a[0]-alpha, b[0]-T]), nodes, init, tol=1.e-9)
    check(sol.success, "scaled frame did not converge")
    grid = np.linspace(1., T, 1001)
    r, dr = p*sol.sol(grid)
    k = r/grid
    a, b = stresses(dr, k)[:2]
    return dict(inner=a[0], h=dr[0], radial=min(a/k), hoop=min(b/dr))


def tension_test(row):
    alpha = row["stretch"]
    # At zero inner radial stress h0 = k0^(-1/2). This gives a scalar boundary test.
    def test(p):
        out, _ = m["advance"]([alpha*p], [(alpha*p)**(-.5)], RATIO, True)
        return out[0, 0]-p
    p = brentq(test, 1., 1.40)
    stress, h = stretched(alpha, p)
    second = verify_stretch(alpha, p)
    check(abs(stress) < 1.e-8 and abs(second["inner"]) < 1.e-7 and abs(h-second["h"]) < 1.e-7
          and min(test(v) for v in np.linspace(1., p, 11)[:-1]) > 0., "inconsistent preload")
    total = p*alpha
    g = row["pressure_kPa"]*total**3/(total-total**-5)
    return dict(code=row["code"], pre=p, act=total, ratio=g*m["TANGENT"]/row["reported_slope_kPa"],
                slope_kPa=g*m["TANGENT"], G_kPa=g, **second)


def study():
    inputs = load("frame_test.json")["Q209"]["rows"]
    plate = []
    for case, row in zip(m["SETTINGS"], inputs, strict=True):
        check(case[0] == row["code"], "changed fixture")
        a, b = [terms(row["stretch"], case[4]*1.e-6, n) for n in (64, 128)]
        check(max(abs(a[k]/b[k]-1.) for k in ("geometric", "nominal", "variable")) < 1.e-8,
              "unresolved energy components")
        plate.append(dict(code=case[0], **b))
    a = dict(negative=all(x["ratio"] > 1. for x in plate), main=plate[2]["ratio"] > 100.,
             thick=plate[4]["ratio"] < 50., local=all(x["deformed"] > 1. for x in plate),
             change=any(abs(x["deformed"]/x["ratio"]-1.) > .10 for x in plate))
    thresholds = []
    for size in MODES[:5]:
        root, refined = [support(size, n) for n in (96, 176)]
        check(abs(root/refined-1.) < 1.e-6, "buckling root on quadrature refinement")
        thresholds.append(dict(modes=size, strain=refined))
    g = inputs[2]["ring_G_kPa"]*1000.
    small, full = [stiffeners(g, n) for n in (120, 240)]
    for x, y in zip(small, full, strict=True):
        check(max(abs(x[k]/y[k]-1.) for k in x if k != "modes") < 1.e-5, "support on refinement")
    u = [t["strain"] for t in thresholds]
    b = dict(early=u[3] < .001, single=u[0] >= 1.05*u[3], few=abs(u[2]/u[3]-1.) < .01,
             tension=full[-1]["tension_N_m"] > .1, foundation=full[-1]["foundation_N_m3"] > 1.e6)
    prestretch = [tension_test(x) for x in inputs]
    c = dict(large=prestretch[2]["pre"] > 1.05, finite=max(x["pre"] for x in prestretch) < 1.2,
             signs=min(min(x["radial"], x["hoop"]) for x in prestretch) >= -1.e-7,
             moves=abs(prestretch[2]["slope_kPa"]-19.) > 5.,
             worse=sum(abs(np.log(x["ratio"])) < abs(np.log(y["ratio"]))
                       for x, y in zip(prestretch, inputs, strict=True)) <= 2)
    return ev["report"]("buckling", INPUTS, Q212=dict(score=a, rows=plate),
                        Q213=dict(score=b, thresholds=thresholds, supports=full), Q214=dict(score=c, rows=prestretch))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "buckling.json"))

"""Q73–75. Repeat the axial profiles, testing the full Coulomb sum against competing sign textures."""
from functools import lru_cache
from math import asinh, exp, log, pi, sqrt
from pathlib import Path
import runpy
import sys

import numpy as np
from scipy.special import k0

ev = runpy.run_path(str(Path(__file__).resolve().with_name("evaluate.py")))
nb = ev["model"]("neighbors")
C, check, complement = (nb[k] for k in ("C", "check", "complement"))
D = 6.
B = C*(10./nb["D_PER_EA"])**2/D**3
PERIODS = (22, 24, 28, 32, 40)
X = (0., .25, .5, .75, 1.)
WIDTHS = tuple(range(1, 65)) + tuple(2**i for i in range(7, 14))


def parts(x):
    z, q = complement(x)
    return ((z[:2], q[:2]), (z[2:], q[2:]))


def interactions(u, v, radius, shift=0.):
    """Independent direct interaction. Subtract a constant from the kernel for neutral profiles."""
    z, q = u
    w, p = v
    lateral = np.asarray(radius, float)[..., None, None]
    height = np.asarray(shift, float)[..., None, None]
    dz = z[:, None]-w
    reference = np.hypot(lateral, height)
    check(np.min(reference) > 0., "coincident sites")
    distance = np.hypot(lateral, height-dz)
    check(np.min(distance) > 0., "intersecting profiles")
    delta = (dz*(2.*height-dz))/(distance*reference*(distance+reference))
    return C*np.sum(delta*(q[:, None]*p), axis=(-2, -1))


def row_images(profile, n, alt, modes=20):
    """Nonzero reciprocal modes of a row. The alternating row uses all half-integers."""
    z, q = profile
    scale = np.hypot(np.asarray(n)[:, None, None], (z[:, None]-z)/D)
    k = np.arange(1, modes+1)-(.5 if alt else 0.)
    series = k0(2*pi*k*scale[..., None]).sum(axis=-1)
    return (4*C/D)*np.sum(series*(q[:, None]*q), axis=(1, 2))


def log_row(profile, n):
    z, q = profile
    delta = (z[:, None]-z)/D
    return -(C/D)*(np.log1p((delta/n)**2) * (q[:, None]*q)).sum()


def log_series(profile):
    """Sum the neutral zero mode over n >= 1 by the sinh product."""
    z, q = profile
    x = pi*(z[:, None]-z)/D
    y = np.divide(np.sinh(x), x, out=np.ones_like(x), where=x != 0.)
    return -(C/D)*(np.log(y)*(q[:, None]*q)).sum()


def walls(n, width):
    check(type(width) is int and width >= 1, "invalid stripe width")
    return 1.-abs(n % (2*width)-width)/width


def stripe_log(width):
    """All rows of the common dipole term. Group the logarithm into residue classes modulo 2L."""
    n = np.arange(1, 2*width)
    q = complement(0.)[1][0]
    ratio = np.sinh(pi*(20./D)/(2*width))/np.sin(pi*n/(2*width))
    return -(2*C/D)*q*q*(walls(n, width)@np.log1p(ratio**2))


def sheet(x, depth=24):
    f, g = parts(x)
    n = np.arange(1, depth+1)
    signs = (-1.)**n
    rf, rg = (row_images(p, n, False) for p in (f, g))
    af, ag = (row_images(p, n, True) for p in (f, g))
    extra = rf+signs*ag
    # Check several rows against direct, finite sums. The residual includes the missing dipole tail.
    errors = []
    m = np.arange(-8192, 8193)
    for i in (1, 2, 3, 4):
        d = D*np.hypot(i, m)
        for p, r, a in ((f, rf, af), (g, rg, ag)):
            raw = interactions(p, p, d)
            errors.extend([abs(raw.sum()-log_row(p, i)-r[i-1]), abs(((-1.)**m)@raw-a[i-1])])
    check(max(errors) < 1.e-6, "row transform failed")
    stripes = [stripe_log(w)-2*walls(n, w)@extra for w in WIDTHS]
    # Checkerboard. n = 0 has only the m-odd differences at fixed n, counted in both directions.
    odd = D*np.arange(1, 32768, 2)
    zero = -2.*np.sum(interactions(f, f, odd)-interactions(g, g, odd))
    checker = zero+log_series(g)-log_series(f)+np.sum(signs*(af-ag)+rg-rf)
    i = int(np.argmin(stripes))
    slope = (8192*stripes[-1]-4096*stripes[-2])/log(2.)
    return dict(x=x, stripe=stripes, checker=checker, minimum=stripes[i], width=WIDTHS[i],
                slope=slope, row_error=max(errors))


def single():
    cases = [sheet(x) for x in (0., .5, .75, 1.)]
    alt = [sheet(x["x"], 36) for x in cases]
    diff = max(max(abs(a-b) for a, b in zip(x["stripe"], y["stripe"], strict=True))
               for x, y in zip(cases, alt, strict=True))
    check(diff < 1.e-9, "stripe sum unresolved")
    zero, half, three, whole = cases
    score = dict(lower=half["minimum"] < 0.,
                 wider=half["minimum"] < min(half["stripe"][0], half["checker"]),
                 strength=three["width"] > half["width"], full=whole["minimum"] < 0.,
                 tail=all(abs(c["slope"]/(-4*B)-1.) < .01 for c in cases),
                 control=zero["checker"] < zero["minimum"])
    return dict(score=score, widths=WIDTHS, cases=cases, convergence=diff, b=B)


def tail(P, x, radius, modes):
    """Analytic tail of the path sum. This bounds truncation in exact arithmetic, not roundoff."""
    a = exp(-2*pi*D/P)
    # For m>=1, K0(mt) <= sqrt(pi/(2mt))*exp(-mt). Use an l-infinity shell at radius l.
    charge = sum(abs(complement(x)[1]))
    scale = (4*C/P)*charge**2*sqrt(P/(4.*D))/(1.-a)
    # Half the signed offsets, no more than 8l per shell and horizontal length no more than l.
    left = scale*4*radius*(radius+1)*(2*radius+1)/6*a**(modes+1)/sqrt(modes+1)
    l = radius+1
    right = 4*scale*a**l*(l*l/(1.-a)+2*l*a/(1.-a)**2+a*(1.+a)/(1.-a)**3)
    return left+right


@lru_cache(maxsize=4)
def radial(P, radius, modes):
    check(P in PERIODS and 32 <= radius <= 128 and 32 <= modes <= 128, "outside repeat comparison")
    n, m = np.indices((radius+1, radius+1))
    r = D*np.hypot(n, m)
    k = (2*pi/P)*np.arange(1, modes+1)
    r[0, 0] = D
    kernel = (4.*C/P)*k0(r[..., None]*k)
    kernel[0, 0] = 0.
    return n, m, k, kernel


def patch(P, x, rows=5, columns=6):
    """Signed vertical coupling of two finite, identical footprints at each separation."""
    check(P > 20. and 1 <= rows <= 8 and 1 <= columns <= 8, "intersecting layers or large patch")
    n, m = np.indices((rows, columns)).reshape((2, -1))
    r = D*np.hypot(n[:, None]-n, m[:, None]-m)
    parity = ((n+m) % 2) == 0
    g, h = complement(x), complement(-x)
    out = []
    for gap in (P, 2*P, 3*P):
        aa, bb, ab = (interactions(a, b, r, gap) for a, b in ((g, g), (h, h), (g, h)))
        matrix = np.where(parity[:, None] != parity, ab, np.where(parity, aa, bb))
        check(np.max(abs(matrix-matrix.T)) < 1.e-10, "asymmetric layer interaction")
        out.append(np.linalg.eigvalsh(-matrix)[0])
    return out


def lattice(P, x, radius=64, modes=56, audit=True):
    check(x in X, "unknown contrast")
    n, m, k, kernel = radial(P, radius, modes)
    a, b = complement(x), complement(-x)
    u, v = nb["waves"]([a, b], k)
    aa, bb, ab = (kernel@w for w in (u*u, v*v, u*v))
    odd = ((n+m) % 2) == 1
    mult = (1+(n > 0).astype(int))*(1+(m > 0).astype(int))
    # For the uniform, checker and stripe patterns the same-parity pair has equal AA and BB weight.
    U = mult*np.where(odd, ab, .5*(aa+bb))
    nearest = -ab[1, 0]
    checker = -np.sum(U[odd])
    rows = U.sum(axis=1)
    stripes = [-walls(np.arange(0, radius+1), w)@rows for w in range(1, 65)]
    cost = np.where(odd, ab, np.maximum(aa, bb)).clip(min=0.)
    cost[0, 1] = cost[1, 0] = 0.
    fee = .5*np.sum(n*mult*cost)
    error = tail(P, x, radius, modes)
    i = int(np.argmin(stripes))
    result = dict(P_A=P, x=x, checker=checker, stripe=stripes, minimum=stripes[i], width=i+1, nearest=nearest,
                  path_cost=fee, margin=nearest-fee-error, tail=error)
    if audit:
        # Sum whole copies directly, including both sides. Self-column terms cancel between sign patterns.
        gaps = P*np.arange(-4096, 4097)
        direct = []
        for (g, h), entry, r in [((a, b), ab[0, 1], D), ((a, a), aa[1, 1], D*sqrt(2.)),
                                  ((b, b), bb[1, 1], D*sqrt(2.))]:
            direct.append(abs(interactions(g, h, r, gaps).sum()-entry))
        check(max(direct) < 1.e-6 and error < 1.e-8, "axial image sum failed")
        result.update(image_error=max(direct), patch=patch(P, x))
    return result


def stack():
    cases = {}
    for P in PERIODS:
        for x in X:
            case = cases[P, x] = lattice(P, x)
            other = lattice(P, x, 80, 72, audit=False)
            a, b = [r["stripe"]+[r["checker"], r["margin"]] for r in (case, other)]
            case["difference"] = max(abs(i-j) for i, j in zip(a, b, strict=True))
            check(case["difference"] < 1.e-8, "periodic sum unresolved")
    def uniform(c):
        return min(c["checker"], c["minimum"]) > 0.
    base = nb["states"](complement(.5), complement(-.5), D, 0.)["J"]
    close = cases[22, .5]
    score = dict(close=uniform(close), far=cases[40, .5]["minimum"] < 0., repeat=uniform(cases[24, .75]),
                 rise=all(y > x for x, y in zip([cases[24, x]["stripe"][0] for x in X[:-1]],
                                               [cases[24, x]["stripe"][0] for x in X[1:]], strict=True)),
                 control=cases[22, 0.]["checker"] < 0., images=cases[24, .5]["nearest"] > base)
    sufficient = [r for r in cases.values() if r["margin"] > 0.]
    checks = dict(close=close["margin"] > 0., mid=any(r["P_A"] == 24 for r in sufficient),
                  far=all(r["P_A"] != 40 for r in sufficient),
                  ambiguous=any(uniform(c) and c["margin"] <= 0. for c in cases.values()),
                  layers=all(min(c["patch"]) >= -1.e-9 for c in cases.values()),
                  consistent=bool(sufficient) and all(uniform(c) for c in sufficient))
    return (dict(score=score, cases=list(cases.values()), base_nearest=base),
            dict(score=checks, sufficient=[(r["P_A"], r["x"]) for r in sufficient]))


def study():
    q73 = single()
    q74, q75 = stack()
    return ev["report"]("columns", ["COLUMN_FORECAST.md", "neighbors.json"], Q73=q73, Q74=q74, Q75=q75)


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "columns.json"))

"""Q76. Repeated molecular charge profiles on square columns. Every sign within a column is fixed."""
from functools import lru_cache
from math import exp, pi, sqrt
from pathlib import Path
import runpy
import sys

import numpy as np
from scipy.special import k0

ev = runpy.run_path(str(Path(__file__).resolve().with_name("evaluate.py")))
col = ev["model"]("columns")
C, D, nb, check = (col[k] for k in ("C", "D", "nb", "check"))
PERIODS = (32, 36, 40, 44, 48)


def tail(P, d, q, radius, modes):
    """Q75 shell tail for an arbitrary neutral charge pattern. Uniform in the two allowed offsets."""
    a = exp(-2*pi*d/P)
    scale = (4*C/P)*sum(abs(q))**2*sqrt(P/(4.*d))/(1.-a)
    left = scale*4*radius*(radius+1)*(2*radius+1)/6*a**(modes+1)/sqrt(modes+1)
    l = radius+1
    right = 4*scale*a**l*(l*l/(1.-a)+2*l*a/(1.-a)**2+a*(1.+a)/(1.-a)**3)
    return left+right


@lru_cache(maxsize=4)
def radial(P, d, radius, modes):
    check(24. <= P <= 50. and 5. <= d <= 9. and 48 <= radius <= 128 and 48 <= modes <= 128,
          "column envelope")
    i, j = np.indices((radius+1, radius+1))
    w = (1+(i > 0).astype(int))*(1+(j > 0).astype(int))
    k = 2*pi/P*np.arange(1, modes+1)
    r = d*np.hypot(i, j)
    r[0, 0] = d
    kernel = (4*C/P)*k0(r[..., None]*k)
    kernel[0, 0] = 0.
    return i, j, w, k, kernel


def direct(profile, P, d, half, count=1024):
    z, q = profile
    # Retain only the odd part. Two odd copies give exactly the coefficient of the sign product.
    odd = np.concatenate((z, -z)), .5*np.concatenate((q, -q))
    # Blocks limit temporary storage in a long neutral image sum.
    # Use all four signs with the same axial offset, so the unsummed tail has an O(1/count²) leading term.
    gaps = P*(np.arange(-count, count+1)+.5*int(half))
    return -sum(col["interactions"](odd, odd, d, group).sum() for group in np.array_split(gaps, 128))


def screen(profile, P, half, *, d=D, radius=88, modes=80):
    z, q = profile
    check(type(half) is bool and np.ptp(z) < P and abs(q.sum()) < 1.e-7, "overlap or nonneutral profile")
    i, j, w, k, kernel = radial(P, d, radius, modes)
    s2 = np.square(np.sin(np.outer(k, z))@q)
    odd = (i+j) % 2 == 1
    factor = np.where(np.arange(len(k)) % 2 == 0, -1., 1.)
    u = kernel@s2
    if half:
        u = np.where(odd, kernel@(s2*factor), u)
    nearest = -u[1, 0]
    checker = -np.sum((w*u)[odd])
    rows = (w*u).sum(axis=1)
    stripes = [-col["walls"](np.arange(radius+1), width)@rows for width in range(1, 65)]
    cost = np.maximum(0., u)
    cost[1, 0] = cost[0, 1] = 0.
    path = .5*np.sum(i*w*cost)
    error = tail(P, d, q, radius, modes)
    check(error < 1.e-8, "unresolved distant neighbors")
    width = int(np.argmin(stripes))
    return dict(P_A=P, half=half, nearest=nearest, checker=checker, minimum=stripes[width],
                width=width+1, path=path, margin=nearest-path-error, tail=error)


def roster():
    ids, primary, cases = nb["profiles"]()
    for g, profiles in enumerate(cases):
        for i, profile in enumerate(profiles):
            yield dict(name=ids[i]["name"], seed=ids[i]["seed"], charge=g,
                       primary=(i in primary and g == 0)), profile


def columns():
    probes = list(roster())
    groups = {}
    results, audit = [], []
    for period in PERIODS:
        for meta, profile in probes:
            for half in (False, True):
                row = screen(profile, period, half)
                other = screen(profile, period, half, radius=104, modes=96)
                diff = max(abs(row[k]-other[k]) for k in ("nearest", "minimum", "margin", "checker"))
                check(diff < 1.e-8 and (row["margin"] <= 0. or min(row["checker"], row["minimum"]) > 0.),
                      "inconsistent shell solution")
                if period == 36 and meta["primary"] and meta["name"] == "RFM-5":
                    a = direct(profile, period, D, half, 256)
                    b = direct(profile, period, D, half, 512)
                    error = abs((4.*b-a)/3.-row["nearest"])
                    check(error < 1.e-7, "direct staggered interaction differs")
                    audit.append(dict(half=half, rough=a, refined=b, extrapolated_error=error))
                groups.setdefault((meta["name"], period, half), []).append(row["margin"])
                results.append(dict(**meta, **row, refinement=diff))
    base = [r for r in results if r["primary"] and not r["half"]]
    staggered = [r for r in results if r["primary"] and r["half"]]
    common = [dict(name=name, P_A=p, half=h, low=min(vals), high=max(vals))
              for (name, p, h), vals in groups.items()]
    check(len(results) == 280 and all(len(g) == 4 for g in groups.values()), "incomplete roster")
    scores = dict(registered=all(r["nearest"] < 0. for r in base),
                  favorable=all(any(r["name"] == name and r["nearest"] > 0. for r in staggered)
                                for name in nb["NAMES"]),
                  scale=max(r["nearest"] for r in staggered) > .4407,
                  stripe=any(r["nearest"] > 0. and r["minimum"] < 0. for r in staggered),
                  common=any(c["low"] > 0. for c in common),
                  rfm=next(r["checker"] for r in staggered if r["name"] == "RFM-5" and r["P_A"] == 36) > 0.)
    return dict(score=scores, audit=audit, rows=results, common=common)


def study():
    return ev["report"]("stagger", ["SHIFT_FORECAST.md", "neighbors.json", "columns.json", "junctions.json",
                                    "mesogens.json", "junction_identities.json", "mesogen_identities.json"],
                        Q76=columns())


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "stagger.json"))

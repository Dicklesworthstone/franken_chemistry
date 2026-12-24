"""Q68–69. Reversible angular diffusion and irreducible dissipative mismatch on a thermal population."""
from functools import lru_cache
from math import pi
from pathlib import Path
import runpy
import sys

import numpy as np
from scipy.special import roots_legendre

ev = runpy.run_path(str(Path(__file__).resolve().with_name("evaluate.py")))
d, cancel = (ev["model"](k) for k in ("domains", "cancellation"))
load, check, rec, EPS, Z = (d[k] for k in ("load", "check", "rec", "EPS", "SERIES"))
HZ = rec["FREQUENCIES"]


@lru_cache(maxsize=4)
def rule(order):
    return roots_legendre(order)


def basis(x, w, count):
    """Orthogonalize z p(x) in the stationary measure, differentiating the recurrence exactly."""
    moment = .5*w*(1.-x*x)
    v = np.empty((count, x.size))
    grad = np.empty_like(v)
    for i in range(count):
        a = x*v[i-1] if i else np.ones_like(x)
        b = v[i-1]+x*grad[i-1] if i else np.zeros_like(x)
        for _ in range(2):
            coef = v[:i]@(moment*a)
            a -= coef@v[:i]
            b -= coef@grad[:i]
        norm = np.sqrt(moment@(a*a))
        check(norm > 1.e-8, "singular angular basis")
        v[i], grad[i] = a/norm, b/norm
    check(np.max(abs((v*moment)@v.T-np.eye(count))) < 1.e-9, "angular basis lost orthogonality")
    # The two terms integrate the polar and azimuthal gradients of z p(x) on the unit sphere.
    q = grad*(1.-x*x)-x*v
    stiffness = .5*((q*w)@q.T+(v*w)@v.T)
    return .5*(stiffness+stiffness.T), v@(moment[:, None]*np.column_stack((x, np.ones_like(x))))


def spectrum(law, n, count=36, order=176):
    check(law in ("polar", "headless", "free") and n in d["SIZES"] and 2 <= count <= 96 and
          3*count <= order <= 512, "outside angular spectrum")
    c = d["material"]()
    thermal = c["rt"]/n
    x, w = rule(order)
    energy = .5*(c["C"]-d["K"])*(1.-x*x)
    if law == "polar":
        energy += d["K"]*(1.-x)
    elif law == "headless":
        energy += .5*d["K"]*(1.-x*x)
    else:
        energy *= 0.
    weights = w*np.exp(-energy/thermal)
    weights /= weights.sum()
    stiffness, vector = basis(x, weights, count)
    vals, axes = np.linalg.eigh(stiffness)
    check(np.all(vals > 0.), "nonpositive transverse relaxation rate")
    if law == "free":
        exact = np.arange(1, count+1)*np.arange(2, count+2)
        check(np.max(abs(vals/exact-1.)) < 1.e-8, "incorrect free rotor rates")
    moment = weights@(x*x)
    return dict(law=law, N=n, thermal=thermal, rates=vals*thermal/c["eta"], modes=axes.T@vector,
                A=c["g"]*(1.-moment/3.), eps=EPS*(3.+2.5*(1.-moment)), forces=[c["B"], c["P"]])


def response(spec, hz, slow):
    check(0. <= hz <= 1000. and type(slow) is bool, "unregistered frequency or drag")
    rates = spec["rates"]/(spec["N"]**(1./3.) if slow else 1.)
    v = spec["modes"]*spec["forces"]
    factor = rates/(rates+2j*pi*hz)
    matrix = v.T@(factor[:, None]*v)/spec["thermal"]
    m, e, dielectric = spec["A"]-matrix[0, 0], matrix[0, 1], spec["eps"]+matrix[1, 1]
    a = 1./(1.+Z*dielectric)
    result = (m+Z*a*e*e, e*a, dielectric*a)
    check(abs(e-matrix[1, 0]) < 1.e-10 and result[0].real > 0. and result[2].real > 0.,
          "cross response or storage mismatch")
    return result


def analyze(law, n, static):
    coarse, fine = spectrum(law, n), spectrum(law, n, 72, 352)
    data = {"primary": [], "slow": []}
    m, e, eps = response(fine, 0., False)
    check(abs(m.real*1.e-6-static["M_MPa"]) < 1.e-6 and abs(e.real*1.e3-static["e_mC_m2"]) < 1.e-6
          and abs(eps.real/EPS-static["relative"]) < 1.e-6, "thermal static derivatives changed")
    errors = []
    for label, rows in data.items():
        slow = label == "slow"
        for hz in HZ:
            first, second = (response(s, hz, slow) for s in (coarse, fine))
            errors.append(max(abs(x-y)/k for x, y, k in zip(first, second, (1.e6, .01, 50.*EPS), strict=True)))
            m, e, eps = second
            loss = cancel["residual"](second)
            pair = rec["pair"]
            rows.append(dict(hz=hz, M_MPa=pair(m, 1.e-6), e_mC_m2=pair(e, 1.e3), phase_deg=np.angle(e, deg=True)
                             if abs(e) > 1.e-12 else None, clamped=pair(eps, 1./EPS), **loss))
    check(max(errors) < 1.e-5, "angular mode count unresolved")
    return dict(N=n, fundamental_Hz=fine["rates"][0]/(2.*pi), max_scaled_error=max(errors), **data)


def study():
    spectrum("free", 1)
    ref = load("domains.json")["Q66"]["cases"]
    groups = {}
    for law in ("polar", "headless"):
        groups[law] = [analyze(law, n, static) for n, static in zip(d["SIZES"], ref[law], strict=True)]
    primary = [r["primary"][1] for r in groups["polar"]]
    slow = [r["slow"][1] for r in groups["polar"]]
    a, b = (np.array([r["e_mC_m2"]["magnitude"] for r in group]) for group in (primary, slow))
    old = cancel["source"](10.)
    target = abs(old[1])*1.e3
    prior = cancel["residual"](old)
    first = next((n for n, e in zip(d["SIZES"], a, strict=True) if abs(e/target-1.) <= .05), None)
    phase = primary[-1]["phase_deg"]-np.angle(old[1], deg=True)
    score68 = dict(match=first == 64, gain=a[4] > 10.*a[0], monotone=min(np.diff(a)) > 0.,
                   peak=0 < np.argmax(b) < len(b)-1, slow=b[-1] < .5*a[-1], phase=abs(phase) < 2.)
    swing = [abs(r["primary"][-1]["remainder"]-r["primary"][0]["remainder"]) for r in groups["polar"]]
    all_h = [y for r in groups["headless"] for k in ("primary", "slow") for y in r[k]]
    score69 = dict(single=primary[0]["remainder"] > .36, many=primary[4]["remainder"] < .1,
                   dispersion=max(swing) > .1, field=abs(primary[6]["field_V_m"]/prior["field_V_m"]-1.) < .1,
                   mimic=any(.2 <= r["remainder"] <= .5 for r in primary),
                   headless=all(abs(r["remainder"]-1.) < 1.e-9 and r["e_mC_m2"]["magnitude"] < 1.e-8
                                and r["M_MPa"]["imag"] > 0. and r["clamped"]["imag"] < 0. for r in all_h))
    return ev["report"]("dispersion", ["DISPERSION_FORECAST.md", "domains.json", "coupled.json",
                                      "inventory.json", "reciprocal.json", "cancellation.json"],
                        Q68=dict(score=score68, first=first, phase_error_deg=phase, groups=groups),
                        Q69=dict(score=score69, change=swing, reference=prior))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "dispersion.json"))

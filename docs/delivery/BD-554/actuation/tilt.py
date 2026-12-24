"""Q77–78. Electrostatic stiffness of a prescribed polar reference, including the charge on the tails."""
from functools import lru_cache
from math import pi
from pathlib import Path
import runpy
import sys

import numpy as np
from scipy.special import k1, polygamma

ev = runpy.run_path(str(Path(__file__).resolve().with_name("evaluate.py")))
st, dom = (ev["model"](n) for n in ("stagger", "domains"))
check, nb, C, D = (st[k] for k in ("check", "nb", "C", "D"))
MAT = dom["material"]()
P = 1.e30/(MAT["sites"]*dom["NA"]*D**2)
MPA = MAT["rt"]*1.e-6
EPS = dom["EPS"]


def internal(profile, period=P):
    """In-column angular second derivative, including both signs of every nonzero repeat."""
    z, q = profile
    delta = z[:, None]-z
    a = delta/period
    check(np.max(abs(a)) < 1., "column contacts not separated")
    first = polygamma(1, 1.+a)-polygamma(1, 1.-a)
    second = polygamma(2, 1.+a)+polygamma(2, 1.-a)
    return C*(q@((a*first+.5*a*a*second)/period)@q)


def direct(profile, period, half, radius, count):
    """Hessian by exact pair derivatives in real space. Average the two transverse directions."""
    z, q = profile
    delta = z[:, None]-z
    weights = q[:, None]*q
    images = np.arange(-count, count+1)
    if radius == 0.:
        check(not half, "in-column shift")
        images = images[images != 0]
    r = radius**2
    result = np.zeros(3)
    for g in np.array_split(images, max(1, len(images)//32)):
        x = (g[:, None, None]+.5*half)*period+delta
        inv = 1./(x*x+r)
        h = weights*inv*np.sqrt(inv)
        result += [.5*r*np.sum(h*(3*x*x*inv-1.)),
                   -1.5*r*np.sum(h*x*delta*inv),
                   np.sum(h*(delta*delta*(1.5*r*inv-1.)+delta*x))]
    return C*result


def form(profile, k):
    """B(k)=|sum of q exp(ikz)|² and derivatives in k. Keep both even and odd terms."""
    z, q = profile
    phase = np.exp(1j*np.outer(k, z))
    f, a, b = (phase@(q*(1j*z)**i) for i in range(3))
    return np.vstack([abs(f)**2, 2*(a*f.conj()).real, 2*((b*f.conj()).real+abs(a)**2)])


@lru_cache(maxsize=4)
def derivatives(period, d, radius, modes):
    i, j, w, k, kernel = st["radial"](period, d, radius, modes)
    r = d*np.hypot(i, j)
    r[0, 0] = d
    first = (4*C/period)*k1(r[..., None]*k)
    first[0, 0] = 0.
    phase = np.where((i+j) % 2 == 1, -1., 1.)[..., None]**np.arange(1, modes+1)
    return w, k, r, kernel, first, phase


def curvature(profile, half, period=P, d=D, radius=64, modes=64):
    w, k, r, K, K1, phase = derivatives(period, d, radius, modes)
    b, db, ddb = form(profile, k)
    u, v = (K*phase, K1*phase) if half else (K, K1)
    # Average complete square shells. The zero wavenumber log is harmonic away from the column.
    # Tilt has delta²*dzz and -delta*dx. The shear/tilt term in the energy is -B gamma theta.
    rows = np.stack([-.5*r*r*(u@(k*k*b)), .5*r*(v@(k*k*db)),
                     -(u@(.5*k*k*ddb+k*db))])
    near = rows[:, 1, 0].copy()
    lateral = .5*np.sum(rows*w, axis=(1, 2))
    axial = np.array([0., 0., .5*internal(profile, period)])
    return lateral+axial, near, axial


def response(stiffness, polar):
    """Bare active and series-film response of a jointly stable two-variable quadratic."""
    a, b, c = stiffness
    matrix = np.array([[a, -b], [-b, c]])
    minimum = np.linalg.eigvalsh(matrix)[0]
    result = dict(A_MPa=a, B_MPa=b, C_MPa=c, minimum_MPa=minimum, stable=minimum > 1.e-8)
    if not result["stable"]:
        return dict(**result, reason="No positive definite active reference for this local comparison.")
    e = b*polar/c
    shear = (a-b*b/c)*1.e6
    dielectric = 3.*EPS+polar**2/(1.e6*c)
    factor = 1./(1.+dom["SERIES"]*dielectric)
    rail = shear+dom["SERIES"]*factor*e*e
    # Check with the pre-existing constrained three-equation solution, including continuity.
    ref = dict(MAT, A=a*1.e6, B=b*1.e6, C=c*1.e6, P=polar)
    M, E, U = dom["rec"]["harmonic"](ref, 0.)
    check(np.allclose([rail, e*factor, dielectric*factor], [M, E, U], rtol=1.e-10, atol=1.e-18),
          "inconsistent loaded charge response")
    return dict(**result, active_e_mC_m2=e*1.e3, rail_e_mC_m2=e*factor*1.e3, active_M_MPa=shear*1.e-6,
                rail_M_MPa=rail*1.e-6, active_pm_V=e*1.e12/shear, rail_pm_V=e*factor*1.e12/rail)


def real_check(profile, half, radius, expected):
    a, b = (direct(profile, P, half, radius, count) for count in (96, 192))
    error = abs((4*b-a)/3.-expected)
    check(max(error) < 1.e-4 and max(abs(b-expected)) < 1.e-3, "inconsistent real and reciprocal derivatives")
    return dict(radius_A=radius, raw_difference=max(abs(a-b)), extrapolated_error=max(error))


def calculate():
    baseline = 1.e-6*np.array([MAT[k] for k in "ABC"])
    terms, cases = [], []
    for meta, profile in st["roster"]():
        if meta["name"] != "RFM-5":
            continue
        moment = nb["moment"](profile)
        polar = moment*dom["DEBYE"]*MAT["sites"]*dom["NA"]
        penalty = np.array([0., 0., polar*polar/(3.*EPS)*1.e-6])
        original = response(baseline, polar)
        for half in (False, True):
            coeff, near, axial = curvature(profile, half)
            refined, _, _ = curvature(profile, half, radius=88, modes=88)
            change = max(abs(refined-coeff))
            check(change < 1.e-8, "electrostatic stiffness unresolved")
            sign = st["screen"](profile, P, half)
            audits = [real_check(profile, half, D, near)]
            if not half:
                audits.append(real_check(profile, False, 0., 2.*axial))
            a, b, c = refined*MPA
            terms.append(dict(**meta, half=half, moment_D=moment, sign=sign, A_MPa=a, B_MPa=b, C_MPa=c,
                              axial_C_MPa=axial[2]*MPA, lateral_C_MPa=c-axial[2]*MPA,
                              penalty_MPa=penalty[2], change=change, direct=audits))
            mixed = baseline+MPA*refined
            cases.append(dict(**meta, half=half, margin=sign["margin"], P_C_m2=polar,
                              original=original, mixed=response(mixed, polar),
                              added=response(mixed+penalty, polar)))
    check(len(terms) == 8 and sum(x["primary"] for x in terms) == 2, "missing polar probes")
    same, shifted = [x for x in terms if x["primary"]]
    main = next(x for x in cases if x["primary"] and x["half"])
    half_b = np.array([x["B_MPa"] for x in terms if x["half"]])
    ratio = abs(half_b/shifted["B_MPa"])
    scores = dict(unstaggered=same["A_MPa"] < 0., shifted=shifted["A_MPa"] > 0.,
                  strong=abs(shifted["B_MPa"]) > 1., locked=shifted["C_MPa"] > 2.,
                  sign=min(half_b) > 0. or max(half_b) < 0., spread=min(ratio) <= .5 or max(ratio) >= 2.)
    m = main["mixed"]
    extra = main["added"]
    def passed(row):
        return (row["margin"] > 0. and row["mixed"]["stable"]
                and abs(row["mixed"]["rail_e_mC_m2"]) >= 10.)
    observed = dict(unstable=any(not x["mixed"]["stable"] for x in cases if not x["half"]),
                    stable=m["stable"], loss=m["stable"] and
                    abs(m["rail_e_mC_m2"]) < .5*abs(main["original"]["rail_e_mC_m2"]),
                    sign=any(not x["mixed"]["stable"] or
                             x["mixed"]["rail_e_mC_m2"]*x["original"]["rail_e_mC_m2"] < 0.
                             for x in cases if x["half"]),
                    open=m["stable"] and extra["stable"] and
                    abs(extra["active_e_mC_m2"]) < .75*abs(m["active_e_mC_m2"]),
                    no_common=not any(all(passed(c) for c in cases if c["half"] == h) for h in (False, True)))
    return dict(score=scores, period_A=P, scale_MPa=MPA, cases=terms), dict(score=observed, cases=cases)


def study():
    a, b = calculate()
    return ev["report"]("tilt", ["SHIFT_FORECAST.md", "stagger.json", "mesogens.json", "inventory.json",
                                 "junctions.json", "coupled.json", "reciprocal.json"], Q77=a, Q78=b)


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "tilt.json"))

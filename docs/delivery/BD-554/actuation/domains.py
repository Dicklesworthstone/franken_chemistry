"""Q65–66. Equilibrium fluctuation requirement and a finite-region polar shear model."""
from functools import lru_cache
from math import ceil, sqrt
from pathlib import Path
import runpy
import sys

import numpy as np
from scipy.special import roots_legendre

ev = runpy.run_path(str(Path(__file__).resolve().with_name("evaluate.py")))
rec, inv = (ev["model"](k) for k in ("reciprocal", "inventory"))
check, load = inv["check"], ev["replay"]["envelope"]
EPS, K, net = (rec[k] for k in ("EPS", "K", "net"))
TEMP, R, NA, DEBYE = (inv[k] for k in ("TEMP", "R", "NA", "DEBYE"))
SIZES = tuple(2**i for i in range(9))
LAWS = ("polar", "headless", "sector")
SERIES = 2.*50.e-9/(5.e-6*30.*EPS)


@lru_cache(maxsize=2)
def material(f=.32):
    check(f in (.32, .03), "different mass fraction")
    m = load("inventory.json")["Q31"]["nominal"]["masses_kg_mol"][0]
    sites = 1200.*(1.-f)/m
    c = rec["constants"](net["source"]()[f])
    check(abs(c["P"]-sites*NA*DEBYE*11.8) < 1.e-10 and abs(c["C"]-c["B"]**2/c["A"]-K) < 1.e-4,
          "different site count or free curvature")
    return dict(**c, sites=sites, rt=sites*R*TEMP, g=1.5*c["A"])


def needed(f, order, transverse, boundary, dipole=11.8):
    check(0. < order <= 1. and type(transverse) is bool and boundary in ("clamped", "free")
          and 0. < dipole < 50., "invalid order or curvature")
    c = material(f)
    curvature = c["C"] if boundary == "clamped" else K
    saturation = c["sites"]*NA*DEBYE*dipole
    target = (order*saturation)**2/curvature
    local = (1.-order**2)/(2. if transverse else 1.)
    if local == 0.:
        return dict(minimum=None, reason="No finite independent group can have that derivative.")
    single = c["sites"]*NA*(DEBYE*dipole)**2/(R*TEMP/NA)*local
    ratio = target/single
    check(abs(ratio/(c["rt"]*order**2/(curvature*local))-1.) < 1.e-12, "moment cancellation failed")
    minimum = ceil(ratio)
    return dict(minimum=minimum, unrounded=ratio, target_relative=target/EPS,
                independent_ceiling_relative=single/EPS, variance_limit=local,
                occupied_nm3=minimum*1.e27/(c["sites"]*NA))


def witness(sizes, p, transverse):
    """Fixed cone at x=p, two or four azimuths. Sum responses of independent equal-site groups."""
    check(0. < p < 1. and len(sizes) > 0 and all(type(n) is int and 1 <= n <= 2048 for n in sizes),
          "invalid group")
    z = sqrt(1.-p*p)*np.array([1., -1., 0., 0.] if transverse else [1., -1.])
    def mean(h):
        total = 0.
        for n in sizes:
            w = np.exp(h*n*z)
            total += n*(w@z)/w.sum()
        return total/sum(sizes)
    step = 1.e-5/max(sizes)
    direct = (mean(step)-mean(-step))/(2.*step)
    exact = np.var(z)*sum(n*n for n in sizes)/sum(sizes)
    check(abs(direct/exact-1.) < 1.e-8 and exact <= max(sizes)*np.var(z)+1.e-12,
          "cone calculation inconsistent")
    return dict(sizes=sizes, p=p, azimuths=len(z), derivative=exact, maximum=max(sizes)*np.var(z))


def bound():
    other = load("dipoles.json")["Q32"]["rows"][0]["axial_D"]
    cases, rows, errors = [], {}, []
    for f in (.32, .03):
        for p in (.5, .8, .9, .95, .99, 1.):
            for t in (True, False):
                for b in ("clamped", "free"):
                    val = needed(f, p, t, b)
                    alt = needed(f, p, t, b, other)
                    errors.append(val["minimum"] != alt["minimum"] or
                                  abs(val.get("unrounded", 0.)-alt.get("unrounded", 0.)) > 1.e-10)
                    rows[f, p, t, b] = val["minimum"]
                    cases.append(dict(f=f, p=p, transverse=t, boundary=b, **val))
    examples = [witness(a, .90, t) for t in (True, False) for a in ([11, 11], [1, 3, 7, 11])]
    score = dict(clamped=rows[.32, .9, True, "clamped"] > 10, free=rows[.32, .95, True, "free"] > 30,
                 flexible=rows[.32, .8, False, "clamped"] > 2,
                 sparse=rows[.03, .95, True, "clamped"] > 1.5*rows[.32, .95, True, "clamped"],
                 cancel=not any(errors), perfect=all(m is None for k, m in rows.items() if k[1] == 1.))
    return dict(score=score, cases=cases, examples=examples)


@lru_cache(maxsize=12)
def grid(law, order):
    check(law in LAWS and order in (32, 48, 64, 96, 128), "unknown angular grid")
    x, w = roots_legendre(order)
    if law == "sector":
        x = .5*(x+1.)
    phi = 2.*np.pi*np.arange(order)/order
    z = (np.sqrt(1.-x*x)[:, None]*np.cos(phi)).ravel()
    x = np.repeat(x, order)
    w = np.repeat(w/(2*order), order)
    c = material()
    g = c["g"]
    cold = (K*(1.-x) if law == "polar" else .5*K*(1.-x*x))+.5*(c["C"]-K)*(1.-x*x)
    return x, z, w, cold, g*(1.-x*x/3.), c["B"]*x*z, EPS*(3.+5.*z*z)


def average(law, n, gamma, field, order=64, dipole=11.8):
    """Active potential at fixed strain and field. Average moments before closing the passive layer."""
    check(type(n) is int and 1 <= n <= 256 and abs(gamma) < .35 and abs(field) <= 2.e7
          and 5. <= dipole <= 15., "outside active model")
    x, z, w, cold, a, b, eps = grid(law, order)
    c = material()
    energy_scale = c["rt"]/n
    pol = c["P"]*(dipole/11.8)*z
    energy = cold+(.5*a*gamma-b)*gamma-(pol+.5*eps*field)*field
    low = energy.min()
    weights = w*np.exp((low-energy)/energy_scale)
    total = weights.sum()
    weights /= total
    stress = a*gamma-b
    d = pol+eps*field
    t, charge = weights@stress, weights@d
    dt, dd = stress-t, d-charge
    mech = weights@a-weights@(dt*dt)/energy_scale
    cross = -(weights@(dt*dd))/energy_scale
    dielectric = weights@eps+weights@(dd*dd)/energy_scale
    f = 1./(1.+SERIES*dielectric)
    return dict(x=weights@x, z=weights@z, E=field, stress=t, D=charge,
                potential=low-energy_scale*np.log(total), M=mech, e=cross, eps=dielectric,
                stack_M=mech+SERIES*f*cross**2, stack_e=cross*f, stack_eps=dielectric*f)


def coefficients(law, n, order):
    def avg(g, v):
        return average(law, n, g, v, order)
    row = avg(0., 0.)
    check(abs(row["D"]) < 1.e-10 and abs(row["stress"]) < 1.e-5 and row["stack_M"] > 0. and row["eps"] > 0.,
          "unresolved reference")
    g, f = 1.e-6, 50.
    gp, gm, ep, em = avg(g, 0.), avg(-g, 0.), avg(0., f), avg(0., -f)
    errors = [(gp["stress"]-gm["stress"])/(2.*g)/row["M"]-1.,
              ((gp["D"]-gm["D"])/(2.*g)-row["e"])/.01,
              ((em["stress"]-ep["stress"])/(2.*f)-row["e"])/.01,
              (ep["D"]-em["D"])/(2.*f)/row["eps"]-1.]
    check(max(map(abs, errors)) < 1.e-6, "thermal response differs from finite derivatives")
    return dict(N=n, order=row["x"], M_MPa=row["stack_M"]*1.e-6, e_mC_m2=row["stack_e"]*1.e3,
                relative=row["stack_eps"]/EPS, active_relative=row["eps"]/EPS,
                active_e_mC_m2=row["e"]*1.e3, finite_error=max(map(abs, errors)))


def ensemble():
    cases = {}
    for law in LAWS:
        cases[law] = {}
        for n in SIZES:
            a = coefficients(law, n, 64)
            b = coefficients(law, n, 128)
            diff = max(abs(b[k]-a[k]) for k in b if k != "finite_error")
            check(diff < 1.e-5, "unresolved orientation distribution")
            cases[law][n] = dict(b, quadrature_error=diff)
    ref = load("reciprocal.json")["Q53"]["static"][0]
    base = ref["slope_mC_m2"]
    po, hd, se = (cases[k] for k in LAWS)
    first = next((n for n in SIZES if abs(po[n]["e_mC_m2"]/base-1.) <= .05), None)
    score = dict(single=po[1]["order"] < .4, alignment=po[16]["order"] > .90,
                 lag=po[16]["e_mC_m2"] < .9*base, convergence=first is not None and first >= 32,
                 headless=max(abs(r["e_mC_m2"]) for r in hd.values()) < 1.e-8 and
                 max(r["relative"] for r in hd.values()) >= .9*ref["clamped_relative"],
                 sector=se[4]["e_mC_m2"] > 1.2*po[4]["e_mC_m2"])
    return dict(score=score, first_within_5pct=first, cases={k: list(v.values()) for k, v in cases.items()})


def study():
    return ev["report"]("domains", ["DOMAIN_FORECAST.md", "coupled.json", "inventory.json", "dipoles.json",
                                    "reciprocal.json", "support.json"], Q65=bound(), Q66=ensemble())


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "domains.json"))

"""Q137–140. Crossing strips, a finite pivot, exposed side charge, and the cost of a sliding fit."""
from itertools import product
from pathlib import Path
import runpy
import sys

import numpy as np
from scipy.optimize import brentq

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
lat = ev["model"]("lattice")
fr, MODELS, load, check, EPS = (lat[k] for k in ("fr", "MODELS", "load", "check", "EPS"))
Z, H, PRESSURE, STEP = (fr[k] for k in ("Z", "H", "PRESSURE", "STEP"))
HEIGHTS = (.5, 1., 2.)
SLIP = (0., 1.e12, 1.e13, 1.e14, 1.e15)
INPUTS = [*lat["INPUTS"], "lattice.json", "PIVOT_FORECAST.md"]


def candidates(frame, sample):
    ref = frame["Q130"]
    contacts = ref["contacts"]
    spread = sample["Q136"]["scatter"]
    tests = {(x["G"], x["B"], x["a"]): x for x in sample["Q135"]["grid"]}
    basis = {(x["G"], x["B"]): x["by_size"] for x in sample["Q134"]["sizes"]}
    table = {}
    for pitch in lat["PITCH"]:
        values = []
        for t in frame["Q131"]["grid"]:
            if not t["passes"]:
                continue
            s, b, v = t["G"], t["B"], t["v"]
            flags = []
            for n in lat["SIZES"]:
                m = lat["metrics"](basis[s, b][str(n)], pitch, ref["audit"], spread["max_A"])
                f = lat["fields"](contacts, spread, pitch, v, m["xy"])
                flags.append(bool(f["passes"] and m["lever"]))
                if n == lat["N"]:
                    old = next(j for j in tests[s, b, pitch]["fields"] if j["v"] == v)
                    check(flags[-1] == old["joint"], "changed finite block")
            values.append(dict(a=pitch, v=v, G=s, B=b, sizes=flags, common=all(flags)))
        table[pitch] = values
    return table


def geometry(row, h, full):
    a, v, s, b = (row[t] for t in ("a", "v", "G", "B"))
    w = a if full else .95*a
    r = a*np.sqrt(s/b)
    gp = s*h*a**3/(np.pi*r**4)
    t = a/2.-h
    check(t > 0. and h > 0. and min(s, b) > 0., "no room for strips")
    phi = v*a*a/(2.*w*t)
    strip = b*a*a/(w*t)
    pad = 2.*np.pi*r*r*h/a**3
    check(abs(gp*np.pi*r**4/(h*a**3)-s) < 1.e-9 and abs(gp*np.pi*r*r/(2.*h*a)-b/2.) < 1.e-7
          and abs(strip*w*t/(a*a)-b) < 1.e-8 and abs(2.*w*t*phi/(a*a)-v) < 1.e-8,
          "pivot, volume or axial work mismatch")
    limits = (r >= 1., 2.*r <= w, h <= r, phi <= .85, gp <= 1000., strip <= 1000.)
    return dict(a=a, v=v, G=s, B=b, h=h, full=full, r=r, Gp=gp, width=w, t=t, phi=phi, axial=strip,
                pad_fraction=pad, strip_fraction=2.*w*t/a**2, limits=list(limits), dimensions=all(limits))


def mechanics(x, case, slip):
    """Exact centerline stretch and relative displacements on both disks."""
    s, b = case["G"], case["B"]
    l = np.sqrt(1.+x*x)
    a = 1.-1./l
    energy = .5*b*(l-1.)**2
    stress = b*x*a
    tangent = b*(1.-1./l**3)
    if case["full"]:
        d = slip*case["t"]*1.e-15  # Pa/m times nm in MPa
        energy += .25*s*(x*x+(x/l)**2)+.5*b*a*a+.5*d*(x/l)**2
        stress += .5*s*x+(.5*s+d)*x/l**4+b*a*x/l**3
        tangent += .5*s+(.5*s+d)*(1.-3.*x*x)/l**6+b*(x*x/l**6+a*(1.-2.*x*x)/l**5)
    else:
        check(slip == 0., "side stiffness requires full contact")
        energy += .25*s*(x*x+2.*a)
        stress += .5*s*x*(1.+1./l**3)
        tangent += .5*s*(1.+(1.-2.*x*x)/l**5)
    return energy, stress, tangent


def distortion(x, full):
    inv = 1./np.sqrt(1.+x*x)
    inv = inv*inv if full else inv
    return np.stack([np.stack([inv-1., x], axis=-1), np.stack([-x*inv, 0.*x], axis=-1)], axis=-2)


def solution(law, case, slip=0., n=64):
    """Solve at zero terminal voltage, then prescribe receiver displacement with the exact load relation."""
    p, e0, de = law
    def equilibrium(x):
        t = x/np.sqrt(1.+x*x)
        field = -Z*p*t/(1.+Z*(e0+de*t*t))
        return PRESSURE+mechanics(x, case, slip)[1]+fr["point"](law, 0., 0., x, field)["stress"]
    mount = brentq(equilibrium, -.5, 0., xtol=1.e-14)
    x = mount+np.linspace(0., STEP, n+1)
    applied, spring, travel = fr["load_path"](n)
    value, stress, tangent = mechanics(x, case, slip)
    length = np.sqrt(1.+x*x)
    c = (stress+applied)*length**3
    disc = p*p+4.*de*x*c/length
    check(np.min(disc) > 0., "lost inverse")
    field = 2.*c/(p+np.sqrt(disc))
    terms = fr["point"](law, 0., 0., x, field)
    check(abs(terms["V"][0]) < 1.e-8 and max(abs(terms["stress"]+stress+applied)) < 1.e-8
          and min(terms["slope"]) > 0. and abs(travel[-1]-1.5) < 1.e-8, "inconsistent load")
    return dict(x=x, field=field, V=terms["V"], D=terms["D"], stress=stress+terms["stress"],
                energy=value+terms["energy"], M=terms["M"]+tangent, spring=spring, travel=travel)


def evaluate(contacts, case, slip=0.):
    rows = {}
    for m in MODELS:
        law = fr["coefficients"](contacts[m], case["v"])
        t = solution(law, case, slip)
        x, v, e = (t[k] for k in ("x", "V", "field"))
        u = distortion(x, case["full"])
        maximum = np.max(np.linalg.svd(u, compute_uv=False))*case["r"]/case["h"]
        stress = maximum*case["Gp"]
        peak = np.max(abs(case["a"]*x/np.sqrt(1.+x*x)))
        check(case["full"] or max(np.sqrt(1.+x*x))*case["width"] < case["a"], "strips touch")
        stable = min(t["M"]+t["spring"]) > 0. and t["M"][0] > 0.
        check(not stable or min(np.diff(v)) > 0., "nonmonotone stable command")
        possible = maximum <= .20 and stress <= 100.
        rail = max(abs(e)) <= 10. and max(v) <= 50. and min(v) >= -1.e-8 and max(abs(x)) <= .1 and STEP <= .05
        rows[m] = dict(mount=x[0], field=max(abs(e)), voltage=v[-1], strain=maximum, stress=stress,
                       slip_nm=peak if case["full"] else 0., possible=possible, allowed=stable and rail)
    ok = all(t["possible"] for t in rows.values())
    return dict(Ks=slip, **rows, possible=ok, passes=ok and all(t["allowed"] for t in rows.values()))


def wall(u, phi, fraction):
    """Alternating charged and polar-free widths at zero mean field. Fields in MV/m, energy in MJ/m³."""
    p = phi*u["p"]
    free, solid = 3.*EPS, 3.*EPS+phi*u["cl"]
    cap = fraction*solid+(1.-fraction)*free
    air = (1.-fraction)*p/cap
    rest = -fraction*p/cap
    energy = .5*(fraction*free*air**2+(1.-fraction)*solid*rest**2)
    check(abs(air*free-rest*solid-p) < 1.e-10 and abs(air*fraction+rest*(1.-fraction)) < 1.e-9,
          "side boundary failed")
    return dict(gap=air, solid=rest, energy=energy, cancel=max(0., 1.-10./max(abs(air), abs(rest))))


def study():
    frame = load("frame.json")
    ref = frame["Q130"]["contacts"]
    table = candidates(frame, load("lattice.json"))
    totals = [sum(t["common"] for t in rows) for rows in table.values()]
    designs = [v for group in table.values() for v in group if v["common"]]
    def key(v):
        return v["v"], v["G"], v["B"]
    a = (.60, .5, 100.)
    one = dict(shared=totals[3] >= 30,
               reference=all(any(key(t) == a and t["a"] == p for t in designs) for p in (16., 32.)),
               eight=totals[2] < 8, dilute=all(t["v"] > .5 for t in designs))
    prior = {key(v): v for v in frame["Q131"]["grid"]}
    gaps, touching, walls = [], [], []
    difference = []
    for v, h in product(designs, HEIGHTS):
        for full in (False, True):
            case = geometry(v, h, full)
            model = dict(**case, rows=[])
            if full:
                touching.append(model)
            else:
                gaps.append(model)
            if not case["dimensions"]:
                continue
            for slip in SLIP if full else (0.,):
                sol = evaluate(ref, case, slip)
                model["rows"].append(sol)
                if not full:
                    difference.extend(abs(prior[key(v)][m]["voltage"]-sol[m]["voltage"]) for m in MODELS)
                    if sol["passes"]:
                        walls.append(dict(index=len(gaps)-1,
                                          pairs=[dict(wide=wall(ref[m], case["phi"], .05),
                                                      narrow=wall(ref[m], case["phi"], .005)) for m in MODELS]))
    ok = [gaps[t["index"]] for t in walls]
    two = dict(sixteen=any(t["a"] == 16. for t in ok), small=not any(t["a"] == 8. for t in ok),
               room=any(t["phi"] <= .75 for t in ok),
               estimate=any(t["a"] == 16. and t["h"] == 1. and key(t) == a for t in ok),
               soft=any(t["h"] >= 1. and t["Gp"] <= 200. for t in ok), voltage=bool(difference) and max(difference) < 2.)
    combos = [z for t in walls for z in t["pairs"]]
    sides = [t[k] for t in combos for k in ("wide", "narrow")]
    three = dict(field=bool(sides) and min(t["gap"] for t in sides) > 10.,
                 screening=bool(sides) and min(t["cancel"] for t in sides) > .95,
                 energy=bool(combos) and min(t["wide"]["energy"] for t in combos) > .1,
                 ratio=bool(combos) and all(abs(t["narrow"]["gap"]/t["wide"]["gap"]-1.) < .1
                                           and t["wide"]["energy"] > 5.*t["narrow"]["energy"] for t in combos))
    passed = [(v, t) for v in touching for t in v["rows"] if t["passes"]]
    four = dict(zero=any(t["Ks"] == 0. for v, t in passed),
                room=any(t["Ks"] == 0. and v["phi"] <= .75 for v, t in passed),
                stuck=bool(touching) and not any(t["Ks"] == 1.e15 for v, t in passed),
                slide=any(t["Ks"] == 1.e13 for v, t in passed),
                distance=any(max(t[m]["slip_nm"] for m in MODELS) > .5 for v, t in passed))
    return ev["report"]("pivot", INPUTS, Q137=dict(score=one, counts=totals, cases=[z for t in table.values() for z in t]),
                        Q138=dict(score=two, grid=gaps, voltage_delta=max(difference, default=None)),
                        Q139=dict(score=three, sides=walls), Q140=dict(score=four, grid=touching))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "pivot.json"))

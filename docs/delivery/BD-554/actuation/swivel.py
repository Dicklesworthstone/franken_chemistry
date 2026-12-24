"""Q40. Fix the chord axis alone. Integrate its free azimuth before applying a load."""
from math import cos, isfinite, pi, radians, sin
from pathlib import Path
import runpy
import sys

import numpy as np
from scipy.special import i0, softmax

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
reg = ev["model"]("registry")
chord, drive, film, check, KT, CELL = (reg[k] for k in ("chord", "drive", "film", "check", "KT", "CELL"))
tasks, anchor = (film[k] for k in ("tasks", "anchor"))
DEBYE, NA = anchor["D"], anchor["NA"]
Y = ev["model"]("compare")["Y"]
AMP = 1.e7


def split(end, moment):
    """Directed axial projection and unsigned transverse norm, both in the supplied units."""
    tip, m = np.asarray(end), np.asarray(moment)
    check(tip.ndim == 3 and tip.shape[1:] == (2, 3) and m.shape == (len(tip), 3)
          and len(m) > 0 and np.isfinite(tip).all() and np.isfinite(m).all(), "invalid geometry or moment")
    vector = tip[:, 1]-tip[:, 0]
    length = np.linalg.norm(vector, axis=1)
    check(min(length) > 3., "degenerate end pair")
    axis = vector/length[:, None]
    axial = np.sum(m*axis, axis=1)
    side = np.linalg.norm(m-axial[:, None]*axis, axis=1)
    check(np.allclose(side*side+axial*axial, (m*m).sum(axis=1), rtol=1.e-12, atol=1.e-24),
          "projection changed the moment")
    return length, axial, side


def geometry(name, energy="MP2", n=24):
    check(name in ("N2-35", "N2-45") and energy in ("MP2", "MMFF", "RHF"), "unknown molecule or theory")
    planar = name == "N2-35"
    raw = (D/("planar_scan.jsonl" if planar else "chord_scan.jsonl")).read_bytes()
    samples, factor = chord["read"](raw, planar=planar)
    levels = chord["profiles"](samples, factor)[energy]
    ends = np.asarray([s["ends_A"] for s in samples])
    dip = np.asarray([s["mu_D" if energy == "MMFF" else "dipole_D"] for s in samples])
    parts = [chord["refine"](levels, col, ends, n, parity=sign)
             for col, sign in zip(dip.T, (1., 1., -1.), strict=True)]
    u, _, tip = parts[0]
    moment = np.column_stack([a[1] for a in parts])
    length, axial, side = split(tip, moment)
    # Reflection of a polar vector and a chord in the same plane leaves both invariants unchanged.
    length, axial, side, clamped, u = (np.r_[q[::-1], q] for q in (length, axial, side, moment[:, 1], u))
    u *= 1.e3/(NA*KT)
    span = softmax(-u)@length
    return dict(name=name, energy=energy, bins=n, span_A=span, strain=-length/span, u=u,
                axial=axial*DEBYE, side=side*DEBYE, clamped=clamped*DEBYE)


def projections(g, angle, clamped):
    check(0. <= angle <= 90. and isinstance(clamped, bool) and (not clamped or angle == 0.),
          "bad field or constraint")
    if clamped:
        return g["clamped"], 0.*g["side"]
    return (cos(radians(angle)) if angle != 90 else 0.)*g["axial"], sin(radians(angle))*g["side"]


def distribution(g, angle=0., fraction=1., clamped=False):
    check(0. <= fraction <= 1., "head fraction")
    mu, trans = projections(g, angle, clamped)
    u, e = g["u"], g["strain"]
    w = softmax(-u)
    d0 = (2*fraction-1.)*((e-w@e)@(w*(mu-w@mu)))/KT
    # Require agreement with a direct discrete integral over the circle.
    x = AMP*trans/KT
    az = (np.arange(64)+.5)*2.*pi/64
    check(max(abs(x)) < 5. and np.max(abs(i0(x)-np.mean(np.exp(np.outer(x, np.cos(az))), axis=1))) < 1.e-12,
          "azimuthal average unresolved")

    def mean(field, stress):
        check(abs(field) <= AMP and isfinite(stress), "field or load outside comparison")
        common = -u-stress*CELL*e/KT+np.log(i0(trans*field/KT))
        return sum(weight*(softmax(common+sign*field*mu/KT)@e) for weight, sign in
                   ((fraction, 1.), (1.-fraction, -1.)) if weight)
    numerical = (mean(1.e4, 0.)-mean(-1.e4, 0.))/2.e4
    check(abs(numerical-d0) < 1.e-16, "zero-field derivative mismatch")
    return d0, mean


def static(g, angle=0., fraction=1., clamped=False):
    d0, mean = distribution(g, angle, fraction, clamped)
    pre = tasks["PRELOAD"]
    start, end = mean(-AMP, pre), mean(AMP, pre)
    signed = end-start
    direction = 1 if signed > 0. else -1

    def stroke(extra):
        return mean(direction*AMP, pre+extra)-mean(-direction*AMP, pre)-extra/Y
    # At fixed stress, reversing the endpoints negates the signed free strain exactly.
    # Only the contracting field order can support an added tensile load.
    rating = None
    if abs(signed) > 1.e-9:
        r = tasks["sizing"](stroke, Y)
        rating = dict(final_MVm=10*direction, block_kPa=r["block_kPa"],
                      capacity_J_m3=r["capacity_J_m3"], **r["pad"])
    return dict(name=g["name"], bins=g["bins"], energy=g["energy"], angle_deg=angle, fraction=fraction,
                clamped=clamped, span_A=g["span_A"], zero_pm_V=d0*1.e12, signed_free=signed,
                even_strain=.5*(end+start)-mean(0., pre), rating=rating)


def axial(g, *, finite=False):
    f = (2*pi/g["bins"], g["u"], g["strain"], g["axial"])
    coeff = drive["susceptibility"](*f, False, 1.e4, 10., 15.e6, 2.5e5)
    result = dict(name=g["name"], half=False, bins=g["bins"], hz=10., diffusion=1.e4, Y_MPa=15.,
                  **drive["ports"](*coeff, 10., 2.5e5))
    if finite:
        result["finite"] = drive["finite_response"](*f, result)
    return result


def study():
    cases, sensitivities, dynamic = [], [], []
    for name in ("N2-35", "N2-45"):
        g = geometry(name)
        for options in (dict(), dict(clamped=True), dict(angle=90.), dict(fraction=.5), dict(angle=45.),
                        dict(fraction=.9), dict(fraction=0.)):
            cases.append(static(g, **options))
        for spec in (dict(n=48), dict(n=96), dict(n=192), dict(energy="MMFF"), dict(energy="RHF")):
            test = geometry(name, **spec)
            sensitivities.append(static(test))
        dynamic.append(axial(g, finite=True))
    first, ref, second = cases[0], cases[1], cases[7]
    saved = ev["replay"]["envelope"]("registry.json")["Q35"]["cases"][2]
    check(abs(ref["zero_pm_V"]-saved["zero_pm_V"]) < 1.e-5, "clamped reference mismatch")
    x = abs(first["zero_pm_V"])
    score = dict(attenuated=x < .5*abs(ref["zero_pm_V"]), retained=x > 25.,
                 placement=abs(second["zero_pm_V"]) < x/3.,
                 cancellation=all(abs(cases[k]["zero_pm_V"]) < .01 and abs(cases[k]["signed_free"]) < 1.e-9
                                  for k in (2, 3, 9, 10)),
                 size=all(cases[k]["rating"] is None or cases[k]["rating"]["min_cm3"] > 5.
                          for k in (0, 2, 7, 9)),
                 damper=dynamic[0]["output_J_m3"] < 100.)
    return ev["report"]("swivel", ["SWIVEL_FORECAST.md", "registry.json", "chord_scan.jsonl", "planar_scan.jsonl"],
                        Q40=dict(score=score, cases=cases, sensitivity=sensitivities, dynamic=dynamic))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "swivel.json"))

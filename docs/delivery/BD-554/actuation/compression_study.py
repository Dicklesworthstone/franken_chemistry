"""Q215–218. What can tensile data and a free expansion settle about a loaded actuator?"""
from math import ceil, exp, sqrt
from pathlib import Path
import runpy
import sys

import numpy as np
from scipy.optimize import brentq

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
m = ev["model"]("compression")
ring, require, Support, verdict, basic = (m[k] for k in ("ring", "require", "Support", "verdict", "residual"))
G, END, S, UNIT = (m[k] for k in ("G", "END", "S", "UNIT"))
INPUTS = ["COMPRESSION_FORECAST.md", "frame_test.json", "buckling.json"]
FOCUS = (200, 11)


def perturb(c, t, shear):
    a = c**(-.5)
    if shear:
        return np.array([[a, t*a, 0.], [0., a, 0.], [0., 0., c]])
    return np.diag([a*exp(t), a*exp(-t), c])


def transverse(energy, c, shear, h):
    def difference(step):
        return sum(energy(perturb(c, s, shear)) for s in (step, -step))-2.*energy(perturb(c, 0., shear))
    # Normalize by the change in squared stretch for shear or log-axis splitting.
    return c*(16.*difference(h)-difference(2.*h))/(12.*h*h*(1. if shear else 4.))


def audit():
    old = ev["replay"]["envelope"]("frame_test.json")["Q211"]
    b = old["fit"]["coefficient"]
    def critical(c):
        gap = (1.-c)**3*(1.+c)/c**2
        return 1./(4.*gap*(1.-c*c))
    def coefficient(c):
        return 1.-b/critical(c) if c < 1. else 1.
    def invariant(F):
        i1, i2 = np.sum(F**2), np.sum(np.linalg.inv(F)**2)
        return .5*(i1-3.)+b*max(i2-i1, 0.)**2
    root = brentq(coefficient, END, 1.)
    force = old["fit"]["touch_mm"]*.001*m["SOFT"]
    touch = 1.-m["travel"](force, m["SOFT"])/(141*m["PITCH"])
    tests = []
    for c in (1., touch, root, END):
        direct = [transverse(invariant, c, shear, h) for shear in (False, True) for h in (.001, .0005)]
        require(max(abs(x-coefficient(c)) for x in direct) < 2.e-7, "in-plane energy difference failed")
        tests.append(dict(c=c, analytic=coefficient(c), direct=direct))
    onset = root**(-.5)-1.
    stronger = 1.-1000./critical(1.09**-2)
    score = dict(unstable=coefficient(END) < 0. < old["fit"]["min_voltage_slope"],
                 onset=.08 < onset < .121, critical=20. < critical(END) < 40.,
                 touch=coefficient(touch) > 0., early=stronger < 0.)
    return dict(score=score, b=b, critical=critical(END), onset=onset, tests=tests, stronger=stronger)


def compare_laws(support):
    share = support.rhs/(support.eq@support.cap)
    laws = [support.law(share*support.cap), *(support.extreme(0, high)[1] for high in (False, True))]
    rows = []
    tensions = np.linspace(1., 2., 81)
    for label, law in zip(("constant", "low", "high"), laws, strict=True):
        def tension(x):
            return law.energy(np.diag([x, x**(-.5), x**(-.5)]))
        # Compare the three-dimensional energy with the same prescribed tensile path.
        work = max(abs(tension(x)-(.5*G*(x*x+2./x-3.)+basic(x)[0])) for x in tensions)
        h = 2.e-6
        tension_error = max(abs((tension(x+h)-tension(x-h))/(2.*h)-G*(x-x**-2)-basic(x)[1])
                            for x in tensions)
        def energy(c):
            return law.energy(perturb(c, 0., True))
        grid = np.linspace(END, 1., 81)
        error = max(abs((energy(c+h)-energy(c-h))/(2.*h)+law.compression(c)) for c in grid)
        pressure = [c**3*law.compression(c) for c in grid]
        shear = [transverse(law.energy, END, True, dx) for dx in (.001, .0005)]
        require(work < 1.e-7 and max(tension_error, error) < .01 and abs(shear[0]-shear[1]) < 5.,
                "spectral response unresolved")
        rows.append(dict(name=label, shares=law.shares, pressure_Pa=pressure[0],
                         max_tension_error_Pa=tension_error, max_compression_error_Pa=error,
                         min_step_Pa=min(-np.diff(pressure)), shear_Pa=shear))
    # Upper bound on d(c^3 P)/dc on [END, 1] for every split, including the cut points by continuity.
    slope_bound = G*(1.-4.*END**3)+1.5*basic(END**(-.5))[1]
    anchors = [G*(1.+2./x**3)+basic(x)[2] for x in (1., 1.1, 1.5, 2.)]
    require(max(abs(x-y) for x, y in zip(anchors, (15000., 19000., 20000., 21000.), strict=True)) < 1.e-6,
            "changed tensile anchors")
    ultimate = G*(2.-.25)+basic(2.)[1]
    score = dict(share=.6 < share < .95, same=len({r["shares"] for r in rows}) >= 2
                 and all(abs(r["pressure_Pa"]-S) < .01 and r["max_tension_error_Pa"] < .01 for r in rows),
                 transverse=min(min(r["shear_Pa"]) for r in rows) > 0.,
                 axial=slope_bound < 0. and min(r["min_step_Pa"] for r in rows) > 0., stress=ultimate > 18000.)
    return dict(score=score, constant_share=share, cuts=support.cuts, rows=rows, tensile_Pa=anchors,
                stress_at_two_Pa=ultimate, slope_upper_Pa=slope_bound)


def comparison(layers, units):
    group = Support(layers)
    row = group.thresholds()
    ceiling = S*np.asarray(group.ratios)-group.demand/units
    witnesses = []
    for i, (name, _, _) in enumerate(m["TASKS"]):
        for high in (False, True):
            value, law = group.extreme(i, high)
            forces = [m["equilibrium"](law, layers, units, k) for _, k, _ in m["TASKS"]]
            at_target = [law.compression(c) for c in group.ratios]
            outcomes = [y >= goal for y, (_, _, goal) in zip(forces, m["TASKS"], strict=True)]
            require(outcomes == list(np.array(at_target) <= ceiling), "root and stress comparison disagree")
            witnesses.append(dict(task=name, high=high, resistance_Pa=value, shares=law.shares,
                                  target_Pa=at_target, touch_mm=forces[0]*1000./m["SOFT"],
                                  four_N=4.*forces[1], passes=outcomes))
    return dict(**row, units=units, volume_cm3=units*UNIT*1.e6, ceiling_Pa=ceiling.tolist(),
                verdict=verdict(row, units), cuts=group.cuts, witnesses=witnesses)


def survey():
    rows = [Support(n).thresholds() for n in range(130, 361)]
    census = {k: 0 for k in ("none", "mixed", "all")}
    for row in rows:
        for count in range(1, 21):
            census[verdict(row, count)] += 1
    def best(key):
        optimum = min((r[key], i) for i, r in enumerate(rows) if r[key] is not None)
        units, index = optimum
        require(0 < index < len(rows)-1 and ceil(units) <= 20, "extend the design interval")
        nearby = rows[index-1:index+2]
        passing = [r["layers"] for r in rows if r[key] is not None and r[key] <= ceil(units)]
        require(not any(r[key] is not None and r[key] <= ceil(units)-1 for r in rows), "not minimal")
        return dict(min_units=units, whole=ceil(units), layers=rows[index]["layers"],
                    whole_cm3=ceil(units)*UNIT*1.e6, nearby=nearby, passing_layers=passing)
    return best("possible_units"), best("robust_units"), census, rows


def observations(group):
    rows = []
    for name, c in zip(("target", "10%", "5%"), (group.ratios[0], .90, .95), strict=True):
        for high in (False, True):
            law = group.extreme(0, high)[1]
            value = law.compression(c)
            probe = Support(group.layers, [(c, value-100., value+100.)])
            result = probe.thresholds()
            rows.append(dict(name=name, high=high, c=c, synthetic_Pa=value, **result,
                             verdict=verdict(result, FOCUS[1])))
    try:
        Support(group.layers, [(1., 100., 200.)]).thresholds()
    except ValueError as exc:
        require("inconsistent" in str(exc), "unexpected refusal")
    else:
        raise ValueError("accepted nonzero unloaded stress")
    return rows


def study():
    first = audit()
    group = Support(FOCUS[0])
    second = compare_laws(group)
    joint, short, long = [comparison(*pair) for pair in (FOCUS, (141, 8), (274, 15))]
    (low, high), (_, grip) = joint["resistance_Pa"]
    score = dict(touch=low <= joint["ceiling_Pa"][0] < high, grip=grip <= joint["ceiling_Pa"][1],
                 width=high-low > 1000., short=short["verdict"] == "none", long=long["verdict"] == "all")
    third = dict(score=score, focus=joint, short=short, long=long)
    possible, robust, census, rows = survey()
    probes = observations(group)
    tests = [r["verdict"] for r in probes]
    last = dict(gap=robust["whole"] > possible["whole"], size=robust["whole"] <= 14,
                direct=tests[:2] == ["all", "none"], small="mixed" in tests[4:], medium="mixed" in tests[2:4])
    return ev["report"]("compression", INPUTS, Q215=first, Q216=second, Q217=third,
                        Q218=dict(score=last, possible=possible, robust=robust, census=census,
                                  observations=probes, error_Pa=100., rows=rows))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "compression_study.json"))

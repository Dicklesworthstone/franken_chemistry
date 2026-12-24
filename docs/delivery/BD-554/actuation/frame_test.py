"""Q208–211. Interpret the passive fixture, tensile tangent, and an exact uniaxial ambiguity."""
from pathlib import Path
import runpy
import sys

import numpy as np
from scipy.optimize import brentq

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
m = ev["model"]("annulus")
check, ref, RATIO, curve, energy = (m[k] for k in ("check", "REF", "RATIO", "curve", "energy"))
RATIOS = (0., .16, .32, .50, .75)


def verification(reference):
    s = reference["stretch"]
    radial = reference["inner_radial"]
    _, interp = m["advance"]([s], [radial], RATIO, True, True)
    r = np.linspace(1., 1./RATIO, 1025)
    k, h = interp(np.log(r))[:2]
    p, hoop = m["stresses"](h, k)[:2]
    norm = min(k*h)
    check(abs(k[-1]-1.) < 1.e-10 and np.min(h) > 0., "wrong radial solution")
    # Integrate radial balance in the reference configuration.
    force_check = abs((r*p)[-1]-p[0]-np.trapezoid(hoop, r))
    meshes = [m["finite_elements"](s, n) for n in (64, 256, 1024)]
    diff = [abs(t["pull"]-reference["pull"]) for t in meshes]
    check(diff[0] > diff[1] > diff[2] and diff[2] < 1.e-6 and force_check < 1.e-6, "frame result unresolved")
    fraction = np.trapezoid((p < 0.).astype(float), r)/(r[-1]-1.)
    predicted = curve(s, fine=True)
    check(abs(p[0]+reference["pull"]) < 1.e-9 and predicted["q_slope"][0] > 0., "inconsistent forces")
    return dict(meshes=meshes, convergence=diff, quadrature=force_check, min_area=norm, fraction=fraction,
                p_range=[min(p), max(p)], hoop_range=[min(hoop), max(hoop)],
                profile=dict(r=r[::8].tolist(), k=k[::8].tolist(), h=h[::8].tolist(),
                             radial=p[::8].tolist(), hoop=hoop[::8].tolist()))


def branch(ratio, n, fine):
    alpha = np.linspace(1.001, 1.25, n+1)
    t = curve(alpha, ratio, fine)
    def turning(key):
        y = t[key]
        if min(y) > 0.:
            return None
        j = np.flatnonzero(y <= 0.)[0]
        check(j > 0, "wrong initial slope")
        return brentq(lambda a: curve(a, ratio, True)[key][0], alpha[j-1], alpha[j])
    main = curve(1.+ref[6], ratio, fine)["s"][0]
    free = curve(1.+ref[6], 0., fine)["s"][0]
    return dict(ratio=ratio, voltage_turn=turning("v_slope"), charge_turn=turning("q_slope"),
                min_voltage=min(t["v_slope"]), min_charge=min(t["q_slope"]),
                factor=np.sqrt(main/free), s=t["s"], q2=t["q2"])


def sweep():
    rows = []
    for ratio in RATIOS:
        a, b = branch(ratio, 125, False), branch(ratio, 250, True)
        difference = max(abs(b[k][::2]-a[k]).max() for k in ("s", "q2"))
        check(difference < 1.e-6 and abs(a["factor"]-b["factor"]) < 1.e-7, "grid comparison")
        for k in ("voltage_turn", "charge_turn"):
            check((a[k] is b[k] is None) or (a[k] is not None and b[k] is not None and
                                            abs(a[k]-b[k]) < 1.e-6), "turning point unresolved")
        rows.append(dict(**{k: val.tolist() if isinstance(val, np.ndarray) else val for k, val in b.items()},
                         change=difference))
    return rows


def shape(b, g):
    stretch = np.linspace(1., 2., 1001)
    before, after = energy(stretch, 0.), energy(stretch, b)
    null = max(max(abs(a-z)) for a, z in zip(before, after, strict=True))
    a = np.linspace(1., 1.25, 1001)
    lam = 1./a**2
    y, slope, tangent = energy(lam, b)
    pressure = -slope*lam**3
    change = 2.*lam**3/a*(tangent*lam+3.*slope)
    h = 1.e-5
    direct = sum(w*energy(lam+k*h, b)[0] for k, w in ((-2, 1.), (-1, -8.), (1, 8.), (2, -1.)))/(12.*h)
    error = max(abs(direct-slope))
    check(min(tangent) > 0. and error < 1.e-6 and min(pressure) >= 0., "inconsistent null law")
    results = [m["load_point"](141, 8, g, b, k) for k in (m["KL"], m["KH"])]
    return dict(coefficient=b, tensile_error=null, check=error, min_voltage_slope=min(change),
                touch_mm=results[0]*1000., four_N=4.*m["KH"]*results[1], field2=pressure[::10].tolist(),
                true_pressure=g*(-energy((1.+ref[6])**-2, b)[1])/(1.+ref[6])**6)


def ambiguity():
    lam = (1.+ref[6])**-2
    g = ref[1]*1000./m["TANGENT"]
    def error(coef):
        return -g*lam**3*energy(lam, coef)[1]-m["PRESSURE"]
    groups = [shape(x, g) for x in (0., 1., 10., 100., 1000.)]
    fit = None
    if error(0.)*error(1.e3) <= 0.:
        fit = shape(brentq(error, 0., 1.e3), g)
        check(abs(fit["true_pressure"]-m["PRESSURE"]) < 1.e-5, "inconsistent free fit")
    return dict(G_kPa=g/1000., rows=groups, fit=fit)


def study():
    rows = [m["calibration"](s) for s in m["SETTINGS"]]
    r = rows[2]
    v = verification(r)
    a = dict(inside=r["within"], change=r["ring_G_kPa"] < .70*r["free_G_kPa"],
             compress=v["fraction"] >= .5, stable=r["slope_voltage"] > 0.,
             linear=abs(r["linear_slope"]/r["ring_slope"]-1.) > .10)
    errors = [abs(x["field_ratio"]-1.) for x in rows[:5]]
    improved = sum(abs(np.log(x["ratio"])) < abs(np.log(x["free_ratio"])) for x in rows)
    b = dict(printed=sum(x > .05 for x in errors) == 1, improves=improved >= 4, few=sum(x["within"] for x in rows) <= 3,
             large=rows[4]["ratio"] > 3., modified=rows[5]["ratio"] < 1.)
    logs = np.log([x["ratio"] for x in rows[:5]])
    held = (logs.sum()-logs)/4.
    ratio = np.exp(.5*(held-logs))
    factor = np.maximum(ratio, 1./ratio)
    branches = sweep()
    c = dict(worst=max(factor) > 1.5, typical=np.median(factor) < 1.25, raises=branches[2]["factor"] > 1.20,
             turns=any(z["voltage_turn"] is not None for z in branches),
             monotone=all(z["charge_turn"] is None for z in branches))
    null = ambiguity()
    fit, tests = null["fit"], null["rows"]
    d = dict(identical=all(x["tensile_error"] < 1.e-9 for x in tests),
             moderate=fit is not None and 1. < fit["coefficient"] < 100.,
             stable=fit is not None and fit["min_voltage_slope"] > 0.,
             grip=any(x["four_N"] >= 32.7 for x in tests), stroke=tests[-1]["touch_mm"] < .75*tests[0]["touch_mm"])
    return ev["report"]("frame-test", m["INPUTS"], Q208=dict(score=a, **v), Q209=dict(score=b, rows=rows),
                        Q210=dict(score=c, mean=np.exp(logs.mean()), left_out=np.exp(held).tolist(),
                                  voltage_ratio=ratio.tolist(), factors=factor.tolist(), median=np.median(factor),
                                  branches=branches), Q211=dict(score=d, **null))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "frame_test.json"))

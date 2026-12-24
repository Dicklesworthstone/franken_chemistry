"""Q108–109. Coupled voltage, force and thermal checks on preselected molecular equilibrium paths."""
import json
from math import cos, sin
from pathlib import Path
import runpy
import sys

import numpy as np
from scipy.optimize import brentq

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
cap, pair = (ev["model"](k) for k in ("caps", "pair"))
g, load, check = (cap[k] for k in ("g", "load", "check"))
app = ev["model"]("domain_pad")
G, K, EPS, Z = (pair["G"]*1.e-6, pair["K"]*1.e-6, pair["EPS"]*1.e6, pair["Z"]*1.e-6)
P, R, L, AREA, H = (app[k] for k in ("P", "K", "L", "AREA", "H"))
SHEAR = app["app"]["force_point"](.0015)["travel_m"]/L
INPUTS = ["EXCURSION_FORECAST.md", "isomer_scan.json", "cap_scan.json", "caps.json",
          "isomer_identities.json", "cap_identities.json", "balance_roles.json", "support_scan.json",
          "junctions.json", "junction_identities.json", "pins.json", "coupled.json", "inventory.json"]
SAMPLES = ((104729, 3), (196613, 4))
SPRING = 500.*g["K0"]


def specimens():
    ref = g["read"]()[0]
    f = load("balance_roles.json")["Q93"]["fixed"]
    q = load("caps.json")
    for (seed, index), srcname, prior in zip(SAMPLES, ("isomer_scan", "cap_scan"),
                                            (q["Q105"]["exposed"], q["Q106"]["groups"][0]), strict=True):
        fam = load(srcname+".json")["families"][0]
        jd = fam["record"]
        trial = next(r for r in fam["rows"] if r["seed"] == seed and r["trial"]["index"] == index)
        linear = next(r["cases"][-1] for r in prior["rows"] if r["seed"] == seed and r["index"] == index)
        check(linear["k"] == 500. and jd["name"] == "Near", "changed molecular control")
        arm = cap["make"](trial, jd, ref)
        for i, model in enumerate(g["MODELS"]):
            a = g["roles"]["pendant"](arm["parent"][i])
            yield dict(seed=seed, index=index, name=model, p=float(a[3]), fraction=f, arm=arm, jd=jd,
                       q=np.array(jd["charges_e"][i]), ref=linear[model], start=trial["minimum"])


def host(strain, field, p):
    """MPa, MV/m. Minimize the host angle independently of the Cartesian solvers."""
    a = 1./3.
    def response(theta):
        s, c = sin(theta), cos(theta)
        b = 1.-a*c*c
        h = a*c*s
        co = c*c-s*s
        k = K-5.*EPS*field*field
        potential = .5*G*(b*strain**2-2.*h*strain+.5*a*s*s)+.5*k*s*s-p*s*field
        grad = np.array([G*(b*strain-h), -p*s-5.*EPS*s*s*field])
        torque = G*a*((.5+strain*strain)*s*c-strain*co)+k*s*c-p*field*c
        stiffness = G*a*((.5+strain*strain)*co+4.*strain*s*c)+k*co+p*field*s
        mix = np.array([G*a*(2.*strain*s*c-co), -p*c-10.*EPS*field*s*c])
        second = np.diag([G*b, -5.*EPS*s*s])-np.outer(mix, mix)/stiffness
        return torque, stiffness, potential, grad, second
    theta = brentq(lambda v: response(v)[0], -.55, .55, xtol=1.e-14)
    residual, c, value, grad, h = response(theta)
    check(abs(residual) < 1.e-9 and c > .1, "unstable host")
    return theta, value, grad, h


def mixture(spec, strain, field, molecular):
    theta, value, grad, h = host(strain, field, spec["p"])
    f = spec["fraction"]
    x = np.mean(molecular, axis=0)*spec["arm"]["density"]*4184.e-6
    value = f*x[0]+(1.-f)*value-1.5*EPS*field**2
    grad = f*x[1:3]+(1.-f)*grad-np.array([0., 3.*EPS*field])
    h = f*x[3:].reshape(2, 2)+(1.-f)*h-np.diag([0., 3.*EPS])
    check(abs(h[1, 0]-h[0, 1]) < 1.e-7, "nonreciprocal relaxed film")
    return theta, value, grad, h, -x[2]


def loading(start, progress, factor):
    if start is None:
        return P*factor*1.e-6, 0., 0.
    inc = SHEAR*progress
    force, tangent, y = app["reaction"](inc*L)
    return (P+R*inc+force/AREA)*1.e-6, (R+tangent*L/AREA)*1.e-6, y*1.e3


def rails(field, grad, h):
    f = 1./(1.-Z*h[1, 1])
    return dict(voltage=(field-Z*grad[1])*H*1.e6, charge=-grad[1], M=h[0, 0]+Z*f*h[0, 1]**2,
                e=-f*h[0, 1]*1.e3, permittivity=-f*h[1, 1]/EPS)


def command(spec):
    e = spec["ref"]["e"]*.001
    m = e/(spec["ref"]["d"]*1.e-12)
    force = app["reaction"](L*SHEAR)[0]
    return H*((m+R)*SHEAR+force/AREA)/e


def protocol(n):
    # The start of the second segment is the final mounting point.
    return [(None, i/n) for i in range(n+1)]+[(i/n, 1.) for i in range(1, n+1)]+(
        [(i/n, 1.) for i in range(n-1, -1, -1)] if n == 8 else [])


def verify(spec, raw, n):
    check((raw["seed"], raw["index"], raw["model"], raw["n"]) ==
          (spec["seed"], spec["index"], spec["name"], n), "different path")
    rows = []
    for j, ((progress, factor), r) in enumerate(zip(protocol(n), raw["path"], strict=True)):
        setting = None if progress is None else rows[n]["strain"]
        pressure, tangent, y = loading(setting, progress, factor)
        field, strain = r["field"], r["strain"]
        parts = np.array(r["parts"])
        check(parts.shape == (n, 7) and r["least"] > 0. and r["residual"] < 2.e-7
              and r["rms"] > 0. and r["asym"] < .002 and r["iters"] <= 20, "unresolved molecular state")
        angle, value, grad, h, polar = mixture(spec, strain, field, parts)
        port = rails(field, grad, h)
        check(abs(pressure+grad[0]) < 2.e-7 and port["M"]+tangent > 0. and port["permittivity"] > 0.
              and (abs(port["voltage"]) < 1.e-4 if setting is None
                   else abs(strain-setting-progress*SHEAR) < 1.e-10), "force, charge or continuation error")
        if j == 0:
            check(abs(strain)+abs(field) < 1.e-10 and abs(port["e"]-spec["ref"]["e"]) < .001
                  and abs(port["e"]*1000./port["M"]-spec["ref"]["d"]) < 1., "reference tangent mismatch")
        if j in (0, n, 2*n):
            check(r["spacing_error"] < .001 and r["rms_error"] < .001, "spacing disagreement")
        rows.append(dict(strain=strain, field=field, angle=angle, receiver_mm=y, stress=-pressure, polar=polar,
                         rms=r["rms"], enthalpy=value-.5*Z*grad[1]**2, **port))
    return rows


def path_work(rows):
    a = np.array([r["strain"] for r in rows])
    v = np.array([r["voltage"]/(H*1.e6) for r in rows])
    d = np.array([r["charge"] for r in rows])
    stress = np.array([r["stress"] for r in rows])
    enthalpy = np.array([r["enthalpy"] for r in rows])
    stored = enthalpy+v*d
    scale = 1.e6*app["V"]
    electrical = .5*(v[1:]+v[:-1])*np.diff(d)
    mechanical = -.5*(stress[1:]+stress[:-1])*np.diff(a)
    error = electrical-mechanical-np.diff(stored)
    return dict(electrical_J=electrical.sum()*scale, absolute_J=abs(electrical).sum()*scale,
                mechanical_J=mechanical.sum()*scale, stored_J=(stored[-1]-stored[0])*scale,
                trapezoid_error_J=error.sum()*scale, local_error_J=max(abs(error))*scale)


def analyze(raw):
    header, *cases = [json.loads(line) for line in raw.splitlines()]
    check(header["schema"] == "quiet.excursion-scan.v1" and header["inputs"] == {k: ev["sha"](k) for k in INPUTS}
          and header["status"] == "Estimated" and header["grants"] == [] and header["admitted"] is False
          and len(cases) == 8, "incomplete equilibrium acquisition")
    travel, audit = [], []
    for spec, coarse, fine in zip(specimens(), cases[::2], cases[1::2], strict=True):
        c = verify(spec, coarse, 4)
        f = verify(spec, fine, 8)
        top = f[16]
        coords = np.array(fine["path"][16]["xyz_A"])
        check(coords.shape == (8, len(spec["jd"]["atoms"]), 3) and np.max(abs(coords)) < 40.
              and abs(top["receiver_mm"]-1.5) < 1.e-8, "different target")
        for j, row in enumerate(f[8:17]):
            check(abs(f[24-j]["receiver_mm"]-row["receiver_mm"]) < 1.e-8, "different reversal load")
        key = dict(seed=spec["seed"], index=spec["index"], charge_model=spec["name"])
        linear = command(spec)
        travel.append(dict(**key, linear_V=linear, final_V=top["voltage"], difference=top["voltage"]/linear-1.,
                           max_angle=max(abs(r["angle"]) for r in f), mounted=f[8]["strain"], path=f))
        shared = max(abs(a["voltage"]-b["voltage"]) for a, b in zip(c, f[0:17:2], strict=True))
        forward = path_work(f[8:17])
        back = path_work(f[16:])
        loop = abs(forward["electrical_J"]+back["electrical_J"])/forward["absolute_J"]
        reverse = max(abs(f[8+j]["voltage"]-f[24-j]["voltage"]) for j in range(9))
        audit.append(dict(**key, common_V=shared, reverse_V=reverse, return_A=fine["distance_A"],
                          return_V=f[-1]["voltage"], delta_polar_mC_m2=(top["polar"]-f[8]["polar"])*1000.,
                          maximum_rms=max(r["rms"] for r in f), minimum_M=min(r["M"] for r in f),
                          change=max(abs(r["e"]/spec["ref"]["e"]-1.) for r in f),
                          loop=loop, outward=forward, back=back, coarse=path_work(c[4:])))
    v = [r["final_V"] for r in travel]
    score = dict(primary=max(v[::2]) < 25., alternate=all(28. < a < 50. for a in v[1::2]),
                 order=v[2] < v[0] and v[3] < v[1], linear=max(abs(r["difference"]) for r in travel) > .05,
                 angle=max(r["max_angle"] for r in travel) < .15,
                 mounted=min(abs(r["mounted"]) for r in travel) > .02)
    score2 = dict(refinement=all(r["common_V"] < .5 for r in audit),
                  reverse=all(abs(r["return_V"]) < .01 and r["return_A"] < .0001 for r in audit),
                  change=all(abs(r["delta_polar_mC_m2"]) > 1. for r in audit[::2]),
                  thermal=max(r["maximum_rms"] for r in audit) > .30,
                  slope=max(r["change"] for r in audit) > .05,
                  loop=max(r["loop"] for r in audit) < .01)
    return dict(score=score, increment=SHEAR, rows=travel), dict(score=score2, rows=audit)


def study():
    q1, q2 = analyze((D/"excursion_scan.jsonl").read_bytes())
    return ev["report"]("excursion", [*INPUTS, "excursion_scan.jsonl"], Q108=q1, Q109=q2)


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "excursion.json"))

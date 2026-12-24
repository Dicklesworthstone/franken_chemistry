"""Q145–147. A pitch matched to whole molecular repeats, with explicit tensor and lateral layer fields."""
from itertools import product
from pathlib import Path
import runpy
import sys

import numpy as np
from scipy.optimize import brentq

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
pv, room = (ev["model"](k) for k in ("pivot", "room"))
lat, fr, check, load, MODELS, EPS, H, Z, PRESSURE, STEP = (pv[k] for k in
    ("lat", "fr", "check", "load", "MODELS", "EPS", "H", "Z", "PRESSURE", "STEP"))
so, ca = fr["so"], fr["ca"]
REPEATS = (6, 12, 16, 20, 24, 32, 48, 64)
SLIP = (0., 1.e13)
V, G, B, STRIP = .60, .25, 50., 15./32.
PHI = V/(2.*STRIP)
INPUTS = [*room["INPUTS"], "room.json", "room_scan.jsonl", "tripod_moments.json", "REGISTER_FORECAST.md"]


def shape(source, repeats):
    w = source["fraction"]
    pitch = source["P"]*(repeats+w["span"])*.1
    case = pv["geometry"](dict(a=pitch, v=V, G=G, B=B), pitch/32., True)
    check(abs(case["phi"]-PHI) < 1.e-10, "different occupation")
    possible = w["fraction"]*repeats/(repeats+w["span"])
    return case, possible


def structural(sample, frame, case):
    data = frame["Q130"]
    spread = sample["Q136"]["scatter"]
    table = next(t["by_size"] for t in sample["Q134"]["sizes"] if t["G"] == G and t["B"] == B)
    for vec in table.values():
        m = lat["metrics"](vec, case["a"], data["audit"], spread["max_A"])
        f = lat["fields"](data["contacts"], spread, case["a"], V, m["xy"])
        if not m["lever"] or not f["passes"]:
            return False
    return True


def tensors(entry):
    b, _, _, matrices, shell = so["prepare"](*entry)
    k = 500.*so["spring"](1.5)*shell[1.5]
    h = so["replace"](matrices[-1], so["K"]*so["I"], k)
    x = b["n"]
    y = ca["fa"]["around"](x, 16)[0]
    frame = np.column_stack((x, y, np.cross(x, y)))
    scale = b["density"]*so["g"]["charge"]
    p = scale*b["dipole"]@frame
    chi = scale*so["g"]["field"]*np.stack([frame.T@h[q:q+3, q:q+3]@frame for q in (11, 14)])
    check(np.min(np.linalg.eigvalsh(chi)) > 0. and min(p[:, 0]) > 0., "nonpassive pose")
    return p, chi


def roll(tensor, angle):
    c, s = np.cos(angle), np.sin(angle)
    r = np.array([[1., 0., 0.], [0., c, -s], [0., s, c]])
    return [(p@r, r.T@t@r) for p, t in zip(*tensor, strict=True)]


def choose(tensor):
    p, c = tensor
    def fields(angles):
        y = np.column_stack([np.zeros_like(angles), np.cos(angles), np.sin(angles)])
        normal = PHI*p@y.T
        eps = 3.*EPS+PHI*np.sum((y@c)*y, axis=-1)
        grad = (2.*STRIP*normal/eps)/(2.*STRIP/eps+(1.-2.*STRIP)/(3.*EPS))
        return np.maximum(abs(grad/(3.*EPS)), abs((grad-normal)/eps))
    angles = np.arange(720)*np.pi/720.
    both = fields(angles)
    worst = np.max(both, axis=0)
    pick = np.argmin(worst)
    exact = np.arctan2(p[0, 1], -p[0, 2])
    null = fields(np.array([exact]))[:, 0]
    check(null[0] < 1.e-8, "failed to null normal moment")
    return dict(angle=angles[pick], minimum=worst[pick], count=np.sum(worst <= 10.),
                alternate_at_null=null[1], peak=np.max(abs(roll(tensor, angles[pick])[0][0][2]/p[0, 0])))


def material(unit, x, phi=PHI):
    """Eliminate three lateral fields at fixed mean lateral field. Retain two shear derivatives."""
    p, chi = unit
    px, py, pz = phi*p
    xx, xy, xz, yy, yz, zz = (phi*chi)[np.triu_indices(3)]
    c = 1./np.sqrt(1.+x*x)
    t, dt, d2t = x*c, c**3, -3.*x*c**5
    dc, d2c = -x*c**3, (2.*x*x-1.)*c**5
    eps = 3.*EPS
    normal = eps+yy
    a = STRIP/normal
    s = 2.*a+(1.-2.*STRIP)/eps
    offset = 2.*a*py/s
    caa, cb = xy*t-yz*c, yz
    da, dda = xy*dt-yz*dc, xy*d2t-yz*d2c
    zeta = a*(py-offset)
    polar = STRIP*(px*t+pz*(1.-c))-zeta*(caa+cb)
    first = STRIP*(px*dt-pz*dc)-zeta*da
    second = STRIP*(px*d2t-pz*d2c)-zeta*dda
    aa = xx-zz
    ee = eps+STRIP*(2.*zz+aa*t*t-2.*xz*c*t)-a*(caa*caa+cb*cb)+a*a*(caa+cb)**2/s
    via = a*caa-a*a*(caa+cb)/s
    de = 2.*STRIP*(aa*t*dt-xz*(dc*t+c*dt))-2.*via*da
    dde = (2.*STRIP*(aa*(t*d2t+dt*dt)-xz*(d2c*t+2.*dc*dt+c*d2t))
           -2.*via*dda-2.*(a-a*a/s)*da**2)
    return (polar, first, second), (ee, de, dde), (py, normal, offset, a*(caa+cb)/s, caa, cb)


def lateral(transverse, e):
    py, normal, offset, slope, a, b = transverse
    d = offset+slope*e
    return np.stack([(d-py-a*e)/normal, (d-py-b*e)/normal, d/(3.*EPS)])


def path(unit, case, slip, n=64):
    def balance(x):
        (p, dp, _), (cap, dc, _), _ = material(unit, x, case["phi"])
        e = -Z*p/(1.+Z*cap)
        return pv["mechanics"](x, case, slip)[1]+PRESSURE-dp*e-.5*dc*e*e
    mount = brentq(balance, -.5, 0., xtol=1.e-14)
    x = mount+np.linspace(0., STEP, n+1)
    (p, dp, ddp), (cap, dc, ddc), normal = material(unit, x, case["phi"])
    value, stress, slope = pv["mechanics"](x, case, slip)
    pressure, spring, travel = fr["load_path"](n)
    need = stress+pressure
    disc = dp*dp+2.*dc*need
    check(min(disc) > 0. and min(dp) > 0., "unreachable field")
    e = 2.*need/(dp+np.sqrt(disc))
    d = p+e*cap
    v = H*(e+Z*d)
    tang = slope-ddp*e-.5*ddc*e*e+Z*(dp+dc*e)**2/(1.+Z*cap)
    by = lateral(normal, e)
    check(max(abs(STRIP*(by[0]+by[1])+(1.-2.*STRIP)*by[2])) < 1.e-8 and min(cap) > 0.
          and max(abs(need-e*dp-.5*dc*e*e)) < 1.e-8 and abs(v[0]) < 1.e-7
          and abs(travel[-1]-1.5) < 1.e-8, "mismatched field, voltage, load or receiver")
    return dict(x=x, e=e, by=by, v=v, d=d, tangent=tang, spring=spring, travel=travel,
                energy=value+.5*e*e*cap+.5*Z*d*d)


def limits(unit, case, slip):
    t = path(unit, case, slip)
    x, v = t["x"], t["v"]
    peak = np.max(np.hypot(t["e"], t["by"]))
    strain = case["r"]/case["h"]*np.max(np.linalg.svd(pv["distortion"](x, True), compute_uv=False))
    stable = min(t["tangent"]+t["spring"]) > 0. and t["tangent"][0] > 0.
    check(not stable or min(np.diff(v)) > 0., "nonmonotone command")
    rest = abs(unit[0][1])/np.linalg.norm(unit[0])
    possible = (max(abs(x)) <= .10 and max(v) <= 50. and min(v) >= -1.e-8 and stable and rest <= .05
                and strain <= .20 and strain*case["Gp"] <= 100. and peak <= 10.)
    return [v[-1], peak, rest, x[0], bool(possible)]


def assess(entry, source, lattice, frame):
    tensor = tensors(entry[:2])
    chosen = choose(tensor)
    angle = chosen["angle"]
    orientations = [roll(tensor, a) for a in (angle, angle+np.pi)]
    for unit in orientations[0]:
        check(np.max(abs(lateral(material(unit, 0.)[2], 0.))) <= chosen["minimum"]+1.e-8,
              "roll mismatch")
    transverse = [abs(p[2]/p[0]) for p, _ in orientations[0]]
    rows = []
    for n in REPEATS:
        case, phi = shape(source, n)
        thermal = structural(lattice, frame, case)
        fitting = phi >= PHI
        records = []
        if fitting:
            factor = np.sqrt(phi/PHI)
            proposal = dict(source["fraction"])
            proposal["basis"] = (factor*np.array(proposal["basis"])).tolist()
            room["interval"](entry[2], proposal)
            for slip in SLIP:
                mean = pv["evaluate"](frame["Q130"]["contacts"], case, slip)
                typical = thermal and case["dimensions"] and mean["passes"]
                checks = [[limits(u, case, slip) for u in units] for units in orientations]
                valid = [thermal and case["dimensions"] and all(t[-1] for t in group) for group in checks]
                records.append(dict(Ks=slip, averaged=typical, tests=checks, ordered=valid))
        rows.append(dict(repeats=n, pitch=case["a"], available=phi, thermal=thermal, fits=fitting, records=records))
    return dict(seed=source["seed"], index=source["index"], roll=chosen, transverse=transverse, rows=rows)


def study():
    source, lattice, frame = load("room.json")["Q141"]["rows"], load("lattice.json"), load("frame.json")
    target = load("tripod_moments.json")["Q124"]["rows"][0]
    index = lambda r: (r["seed"], r["index"])
    e = (target["seed"], target["index"])
    cases = []
    for (raw, b), geom, t in zip(ca["population"]()[2], room["structures"](), source, strict=True):
        check(index(raw) == index(t) == index(geom), "pose mismatch")
        cases.append(assess((raw, b, geom), t, lattice, frame))
    rep = next(t for t in cases if index(t) == e)
    fits = [r["repeats"] for r in rep["rows"] if r["fits"]]
    measures = [(index(t), row["repeats"], s) for t in cases for row in t["rows"] for s in row["records"]]
    one = dict(some=sum(r["fits"] for t in cases for r in t["rows"] if r["repeats"] == 16) >= 24,
               reference=bool(fits) and min(fits) > 24,
               survives=any(s["averaged"] and s["Ks"] == 1.e13 for _, n, s in measures),
               longest=not any(s["averaged"] and s["Ks"] == 1.e13 and n == 64 for _, n, s in measures),
               free=any(s["averaged"] and s["Ks"] == 0. and n == 64 for _, n, s in measures))
    rolls = [t["roll"] for t in cases]
    count = sum(s["minimum"] <= 10. for s in rolls)
    two = dict(any_pose=count > 0, minority=count < 24, angles=sum(s["count"] for s in rolls) <= .05*720.*48.,
               single=sum(s["alternate_at_null"] > 10. for s in rolls) >= 10,
               transverse=max(max(z["transverse"]) for z in cases) > .1)
    valid = {key for key, _, s in measures if any(s["ordered"])}
    three = dict(free=any(s["Ks"] == 0. and any(s["ordered"]) for _, _, s in measures),
                 rare=len(valid) <= 8, mean=any(s["averaged"] and not any(s["ordered"]) for _, _, s in measures),
                 reference=e not in valid,
                 roll=any(abs(x[0]-y[0]) >= .1 for _, _, s in measures
                          for x, y in zip(*s["tests"], strict=True)))
    return ev["report"]("register", INPUTS, Q145=dict(score=one, rows=cases), Q146=dict(score=two),
                        Q147=dict(score=three, survivors=[list(k) for k in sorted(valid)]))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "register.json"))

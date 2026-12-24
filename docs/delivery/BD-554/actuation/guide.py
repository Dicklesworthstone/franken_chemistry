"""Q94–96. Directional contacts and a compliant collective motion at three points on J3."""
from itertools import product
from pathlib import Path
import runpy
import sys

import numpy as np

ev = runpy.run_path(str(Path(__file__).resolve().with_name("evaluate.py")))
roles = ev["model"]("balance_roles")
su, load, check, EPS, field, charge = (roles[k] for k in ("support", "load", "check", "EPS", "field", "charge"))
KT = su["p"]["RT"]/4.184  # kcal/mol
K0 = 3.*KT/100.
AXIAL = (.1, 1., 10., 30., 100., 300., 500.)
TRANS = (.01, *AXIAL)
GAINS = tuple(i*.05 for i in range(1, 21))
MODELS = ("mmff", "alternate")


def centered(t):
    a = t.reshape(3, 3, 4)
    return (a-a.mean(axis=0)).reshape(9, 4)


def frame(row, ends):
    xyz = np.array(row["xyz_A"])
    axis = xyz[ends[1]]-xyz[ends[0]]
    axis /= np.linalg.norm(axis)
    y = np.cross(axis, np.eye(3)[np.argmin(abs(axis))])
    y /= np.linalg.norm(y)
    rot = np.column_stack((axis, y, np.cross(axis, y)))
    centers = np.array([xyz[v[:2]].mean(axis=0) for v in row["arms"]])
    return rot, (centers-centers.mean(axis=0))@rot


def aims(rot, pos):
    # Center coordinates are in the local frame. Forces remain in the Cartesian file frame.
    return np.column_stack([np.outer(pos[:, j], rot[:, i]).ravel()
                            for i, j in ((0, 1), (0, 2), (1, 0), (2, 0))])


def align(fixed, moving):
    u, _, v = np.linalg.svd(moving[:, 1:].T@fixed[:, 1:])
    best = u@np.diag([1., np.linalg.det(u@v)])@v
    check(abs(np.linalg.det(best)-1.) < 1.e-10, "orientation reversal")
    return np.column_stack((moving[:, 0], moving[:, 1:]@best))


def local(n, x, t):
    check(x in AXIAL and t in TRANS and abs(n@n-1.) < 1.e-9, "unsupported contact")
    return K0*np.kron(np.eye(3), t*np.eye(3)+(x-t)*np.outer(n, n))


def plane(target, a, low, high):
    check(0. < a <= 1. and 0. <= low < high <= 500., "unsupported shared plane")
    w = (1.-a)*target[:, :2]+a*target[:, 2:]
    q, r = np.linalg.qr(w)
    check(min(abs(r.diagonal())) > 1.e-6, "degenerate plane")
    return K0*(high*np.eye(9)+(low-high)*(q@q.T))


def compliance(u, d, spring):
    """Remove nine unknown spring forces by equilibrium, then independently solve in elastic coordinates."""
    a = u[:9]
    check(spring.shape == (9, 9) and np.max(abs(spring-spring.T)) < 1.e-9
          and np.linalg.eigvalsh(spring)[0] > -1.e-9 and np.linalg.eigvalsh(a.T@spring@a)[0] > 1.e-10,
          "unstable spring or unrestrained rigid mode")
    system = np.block([[np.eye(9)+spring@d[:9, :9], spring@a], [a.T, np.zeros((6, 6))]])
    rhs = np.vstack((-spring@d[:9], -u.T))
    sol = np.linalg.solve(system, rhs)
    h = d+d[:, :9]@sol[:9]+u@sol[9:]
    # D = Z Z^T. Coordinates along Z each have unit curvature. The six rigid coordinates start free.
    values, vectors = np.linalg.eigh(d)
    z = np.column_stack((u, vectors*np.sqrt(np.maximum(values, 0.))))
    stiffness = np.diag([0.]*6+[1.]*15)+z[:9].T@spring@z[:9]
    check(np.linalg.eigvalsh(stiffness)[0] > 0., "nonpositive elastic basis")
    other = z@np.linalg.solve(stiffness, z.T)
    check(np.allclose(other, h, atol=2.e-7, rtol=1.e-7) and np.max(abs(h-h.T)) < 2.e-7
          and np.max(abs(spring@h[:9]+sol[:9])) < 1.e-7, "support equilibrium or compliance mismatch")
    return .5*(h+h.T)


def observe(system, spring, rigid=False):
    u, d, t = system
    h = compliance(u, np.zeros_like(d) if rigid else d, spring)
    target_force = spring@t
    y = h[:, :9]@target_force
    work = target_force.T@(t-y[:9])
    residual = work-work.T
    check(np.max(abs(residual)) < 1.e-6 and np.linalg.eigvalsh(work)[0] > -1.e-6
          and np.max(abs(work[:2]-work[2:])) < 1.e-6, "inconsistent two-way mechanical work")
    soft = (KT*np.linalg.eigvalsh(h[9:11, 9:11])[-1])**.5
    drift = (KT*max(np.linalg.eigvalsh(h[i:i+3, i:i+3])[-1] for i in (0, 3, 6)))**.5
    return h, y, work, soft, drift


def read():
    src = load("support_scan.json")
    q93 = load("balance_roles.json")["Q93"]
    pins = load("pins.json")["rows"]
    ends = su["p"]["junction"]["read"]()["J3"]["ends"]
    check(src["inputs"] == {f: ev["sha"](f) for f in su["SOURCES"]}, "different support problem")
    result = []
    for seed, grid in zip(su["p"]["SEEDS"], src["rows"], strict=True):
        def get(name):
            return next(s for s in pins if s["seed"] == seed and s["name"] == name)
        rot, pos = frame(get("J3"), ends)
        systems = []
        for row in grid["grid"]:
            u, d, t, _ = su["system"](row)
            check(np.max(abs(centered(t)-aims(rot, pos))) < 1.e-7, "different geometry")
            systems.append((u, d, centered(t)))
        check(grid["seed"] == seed and len(systems) == 2, "changed Hessian")
        result.append(dict(seed=seed, rot=rot, pos=pos, target=aims(rot, pos), systems=systems,
                           axis=get("J3")["axial_eA"], parent=get("RFM-5")["axial_eA"],
                           density=q93["density"], old=[x for x in q93["cases"] if x["seed"] == seed]))
    return result


def measure(src, spring, idx, angular_tolerance=0.):
    h, y, work, soft, drift = observe(src["systems"][idx], spring)
    # Both shear conventions, including transport of the permanent moment at a moving surface.
    density, axis = src["density"], src["axis"]
    _, s = su["measure"](np.column_stack((y, h[:, 9:])), work, axis, density)
    entry = dict(core_rad=soft, contact_A=drift, tilt=s["tilt"], M_MPa=max(0., s["M_MPa"]))
    for i, name in enumerate(MODELS):
        q = 11+i*2
        p = density*charge*axis[i]
        e = density*charge*su["mean"](y[q:q+2, :2])
        eps = 3.*EPS+density*charge*field*1.e-6*su["mean"](h[q:q+2, q:q+2])
        a = roles["pendant"](src["parent"][i])
        b = np.array([entry["M_MPa"]*1.e6, e, eps, p])
        frac = a[3]/(p+a[3])
        r = roles["combine"](a, b, frac)
        check(abs(r["rest_mC_m2"]) < 1.e-9, "nonzero equilibrium polarization")
        joint = soft <= .30+angular_tolerance and abs(r["rail_e"]) >= 10. and abs(r["rail_pm_V"]) >= 5000.
        entry[name] = dict(ratio=e/p, e=r["rail_e"], d=r["rail_pm_V"], joint=joint, tight=joint and drift <= 1.)
    return entry


def compare(src, spring):
    old, now = (measure(src, spring, i) for i in range(2))
    _, y, _, rms, _ = observe(src["systems"][-1], spring, True)
    now.update(rigid_rad=rms, rigid_tilt=su["mean"](y[9:11, :2]))
    for k in MODELS:
        check(abs(now[k]["e"]-old[k]["e"]) < .02 and abs(now[k]["d"]-old[k]["d"]) < 10.
              and (now[k]["joint"], now[k]["tight"]) == (old[k]["joint"], old[k]["tight"]),
              "unresolved contact comparison")
    check(abs(now["core_rad"]-old["core_rad"]) < .001 and abs(now["contact_A"]-old["contact_A"]) < .001
          and now["core_rad"] >= rms-1.e-7, "unresolved contact displacement")
    return dict(seed=src["seed"], **now)


def axes(sources):
    rows = []
    for src in sources:
        for x, t in product(AXIAL, TRANS):
            case = compare(src, local(src["rot"][:, 0], x, t))
            if x == t and x in su["SCALES"]:
                for ref in src["old"]:
                    if ref["ratio"] == x:
                        r = case[ref["charge"]]
                        b = ref["balanced"]
                        check(abs(r["e"]-b["rail_e"]) < 1.e-6 and abs(r["d"]-b["rail_pm_V"]) < 1.e-4
                              and abs(case["core_rad"]-ref["rms"]) < 1.e-6, "isotropic mismatch")
            rows.append(dict(x=x, t=t, **case))
    end = [r for r in rows if r["x"] == 500 and r["t"] == .01]
    def cheaper(seed):
        ref = next(r for r in rows if r["seed"] == seed and r["x"] == r["t"] == 100.)
        return any(r["core_rad"] <= .30 and r["M_MPa"] < ref["M_MPa"] for r in rows if r["seed"] == seed)
    score = dict(rigid=all(abs(r["rigid_tilt"]+1.) < .02 for r in end),
                 flexible=all(abs(r["tilt"]) > .7 for r in end),
                 wander=all(r["contact_A"] > 5. for r in end), cheaper=all(cheaper(r["seed"]) for r in end),
                 simultaneous=any(r["mmff"]["joint"] for r in rows),
                 tight=not any(r[m]["tight"] for r in rows for m in MODELS))
    return dict(score=score, rows=rows)


def guides(sources, low, high, borrowed=False):
    rows = []
    for src, other in zip(sources, reversed(sources), strict=True):
        t = aims(src["rot"], align(src["pos"], other["pos"])) if borrowed else src["target"]
        for a in GAINS:
            case = compare(src, plane(t, a, low, high))
            rows.append(dict(a=a, **case))
    common = {}
    for m, criterion in product(MODELS, ("joint", "tight")):
        common[m+"_"+criterion] = [a for a in GAINS if all(r[m][criterion] for r in rows if r["a"] == a)]
    return dict(low=low, high=high, borrowed=borrowed, common=common, rows=rows)


def ideal(sources):
    study = guides(sources, 0., 500.)
    rows = study["rows"]
    def count(seed, name):
        return sum(r[name] <= .3 for r in rows if r["seed"] == seed)
    seeds = su["p"]["SEEDS"]
    score = dict(rotation=all(abs(r[k]["ratio"]+r["a"]) < 1.e-6 and abs(r["tilt"]+r["a"]) < 1.e-6
                              for r in rows for k in MODELS),
                 cost=all(r["M_MPa"] < 1.e-6 for r in rows),
                 independent=all(any(r["mmff"]["joint"] for r in rows if r["seed"] == seed) for seed in seeds),
                 tight=bool(study["common"]["mmff_tight"]), alternate=not study["common"]["alternate_tight"],
                 overoptimistic=any(count(s, "rigid_rad") >= max(1, 2*count(s, "core_rad")) for s in seeds))
    return dict(score=score, **study)


def imperfect(sources):
    entries = {(lo, hi, b): guides(sources, lo, hi, b)
               for lo, hi, b in product((.1, 1., 10.), (100., 500.), (False, True))}
    def count(lo, hi, name="joint"):
        return sum(r["mmff"][name] for r in entries[lo, hi, False]["rows"])
    def common(lo, b=False):
        return entries[lo, 500., b]["common"]["mmff_joint"]
    shifts = [abs(abs(f["mmff"]["e"]/g["mmff"]["e"])-1.)
              for f, g in zip(entries[1., 500., True]["rows"], entries[1., 500., False]["rows"], strict=True)]
    score = dict(common=bool(common(.1)), tight=count(1., 500., "tight") > 0, stiff=count(10., 500.) == 0,
                 upper=count(.1, 100.) < count(.1, 500.), change=max(shifts) > .1, borrowed=not common(1., True))
    return dict(score=score, greatest_change=max(shifts), cases=list(entries.values()))


def study():
    sources = read()
    return ev["report"]("guide", ["GUIDE_FORECAST.md", "balance_roles.json", "support_scan.json", "pins.json",
                                   "junctions.json", "junction_identities.json", "coupled.json", "inventory.json"],
                        Q94=axes(sources), Q95=ideal(sources), Q96=imperfect(sources))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "guide.json"))

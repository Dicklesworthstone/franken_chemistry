"""Q114–116. Normal alignment, distributed errors and the first nonzero cost of shearing a contact plane."""
from itertools import combinations
from pathlib import Path
import runpy
import sys

import numpy as np
from scipy.optimize import brentq

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
mix = ev["model"]("mixture")
ex, g, check, load, Z, H, PRESSURE, SHEAR = (mix[k] for k in
    ("ex", "g", "check", "load", "Z", "H", "PRESSURE", "SHEAR"))
SPRING, DEBYE = ex["SPRING"], 4.803204713
INPUTS = ["FACE_FORECAST.md", "isomer_scan.json", "cap_scan.json", "isomer_identities.json", "caps.json"]
MODELS = ("mmff", "alternate")
ANGLES = (0., 1., 2., 3., 5., 7.5, 10., 15., 20.)


def symmetric(packed, n):
    a = np.array(packed)
    check(a.shape == (n*(n+1)//2,) and np.isfinite(a).all(), "invalid packed curvature")
    z = np.zeros((n, n))
    i, j = np.triu_indices(n)
    z[i, j] = z[j, i] = a
    return z


def supported(row, k=SPRING):
    h, stiff = symmetric(row["h"], 17), symmetric(row["k"], 9)
    check(row["low"] > 1.e-9 and row["asym"] < .001 and row["residual"] < 1.e-8
          and row["delta"] < 1.e-6 and row["energy_error"] < 1.e-7
          and np.linalg.eigvalsh(h)[0] > -1.e-8 and np.linalg.eigvalsh(stiff)[0] > -1.e-7
          and np.max(abs(stiff-k*(np.eye(9)-k*h[:9, :9]))) < 1.e-7,
          "unstable compliance or inconsistent spring work")
    core = np.sqrt(g["KT"]*np.linalg.eigvalsh(h[9:11, 9:11])[-1])
    drift = np.sqrt(g["KT"]*max(np.linalg.eigvalsh(h[i:i+3, i:i+3])[-1] for i in (0, 3, 6)))
    return h, stiff, core, drift


def direction(x):
    length = np.linalg.norm(x)
    check(length > 1.e-8, "undefined direction")
    return x/length


def body(xyz, ends, links, q, density):
    p = np.array([xyz[pair].mean(axis=0) for pair in links])
    r = p-p.mean(axis=0)
    core = direction(xyz[ends[1]]-xyz[ends[0]])
    normal = direction(np.cross(r[0]-r[2], r[1]-r[2]))
    dot = core@normal
    check(abs(dot) > 1.e-9 and q.shape == (2, len(xyz)) and np.max(abs(q.sum(axis=1))) < 1.e-8
          and np.max(abs(r@normal)) < 1.e-10 and density > 0., "ambiguous or nonneutral contact plane")
    return dict(positions=r, core=core, n=normal*np.sign(dot), angle=np.rad2deg(np.arccos(min(1., abs(dot)))),
                dipole=q@(xyz-xyz.mean(axis=0)), density=density)


def around(n, count):
    u = direction(np.cross(n, np.eye(3)[np.argmin(abs(n))]))
    a = np.arange(count)*2.*np.pi/count
    return np.outer(np.cos(a), u)+np.outer(np.sin(a), np.cross(n, u))


def absolute(a, b):
    """Average |a + b cos(angle)| over the circle, including changes in sign."""
    if abs(a) >= abs(b):
        return abs(a)
    return 2./np.pi*(np.sqrt(b*b-a*a)+a*np.arcsin(a/abs(b)))


def orient(body, h, stiff, axis, degrees=0., count=8, k=SPRING):
    """Average the roll analytically with a dyad and integrate the error circle through degree four."""
    check(count >= 5 and 0. <= degrees < 90. and abs(axis@axis-1.) < 1.e-9, "invalid error cone")
    r = body["positions"]
    den = body["density"]
    a = np.deg2rad(degrees)
    n = axis[None, :]*np.cos(a)+around(axis, count)*np.sin(a)
    plane = .5*(np.eye(3)-n[:, :, None]*n[:, None, :])
    # T maps a transverse field direction t onto the vector of desired displacements.
    t = (r[None, :, None, :]*n[:, None, :, None]).reshape(-1, 9, 3)
    def roll(z):
        return np.sum(plane*z, axis=(1, 2)).mean()
    m = roll(t.transpose(0, 2, 1)@stiff@t)*den*4184.
    check(m >= -1.e-3, "negative shear cost")
    coefs = []
    for i, moment in enumerate(body["dipole"]):
        j = 11+3*i
        mu = (moment@axis)*np.cos(a)
        mag = absolute(mu, np.linalg.norm(np.cross(axis, moment))*np.sin(a))
        scale = den*g["charge"]
        e = scale*roll(k*h[j:j+3, :9]@t)
        eps = 3.*g["EPS"]+scale*g["field"]*1.e-6*roll(h[j:j+3, j:j+3])
        coefs.append([max(0., m), e, eps, mu*scale, mag*scale])
    return np.array(coefs)


def stretch(body, stiff, k=SPRING):
    """Relax a unit planar stretch along a transverse direction. Compare two rigid-body projections."""
    r, n = body["positions"], body["n"]
    rigid = np.column_stack([q.ravel() for e in np.eye(3) for q in (np.broadcast_to(e, r.shape), np.cross(e, r))])
    a = k*(np.eye(9)-rigid@np.linalg.pinv(rigid))
    lengths = np.zeros((3, 3, 3))
    for p, (i, j) in enumerate(combinations(range(3), 2)):
        lengths[p, i] = direction(r[i]-r[j])
        lengths[p, j] = -lengths[p, i]
    edges = lengths.reshape(3, 9)
    b = k*edges.T@np.linalg.solve(edges@edges.T, edges)
    check(np.linalg.matrix_rank(rigid) == 6 and np.max(abs(a-b)) < 1.e-7
          and np.linalg.eigvalsh(a-stiff)[0] > -1.e-6 and np.max(abs(stiff@rigid)) < 1.e-6,
          "inconsistent cost of changing contact distances")
    def average(count, matrix):
        t = around(n, count)
        target = ((t@r.T)[:, :, None]*t[:, None, :]).reshape(count, 9)
        return np.mean(np.sum(target*(target@matrix), axis=1))*body["density"]*4184.e-6
    out = np.array([average(8, mat) for mat in (a, stiff)])
    check(np.allclose(out, [average(17, mat) for mat in (b, stiff)], rtol=1.e-9, atol=1.e-7),
          "stretch average unresolved")
    return out


def host():
    return np.array([g["roles"]["pendant"](moment) for moment in g["read"]()[0]["parent"]])


def result(a, b, f, extra=0., *, sign=-1.):
    """Measure proper terminal response and prescribed incremental travel. SI except MPa and MV/m."""
    m, e, eps, p = ((1.-f)*a+f*b[:4]*np.array([1., sign, 1., sign]))
    tot = (1.-f)*abs(a[-1])+f*b[4]
    check(abs(p) <= tot+1.e-8 and tot > 0. and eps > 0. and m >= 0., "invalid mixture")
    mult = 1./(1.+Z*eps*1.e6)
    M, slope = m*1.e-6+Z*mult*e*e, e*mult
    check(abs(slope) > 1.e-11 and M > 0., "vanishing slope or modulus")
    v = (PRESSURE+(M+extra)*SHEAR)*H*1.e6/slope
    field = mult*(v/(H*1.e6)-Z*e*SHEAR)
    return dict(M=M, e=1.e3*slope, d=1.e6*slope/M, imbalance=abs(p)/tot, voltage=v,
                field=field, resting_mC_m2=p*1.e3, relative=eps/g["EPS"])


def four(out, core, drift):
    return core <= .30 and drift <= 1. and abs(out["e"]) >= 10. and abs(out["d"]) >= 5000.


def inspect(b, row, first, f, previous=None, k=SPRING):
    check(row["grad"] < 1.e-8 and row["movement"] < 1.e-7 and
          [x["step"] for x in row["grids"]] == [2.e-4, 1.e-4], "changed stationary state")
    convergence = []
    for grid in row["grids"]:
        h, stiffness, core, drift = supported(grid, k)
        trial = []
        for angle in ANGLES:
            q = orient(b, h, stiffness, b["n"], angle, k=k)
            r = orient(b, h, stiffness, b["n"], angle, 13, k=k)
            check(np.allclose(q, r, atol=2.e-6, rtol=1.e-9), "cone quadrature failed")
            trial.append(q)
        aligned = trial[0]
        work = stretch(b, stiffness, k)
        convergence.append(np.r_[core, drift, work, np.array(trial).ravel()])
    # Respect dimensions and the predicted zero of the contact energy.
    # Floors are in rad, Å, MPa twice, then Pa, C/m², F/m and two C/m².
    floor = np.r_[[.01, .01, 1., 1.], np.tile([1., 1.e-5, g["EPS"], 1.e-5, 1.e-5], 2*len(ANGLES))]
    scaled = abs(convergence[1]-convergence[0])/(floor+abs(convergence[1]))
    # Both spacings use independent Cartesian Hessians with the same initial molecular coordinates.
    error = np.max(scaled)
    axial = orient(b, h, stiffness, b["core"], k=k)
    compared = 0.
    if previous is not None:
        check(abs(core-previous["core_rad"]) < .002 and abs(drift-previous["contact_A"]) < .002 and
              abs(axial[0, 0]*1.e-6-previous["M_MPa"]) < .002, "different core-frame compliance")
        for i, name in enumerate(MODELS):
            control = result(first[i], axial[i], f)
            ref = previous[name]
            compared = max(compared, abs(control["d"]-ref["d"]))
            check(abs(control["e"]-ref["e"]) < .02 and abs(control["d"]-ref["d"]) < 10.
                  and abs(control["imbalance"]-ref["mismatch"]) < 1.e-6,
                  "old core reference failed")
    d = dict(seed=row["seed"], index=row["index"], rms=core, drift=drift, eligible=core <= .30 and drift <= 1.,
             degrees=b["angle"], max_error=error, control_pm_V=compared, K_rigid=work[0], K_relaxed=work[1],
             M_Pa=aligned[0, 0], slope_error=max(abs(aligned[:, 1]+aligned[:, 3]))*1.e3)
    for i, name in enumerate(MODELS):
        out = result(first[i], aligned[i], f)
        d[name] = dict(**out, axial_D=(b["dipole"][i]@b["core"])*DEBYE,
                       projected_D=(b["dipole"][i]@b["n"])*DEBYE, four=four(out, core, drift))
    return d, np.array(trial), axial


def fraction_grid(first, coeff):
    f = (np.arange(1, 1000)*.001)[:, None]
    m = (1.-f)*first[:, 0]*1.e-6+f*coeff[:, 0]*1.e-6
    e = (1.-f)*first[:, 1]-f*coeff[:, 1]
    eps = 1.e6*((1.-f)*first[:, 2]+f*coeff[:, 2])
    p = (1.-f)*first[:, 3]-f*coeff[:, 3]
    total = (1.-f)*first[:, 3]+f*coeff[:, 4]
    # Avoid a division by a potentially vanishing e in the selection rule.
    need = ((m*SHEAR+PRESSURE)*(1.+Z*eps)+Z*e**2*SHEAR)*H*1.e6
    allowed = (need > 0.) & (need <= 50.*e)
    balance = np.abs(p) <= .05*total
    def interval(mask):
        good = f[np.all(mask, axis=1), 0]
        return dict(count=len(good), first=good[0], last=good[-1]) if len(good) else dict(count=0)
    return dict(joint=interval(allowed & balance), voltage=interval(allowed),
                balanced=interval(balance), single=[interval((allowed & balance)[:, i:i+1]) for i in (0, 1)])


def series(first, coefs, f):
    rows = []
    for a, coefficients in zip(ANGLES, coefs, strict=True):
        table = fraction_grid(first, coefficients)
        row = dict(degrees=a, shear_MPa=f*coefficients[0, 0]*1.e-6, fractions=table)
        for i, name in enumerate(MODELS):
            r = result(first[i], coefficients[i], f)
            row[name] = dict(**r, passes=0. < r["voltage"] <= 50.)
        rows.append(row)
    return rows


def quartic(ref, coeff):
    load = ex["P"]*1.e-6
    m, slope = ref["M"], ref["e"]*.001
    def stress(x):
        return m*x+.5*coeff*x**3
    start = brentq(lambda x: stress(x)+load, -.15, 0., xtol=1.e-14)
    final = start+SHEAR
    extra = .5*coeff*(final**2+final*start+start**2)
    v = (PRESSURE+(m+extra)*SHEAR)*H*1.e6/slope
    check(abs(stress(final)-slope*v/(H*1.e6)+PRESSURE+load) < 1.e-10, "preload balance failed")
    return dict(start=start, final=final, secant=extra, voltage=v, increase=v/ref["voltage"]-1.)


def sample():
    raw = load("face_scan.json")
    check(raw["inputs"] == {k: ev["sha"](k) for k in INPUTS} and abs(raw["spring"]-SPRING) < 1.e-8
          and raw["schema"] == "quiet.face-scan.v1" and len(raw["rows"]) == 96, "incomplete scan")
    q = load("caps.json")
    items = iter(raw["rows"])
    for name, prior in zip(INPUTS[1:3], (q["Q105"]["exposed"], q["Q106"]["groups"][0]), strict=True):
        fam = load(name)["families"][0]
        rec = fam["record"]
        den = 1200./ex["cap"]["iso"]["mass"](rec)
        for trial, record in zip(fam["rows"], prior["rows"], strict=True):
            row = next(items)
            check((trial["seed"], trial["trial"]["index"]) == (row["seed"], row["index"])
                  == (record["seed"], record["index"]) and record["cases"][-1]["k"] == 500.,
                  "different geometry or comparison")
            start = trial["minimum"]
            b = body(np.array(start["geometry"]), rec["ends"], [arm[:2] for arm in start["arms"]],
                     np.array(rec["charges_e"]), den)
            yield b, row, record["cases"][-1]


def study():
    first, f = host(), load("caps.json")["Q107"]["fixed"]
    rows, population = [], []
    for b, row, prev in sample():
        case, trials, _ = inspect(b, row, first, f, prev)
        rows.append(case)
        if case["eligible"]:
            population.append(trials)
    keep = [x for x in rows if x["eligible"]]
    check(len(keep) == 77 and all(t["max_error"] < .003 for t in rows), "spacing or eligibility changed")
    stats = dict(positive=sum(all(t[m]["projected_D"] > 0. for m in MODELS) for t in keep),
                 tilted=sum(t["degrees"] > 40. for t in keep),
                 core=np.median([t["mmff"]["axial_D"] for t in keep]),
                 normal=np.median([t["mmff"]["projected_D"] for t in keep]),
                 stiffness=max(t["M_Pa"] for t in keep), slope=max(t["slope_error"] for t in keep),
                 motion=sum(all(t[m]["four"] for m in MODELS) for t in keep))
    one = dict(sign=stats["positive"] >= 60, tilt=stats["tilted"] >= 20, projection=stats["normal"] > 8.,
               loss=stats["normal"] < .85*stats["core"], rigid=stats["stiffness"] < 1. and stats["slope"] < .001,
               motion=stats["motion"] >= 30)
    averages = np.mean(population, axis=0)
    sweep = series(first, averages, f)
    nominal = sweep[0]
    def fails(name):
        return next((i for i, r in enumerate(sweep) if not r[name]["passes"]), len(ANGLES))
    two = dict(voltage=all(nominal[m]["passes"] for m in MODELS),
               rest=any(nominal[m]["imbalance"] > .05 for m in MODELS),
               composition=nominal["fractions"]["joint"]["count"] > 0,
               scatter=any(not sweep[4][m]["passes"] for m in MODELS), first=fails("alternate") < fails("mmff"),
               cost=.2 <= sweep[2]["shear_MPa"] <= 1.5)
    cost = {}
    for mode in ("rigid", "relaxed"):
        K = f*np.mean([t["K_"+mode] for t in keep])
        cost[mode] = dict(K_MPa=K, unloaded=.5*K*SHEAR**2,
                          **{name: quartic(nominal[name], K) for name in MODELS})
    a, b = cost["rigid"], cost["relaxed"]
    three = dict(large=a["K_MPa"] > 300., relaxed=b["K_MPa"] < .35*a["K_MPa"], secant=b["unloaded"] > .1,
                 shift=all(b["unloaded"] > 2.*b[m]["secant"] for m in MODELS),
                 small=all(b[m]["increase"] < .1 for m in MODELS), high=any(a[m]["increase"] > .1 for m in MODELS))
    return ev["report"]("faces", [*INPUTS, "face_scan.json", "mixture.json", "support_scan.json",
                                  "junctions.json", "junction_identities.json", "pins.json", "coupled.json",
                                  "inventory.json", "balance_roles.json"],
                        Q114=dict(score=one, summary=stats, rows=rows), Q115=dict(score=two, angles=sweep),
                        Q116=dict(score=three, **cost))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "faces.json"))

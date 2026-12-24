"""Q117–120. Rigid three-leg scaffolds, paired hold points and the cost of a rotational constraint."""
from itertools import product
import json
from pathlib import Path
import runpy
import sys

import numpy as np

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
fa = ev["model"]("faces")
K, g, check, load, MODELS = (fa[k] for k in ("SPRING", "g", "check", "load", "MODELS"))
iso = fa["ex"]["cap"]["iso"]
TYPES = {"C3": 3, "A3": 3, "A2": 2, "A1": 1, "AA": 2, "Near": 2}
INPUTS = ["TRIPOD_FORECAST.md", "tripod_identities.json", "isomer_identities.json", "isomer_scan.json",
          "cap_scan.json", "face_scan.json", "caps.json"]


def families():
    raw = load("tripod_scan.json")
    check(raw["schema"] == "quiet.tripod-scan.v1" and raw["inputs"] == {s: ev["sha"](s) for s in INPUTS}
          and abs(raw["spring"]-K) < 1.e-8, "inputs or spring changed")
    identity = [json.loads((D/k).read_bytes()) for k in INPUTS[1:3]]
    check(all(f["admitted"] is False and not f["grants"] for f in identity), "wrong authority")
    items = [*identity[0]["molecules"], identity[1]["molecules"][0]]
    for name, graph, family in zip(TYPES, items, [*raw["families"], raw["control"]], strict=True):
        jd, arms = family["record"], family["arms"]
        check(jd["name"] == graph["name"] == name and jd["id"] == graph["id"]
              and iso["inv"]["counts"](jd["formula"]) == iso["inv"]["counts"](graph["formula"])
              and jd["claim_class"] == "NoClaim" and jd["refusal"] is None and jd["mass"]["unit"] == "g/mol",
              "unexpected molecular identity")
        edges = {tuple(sorted((b["a"], b["b"]))) : b["o"] for b in graph["bonds"]}
        check(len(arms) == 3 and len(set(sum(arms, []))) == 6 and all(jd["atoms"][j] == "C" for j in sum(arms, []))
              and all(edges[tuple(sorted(t))] == TYPES[name] for t in arms)
              and tuple(sorted((family["root"], jd["ends"][1]))) in edges, "unexpected grip")
        seeds = (104729, 130363, 196613, 262147) if name == "Near" else (327673, 393241)
        check([(r["seed"], r["index"]) for r in family["rows"]] == list(product(seeds, range(24))),
              "missing attempt")
        yield name, family


def recover(grid):
    check(grid["minimum"] > 0. and grid["asym"] < .001 and grid["difference"] < 1.e-7
          and grid["residual"] < 1.e-8 and grid["lower"] > 1.e-9, "unsupported Hessian")
    h = fa["symmetric"](grid["h"], 26)
    check(np.linalg.eigvalsh(h)[0] > -1.e-7, "negative response")
    return h


def grip(h, alpha, k=K):
    """alpha multiplies the independent k/4 spring on each relative displacement."""
    check(0. <= alpha <= 1. and h.shape == (26, 26) and 0. < k <= K, "invalid bond hold")
    gain = np.linalg.solve((4./k)*np.eye(9)+alpha*h[17:, 17:], alpha*np.eye(9))
    after = h-h[:, 17:]@gain@h[17:]
    check(np.min(np.linalg.eigvalsh(after)) > -1.e-7 and
          np.min(np.linalg.eigvalsh(h-after)) > -1.e-7 and np.max(abs(after-after.T)) < 1.e-7,
          "nonpassive spring increment")
    return after, gain


def width(h):
    core = np.sqrt(g["KT"]*np.linalg.eigvalsh(h[9:11, 9:11])[-1])
    def size(t):
        total = t@h@t.T
        return np.sqrt(g["KT"]*max(np.linalg.eigvalsh(total[j:j+3, j:j+3])[-1] for j in (0, 3, 6)))
    eye = np.eye(len(h))
    midpoint = size(eye[:9])
    ends = max(size(eye[:9]+s*eye[17:]) for s in (-.5, .5))
    return np.array([core, midpoint, ends])


def coefficients(b, h, axis, degrees, *, alpha=1., count=8, k=K):
    """Obtain the split-bond law by adding only the relative-motion residual, at common total stiffness."""
    # At any rigid displacement of the three contact points, the isolated molecular cost is zero.
    # Project off roundoff from the difference of the large terms k and k² H.
    r = b["positions"]
    v = np.column_stack([x.ravel() for e in np.eye(3) for x in (np.broadcast_to(e, r.shape), np.cross(e, r))])
    z = np.linalg.qr(v, mode="complete")[0][:, 6:]
    raw = k*(np.eye(9)-k*h[:9, :9])
    stiff = z@(z.T@raw@z)@z.T
    check(np.max(abs(raw-stiff)) < 1.e-8 and np.linalg.eigvalsh(z.T@stiff@z)[0] > 0.,
          "contact projection changed internal work")
    base = fa["orient"](b, h, stiff, axis, degrees, count, k)
    after, gain = grip(h, alpha, k)
    phi = np.deg2rad(degrees)
    n = axis[None, :]*np.cos(phi)+fa["around"](axis, count)*np.sin(phi)
    plane = .5*(np.eye(3)-n[:, :, None]*n[:, None, :])
    def target(r):
        return (r[None, :, None, :]*n[:, None, :, None]).reshape(count, 9, 3)
    def roll(matrix):
        return np.mean(np.sum(plane*matrix, axis=(1, 2)))
    mid = target(b["positions"])
    bond = target(b["bonds"])
    residual = bond-k*h[17:, :9]@mid
    force = gain@residual
    cost = roll(residual.transpose(0, 2, 1)@force)
    den = b["density"]
    trial = base.copy()
    trial[:, 0] += den*4184.*cost
    # A second calculation uses the separate midpoint and relative force ports of the updated response.
    both = np.concatenate([k*mid, k*.25*alpha*bond], axis=1)
    select = [*range(9), *range(17, 26)]
    delta = np.concatenate([mid, bond], axis=1)-after[np.ix_(select, select)]@both
    predicted = roll(both.transpose(0, 2, 1)@delta)
    check(cost >= -1.e-9 and abs(predicted*den*4184.-trial[0, 0]) < .05, "split energy disagreement")
    for i in range(2):
        j = 11+3*i
        u = den*g["charge"]
        trial[i, 1] += u*roll(h[j:j+3, 17:]@force)
        trial[i, 2] = 3.*g["EPS"]+u*g["field"]*1.e-6*roll(after[j:j+3, j:j+3])
        check(abs(trial[i, 1]-u*roll(after[j:j+3, select]@both)) < 1.e-8, "charge reciprocity failed")
    return base, trial


def geometry(group, row):
    r = group["record"]
    xyz = np.array(row["xyz"])
    b = fa["body"](xyz, r["ends"], group["arms"], np.array(r["charges_e"]), 1200./iso["mass"](r))
    b["bonds"] = np.array([xyz[i]-xyz[j] for i, j in group["arms"]])
    b["center"] = fa["direction"](xyz[group["root"]]-xyz[r["ends"][1]])
    check(np.max(abs(b["positions"]@b["n"])) < 1.e-8, "wrong normal")
    return b


def analyze(b, row, first, f):
    check(row["grad"] < 1.e-8 and row["movement"] < 1.e-7
          and [r["step"] for r in row["grids"]] == [2.e-4, 1.e-4], "unresolved stationary state")
    m = b["positions"]
    values = dict(seed=row["seed"], index=row["index"], degrees=b["angle"], core_A=np.linalg.norm(m@b["core"]),
                  center_A=np.linalg.norm(m@b["center"]), bond_A=np.linalg.norm(b["bonds"]@b["n"]),
                  projection_D=(b["dipole"]@b["n"]*fa["DEBYE"]).tolist(), center_D=(b["dipole"]@b["center"]*fa["DEBYE"]).tolist())
    convergence = []
    for grid in row["grids"]:
        h = recover(grid)
        after = grip(h, 1.)[0]
        rms = [width(q) for q in (h, after)]
        table = np.array([coefficients(b, h, b["n"], degree) for degree in (0., 2.)])
        convergence.append((np.array(rms), table))
    coarse, ref = convergence
    d2 = np.max(abs(coarse[1]-ref[1]), axis=(0, 1, 2))
    values["rms_error"] = np.max(abs(coarse[0]-ref[0]))
    values["spacing"] = d2.tolist()
    check(values["rms_error"] < .002 and d2[0] < 1.e4 and d2[1] < .00002 and d2[2] < 1.e-12,
          "change across the two numerical spacings")
    check(np.min(rms[0]-rms[1]) > -1.e-8 and np.min(table[:, 1, :, 0]-table[:, 0, :, 0]) > -.01,
          "adding constraints increased fluctuations or reduced stiffness")
    bound = .25*K*values["bond_A"]**2*b["density"]*4184.
    check(table[0, 1, 0, 0] < bound+.02, "split grip exceeds rigid motion bound")
    values["bound_MPa"] = bound*1.e-6
    for i, mode in enumerate(("mid", "split")):
        coeff = table[0, i]
        core, drift, ends = rms[i]
        record = dict(rms=core, midpoint=drift, ends=ends, M_MPa=coeff[0, 0]*1.e-6)
        for j, key in enumerate(MODELS):
            q = fa["result"](first[j], coeff[j], f)
            four = fa["four"](q, core, drift if i == 0 else ends)
            record[key] = dict(e=q["e"], d=q["d"], imbalance=q["imbalance"], four=four,
                               five=four and q["imbalance"] <= .05)
        values[mode] = record
    values["eligible"] = rms[0][0] <= .30 and rms[0][1] <= 1.
    return values, table


def summary(rows, name):
    data = [r[name] for r in rows]
    def count(k):
        return sum(all(r[m][k] for m in MODELS) for r in data)
    return dict(M=np.median([r["M_MPa"] for r in data]), rms=np.median([r["rms"] for r in data]),
                slope=np.median([abs(r["mmff"]["e"]) for r in data]),
                response=np.median([abs(r["mmff"]["d"]) for r in data]), four=count("four"), five=count("five"))


def budget(a, b, extra=0.):
    trial = b.copy()
    prior = a.copy()
    prior[:, 0] += extra*1.e6
    trial[:, 0] += extra*1.e6
    plan = fa["fraction_grid"](prior, trial)
    # Enumerate the allowed range again, now using terminal slopes and checking each role separately.
    good = plan["joint"]
    if not good["count"]:
        return plan
    points = np.arange(round(1000.*good["first"]), round(1000.*good["last"])+1)*.001
    output = []
    for f in points:
        rows = [fa["result"](a[i], b[i], f, extra) for i in range(2)]
        if all(0. < r["voltage"] <= 50. and r["imbalance"] <= .05 for r in rows):
            spare = min((50.-r["voltage"])*r["e"]*.001/(fa["SHEAR"]*fa["H"]*1.e6) for r in rows)
            output.append(dict(f=f, mmff=rows[0], alternate=rows[1], spare=spare))
    check(len(output) == good["count"], "fraction grid disagreement")
    return dict(**plan, greatest=max(output, key=lambda t: t["spare"]))


def family(name, grp, first, f, near):
    rows, solved, failures = [], [], []
    den = 1200./iso["mass"](grp["record"])
    for i, row in enumerate(grp["rows"]):
        if "failure" in row:
            failures.append({k: row[k] for k in ("seed", "index", "failure")})
            continue
        b = geometry(grp, row)
        d, table = analyze(b, row, first, f)
        if name == "Near":
            r = near[i]
            check((r["seed"], r["index"]) == (d["seed"], d["index"]) and r["eligible"] == d["eligible"]
                  and all(abs(r[m]["d"]-d["mid"][m]["d"]) < .01 for m in MODELS),
                  "old projected control failed")
        rows.append(d)
        if d["eligible"]:
            solved.append(table)
    valid = [dict(minimum=dict(trace=[{"energy": r["energy"]}], geometry=r["xyz"])) if "failure" not in r else {}
             for r in grp["rows"]]
    repeats = iso["repeats"](valid, grp["record"]["atoms"])
    details = dict(denominator=len(grp["rows"]), resolved=len(rows), valid=len(solved), failures=failures,
                   repeat_pairs=len(repeats), mol_m3=den, core_pass=sum(r["core_A"] < .5 for r in rows),
                   core_A=np.median([r["core_A"] for r in rows]), center_A=np.median([r["center_A"] for r in rows]),
                   angle=np.median([r["degrees"] for r in rows]), min_D=min(r["projection_D"][0] for r in rows),
                   normal=np.median([r["projection_D"] for r in rows], axis=0).tolist(),
                   mid=summary(rows, "mid"), split=summary(rows, "split"), rows=rows)
    sweep = dict(eligible=len(solved))
    if len(solved) >= 12:
        mean = np.mean(solved, axis=0)
        for j, mode in enumerate(("mid", "split")):
            sweep[mode] = {key: budget(first, mean[d, j], add) for key, d, add in
                           (("exact", 0, 0.), ("two", 1, 0.), ("extra", 0, .5))}
    else:
        sweep["failure"] = dict(code="FCHEM-RUNG-OUT-OF-DOMAIN", reason="fewer than twelve stable cases",
                                next="Reassess angular and contact motion before using an average.")
    return details, sweep


def study():
    first = fa["host"]()
    f = load("caps.json")["Q107"]["fixed"]
    near = load("faces.json")["Q114"]["rows"]
    groups, sweep = {}, {}
    for name, grp in families():
        groups[name], sweep[name] = family(name, grp, first, f, near)
    c, a, v, e, aa, old = (groups[name] for name in TYPES)
    new = list(TYPES)[:-1]
    previous = summary([r for r in old["rows"] if r["eligible"]], "split")
    check(old["valid"] == 77 and all(groups[k]["resolved"] > 0 for k in TYPES), "absent control population")
    one = dict(level=a["core_pass"] >= 24, angle=max(c["angle"], a["angle"]) < 12.,
               support=a["center_A"] < .15, shorter=min(v["center_A"], e["center_A"]) > a["center_A"],
               ester=aa["angle"] == max(groups[k]["angle"] for k in new), moment=min(c["min_D"], a["min_D"]) > 8.)
    mid, split = a["mid"], a["split"]
    two = dict(thermal=mid["rms"] < .20, compare=c["mid"]["rms"] > mid["rms"],
               motion=mid["four"] >= 36, balance=mid["five"] < 8, flexible=aa["mid"]["four"] < mid["four"],
               charge=mid["slope"] > 20.)
    moduli = [groups[k]["split"]["M"] for k in new]
    three = dict(hold=split["M"] > 2., response=mid["response"] > 2.*split["response"],
                 charge=abs(split["slope"]/mid["slope"]-1.) < .1, spread=max(moduli) >= 2.*min(moduli),
                 lost=mid["four"]-split["four"] >= 18, old=previous["M"] > 5.)
    def count(name, mode="mid", point="exact"):
        row = sweep[name]
        return row[mode][point]["joint"]["count"] if mode in row else None
    four = dict(any_mid=any((count(k) or 0) >= 10 for k in new), tilted=bool(count("A3", "mid", "two")),
                limit=count("A3", "split") == 0, near=count("Near", "split") == 0,
                spare=any(count(k) and sweep[k]["mid"]["exact"]["greatest"]["spare"] > 1. for k in new),
                price=all(count(k, "split", "extra") == 0 for k in new))
    return ev["report"]("tripods", [*INPUTS, "tripod_scan.json", "faces.json", "support_scan.json", "junctions.json",
                                    "junction_identities.json", "pins.json", "coupled.json", "inventory.json",
                                    "balance_roles.json"],
                        Q117=dict(score=one, groups=groups), Q118=dict(score=two, fixed=f),
                        Q119=dict(score=three, old=previous), Q120=dict(score=four, cases=sweep))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "tripods.json"))

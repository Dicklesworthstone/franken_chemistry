"""Q99–100. A fixed three-point rule on two unseen batches of unreacted J3 conformers."""
from pathlib import Path
import runpy
import sys

import numpy as np

ev = runpy.run_path(str(Path(__file__).resolve().with_name("evaluate.py")))
lim = ev["model"]("limit")
g, check, K0, load = (lim[k] for k in ("g", "check", "K0", "load"))
su, roles, charge, field = (g[k] for k in ("su", "roles", "charge", "field"))
SEEDS = (104729, 130363)
KEYS = ("geometry", "weak", "finite", "scalar", "transfer", "personalized", "isotropic")
INPUTS = ["TRANSFER_FORECAST.md", "junctions.json", "junction_identities.json"]
CEILING = 500.


def validate(row, ref, ends, *, contacts=None):
    r = row["minimum"]
    if contacts is None:
        contacts = [[0, 1, 2], [12, 11, 9], [18, 17, 15]]
    check(row["trial"]["code"] == 0 and r["grad"] < 1.e-7 and
          abs(row["trial"]["E_kcal_mol"]-r["initial"]) < .0001 and
          r["arms"] == contacts, "changed trial")
    rot, pos = g["frame"]({"xyz_A": r["geometry"], "arms": r["arms"]}, ends)
    t = g["aims"](rot, pos)
    sys = []
    for h, grid in zip((2.e-4, 1.e-4), r["grids"], strict=True):
        u, d, target, _ = su["system"](grid)
        check(grid["spacing"] == h and np.max(abs(g["centered"](target)-t)) < 1.e-6,
              "unresolved support positions")
        control = grid["reference"]
        y, work = su["solve"](u, d, target, K0*100.)
        check(control["ratio"] == 100. and control["min_eig"] > 0. and control["imbalance"] < 1.e-7
              and np.allclose(y, control["response"], rtol=1.e-6, atol=1.e-6)
              and np.allclose(work, control["energy_curvature"], rtol=1.e-6, atol=1.e-6),
              "independent Cartesian control changed")
        sys.append((u, d, g["centered"](target)))
    return dict(seed=row["seed"], rot=rot, pos=pos, target=t, axis=r["axis"], systems=sys,
                parent=ref["parent"], density=ref["density"])


def gain(pos):
    return .27*lim["positive"](pos[:, 1:].T@pos[:, 1:])


def springs(src, ref, b, *, transfer=True):
    t = src["target"]
    a = gain(src["pos"])
    make = lim["spring_matrix"]
    cases = dict(geometry=make(t, a, CEILING), weak=make(t, a, CEILING, .1), finite=make(t, a, CEILING, 1.),
                 scalar=g["plane"](t, .70, 0., CEILING),
                 personalized=make(t, .70*b["delta"]-b["theta"], CEILING), isotropic=K0*CEILING*np.eye(9))
    if transfer:
        borrowed = g["align"](src["pos"], ref["pos"])
        fixed = g["aims"](src["rot"], borrowed)
        cases["transfer"] = make(fixed, gain(borrowed), CEILING)
    return cases


def one(src, fraction, k, idx):
    h, y, work, rms, drift = g["observe"](src["systems"][idx], k)
    den = src["density"]
    _, s = su["measure"](np.column_stack((y, h[:, 9:])), work, src["axis"], den)
    entry = dict(core_rad=rms, contact_A=drift, tilt=s["tilt"], M_MPa=max(0., s["M_MPa"]))
    for i, model in enumerate(g["MODELS"]):
        p = den*charge*src["axis"][i]
        e = s[model]["e_mC_m2"]*.001
        j = 11+i*2
        eps = 3.*g["EPS"]+den*charge*field*1.e-6*su["mean"](h[j:j+2, j:j+2])
        result = roles["combine"](roles["pendant"](src["parent"][i]),
                                  np.array([entry["M_MPa"]*1.e6, e, eps, p]), fraction)
        tight = (rms <= .3 and drift <= 1. and abs(result["rail_e"]) >= 10.
                 and abs(result["rail_pm_V"]) >= 5000.)
        entry[model] = dict(e=result["rail_e"], d=result["rail_pm_V"], mismatch=result["imbalance"],
                            four=tight, five=tight and result["imbalance"] <= .05)
    return entry


def passes_spacing(now, prev):
    return (abs(now["core_rad"]-prev["core_rad"]) < .002
            and abs(now["contact_A"]-prev["contact_A"]) < .002
            and all(abs(now[m]["e"]-prev[m]["e"]) < .02 and abs(now[m]["d"]-prev[m]["d"]) < 10.
                    and all(now[m][v] == prev[m][v] for v in ("four", "five")) for m in g["MODELS"]))


def evaluate(src, ref, f, *, keys=KEYS, preserve_refusals=False):
    sv = np.linalg.svd(src["pos"][:, 1:], compute_uv=False)
    full = np.eye(9)*K0*CEILING
    floor = g["observe"](src["systems"][-1], full)[3]
    r = dict(rms_floor=floor, condition=sv[0]/sv[1], axis_eA=src["axis"])
    if min(src["axis"]) <= 0. or floor >= .3:
        r["failure"] = dict(code="FCHEM-RUNG-OUT-OF-DOMAIN", reason="sign or thermal margin unavailable",
                            next="Compare the original chemical geometry with an independent restrained minimum.")
        return r, {}
    a, b = (lim["bound"](v, CEILING) for v in src["systems"])
    check(abs(b["gain"]-a["gain"]) < .003, "unresolved rotation bound")
    interval = lim["scalar"](b)
    r.update(maximum=b["gain"], interval=interval, scalar=interval[-1] if interval else 0.,
             target=np.trace(gain(src["pos"]))*0.5)
    k1, k2 = (springs(src, ref, m, transfer="transfer" in keys) for m in (a, b))
    cases = {}
    for key in keys:
        now = one(src, f, k2[key], -1)
        prev = one(src, f, k1[key], 0)
        if preserve_refusals and not passes_spacing(now, prev):
            cases[key] = dict(failure=dict(code="FCHEM-RUNG-OUT-OF-DOMAIN", reason="spacing sensitivity",
                                           next="Resolve support compliance with independent force derivatives.",
                                           fine=now, coarse=prev))
            continue
        check(passes_spacing(now, prev), "unresolved spacing sensitivity")
        cases[key] = now
    check(abs(cases["geometry"]["tilt"]+r["target"]) < 1.e-6 and cases["geometry"]["M_MPa"] < 1.e-6,
          "geometric rotation mismatch")
    return r, cases


def study():
    raw = load("transfer_scan.json")
    check(raw["schema"] == "quiet.transfer-scan.v1" and raw["inputs"] == {f: ev["sha"](f) for f in INPUTS}
          and len(raw["rows"]) == 48, "different start budget")
    jd = su["p"]["junction"]["read"]()["J3"]
    ref = g["read"]()[0]
    f = load("balance_roles.json")["Q93"]["fixed"]
    exposed, old = evaluate(ref, ref, f)
    check(old["transfer"] == old["geometry"] or abs(old["transfer"]["tilt"]-old["geometry"]["tilt"]) < 1.e-6,
          "template changed orientation on its original geometry")
    bounds = []
    studies = []
    for seed in SEEDS:
        batch = [r for r in raw["rows"] if r["seed"] == seed]
        check([r["trial"]["index"] for r in batch] == list(range(24)), "missing or repeated input")
        best = min(batch, key=lambda r: r["trial"].get("E_kcal_mol", float("inf")))
        for r in batch:
            check(r["best"] == (r is best), "post-selection")
            trials = dict(seed=seed, index=r["trial"]["index"], best=r["best"])
            if "failure" in r:
                result, cases = dict(failure=r["failure"]), {}
            else:
                src = validate(r, ref, jd["ends"])
                xyz = np.asarray(r["minimum"]["geometry"])
                check(np.max(abs(np.asarray(jd["charges_e"])@xyz@src["rot"][:, 0]-src["axis"])) < 1.e-6,
                      "moment reference changed")
                result, cases = evaluate(src, ref, f)
            bounds.append(dict(**trials, **result))
            studies.append(dict(**trials, cases=cases))
    valid = [r for r in bounds if "maximum" in r]
    check(valid, "no resolved minima")
    mid = np.median([r["maximum"] for r in valid])
    score = dict(margin=len(valid) >= 40, geometry=any(r.get("condition", 0.) > 30. for r in bounds),
                 mean=sum(r["maximum"] > 1. for r in valid) > 24,
                 scalar=any(r["scalar"] < .1 for r in valid),
                 twice=sum(r["maximum"] > 2.*r["scalar"] for r in valid) >= 8,
                 energy=any(r["best"] and r["maximum"] < mid for r in valid))
    summary = {}
    for key in KEYS:
        samples = [r["cases"][key] for r in studies if r["cases"]]
        summary[key] = {m: {n: sum(bool(v[m][n]) for v in samples) for n in ("four", "five")}
                        for m in g["MODELS"]}
        summary[key]["both"] = {n: sum(all(v[m][n] for m in g["MODELS"]) for v in samples)
                                for n in ("four", "five")}
    def count(key):
        return summary[key]["mmff"]["four"]
    hits = count("geometry")
    q = dict(primary=hits >= 16, scalar=hits >= count("scalar")+4, rest=summary["geometry"]["mmff"]["five"] < 12,
             both=summary["geometry"]["both"]["five"] < 4, stiff=hits >= count("finite")+4,
             template=2*count("transfer") < hits)
    return ev["report"]("transfer", [*INPUTS, "transfer_scan.json", "support_scan.json", "pins.json",
                                     "balance_roles.json", "limit.json", "coupled.json", "inventory.json"],
                        Q99=dict(score=score, resolved=len(valid), median=mid, rows=bounds),
                        Q100=dict(score=q, fraction=f, exposed=dict(**exposed, cases=old), denominator=len(bounds),
                                  counts=summary, rows=studies))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "transfer.json"))

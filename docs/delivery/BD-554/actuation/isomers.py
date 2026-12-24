"""Q101–102. Hard-contact thermal floor and support transfer for equal-formula isomers."""
from fractions import Fraction
from itertools import combinations, product
import json
from pathlib import Path
import runpy
import sys

import numpy as np

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
tr = ev["model"]("transfer")
g, su, check, load, K0 = (tr[k] for k in ("g", "su", "check", "load", "K0"))
inv = su["p"]["inv"]
KEYS = tuple(k for k in tr["KEYS"] if k != "transfer")
CONTACTS = {"Near": [[0, 1, 2], [15, 14, 12], [48, 47, 45]],
            "Middle": [[0, 1, 2], [23, 22, 20], [45, 44, 42]],
            "Far": [[0, 1, 2], [30, 29, 27], [43, 42, 40]]}
INPUTS = ["ISOMER_FORECAST.md", "isomer_identities.json"]


def mass(record):
    return float(Fraction(record["mass"]["hi"]))*1.e-3


def validate(fam, graph):
    jd = fam["record"]
    check(jd["name"] == graph["name"] and jd["id"] == graph["id"] and jd["ends"] == [33, 9]
          and jd["formula"] == "C33H21F4NO11" and inv["counts"](jd["formula"]) == inv["counts"](graph["formula"])
          and jd["claim_class"] == "NoClaim" and jd["refusal"] is None and not jd["batches"]
          and jd["mass"]["unit"] == "g/mol" and .683 < mass(jd) < .684, "different molecular record")
    edges = {tuple(sorted((b["a"], b["b"]))): b["o"] for b in graph["bonds"]}
    for a, b, c in CONTACTS[jd["name"]]:
        check(all(jd["atoms"][i] == "C" for i in (a, b, c)) and edges[min(a, b), max(a, b)] == 2
              and edges[min(c, b), max(c, b)] == 1, "different vinyl contact")
    rows = fam["rows"]
    check([(r["seed"], r["trial"]["index"]) for r in rows] == list(product(tr["SEEDS"], range(24))),
          "different 48 starts")
    for seed in tr["SEEDS"]:
        group = [r for r in rows if r["seed"] == seed]
        best = min(group, key=lambda r: r["trial"].get("E_kcal_mol", float("inf")))
        check([r for r in group if r["best"]] == [best], "post-selection")
    return jd


def families():
    raw = load("isomer_scan.json")
    graph = json.loads((D/INPUTS[1]).read_bytes())
    check(raw["schema"] == "quiet.isomer-scan.v1" and raw["inputs"] == {s: ev["sha"](s) for s in INPUTS}
          and graph["admitted"] is False and graph["grants"] == [] and len({r["id"] for r in graph["molecules"]}) == 3,
          "wrong authority or duplicated graph")
    for name, fam, mol in zip(CONTACTS, raw["families"], graph["molecules"], strict=True):
        jd = validate(fam, mol)
        check(jd["name"] == name, "unexpected isomer")
        yield jd, fam["rows"]


def source(row, jd, ref):
    src = tr["validate"](row, ref, jd["ends"], contacts=CONTACTS.get(jd["name"]))
    src["density"] = 1200./mass(jd)
    xyz = np.asarray(row["minimum"]["geometry"])
    q = np.array(jd["charges_e"])
    check(np.max(abs(q.sum(axis=1))) < 1.e-7 and np.max(abs(q@xyz@src["rot"][:, 0]-src["axis"])) < 1.e-6,
          "wrong permanent charge")
    return src


def thermal(system):
    """Saddle solve at zero contact displacement and conditional covariance of a finite spring."""
    u, d, _ = system
    a = u[:9]
    rhs = np.vstack((-d[:9, 9:11], -u[9:11].T))
    block = np.block([[d[:9, :9], a], [a.T, np.zeros((6, 6))]])
    force = np.linalg.solve(block, rhs)
    y = d[:, 9:11]+d[:, :9]@force[:9]+u@force[9:]
    fixed = y[9:11]
    h = g["compliance"](u, d, tr["CEILING"]*K0*np.eye(9))
    soft = h[9:11, 9:11]
    schur = soft-h[9:11, :9]@np.linalg.solve(h[:9, :9], h[:9, 9:11])
    check(np.max(abs(y[:9])) < 1.e-8 and np.max(abs(schur-fixed)) < 1.e-8 and
          np.linalg.eigvalsh(fixed)[0] > 0. and np.linalg.eigvalsh(soft-fixed)[0] >= -1.e-8,
          "hard-support conditional covariance mismatch")
    return [(g["KT"]*np.linalg.eigvalsh(c)[-1])**.5 for c in (fixed, soft)]


def superpose(x, y):
    x, y = x-x.mean(axis=0), y-y.mean(axis=0)
    left, _, right = np.linalg.svd(x.T@y)
    rot = left@np.diag([1., 1., np.linalg.det(left@right)])@right
    check(abs(np.linalg.det(rot)-1.) < 1.e-8, "improper rotation")
    return (np.sum((x@rot-y)**2)/len(x))**.5


def repeats(rows, atoms):
    use = np.asarray(atoms) != "H"
    hits = []
    for (ia, ra), (ib, rb) in combinations(enumerate(rows), 2):
        if "minimum" not in ra or "minimum" not in rb:
            continue
        a, b = ra["minimum"], rb["minimum"]
        de = abs(a["trace"][-1]["energy"]-b["trace"][-1]["energy"])
        if de <= .0001:
            err = superpose(np.array(a["geometry"])[use], np.array(b["geometry"])[use])
            if err <= .05:
                hits.append(dict(indices=[ia, ib], rms_A=err, gap=de))
    return hits


def refusal(row):
    if "minimum" not in row:
        return row["failure"]
    for grid in row["minimum"]["grids"]:
        try:
            su["system"](grid)
        except ValueError as exc:
            return dict(code="FCHEM-RUNG-OUT-OF-DOMAIN", reason=str(exc), spacing=grid["spacing"],
                        asym=grid["asym"], residual=grid["residual_rigid"],
                        next="Check the molecular curvature independently at a fresh spacing.")
    return None


def analyze(jd, batch, ref, fraction):
    name = jd["name"]
    thermo, records = [], []
    for row in batch:
        trial = dict(seed=row["seed"], index=row["trial"]["index"], best=row["best"])
        problem = refusal(row)
        if problem:
            thermo.append(dict(**trial, failure=problem))
            records.append(dict(**trial, cases={}))
            continue
        src = source(row, jd, ref)
        coarse, fine = (thermal(s) for s in src["systems"])
        check(all(abs(x-y) < .001 and (x <= .30) == (y <= .30) for x, y in zip(coarse, fine, strict=True)),
              "unresolved support width")
        thermo.append(dict(**trial, hard=fine[0], finite=fine[1], axis_D=(np.array(src["axis"])*4.803204713).tolist()))
        if name != "J3":
            upper, cases = tr["evaluate"](src, ref, fraction, keys=KEYS, preserve_refusals=True)
            records.append(dict(**trial, limits=upper, cases=cases))
    measured = [r for r in thermo if "hard" in r]
    check(measured, "no stable molecular geometry")
    motion = dict(name=name, denominator=len(batch), median_hard=np.median([r["hard"] for r in measured]),
                  median_finite=np.median([r["finite"] for r in measured]), fixed=sum(r["hard"] <= .30 for r in measured),
                  eligible=sum(r["finite"] <= .30 for r in measured), repeats=repeats(batch, jd["atoms"]), rows=thermo)
    if name == "J3":
        return motion, None
    valid = [r for r in records if r["cases"]]
    check(valid, "no eligible molecules")
    return motion, dict(name=name, denominator=len(batch), valid=len(valid), median=np.median(
        [r["limits"]["maximum"] for r in valid]), counts={k: counts([r["cases"][k] for r in valid]) for k in KEYS},
        rows=records)


def counts(samples):
    samples = [r for r in samples if "failure" not in r]
    result = {m: {n: sum(bool(v[m][n]) for v in samples) for n in ("four", "five")} for m in g["MODELS"]}
    result["both"] = {n: sum(all(v[m][n] for m in g["MODELS"]) for v in samples) for n in ("four", "five")}
    return result


def study():
    ref = g["read"]()[0]
    f = load("balance_roles.json")["Q93"]["fixed"]
    base = su["p"]["junction"]["read"]()["J3"]
    sample = load("transfer_scan.json")["rows"]
    j = analyze(base, sample, ref, f)[0]
    thermal_rows, cases = zip(*(analyze(jd, rows, ref, f) for jd, rows in families()), strict=True)
    near, mid, far = thermal_rows
    s1 = dict(internal=sum(r["hard"] > .3 for r in j["rows"] if "hard" in r) >= 25,
              order=far["median_hard"] < near["median_hard"], far=far["eligible"] >= 36,
              middle=mid["eligible"] >= near["eligible"]+8,
              low=min(r["median_finite"] for r in thermal_rows) < .15,
              repeated=any(r["repeats"] for r in thermal_rows))
    def hits(i, kind):
        return cases[i]["counts"][kind]["mmff"]["four"]
    s2 = dict(improved=hits(2, "geometry") > 6, personalized=max(hits(i, "personalized") for i in range(3)) >= 24,
              balance=all(r["counts"]["geometry"]["both"]["five"] < 6 for r in cases),
              residual=hits(2, "geometry") >= hits(2, "finite")+6,
              isotropic=all(hits(i, "isotropic") == 0 for i in range(3)), maximum=cases[2]["median"] > cases[0]["median"])
    return ev["report"]("isomers", [*INPUTS, "isomer_scan.json", "junctions.json", "junction_identities.json",
                                   "transfer.json", "transfer_scan.json", "balance_roles.json", "pins.json",
                                   "support_scan.json", "coupled.json", "inventory.json"],
                        Q101=dict(score=s1, groups=[j, *thermal_rows]), Q102=dict(score=s2, fraction=f, groups=cases))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "isomers.json"))

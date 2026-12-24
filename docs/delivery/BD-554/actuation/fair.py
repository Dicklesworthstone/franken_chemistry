"""Q188–191. Classify matched crystal searches and isolate the source of the energy difference."""
from itertools import product
import json
from pathlib import Path
import runpy
import sys

import numpy as np

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
scan = ev["model"]("fair_scan")
db, iv, MODELS, LAWS, check, cr, factory, ps = (scan[k] for k in ("db", "iv", "MODELS", "LAWS", "check", "cr",
                                                                 "factory", "ps"))
INPUTS = [*scan["INPUTS"], "fair_scan.jsonl"]
CLASSES = ("polar", "intermediate", "compensating")


def alignment(sign, r):
    check(sign in (1, -1) and r.shape == (3, 3) and np.linalg.det(r) > .999999
          and np.max(abs(r.T@r-np.eye(3))) < 1.e-8, "invalid molecular rotation")
    p = .5*np.linalg.norm(sign*r[:, 0]+[1., 0., 0.])
    return p, "polar" if p >= .8 else "compensating" if p <= .2 else "intermediate"


def evaluate_fixed():
    rows = []
    for shape, charge, law in product((0, 1), (0, 1), LAWS):
        model = factory(law, charge)
        ref = factory(law, shape)
        cell, offset, _ = iv["repeat"](ref, 3)
        polar = iv["direct"](model, iv["geometry"](model, offset, 1), cell)
        cell, offset = scan["seed"](ref, 8)
        anti = iv["direct"](model, iv["geometry"](model, offset), db["reduce_basis"](cell))
        diff = {k: anti[k]-polar[k] for k in ("total", "electrical", "dispersion")}
        if shape == charge and law == "buffered":
            previous = cr["load"]("competition.json")["Q187"]["results"][shape]
            check(previous["stable"]["key"] == 3 and abs(diff["total"]-previous["stable"]["difference"]) < 1.e-7,
                  "energy difference changed")
        rows.append(dict(geometry=MODELS[shape], model=MODELS[charge], law=law, polar=polar, anti=anti, delta=diff))
    return rows


def validate(raw, case):
    law, k, key, sign = case
    meta = dict(law=law, model=MODELS[k], seed=key, sign=sign)
    check(all(raw[t] == v for t, v in meta.items()) and ("point" in raw) != ("failure" in raw), "wrong trial key")
    if "failure" in raw:
        check(raw["failure"]["code"] == "FCHEM-RUNG-OUT-OF-DOMAIN" and raw["failure"]["next"],
              "unclassified rejection")
        return dict(**meta, failure=raw["failure"])
    model = factory(law, k)
    start, p = scan["seed"](model, key)
    initial = start, p+scan["MOTION"], scan["Rotation"].from_rotvec(scan["TILT"]).as_matrix()
    y0, _ = scan["value"](model, initial, sign, scan["ZERO"])
    point = raw["point"]
    b, x, r = [np.asarray(point[t]) for t in ("cell", "offset", "rotation")]
    order, final = alignment(sign, r)
    energy, g = scan["value"](model, (b, x, r), sign, scan["ZERO"])
    eig = np.array(point["curvature"])
    history = np.array(point["history"]+[energy])
    moment = 2.*np.linalg.norm(model["q"]@model["x"])*order
    check(abs(y0-point["initial"]) < 1.e-7*max(1., abs(y0)) and abs(energy-point["final"]) < 1.e-7
          and abs(energy-point["direct"]["total"]) < 1.e-7 and abs(moment-point["direct"]["moment"]) < 1.e-7
          and np.max(abs(g)) < 1.e-5 and point["asymmetry"] < .01 and point["change"] < .01
          and eig.shape == (15,) and min(eig) > 1.e-5 and min(np.diff(eig)) >= 0.
          and energy < y0 and max(np.diff(history)) < 1.e-8, "invalid relaxed two-site point")
    return dict(**meta, alignment=order, category=final, final=energy, initial=y0, curvature=eig[0],
                volume=np.linalg.det(b)/2., direct=point["direct"], steps=point["steps"])


def compare(rows):
    results = []
    for law, name in product(LAWS, MODELS):
        selected = [x for x in rows if (x["law"], x["model"]) == (law, name) and "final" in x]
        ref = cr["load"]("competition.json")["Q187"]["results"][MODELS.index(name)]
        table = dict(law=law, model=name, qualified=len(selected), original=ref["polar"], bias=ref["bias"])
        for label in CLASSES:
            group = [t for t in selected if t["category"] == label]
            if group:
                best = min(group, key=lambda t: t["final"])
                table[label] = dict(count=len(group), seed=best["seed"], sign=best["sign"],
                                    energy=best["final"], alignment=best["alignment"])
        if "polar" in table and "compensating" in table:
            table["gap"] = table["compensating"]["energy"]-table["polar"]["energy"]
            table["ratio"] = abs(table["gap"])/ref["bias"]
        results.append(table)
    return results


def score(fixed, rows, results):
    original = [t["delta"] for t in fixed if t["model"] == t["geometry"] and t["law"] == "buffered"]
    changes = [abs(x["delta"]["total"]-y["delta"]["total"]) for x, y in zip(fixed[::2], fixed[1::2], strict=True)]
    a = dict(radial=all(t["dispersion"] <= -4. for t in original), electric=any(t["electrical"] > 0. for t in original),
             charge=all(t["delta"]["total"] < 0. for t in fixed if t["law"] == "buffered"),
             sensitivity=max(changes) >= 1., simple=all(t["delta"]["total"] < 0. for t in fixed if t["law"] == "lj"))
    group = [t for t in rows if t["law"] == "buffered" and "final" in t]
    b = dict(stationary=len(group) >= 28,
             changed=all(any(t["category"] != category and t["sign"] == sign for t in group)
                         for category, sign in (("polar", 1), ("compensating", -1))),
             middle=sum(t["category"] == "intermediate" for t in group) >= 4,
             partial=any(.8 <= t["alignment"] <= .999 for t in group),
             lost=any(t["sign"] == -1 and t["seed"] >= 8 and t["alignment"] > .2 for t in group))
    buffered, simple = results[:2], results[2:]
    complete = all("gap" in t for t in buffered)
    c = dict(found=complete, improved=any("polar" in t and t["polar"]["energy"] <= t["original"]-.5 for t in buffered),
             ordering=complete and all(t["gap"] < 0. for t in buffered),
             bias=complete and all(t["ratio"] > 10. for t in buffered),
             other=any("gap" in t and "intermediate" in t and t["intermediate"]["energy"] <
                       min(t["polar"]["energy"], t["compensating"]["energy"]) for t in buffered))
    both = all("gap" in t for t in results)
    pairs = list(zip(buffered, simple, strict=True))
    changed = sum("final" in x and "final" in y and x["category"] != y["category"]
                  for x, y in zip(rows[:36], rows[36:], strict=True))
    d = dict(fewer=sum(t["qualified"] for t in simple) < len(group), switches=changed >= 4,
             classes=all("gap" in t for t in simple),
             smaller=both and all(abs(x["gap"]) > abs(y["gap"]) for x, y in pairs),
             reversed=any("gap" in x and "gap" in y and x["gap"]*y["gap"] < 0. for x, y in pairs))
    return a, b, c, d, changed


def study():
    raw = [json.loads(line) for line in (D/"fair_scan.jsonl").read_bytes().splitlines()]
    header = raw[0]
    check(header["schema"] == "quiet.fair-scan.v1" and header["status"] == "Estimated"
          and header["admitted"] is False and header["grants"] == [] and header["trials"] == len(scan["PLAN"]) == 72
          and len(raw) == 73 and header["inputs"] == {name: ev["sha"](name) for name in scan["INPUTS"]},
          "mismatched crystal search inventory")
    fixed = evaluate_fixed()
    rows = [validate(t, case) for t, case in zip(raw[1:], scan["PLAN"], strict=True)]
    results = compare(rows)
    a, b, c, d, changed = score(fixed, rows, results)
    return ev["report"]("fair", INPUTS, Q188=dict(score=a, rows=fixed), Q189=dict(score=b, rows=rows[:36]),
                        Q190=dict(score=c, results=results[:2]),
                        Q191=dict(score=d, results=results[2:], rows=rows[36:], changed=changed))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "fair.json"))

"""Q186–187. Relax antiparallel molecules and compare the selection energy to the most favorable field bias."""
from pathlib import Path
import runpy
import sys

import numpy as np

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
db = ev["model"]("doubled")
iv, check, cr, st, MODELS, SIZES = (db[k] for k in ("iv", "check", "cr", "st", "MODELS", "SIZES"))


def trial(model, root, row):
    key = row["key"]
    cell, offset, _ = iv["repeat"](model, key)
    result = dict(key=key, model=row["model"])
    try:
        data = db["optimize"](model, cell, offset)
    except (ValueError, ArithmeticError, np.linalg.LinAlgError) as err:
        return dict(**result, failure=iv["refusal"](err))
    b = db["reduce_basis"](np.array(data["cell"]))
    xyz = iv["geometry"](model, np.array(data["offset"]))
    ratio = iv["contact"](xyz, root["body"]["radii"], b)
    d = iv["direct"](model, xyz, b)
    check(abs(data["original"]-row["inverted"]["total"]) < 1.e-7 and abs(data["final"]-d["total"]) < 1.e-7
          and d["moment"] < 1.e-8, "incompatible direct or final doubled energy")
    return dict(**result, relaxed=data, direct=d, contact=ratio, density=1200.*root["body"]["volume"]/data["volume"])


def compare(item, root, rows, charge):
    name = MODELS[charge]
    choices = [r for r in rows if r["model"] == name and "relaxed" in r]
    old = [iv["anchored"](s, charge)["final"] for s in ("A43", "A42")]
    other = [b["minimum"]["final"] for t in cr["load"]("inversion.json")["Q184"]["rows"] if t["model"] == name
             for b in t["branches"] if "minimum" in b]
    polar = min(old+other)
    moment = cr["load"]("axial.json")["Q149"]["groups"]["CN"]["axial_D"][charge]
    computed = np.linalg.norm(root["charge"][charge]@root["body"]["xyz"])*cr["fa"]["DEBYE"]
    check(abs(computed-abs(moment)) < 1.e-6, "different projected moment")
    bias = abs(moment)*3.33564e-30*1.e7/(1.380649e-23*298.15)
    result = dict(model=name, polar=polar, moment_D=moment, bias=bias)
    checks = {}
    for criterion in ("positive", "stable"):
        keep = [s for s in choices if s["relaxed"][criterion]]
        if not keep:
            result[criterion] = iv["refusal"]("no qualifying inverted cell")
            continue
        best = min(keep, key=lambda s: s["relaxed"]["final"])
        t = best["relaxed"]
        difference = t["final"]-polar
        result[criterion] = dict(key=best["key"], inverted=t["final"], difference=difference,
                                 field_MV_m=10.*abs(difference)/bias, ratio=abs(difference)/bias)
        if best["key"] not in checks:
            model = iv["a_cell"](item, root, charge, SIZES[0])
            coarser = db["optimize"](model, np.array(t["cell"]), np.array(t["offset"]))
            xyz = iv["geometry"](model, np.array(coarser["offset"]))
            contact = iv["contact"](xyz, root["body"]["radii"], db["reduce_basis"](np.array(coarser["cell"])))
            checks[best["key"]] = dict(key=best["key"], check=coarser, contact=contact,
                                       change=coarser["final"]-t["final"], ratio_change=contact-best["contact"])
    result["coarse"] = list(checks.values())
    return result


def questions(rows, results):
    kept = [t for t in rows if "relaxed" in t]
    good = [t for t in kept if t["relaxed"]["positive"]]
    stable = [t for t in good if t["relaxed"]["stable"]]
    def a43(t):
        return iv["anchored"]("A43", MODELS.index(t["model"]))
    selected = [r["positive"] for r in results if "key" in r["positive"]]
    both = len(selected) == 2
    q186 = dict(found=len(good) >= 8, lower=any(t["relaxed"]["final"] < a43(t)["final"] for t in kept),
                small=both and max(abs(v["difference"]) for v in selected) < 2.,
                broken=any(t["relaxed"]["rotation"][0] < 0. for t in kept),
                density=any(t["density"] > 1.02*a43(t)["density"] for t in stable))
    q187 = dict(weak=all(t["bias"] < .05 for t in results), large=both and all(t["ratio"] > 1. for t in selected),
                disagree=both and np.prod([t["difference"] for t in selected]) < 0.,
                scaling=both and selected[1]["field_MV_m"] > selected[0]["field_MV_m"],
                high=any(t["field_MV_m"] > 100. for t in selected))
    return q186, q187


def study():
    item = cr["fill"]["selected"]()
    root = st["build"](item)
    models = {name: iv["a_cell"](item, root, charge, SIZES[1]) for charge, name in enumerate(MODELS)}
    rows = [trial(models[r["model"]], root, r) for r in cr["load"]("inversion.json")["Q185"]["rows"]]
    check(len({(t["model"], t["key"]) for t in rows}) == 14, "incomplete combinations")
    results = [compare(item, root, rows, k) for k in (0, 1)]
    a, b = questions(rows, results)
    return ev["report"]("competition", db["INPUTS"], Q186=dict(score=a, rows=rows), Q187=dict(score=b, results=results))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "competition.json"))

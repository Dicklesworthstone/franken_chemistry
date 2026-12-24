"""Q161–163. Replay elastic stability, work balance and refinement comparisons."""
import json
from pathlib import Path
import runpy
import sys

import numpy as np

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
scan = ev["model"]("elastic_scan")
check, su = scan["check"], scan["su"]


def verify(case, record):
    fields = ("label", "law", "m", "y", "depth", "b", "period", "first", "k")
    expected = ev["replay"]["canonical"]({k: case[k] for k in fields})
    ev["replay"]["compare"](expected, {k: record[k] for k in fields})
    check(record["first"] > 0. and abs(record["first"]/case["first"]-1.) < 1.e-6,
          "changed surviving harmonic")
    model = scan["system"](case)
    line = scan["linear"](case, model)
    ev["replay"]["compare"](ev["replay"]["canonical"](line), record["linear"])
    u, initial = scan["relax"](model, np.zeros(case["m"]), 0.)
    check(np.max(abs(u)) < 2.*case["period"], "remote minimum")
    results = dict(**expected, linear=line, rigid_first_MPa=case["first"]*case["w"][case["m"]-1]*1.e4)
    for key, mult in (("primary", 8), ("fine", 16)):
        item = record[key]
        trace = np.array(item["trace"])
        end = 2*case["m"]
        check(item["mult"] == mult and trace.shape == (2*end+1, 4) and np.isfinite(trace).all()
              and abs(trace[end, 0]-case["period"]) < 1.e-7 and trace[0, 0] == trace[-1, 0] == 0.
              and np.min(np.diff(trace[:end+1, 0])) > 0. and np.max(abs(trace[:, 0]-trace[::-1, 0])) < 1.e-9
              and np.max(abs(trace[:, 2])) <= item["peak"]+1.e-7 and max(trace[:, 3]) <= item["max_strain"]+1.e-8
              and item["steps"] < 220 and item["worst_force"] < 2.e-9 and item["min_curvature"] > 1.e-9
              and item["min_curvature"] >= line["margin"]-1.e-7 and item["release"] >= -1.e-9
              and abs(item["delta"]-trace[-1, 1]+trace[0, 1]) < 1.e-8
              and abs(item["work"]-item["delta"]-item["corrected"]) < 1.e-8
              and max(abs(trace[0, 1:3]-initial[:2])) < 1.e-7,
              "invalid path diagnostics")
        results[key] = {k: v for k, v in item.items() if k != "trace"}
    a, b = results["primary"], results["fine"]
    results.update(relative_peak=abs(b["peak"]/a["peak"]-1.), ratio=a["release"]/b["release"],
                   physical=all(t["max_strain"] <= .10 for t in (a, b)),
                   crossed=(a["peak"] <= .01) != (b["peak"] <= .01) or (a["max_strain"] <= .1) != (b["max_strain"] <= .1))
    return results


def analyze(content):
    header, *rows = [json.loads(t) for t in content.splitlines()]
    check(header["schema"] == "quiet.elastic-scan.v1" and header["admitted"] is False and header["grants"] == []
          and header["inputs"] == {q: ev["sha"](q) for q in scan["INPUTS"]}, "unknown elastic inputs")
    data = [verify(c, r) for c, r in zip(scan["strip_data"](bool(header.get("exact"))), rows, strict=True)]
    a = [x for x in data if x["label"] == "A"]
    b = [x for x in data if x["label"] == "B"]
    full = [x for x in data if x["depth"] > 10.]
    thin = [x for x in a if x["depth"] == 1.]
    convex = [x for x in data if x["linear"]["margin"] > 0.]
    q = dict(b=all(x in convex for x in full if x["label"] == "B"),
             a=all(x not in convex for x in full if x["label"] == "A"),
             displacement=any(x["linear"]["displacement"] > .1 for x in full if x["label"] == "A"),
             period=any(x["linear"]["displacement"] >= x["b"] for x in data),
             local=all(x["linear"]["traction"] > 1. for x in a))
    r = dict(thin=any(x["primary"]["peak"] > .01 for x in thin),
             stiff=all(x["primary"]["peak"] < .01 for x in full),
             small=all(x["primary"]["max_strain"] <= .1 for x in b),
             strain=any(x["primary"]["max_strain"] > .1 for x in a),
             loop=any(x["primary"]["corrected"] > .001 for x in a))
    returned = lambda x: max(abs(x[k]["delta"]) for k in ("primary", "fine")) < 1.e-6
    t = dict(release=any(1.8 <= x["ratio"] <= 2.2 for x in b),
             persisting=any(1./x["ratio"] > .75 for x in thin), shift=any(x["relative_peak"] > .05 for x in a),
             stored=all(returned(x) for x in full if x["label"] == "B"),
             convex=bool(convex) and all(returned(x) for x in convex))
    return ev["report"]("elastic", [*scan["INPUTS"], "elastic_scan.jsonl"],
                        Q161=dict(score=q, rows=data), Q162=dict(score=r), Q163=dict(score=t))


def study():
    return analyze((D/"elastic_scan.jsonl").read_bytes())


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "elastic.json"))

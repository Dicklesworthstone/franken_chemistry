"""Q43. Scale the adhesive component alone. Check for kinetic energy hidden in position reset."""
from math import hypot, isfinite, sqrt
from pathlib import Path
import runpy
import sys

ev = runpy.run_path(str(Path(__file__).resolve().with_name("evaluate.py")))
graded = ev["model"]("graded")
pad, check = (graded[k] for k in ("pad", "check"))
TRIALS = (1., .5, .25, .1, .02)
KINEMATIC = sqrt(pad["ML"]/pad["KL"])


def radius(y_um, v):
    check(isfinite(y_um) and isfinite(v), "unresolved receiver state")
    return hypot(y_um, 1.e6*v*KINEMATIC)


def inspect(result):
    details = graded["summarize"](result)
    for s, r in zip(details["states"], result["cycles"][1:-1], strict=True):
        envelope = radius(r["end_um"], r["end_m_s"])
        outside = r["end_gap_um"] > result["edge_um"]
        s.update(R_um=envelope, end_m_s=r["end_m_s"], end_gap_um=r["end_gap_um"],
                 outside=outside, strict=bool(outside and s["clean"] and envelope <= 10.))
    return dict(**details, strict=all(s["strict"] for s in details["states"]),
                worst_um=max(s["R_um"] for s in details["states"]))


def case(mat, name, law, fraction, *, fine=False):
    data = graded["fixture"](mat, law, graded["pulse"](80.), graded["MATERIALS"][name],
                             contact_fraction=fraction, fine=fine)
    return dict(material=name, law=law, fraction=fraction, fine=fine, **inspect(data))


def resolved(a, b):
    graded["refine"](a, b)
    for x, y in zip(a["states"], b["states"], strict=True):
        check(x["strict"] == y["strict"] and abs(x["R_um"]-y["R_um"]) < .1
              and abs(x["end_m_s"]-y["end_m_s"]) < .0001, "unresolved reset bound")


def study():
    load = ev["replay"]["envelope"]
    mat = load("coupled.json")["Q33"]["best"]
    past = load("graded.json")["Q42"]["groups"]
    names = ("nominal", "layer")
    blank = [case(mat, name, "bare", 0.) for name in names]
    table, common, fine = [], [], []
    for fraction in TRIALS:
        rows = [case(mat, name, law, fraction) for name in names for law in ("A", "B")]
        table.append(rows)
        common.append(dict(fraction=fraction, nominal=all(r["cleared"] for r in rows[:2]),
                           both=all(r["cleared"] for r in rows), strict=all(r["strict"] for r in rows)))
    for r in blank+sum(table, []):
        if r["fraction"] in (0., 1.):
            previous = next(p for p in past[r["material"]+"80"] if p["law"] == r["law"])
            graded["refine"](r, previous)
        if r["fraction"] in (0., .1) or any(c["both"] and c["fraction"] == r["fraction"] for c in common):
            ref = case(mat, r["material"], r["law"], r["fraction"], fine=True)
            resolved(r, ref)
            fine.append(ref)
    middle = table[TRIALS.index(.1)]
    change = [abs(middle[i]["worst_um"]-middle[i+1]["worst_um"]) for i in (0, 2)]
    pull = [(w+.5*l)*.1 for w, l in (graded["laws"][k] for k in ("A", "B"))]
    score = dict(nominal=any(c["nominal"] for c in common), both=any(c["both"] for c in common),
                 pulling=pull[0] == pull[1] and max(change) > 2., bare=not blank[0]["strict"],
                 strict=not any(c["strict"] for c in common))
    return ev["report"]("skin", ["SKIN_FORECAST.md", "graded.json", "coupled.json"],
                        Q43=dict(score=score, common=common, bare=blank, rows=table, fine=fine,
                                 pull_uJ=pull, change_um=change))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "skin.json"))

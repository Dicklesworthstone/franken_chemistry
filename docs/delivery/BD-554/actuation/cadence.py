"""Q46. Reserve part of each slot for free decay on the same five covers."""
from pathlib import Path
import runpy
import sys

ev = runpy.run_path(str(Path(__file__).resolve().with_name("evaluate.py")))
micro = ev["model"]("microstack")
net, skin, surfaces = (micro[k] for k in ("net", "skin", "SURFACES"))


def primary(group):
    return [r for r in group if r["fraction"] < 1.]


def study():
    material = net["source"]()[.32]
    old = ev["replay"]["envelope"]("microstack.json")["Q45"]["cases"][:5]
    compare, full, fine, options = {}, [], [], []
    for duration in (70., 60., 50.):
        group = [micro["case"](material, law, fraction, duration=duration) for law, fraction in surfaces]
        full.append(group)
        compare[duration] = group
        good = all(r["strict"] for r in primary(group))
        options.append(dict(duration_ms=duration, primary=good, all=all(r["strict"] for r in group),
                            maximum_R_um=max(r["worst_um"] for r in primary(group)),
                            maximum_W=max(r["source95_W"] for r in primary(group))))
        if duration == 70. or good:
            for r in group:
                ref = micro["case"](material, r["law"], r["fraction"], duration=duration, fine=True)
                skin["resolved"](r, ref)
                fine.append(dict(duration_ms=duration, result=ref))
    score = dict(primary=options[0]["primary"], bare=compare[60.][0]["strict"],
                 amplitude=any(not s["stroke"] for s in compare[50.][0]["states"]),
                 decay=options[1]["maximum_R_um"] < .7*max(r["worst_um"] for r in primary(old)),
                 all=not any(q["all"] for q in options),
                 power=any(q["primary"] and q["maximum_W"] < .30 for q in options))
    choice = max((q["duration_ms"] for q in options if q["primary"]), default=None)
    return ev["report"]("cadence", ["CADENCE_FORECAST.md", "microstack.json", "coupled.json"],
                        Q46=dict(score=score, choice_ms=choice, options=options, groups=full, fine=fine))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "cadence.json"))

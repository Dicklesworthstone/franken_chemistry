"""Q223–225. Repeated pulses and the cost of clearance at the same installed length."""
from pathlib import Path
import runpy
import sys

from scipy.optimize import brentq

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
p = ev["model"]("compression_pulse")
m, require = p["m"], p["require"]
INPUTS = ["TRAIN_FORECAST.md", "compression_study.json", "pulse_study.json"]
LAYERS, UNITS = 221, 11
GAPS = (100, 120, 150, 200)
KINDS = ("elastic", "one", "two")


def train(law, gap, kind):
    spec = p["modes"](kind, 0 if kind == "elastic" else 4500)
    def run(fine):
        return p["run"](law, LAYERS, UNITS, spec, fine=fine, pairs=6, gap_m=gap/1.e6)
    first, second = run(False), run(True)
    change = p["compare"](first, second)
    def metrics(row):
        slots = row["slots"]
        passes = [u["clean"] and v["clean"] and v["peak_mm"] >= 1.5
                  for u, v in zip(slots[::2], slots[1::2], strict=True)]
        require(all(passes) == row["meets"], "inconsistent train decision")
        minimum = min(s["clearance_um"] for s in slots)
        drift = abs(slots[-1]["peak_mm"]-slots[1]["peak_mm"])
        settle = max(abs(slots[i][key]-slots[i-2][key])*factor
                     for i in (-2, -1) for key, factor in (("peak_mm", 1000.), ("clearance_um", 1.)))
        return passes, minimum, drift, settle
    passes, minimum, drift, settle = metrics(second)
    a, b, c, d = metrics(first)
    require(passes == a and (minimum >= 10.) == (b >= 10.) and (drift < .05) == (c < .05)
            and (settle < 2.) == (d < 2.), "train decision changed on refinement")
    return dict(**second, spectrum=kind, pairs=passes, minimum_um=minimum, change_mm=change,
                drift_mm=drift, settled_um=settle)


def static_limit(law, task, all_splits):
    """One-sided limits. Every admissible stress increases with compression."""
    name, k, goal = m["TASKS"][task]
    def margin(gap, check=False):
        group = m["Support"](LAYERS, gap=gap)
        c = group.ratios[task]
        witness = group.extreme(task, True)[1] if all_splits else law
        net = (m["S"]*c-witness.compression(c))*UNITS*m["UNIT"]/group.height-goal
        if check:
            force = m["equilibrium"](witness, LAYERS, UNITS, k, gap)
            require(abs(force-goal) < 1.e-7 or (force-goal)*net > 0., "static contact roots disagree")
        return net
    require(margin(0.) > 0., "no feasible gap at zero clearance")
    upper = .0004
    censored = margin(upper) > 0.
    limit = upper if censored else brentq(margin, 0., upper, xtol=1.e-14)
    require(censored or abs(margin(limit, True)) < 1.e-7, "unresolved threshold")
    margins = [margin(g/1.e6, True) for g in GAPS]
    require([v >= 0. for v in margins] == [g <= limit*1.e6 for g in GAPS], "incorrect gap classification")
    return dict(task=name, limit_um=limit*1.e6, censored=censored, margins_N=margins)


def study():
    law = p["cases"]()["constant"]
    previous = ev["replay"]["envelope"]("pulse_study.json")
    refs = [previous["Q219"]["longer"][0], *previous["Q220"]["pairs"][1]]
    rows = []
    for gap in GAPS:
        cases = [train(law, gap, kind) for kind in KINDS]
        if gap == GAPS[0]:
            for case, ref in zip(cases, refs, strict=True):
                ev["replay"]["compare"](ev["replay"]["canonical"](case["slots"][:2]), ref["slots"])
        rows.append(dict(gap_um=gap, cases=cases, passes=all(r["meets"] for r in cases),
                         clearance_um=min(r["minimum_um"] for r in cases)))
    elastic, one, two = rows[0]["cases"]
    first = dict(elastic=elastic["meets"], loss=two["pairs"][0] and not all(two["pairs"][:3]),
                 one=not any(one["pairs"]), drift=two["drift_mm"] < .05,
                 settles=all(t["settled_um"] < 2. for t in rows[0]["cases"]))
    second = dict(recovers=rows[1]["cases"][2]["meets"], still=not rows[1]["cases"][1]["meets"],
                  common=any(t["passes"] for t in rows), high=all(s["peak_mm"] >= 1.5
                  for s in rows[-1]["cases"][2]["slots"][1::2]),
                  buffer=any(t["passes"] and t["clearance_um"] >= 10. for t in rows))
    constant, worst = [[static_limit(law, i, full) for i in range(2)] for full in (False, True)]
    combined = []
    for i, group in enumerate(rows):
        gap = group["gap_um"]
        verdict = m["verdict"](m["Support"](LAYERS, gap=gap/1.e6).thresholds(), UNITS)
        ok, robust = [all(t["margins_N"][i] >= 0. for t in pair) for pair in (constant, worst)]
        require(robust == (verdict == "all") and (not ok or verdict != "none"), "joint gap verdict changed")
        combined.append(dict(gap_um=gap, constant=ok, static_class=verdict, train=group["passes"],
                             joint_constant=group["passes"] and ok, joint_all=group["passes"] and robust))
    third = dict(narrow=100. <= worst[0]["limit_um"] < 150., grip=worst[1]["limit_um"] >= 150.,
                 constant=combined[2]["constant"], common=any(t["joint_constant"] for t in combined),
                 none=not any(t["joint_all"] for t in combined))
    return ev["report"]("train", INPUTS, Q223=dict(score=first, **rows[0]), Q224=dict(score=second, rows=rows[1:]),
                        Q225=dict(score=third, constant=constant, all_splits=worst, combined=combined))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "train_study.json"))

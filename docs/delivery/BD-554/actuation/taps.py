"""Q200–203. Apply the graded-contact decision rule to refined centered CN waveforms."""
import json
from pathlib import Path
import runpy
import sys

import numpy as np

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
raw = ev["model"]("tapped_scan")
t, check = raw["t"], raw["check"]
INPUTS = [*t["INPUTS"], "tapped_scan.jsonl"]


def validated(trial):
    if "failure" in trial:
        check(trial["failure"]["next"] and trial["failure"]["code"] == "FCHEM-RUNG-OUT-OF-DOMAIN",
              "unidentified failed pulse")
        return
    s = trial["states"]
    check(len(s) == 4 and [z["level"] for z in s] == ["firm", "soft"]*2 and len(trial["tail"]) == 3
          and trial["fine"] is True and trial["missed"] == [0, 0], "wrong sequence")
    gross, returned, load, heat = [sum(y[k] for y in s)*.0025 for k in
                                    ("gross_mJ", "returned_mJ", "load_mJ", "heat_mJ")]
    check(np.max(abs(np.subtract([gross, returned, gross-returned, gross-.95*returned, load, heat],
                                  [trial[k] for k in ("gross_W", "returned_W", "net_W", "source95_W",
                                                     "load_W", "angular_W")]))) < 1.e-9,
          "lost work accounting")
    for r in s:
        plain = r["sequence"] and r["stroke"] and r["repeat"] and abs(r["end_um"]) <= 10.
        radius = t["skin"]["radius"](r["end_um"], r["end_m_s"])
        check(abs(radius-r["R_um"]) < 1.e-6 and bool(plain and radius <= 10. and
              r["end_gap_um"] > (20. if trial["fraction"] else 0.)) == r["strict"], "changed reset decision")
        loss = (r["heat_mJ"]+r["stored_mJ"]+r["viscous_mJ"]+r["compression_uJ"]*.001+r["opening_mJ"]
                +r.get("active_mJ", 0.)+r.get("passive_mJ", 0.))
        check(abs(r["gross_mJ"]-r["returned_mJ"]-loss-1000.*r["balance_J"]) < 1.e-7, "lost slot energy")
    check(max(trial["levels"]) <= 50. and trial["strict"] == all(w["strict"] for w in s)
          and trial["passes"] == (trial["strict"] and trial["idle"] and trial["limits"])
          and trial["max_closure_J"] < 1.e-8 and trial["max_loop_J"] < 3.e-6
          and trial["error"] < 1.e-5 and trial["refinement"]["stroke_mm"] < .0001, "pulse screen or convergence")
    delta = max(abs(u["peak_mm"]-r["mm"]) for u, r in zip(s, t["TARGET"]["peaks"], strict=True))
    check(abs(delta-trial["mismatch"]) < 1.e-7 and bool(trial["passes"] and delta <= .002) == trial["match"],
          "changed reference match")
    if "waves" in trial:
        waves = trial["waves"]
        check(all(len(w) == 401 for w in waves.values()), "missing wave")
        for j in (0, 1):
            points = slice(j*200, j*200+201)
            check(abs(max(waves["y_mm"][points])-s[2+j]["peak_mm"]) < .004
                  and abs(max(waves["v"][points])-trial["levels"][1-j]) < 1.e-5, "mismatched pulse trace")


def read():
    doc = [json.loads(line) for line in (D/"tapped_scan.jsonl").read_bytes().splitlines()]
    header = doc[0]
    check(header["inputs"] == {k: ev["sha"](k) for k in t["INPUTS"]} and header["admitted"] is False
          and header["status"] == "Estimated" and header["grants"] == [] and header["schema"] == "quiet.tapped-scan.v1"
          and len(doc) == 23, "different tapped inputs")
    rows, tests = doc[1:9], doc[9:]
    for i, r in enumerate(rows):
        check(r["index"] == i, "different case")
        if "failure" in r:
            validated(r)
            continue
        ev["replay"]["compare"](ev["replay"]["canonical"](t["params"](i)), r["params"])
        check(len(r["trace"]) <= 6 and r["trace"][0]["levels"] == r["params"]["static"] == r["nominal"]["levels"]
              and r["tuned"]["levels"] == r["trace"][-1]["levels"] and "waves" in r["tuned"], "incorrect tuning input")
        for trial in (r["nominal"], r["tuned"]):
            check(trial["index"] == i and (trial["law"], trial["fraction"], trial["branch_MPa"]) == ("B", .1, 0.),
                  "different nominal surface")
            validated(trial)
    groups = []
    for first in (0, 4):
        choice = raw["choice"](rows[first:first+4])
        cases = tests[7*len(groups):7*(len(groups)+1)]
        for trial, expected in zip(cases, raw["CONTROLS"], strict=True):
            check((trial["law"], trial["fraction"], trial["branch_MPa"]) == expected
                  and trial["index"] == choice["index"] and trial["levels"] == choice["tuned"]["levels"],
                  "changed challenge setting")
            validated(trial)
        check(cases[2] == {k: v for k, v in choice["tuned"].items() if k != "waves"}, "lost baseline control")
        groups.append(cases)
    return rows, groups


def compact(r):
    return {k: v for k, v in r.items() if k not in ("waves", "tail", "states", "startup")}


def score(rows, groups):
    complete = [r for r in rows if "nominal" in r]
    a, b = [[r[k] for r in complete] for k in ("nominal", "tuned")]
    q200 = dict(high=sum(t["peak_mm"] > 1.5 for t in a) >= 4,
                near=len(a) == 8 and all(abs(t["peak_mm"]-1.5) <= .1 for t in a),
                miss=any(np.max(abs(np.subtract(r["peak_mm"], 1.50 if r["level"] == "firm" else .811))) > .02
                         for v in a for r in v["states"]),
                failure=any(not (r["strict"] and r["idle"]) for r in a),
                field=len(a) == 8 and all(r["local"] <= 10. and max(r["levels"]) <= 50. for r in a))
    ok = [r for r in b if r["match"]]
    mmff = [r for r in b if r["index"] % 2 == 0]
    q201 = dict(both=len({r["index"]//4 for r in ok}) == 2,
                fail=any(r["index"] % 2 == 1 and not r["match"] for r in b),
                amplitude=len(mmff) == 4 and all(r["mismatch"] <= .002 for r in mmff),
                limit=any(max(r["levels"]) > 47. for r in b), residual=any(r["worst_um"] > 10. for r in b))
    q202 = dict(gross=any(r["gross_W"] < .30 for r in ok), recovery=bool(ok) and all(r["source95_W"] < .054 for r in ok),
                current=bool(ok) and all(r["peak_A"] < .10 for r in ok),
                receiver=any(abs(r["load_W"]/t["TARGET"]["load_W"]-1.) > .10 for r in ok),
                net=any(r["net_W"] < .010 for r in ok))
    q203 = dict(weak=all(s.get("passes", False) for g in groups for s in g[:3]),
                strong=any(s[3].get("passes") is False for s in groups),
                small=any(s[4].get("passes") for s in groups), large=all(s[6].get("passes") is False for s in groups),
                heat=any(s[5].get("angular_W", 0.) > .01 for s in groups))
    return q200, q201, q202, q203


def study():
    rows, groups = read()
    a, b, c, d = score(rows, groups)
    return ev["report"]("taps", INPUTS, Q200=dict(score=a, rows=[compact(r.get("nominal", r)) for r in rows]),
                        Q201=dict(score=b, rows=[compact(r.get("tuned", r)) for r in rows]), Q202=dict(score=c),
                        Q203=dict(score=d, tests=[[compact(t) for t in batch] for batch in groups]))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "taps.json"))

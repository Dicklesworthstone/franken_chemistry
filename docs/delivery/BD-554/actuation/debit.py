"""Q204–207. Price hidden losses at matched peaks. Separate fixed-command and adjusted-command results."""
import json
from pathlib import Path
import runpy
import sys

import numpy as np

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
raw = ev["model"]("debit_scan")
cost, t, check, load, taps = (raw[k] for k in ("cost", "t", "check", "load", "taps"))
INPUTS = [*raw["INPUTS"], "debit_scan.jsonl"]


def audit(row, plan):
    check(tuple(row["plan"]) == plan and "failure" not in row, "loss test incomplete or reordered")
    kind, i, param = plan
    trial = row["refined"]
    trace = row["trace"]
    if kind in ("elastic", "compensate"):
        check(1 <= len(trace) <= 6 and trace[-1]["levels"] == trial["levels"], "unrecorded tuning")
        for j, step in enumerate(trace[:-1]):
            correction = (np.array(step["peaks"])-[t["SOFT"], t["FIRM"]])/step["slope"]
            expected = np.minimum(290. if i == -1 else 50., step["levels"]-correction)
            check(j == step["step"] and min(step["slope"]) > 0. and
                  max(abs(expected-trace[j+1]["levels"])) < 1.e-6, "changed correction")
    else:
        check(trace == [], "unexpected retuning")
    check(trial["fine"] is True and trial["fraction"] == .1 and trial["law"] == "B", "different cover")
    if kind == "elastic":
        account = row["account"]
        ev["replay"]["compare"](ev["replay"]["canonical"](cost["match"]["account"](trial)), account)
        a = load("ordinary_pad.json")["Q58"]["groups"]["high_root"][2]["rated_rail_V"]
        check(trial["branch"] == 0. and trial["k"] == 3. and trial["root"] is True and
              abs(trial["leakage"]["net_W"]-account["net_W"]-trial["leakage"]["joule_W"]) < 1.e-6 and
              trial["max_balance_J"] < 2.e-8 and trial["max_loop_error_J"] < 3.e-6 and
              max(abs(np.array(trace[0]["levels"])-[.75*a, a])) < 1.e-6 and
              row["refinement"] < 1.e-5, "invalid ordinary loss control")
        mismatch = max(abs(x["mm"]-y["mm"]) for x, y in zip(account["peaks"], t["TARGET"]["peaks"], strict=True))
        check(abs(mismatch-trial["mismatch"]) < 1.e-7 and trial["match"] ==
              (trial["strict"] and trial["idle"] and mismatch <= .002), "wrong ordinary peak control")
        return
    ref = raw["SOURCE"]["Q201"]["rows"][i]
    check((trace[0]["levels"] if trace else trial["levels"]) == ref["levels"] and trial["index"] == i,
          "wrong initial levels")
    taps["validated"](dict(trial, refinement=row["refinement"]))
    sigma = 1.e-10 if kind == "compensate" else param
    strength = abs(t["cases"]()[i]["law"]["T"])*param if kind == "compensate" else 0.
    check(trial["sigma"] == sigma and abs(trial["branch_MPa"]-strength) < 1.e-8 and
          row["refinement"]["source_W"] < 1.e-5, "wrong loss model")
    if sigma:
        active, passive = [sum(x[k] for x in trial["states"])*.0025 for k in ("active_mJ", "passive_mJ")]
        check(abs(active-trial["active_W"])+abs(passive-trial["passive_W"]) < 1.e-9 and min(active, passive) > 0.
              and abs(trial["free_mC_m2"][-1]*.001-trial["active_charge_C_m2"]+trial["passive_charge_C_m2"]) < 1.e-9
              and len(trial["free_mC_m2"]) == 9 and trial["free_mC_m2"][0] == 0. and
              abs(trial["final_field"]+.02*trial["final_passive"]) < 1.e-8 and
              trial["joule_error_J"] < 2.e-7 and trial["idle_J"] >= 0., "charge transfer or heat mismatch")
        for edge in [trial["startup"], *trial["tail"]]:
            losses = (edge["viscous_mJ"]+edge["angular_mJ"]+edge["opening_mJ"]+edge["compression_uJ"]*.001+
                      edge["active_mJ"]+edge["passive_mJ"])
            check(abs(edge["gross_mJ"]-edge["returned_mJ"]-edge["stored_mJ"]-losses) < 2.e-5,
                  "unaccounted energy on startup or return")
    else:
        check(ref["match"] == trial["match"] and abs(trial["source95_W"]-ref["source95_W"]) < 1.e-6,
              "new zero-conduction cost")
    if kind == "budget":
        b = trial["budget"]
        expected = t["TARGET"]["source95_W"]-trial["source95_W"]
        check(row["refinement"]["variation"] < .0001 and
              max(abs(x-expected) for x in (b["saving_W"], b["max_drag_kPa"]*1000.*b["speed_m3_s"],
                                            b["loss_fraction"]*b["variation_W"])) < 1.e-9, "wrong loss budget")


def read():
    h, *rows = [json.loads(x) for x in (D/"debit_scan.jsonl").read_bytes().splitlines()]
    check(h == ev["report"]("debit-scan", raw["INPUTS"], numpy=h["numpy"], scipy=h["scipy"]),
          "different loss study inputs")
    for row, spec in zip(rows, raw["PLAN"], strict=True):
        audit(row, spec)
    return rows


def study():
    groups = {k: [] for k in ("budget", "elastic", "conduct", "compensate")}
    for row in read():
        groups[row["plan"][0]].append(row)
    budgets = [dict(index=x["plan"][1], **x["refined"]["budget"]) for x in groups["budget"]]
    fractions = [b["loss_fraction"] for b in budgets]
    stress = [b["max_drag_kPa"] for b in budgets]
    weak, stronger = [min(b["loss_fraction"] for b in budgets if b["index"] % 4 in indices)
                      for indices in ((2, 3), (0, 1))]
    a = dict(all_small=max(fractions) < .05, single=min(fractions) < .01, friction=max(stress) < 100.,
             fragile=min(stress) < 10., spread=weak < .5*stronger)
    ordinary, = groups["elastic"]
    account, adjusted = ordinary["account"], ordinary["refined"]
    tie = []
    for r in raw["SOURCE"]["Q201"]["rows"][:4]:
        if r["match"]:
            slope = account["returned_W"]-r["returned_W"]
            cut = (account["gross_W"]-r["gross_W"])/slope
            check(abs(account["net_W"]-r["net_W"]+(1.-cut)*slope) < 1.e-8, "recovery intersection")
            tie.append(dict(index=r["index"], credit=cut, margin_W=account["source95_W"]-r["source95_W"],
                            ordinary_net_gain_W=r["net_W"]-account["net_W"]))
    b = dict(rail=adjusted["match"] and max(adjusted["levels"]) < 245., gross=account["gross_W"] > .80,
             net=all(v["ordinary_net_gain_W"] > 0. for v in tie),
             credit=all(.98 < v["credit"] < 1. for v in tie),
             leakage=adjusted["leakage"]["at95_W"]-account["source95_W"] >= .17)
    conducted, damped = [[dict(param=x["plan"][2], **taps["compact"](x["refined"])) for x in groups[group]]
                         for group in ("conduct", "compensate")]
    medium, high = [[x for x in conducted if x["sigma"] == sigma] for sigma in (1.e-10, 1.e-9)]
    other = next(q["high_k"]["at95_W"] for q in load("power_loss.json")["Q60"]["fine"]["cases"]
                 if q["sigma"] == 1.e-10)
    c = dict(task=all(x["strict"] and x["idle"] for x in high), change=any(x["mismatch"] > .002 for x in high),
             remain=any(abs(x["free_mC_m2"][-1]) > .05 for x in medium),
             source=any(x["source95_W"] > .054 for x in high), control=all(x["source95_W"] < other for x in medium))
    low, mid, high, end = [[x for x in damped if x["param"] == r] for r in raw["RATIOS"]]
    d = dict(small=all(x["match"] for x in low), moderate=all(x["match"] and x["source95_W"] < .054 for x in mid),
             large=any(x["match"] for x in high), largest=not any(x["match"] for x in end),
             heat=any(x["match"] and x["angular_W"] > .020 for x in damped))
    return ev["report"]("debit", INPUTS, Q204=dict(score=a, budgets=budgets),
                        Q205=dict(score=b, control=account, levels=adjusted["levels"], mismatch=adjusted["mismatch"],
                                  leakage=adjusted["leakage"], comparisons=tie),
                        Q206=dict(score=c, ordinary_8_W=other, rows=conducted), Q207=dict(score=d, rows=damped))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "debit.json"))

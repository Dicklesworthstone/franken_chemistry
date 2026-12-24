"""Q60. Reprice the two matched commands after admitting conduction to both models."""
from pathlib import Path
import runpy
import sys

import numpy as np
from scipy.optimize import brentq

ev = runpy.run_path(str(Path(__file__).resolve().with_name("evaluate.py")))
match = ev["model"]("match")
ordinary, zero, check, load = (match[k] for k in ("ordinary", "zero", "check", "load"))
SIGMA = (0., 1.e-11, 1.e-10, 2.e-10, 1.e-9)
RECOVERY = (0., .5, .8, .95, 1.)


def source(gross, returned, **fields):
    check(gross > returned >= 0., "invalid electrical budget")
    bills = [gross-x*returned for x in RECOVERY]
    return dict(gross_W=gross, returned_W=returned, net_W=gross-returned, bills_W=bills, at95_W=bills[3], **fields)


def loss(p, sigma):
    """The ordinary layers share a charge relaxation time. Leakage adds q/tau to terminal current."""
    check(0. <= sigma <= 1.e-8, "unregistered conduction scale")
    u, q, amps, lam = (p[k] for k in ("volts", "q", "amps", "stretch"))
    rate = sigma/p["eps_active"]
    power = u*(amps+q*rate)
    gross = np.trapezoid(np.maximum(power, 0.))/(len(u)-1)
    delivered = np.trapezoid(np.minimum(power, 0.))/(len(u)-1)
    # Independent SI check. Both insulating media co-deform, and sigma_i/eps_i=sigma_a/eps_a.
    ea = p["dielectric"]*u/(p["eps_active"]*ordinary["h"]*lam)
    ei = ea*p["eps_active"]/(30.*ordinary["model"]["EPS"])
    si = 30.*ordinary["model"]["EPS"]*rate
    heating = ordinary["volume"]*(sigma*ea**2+2.*50.e-9/ordinary["h"]*si*ei**2)
    heat = np.trapezoid(heating)/(len(u)-1)
    check(max(abs(u*q*rate-heating)) < 1.e-9, "charge relaxation or strain inconsistent")
    # Use the changes in terminal charge over intervals, without differentiating the drive.
    dt = p["step"]
    amp = np.diff(q)/dt+.5*rate*(q[1:]+q[:-1])
    separate = .5*(u[1:]+u[:-1])*amp
    discrepancy = max(abs(np.mean(np.maximum(separate, 0.))-gross),
                      abs(np.mean(np.minimum(separate, 0.))-delivered))
    check(discrepancy < 1.e-5, "port quadrature mismatch")
    return source(gross, -delivered, joule_W=heat, peak_A=max(abs(amp)), error_W=discrepancy)


def polar(volts, sigma, fine):
    drive = zero["pulse"](volts[0]/50., volts[1]/50.)
    spec = (sigma, 10.*sigma, 30.)
    return zero["trial"](zero["net"]["source"]()[.32], zero["pkg"]["geometry"](45., 4.2),
                         "reference", True, "B", .1, drive=drive, fine=fine, conduction=spec)


def bench(k, fine):
    r = load("ordinary_pad.json")["Q58"]["groups"]["high_root" if k == 3. else "other"][2]
    c = ordinary["model"]["specimen"](k=k)
    x = ordinary["solve"](c, r["rated_rail_V"]/ordinary["h"], True, .30, "B", .1, fine, port=True)
    zero["skin"]["resolved"](r, x)
    return x


def analysis(fine):
    ref = load("match.json")["Q59"]
    target = ref["rows"][2]["polar"]
    volts = ref["soft_firm_V"]
    bank = {k: bench(k, fine) for k in (3., 8.)}
    cases, threshold = [], []
    for k, row in bank.items():
        p = row["port"]

        def objective(units):
            return loss(p, units*1.e-10)["at95_W"]-target["source95_W"]
        at = brentq(objective, 0., 10., xtol=1.e-9)
        check(abs(objective(at)) < 1.e-7 and abs(loss(p, 0.)["at95_W"]-row["source95_W"]) < 1.e-5,
              "unresolved crossing or changed control")
        threshold.append(dict(k=k, sigma_S_m=at*1.e-10))
    for sigma in SIGMA:
        r = polar(volts, sigma, fine)
        a = match["account"](r)
        polar_cost = source(a["gross_W"], a["returned_W"], joule_W=r["joule_W"], residual=r["worst_um"],
                            idle=r["idle"], strict=r["strict"], q_mC_m2=r["final_q_mC_m2"],
                            angle_W=a["heat_W"], mismatch_mm=match["error"](r, bank[3.]),
                            peaks=a["peaks"])
        if not sigma:
            check(abs(polar_cost["at95_W"]-target["source95_W"]) < 1.e-5, "lost insulating reference")
        first, other = (loss(row["port"], sigma) for row in bank.values())
        for x in (first, other):
            check(abs(x["net_W"]-x["joule_W"]-ref["rows"][2]["ordinary"]["net_W"]) < 1.e-5,
                  "100% credit did not close")
        slope = first["returned_W"]-polar_cost["returned_W"]
        cut = (first["gross_W"]-polar_cost["gross_W"])/slope if abs(slope) > 1.e-9 else None
        if cut is not None and not 0. <= cut <= 1.:
            cut = None
        cases.append(dict(sigma=sigma, polar=polar_cost, normal=first, high_k=other, crossover=cut))
    return dict(threshold=threshold, cases=cases)


def study():
    a, b = analysis(False), analysis(True)
    for x, y in zip(a["threshold"], b["threshold"], strict=True):
        check(abs(x["sigma_S_m"]/y["sigma_S_m"]-1.) < 1.e-4, "conductivity crossing drift")
    for x, y in zip(a["cases"], b["cases"], strict=True):
        for k in ("polar", "normal", "high_k"):
            check(max(abs(i-j) for i, j in zip(x[k]["bills_W"], y[k]["bills_W"], strict=True)) < 1.e-5,
                  "power sensitivity unresolved")
        check(all(x["polar"][k] == y["polar"][k] for k in ("strict", "idle")) and
              abs(x["polar"]["mismatch_mm"]-y["polar"]["mismatch_mm"]) < .0001, "motion unresolved")
    least, other = (r["sigma_S_m"] for r in a["threshold"])
    blank, small, medium, larger, last = a["cases"]
    new, old = medium["normal"], blank["normal"]
    score = dict(balance=5.e-11 < least < 2.e-10, ratio=other > 2.*least,
                 low=small["normal"]["at95_W"] < .5*small["polar"]["at95_W"],
                 high=larger["normal"]["at95_W"] > larger["polar"]["at95_W"],
                 reset=last["polar"]["strict"] and last["polar"]["idle"] and last["polar"]["mismatch_mm"] > .002,
                 credit=medium["crossover"] is not None and medium["crossover"] > .80,
                 offset=new["at95_W"] < old["at95_W"]+new["joule_W"] and
                 abs(new["net_W"]-old["net_W"]-new["joule_W"]) < 1.e-6)
    return ev["report"]("power_loss", ["LOSS_FORECAST.md", "match.json", "ordinary_pad.json",
                                       "coupled.json", "zero.json", "dipoles.json"],
                        Q60=dict(score=score, recovery=RECOVERY, **a, fine=b))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "power_loss.json"))

"""Loss budgets and dynamic sensitivity on the two CN controls and a matched elastic dielectric."""
import argparse
from concurrent.futures import ProcessPoolExecutor
import json
import os
from pathlib import Path
import runpy
import sys
from time import monotonic

import numpy as np
import scipy

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
cost, taps = (ev["model"](k) for k in ("power_loss", "taps"))
t, check, load = taps["t"], taps["check"], cost["load"]
INPUTS = [*taps["INPUTS"], "taps.json", "power_loss.json", "DEBIT_FORECAST.md"]
COVER = tuple(a*1.e-6*.1 for a in t["app"]["zero"]["graded"]["laws"]["B"])
SIGMAS = (0., 1.e-11, 1.e-10, 1.e-9, 1.e-8)
RATIOS = (.01, .03, .10, .30)
SOURCE = load("taps.json")
WINS = tuple(r["index"] for r in SOURCE["Q201"]["rows"] if r["match"])
CHOSEN = tuple(g[0]["index"] for g in SOURCE["Q203"]["tests"])
PLAN = ([("budget", j, 0.) for j in WINS]+[("elastic", -1, 0.)]+
        [("conduct", j, s) for j in CHOSEN for s in SIGMAS]+
        [("compensate", j, r) for j in CHOSEN for r in RATIOS])


def variation(c, strain, headroom):
    """Total variation debits over four scored slots. Lengths in nm drop out of the traction scale."""
    check(headroom > 0., "no source headroom")
    law, volume = c["law"], c["volume"]
    shape = law["case"]
    q = .5*np.log1p(strain**2)
    slide = strain/np.sqrt(1.+strain**2)
    counter = abs(law["T"])*1.e6*volume*np.sum(abs(np.diff(q)))/.4
    rate = volume*shape["t"]/shape["a"]*np.sum(abs(np.diff(slide)))/.4
    check(min(counter, rate) > 0., "stationary comparison")
    return dict(variation_W=counter, loss_fraction=headroom/counter, speed_m3_s=rate,
                max_drag_kPa=headroom/rate*.001, area_m2=1.e9*volume*shape["t"]/shape["a"]**2,
                slip_range_nm=shape["a"]*np.ptp(slide), saving_W=headroom)


def predict(i, levels, branch, sigma, fine, budget=False, plot=False):
    check(0. <= branch <= 50. and len(levels) == 2 and 0. < levels[0] < levels[1] <= 50.,
          "unregistered CN control")
    c = t["cases"]()[i]
    contents = t["integrate"](c, branch, *COVER, levels, fine, sigma)
    row = t["summary"](c, branch, COVER, levels, contents, plot)
    n, clock, signals, volts, _ = contents
    if budget:
        row["budget"] = variation(c, signals[4, n:5*n+1], t["TARGET"]["source95_W"]-row["source95_W"])
    if sigma:
        # Use independent polarization and capacitance functions, not the ODE interpolants.
        g = signals[4]
        law = c["law"]
        p, cap, _ = t["reg"]["material"](law["unit"], g, law["case"]["phi"])
        free = signals[13]
        u = volts/t["H"]
        field = (u-t["Z"]*(p[0]+free))/(1.+t["Z"]*cap[0])
        layer = (p[0]+cap[0]*field+free)/(30.*t["reg"]["EPS"])
        heat = c["volume"]*sigma*1.e12*(field**2+.2*layer**2)
        difference = []
        for k in range(8):
            a, b = n*k, n*(k+1)
            q = slice(a, b+1)
            difference.append(np.trapezoid(heat[q], clock[q])-np.sum(signals[14:16, b]-signals[14:16, a]))
        err = np.max(np.abs(difference))
        check(err < 2.e-7, "Joule heat mismatch")
        row.update(joule_error_J=err, final_field=field[-1], final_passive=layer[-1],
                   active_charge_C_m2=signals[16, -1], passive_charge_C_m2=signals[17, -1])
    return dict(index=i, law="B", fraction=.1, fine=fine, sigma=sigma, **row)


def tune(fn, initial, limit):
    target = np.array([t["SOFT"], t["FIRM"]])
    trace = []
    levels = np.array(initial)
    trial = fn(levels, False)
    for step in range(6):
        peaks = t["pair_peaks"](trial)
        trace.append(dict(step=step, levels=levels.tolist(), peaks=peaks.tolist(), mismatch=trial["mismatch"]))
        if step == 5 or trial["mismatch"] < .0002:
            break
        other = fn(levels-.25, False)
        slope = (peaks-t["pair_peaks"](other))/.25
        check(np.min(slope) > 0., "insufficient tuning slope")
        trace[-1].update(slope=slope.tolist())
        new = np.minimum(limit, levels-(peaks-target)/slope)
        if np.max(abs(new-levels)) < 1.e-6:
            break
        levels = new
        trial = fn(levels, False)
    return trial, trace


def elastic(levels, fine):
    a = cost["ordinary"]
    check(0. < levels[0] < levels[1] <= 290., "unregistered ordinary control")
    s = a["solve"](a["model"]["specimen"](k=3.), levels[1]/a["h"], True, 0., "B", .1, fine,
                   port=True, soft=levels[0]/levels[1], plot=fine)
    mm = max(abs(x["peak_mm"]-y["mm"]) for x, y in zip(s["states"], t["TARGET"]["peaks"], strict=True))
    p = s.pop("port")
    check(abs(cost["loss"](p, 0.)["net_W"]-cost["match"]["account"](s)["net_W"]) < 1.e-6, "ordinary loop mismatch")
    return dict(**s, levels=list(levels), mismatch=mm, match=bool(s["strict"] and s["idle"] and mm <= .002),
                leakage=cost["loss"](p, 1.e-10))


def control():
    high = load("ordinary_pad.json")["Q58"]["groups"]["high_root"][2]["rated_rail_V"]
    row, trace = tune(elastic, [.75*high, high], 290.)
    fine = elastic(row["levels"], True)
    t["skin"]["resolved"](row, fine)
    check(row["match"] == fine["match"] and abs(row["source95_W"]-fine["source95_W"]) < 1.e-5 and
          abs(row["leakage"]["at95_W"]-fine["leakage"]["at95_W"]) < 1.e-5, "unresolved control")
    return dict(trace=trace, refined=fine, account=cost["match"]["account"](fine),
                refinement=abs(row["source95_W"]-fine["source95_W"]))


def experiment(spec):
    name, i, param = spec
    try:
        if name == "elastic":
            return dict(plan=spec, **control())
        reference = SOURCE["Q201"]["rows"][i]
        levels = reference["levels"]
        branch = abs(t["cases"]()[i]["law"]["T"])*param if name == "compensate" else 0.
        sigma = 1.e-10 if branch else param
        def solve(pair, fine):
            return predict(i, pair, branch, sigma, fine, name == "budget", fine and name != "budget")
        if branch:
            base, trace = tune(solve, levels, 50.)
        else:
            base, trace = solve(levels, False), []
        fine = solve(base["levels"], True)
        stats = t["compare"](base, fine)
        if sigma:
            check(max(abs(fine[k]-base[k]) for k in ("active_W", "passive_W")) < 1.e-5 and
                  np.max(np.abs(np.subtract(fine["free_mC_m2"], base["free_mC_m2"]))) < .001, "charge integration")
        else:
            check(fine["match"] == reference["match"] and
                  max(abs(fine[k]-reference[k]) for k in ("gross_W", "returned_W", "source95_W",
                                                           "peak_mm", "mismatch", "local")) < 1.e-6,
                  "changed Q201 insulating control")
        if name == "budget":
            stats["variation"] = max(abs(fine["budget"][k]/base["budget"][k]-1.)
                                     for k in ("max_drag_kPa", "loss_fraction"))
            check(stats["variation"] < 1.e-4, "loss budget still moving")
        return dict(plan=spec, trace=trace, refined=fine, refinement=stats)
    except (ValueError, ArithmeticError, np.linalg.LinAlgError) as error:
        return dict(plan=spec, failure=taps["raw"]["failed"](error))


def acquire(dest, jobs):
    check(dest.resolve().is_relative_to(Path(os.environ["BUILD_SSD"]).resolve()) and not dest.exists(),
          "use a fresh SSD output")
    start = monotonic()
    with dest.open("x", encoding="utf8") as out, ProcessPoolExecutor(max_workers=jobs) as pool:
        def emit(row):
            print(json.dumps(ev["replay"]["canonical"](row), allow_nan=False, separators=(",", ":")), file=out, flush=True)
        emit(ev["report"]("debit-scan", INPUTS, numpy=np.__version__, scipy=scipy.__version__))
        for row in pool.map(experiment, PLAN):
            emit(row)
            print(row["plan"], row.get("failure", {}).get("reason", "ok"), round(monotonic()-start, 2), "s", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("-j", type=int, default=1, choices=(1, 2, 3, 4))
    args = parser.parse_args()
    try:
        acquire(args.output, args.j)
    except (KeyError, ValueError, RuntimeError, OSError, ArithmeticError, TypeError, MemoryError) as error:
        print(json.dumps(dict(status="Refused", code="FCHEM-RUNG-OUT-OF-DOMAIN", reason=str(error),
                              next="Check the receipt, force balance and conduction state before scoring.",
                              grants=[], admitted=False)), file=sys.stderr)
        sys.exit(2)

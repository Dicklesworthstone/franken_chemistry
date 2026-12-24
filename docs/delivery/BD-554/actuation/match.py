"""Q59. Set the two peak voltages for equal soft and firm excursions, then compare the full power ledgers."""
from math import ceil
from pathlib import Path
import runpy
import sys

ev = runpy.run_path(str(Path(__file__).resolve().with_name("evaluate.py")))
ordinary = ev["model"]("ordinary_pad")
zero, check, load = (ordinary[k] for k in ("zero", "check", "load"))
skin = zero["skin"]


def run(volts, law="B", fraction=.1, *, fine=False, plot=False):
    s, f = volts
    drive = zero["pulse"](s/50., f/50.)
    return zero["trial"](zero["net"]["source"]()[.32], zero["pkg"]["geometry"](45., 4.2),
                         "reference", False, law, fraction, fine=fine, drive=drive, plot=plot)


def error(row, ref):
    return max(abs(a["peak_mm"]-b["peak_mm"]) for a, b in zip(row["states"], ref["states"], strict=True))


def adjust(ref):
    def peaks(r):
        return [r["states"][j]["peak_mm"] for j in (3, 2)]
    goal = peaks(ref)
    volts, trace = [23., 41.], []
    for _ in range(6):
        result = run(volts)
        current = peaks(result)
        trace.append(dict(volts=volts, soft_firm_mm=current, error_mm=error(result, ref)))
        if trace[-1]["error_mm"] <= .0002:
            break
        # Use the angular film's small-signal displacement estimate as a fixed local slope.
        volts = [min(50., v+(g-p)/.045) for g, p, v in zip(goal, current, volts, strict=True)]
    return trace


def account(result):
    states = result["states"]
    gross, returned = (sum(s[k] for s in states)*.0025 for k in ("gross_mJ", "returned_mJ"))
    check(abs(gross-.95*returned-result["source95_W"]) < 1.e-9 and gross > returned >= 0.,
          "unresolved energy")
    return dict(gross_W=gross, returned_W=returned, net_W=gross-returned, load_W=result["load_W"],
                source95_W=result["source95_W"], heat_W=result.get("branch_W", result["angular_W"]),
                peak_A=result["peak_A"], field_MVm=result["max_field_MVm"], passive_MVm=result["interlayer_MVm"],
                worst_um=result["worst_um"], strict=result["strict"], idle=result["idle"],
                power_W=[gross-returned*j*.01 for j in range(101)],
                peaks=[dict(level=r["level"], mm=r["peak_mm"], force_N=r["peak_N"],
                            compression_ms=sum(r["departures_ms"])-sum(r["entries_ms"])) for r in states])


def paired(law, a, b):
    polar, ordinary_row = map(account, (a, b))
    diff = ordinary_row["returned_W"]-polar["returned_W"]
    check(abs(diff) > 1.e-6, "no unique recovery crossover")
    cut = (ordinary_row["gross_W"]-polar["gross_W"])/diff
    check(abs((1.-cut)*(ordinary_row["gross_W"]-polar["gross_W"]) +
              cut*(ordinary_row["net_W"]-polar["net_W"])) < 1.e-9, "crossover mismatch")
    return dict(law=law, mismatch_mm=error(a, b), polar=polar, ordinary=ordinary_row, crossover=cut,
                delta95_W=polar["source95_W"]-ordinary_row["source95_W"],
                relative_load_gap=abs(polar["load_W"]/ordinary_row["load_W"]-1.))


def study():
    ref = load("ordinary_pad.json")["Q58"]["groups"]["high_root"][:3]
    history = adjust(ref[2])
    volts = history[-1]["volts"]
    rows, fine, waves = [], [], {}
    for b in ref:
        law = b["law"]
        a = run(volts, law, b["fraction"], plot=law == "B")
        f = run(volts, law, b["fraction"], fine=True)
        skin["resolved"](a, f)
        check(a["idle"] == f["idle"] and abs(a["source95_W"]-f["source95_W"]) < 1.e-5,
              "unresolved matching run")
        rows.append(paired(law, a, b))
        fine.append(account(f))
        if law == "B":
            model = ordinary["model"]
            for j in (False, True):
                current = ordinary["solve"](model["specimen"](), b["rated_rail_V"]/model["H"], True,
                                            .30, law, .1, fine=j, plot=not j)
                skin["resolved"](b, current)
                check(abs(b["source95_W"]-current["source95_W"]) < .00001, "ordinary power mismatch")
                if not j:
                    waves = dict(polar=a["plot"], ordinary=current["plot"])
    b = ref[2]
    count = ceil(9000*b["rated_rail_V"]/50.)
    scale = count/9000.
    reduced = dict(layers=count, peak_V=b["rated_rail_V"]/scale, peak_A=b["peak_A"]*scale,
                   active_um=5./scale, electrode_nm=100./scale, passive_nm=50./scale,
                   all_good_9999=.9999**count, required_90=.9**(1./count))
    primary = rows[2]
    score = dict(rails=volts[0] < 26. and volts[1] < 45. and primary["mismatch_mm"] <= .002,
                 strict=all(r["polar"]["strict"] and r["polar"]["idle"] for r in rows),
                 work=primary["relative_load_gap"] < .15, crossover=.45 < primary["crossover"] < .80,
                 source=primary["ordinary"]["source95_W"] < .25*primary["polar"]["source95_W"],
                 thin=count > 40000 and reduced["peak_A"] > .2)
    return ev["report"]("match", ["MATCH_FORECAST.md", "ordinary_pad.json", "zero.json", "coupled.json"],
                        Q59=dict(score=score, trials=history, soft_firm_V=volts, rows=rows, fine=fine,
                                 thin=reduced, waves=waves))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "match.json"))

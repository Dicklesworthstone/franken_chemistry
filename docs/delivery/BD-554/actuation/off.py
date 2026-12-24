"""Q51. Taper from the powered rest command to a prescribed zero-voltage boundary."""
from math import cos, pi, sin
from pathlib import Path
import runpy
import sys

from scipy.optimize import brentq

ev = runpy.run_path(str(Path(__file__).resolve().with_name("evaluate.py")))
pkg = ev["model"]("package")
micro = pkg["micro"]
net, graded, check = (micro[k] for k in ("net", "graded", "check"))
pad = graded["pad"]
GAP = 250.e-6


def command(off):
    pulses = graded["pulse"](pkg["DURATION"])
    amp = net["AMP"]

    def drive(t):
        if t < .6:
            return pulses(t)
        if not off:
            return -amp, 0.
        if t >= .62:
            return 0., 0.
        phi = pi*(t-.6)/.02
        return -.5*amp*(1.+cos(phi)), .5*amp*(pi/.02)*sin(phi)
    drive.knots = (.2, .6)
    return drive


def stationary(mat, change):
    """Solve the three static balances at V=0 independently in terms of the receiver's y."""
    length = pkg["LENGTH"]*.001
    area = pkg["V"]*1.e-6/length
    params = net["specimen"](mat, change.get("r", 1.5), change.get("order", 1.), 5.)
    start = net["state"](**params, applied=-net["AMP"], stress=net["PRE"])

    def mismatch(y):
        reaction = pad["KL"]*y
        x = y+GAP+.00025*(reaction/5.)**(2./3.)
        pull = pad["KP"]*x+reaction
        strain = (x+pull/pad["SERIES"])/length
        stress = net["PRE"]+pull/area+net["RETURN"]*strain
        equilibrium = net["state"](**params, applied=0., stress=stress)
        return equilibrium["shear"]-start["shear"]-strain
    root = brentq(mismatch, 0., .003, xtol=1.e-14)
    check(abs(mismatch(root)) < 1.e-9, "stationary force mismatch")
    return root*1000.


def trial(mat, geo, name, law, conductive, *, off=True, fine=False):
    spec = (1.e-9, 1.e-9, 30.) if conductive else None
    fraction = 0. if law == "bare" else .1
    change = pkg["settings"]()[name]
    data = pkg["trial"](mat, geo, law, fraction, change, fine=fine, conductors=spec,
                        drive=command(off), span=8, wave_cycle=8)
    pre = micro["skin"]["inspect"](dict(data, cycles=data["cycles"][:6]))
    if not conductive:
        old = next(r for r in pkg["load"]("package.json")["Q49"]["groups"][name] if r["law"] == law)
        micro["skin"]["resolved"](pre, old)
    end = data["cycles"][-2:]
    last = data["wave"]
    static = stationary(mat, change) if off and not conductive and law == "bare" else None
    if static is not None:
        check(abs(static-last["load_mm"][-1]) < .002, "terminal and static pose differ")
    return dict(material=name, law=law, conductive=conductive, taper=off, fine=fine,
                pre_strict=pre["strict"], pre_R_um=pre["worst_um"], pre_input_W=pre["source95_W"],
                hits_ms=[100*i+t for i, row in enumerate(end) for t in row["enters_ms"]],
                final_mm=last["load_mm"][-1], final_N=last["force_N"][-1], final_gap_um=last["gap_um"][-1],
                final_command_MVm=last["applied_MVm"][-1], static_mm=static,
                after_mJ=sum(r["gross_mJ"]-r["returned_mJ"] for r in end),
                charge_change_mC_m2=end[-1].get("free_mC_m2", 0.),
                pair=end, peak_error_J=max(abs(r["balance_J"]) for r in data["cycles"]))


def study():
    geo, mat = pkg["geometry"](), net["source"]()[.32]
    ideal, conductive, fine = [], [], []

    def case(name, law, leaky, off=True):
        a = trial(mat, geo, name, law, leaky, off=off)
        if law == "B" or name == "reference":
            ref = trial(mat, geo, name, law, leaky, off=off, fine=True)
            check(a["pre_strict"] == ref["pre_strict"] and abs(a["final_mm"]-ref["final_mm"]) < .0001
                  and abs(a["final_N"]-ref["final_N"]) < .001 and len(a["hits_ms"]) == len(ref["hits_ms"])
                  and all(abs(x-y) < .01 for x, y in zip(a["hits_ms"], ref["hits_ms"], strict=True)),
                  "taper not resolved")
            fine.append(ref)
        return a

    for material in ("reference", "axial"):
        for law in ("bare", "B"):
            ideal.append(case(material, law, False))
        conductive.append(case(material, "B", True))
    control = case("reference", "bare", False, False)
    score = dict(hit=all(len(r["hits_ms"]) > 0 for r in ideal), motion=ideal[0]["final_mm"] > .65,
                 weak=ideal[2]["final_N"] > .25, control=not control["hits_ms"],
                 strict=all(r["pre_strict"] for r in conductive),
                 drift=abs(conductive[0]["final_mm"]/ideal[1]["final_mm"]-1.) < .1)
    return ev["report"]("off", ["OFF_FORECAST.md", "package.json", "leakage.json", "coupled.json", "dipoles.json"],
                        Q51=dict(score=score, ideal=ideal, conducting=conductive, control=control, fine=fine))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "off.json"))

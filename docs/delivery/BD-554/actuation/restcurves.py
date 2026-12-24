"""Draw the final commanded contact and the next two slots from Q51–52 on the same clock."""
from pathlib import Path
import runpy
import sys

ev = runpy.run_path(str(Path(__file__).resolve().with_name("evaluate.py")))
off, zero = (ev["model"](k) for k in ("off", "zero"))
pkg, micro, net, check = (off[k] for k in ("pkg", "micro", "net", "check"))
load, compare, canonical = (ev["replay"][k] for k in ("envelope", "compare", "canonical"))


def record(mat, name, conducting, old, geo, saved):
    spec = (1.e-9, 1.e-9, 30.) if conducting else None
    if old:
        data = pkg["trial"](mat, geo, "B", .1, pkg["settings"]()[name], conductors=spec,
                            drive=off["command"](True), span=8, wave_cycle="finish")
    else:
        data = micro["run"](mat, "B", .1, length=geo["active_mm"], volume=geo["active_cm3"],
                            pad_mass=geo["effective_pad_kg"], d_nm=5., conductors=spec,
                            drive=zero["pulse"](), rest=0., span=8, wave_cycle="finish", **pkg["settings"]()[name])
    result = micro["skin"]["inspect"](dict(data, cycles=data["cycles"][:6]))
    check(result["strict"], "primary contact criterion changed")
    compare(canonical(data["cycles"][6:]), saved["pair" if old else "tail"], "idle pose")
    compare(canonical(result["source95_W"]), saved["pre_input_W" if old else "source95_W"], "rail power")
    wave = data["wave"]
    check(len(wave["t_ms"]) == 601 and max(wave["t_ms"]) == 300. and
          abs(max(wave["load_mm"][:201])-data["cycles"][5]["peak_mm"]) < .005, "unresolved plot")
    hits = [i*100.+t for i, c in enumerate(data["cycles"][6:]) for t in c["enters_ms"]]
    if old:
        compare(canonical(hits), saved["hits_ms"], "hit times")
        compare(canonical(wave["force_N"][-1]), saved["final_N"], "terminal reaction")
    else:
        compare(canonical(data["cycles"][5]), saved["sixth"], "last contact")
        check(saved["idle"] and not hits, "unexpected idle contact")
    return dict(active_cm3=geo["active_cm3"], layers=geo["layers"], hits_ms=hits, idle_N=wave["force_N"][-1],
                source_W=result["source95_W"], load_W=result["load_W"], worst_um=result["worst_um"],
                firm_mm=result["states"][2]["peak_mm"], soft_mm=result["states"][3]["peak_mm"],
                rail_V=[round(v*5., 6) for v in wave["applied_MVm"]],
                **{k: [round(v, 6) for v in wave[k]] for k in ("load_mm", "force_N", "gap_um")})


def study():
    mat = net["source"]()[.32]
    prior, changed = load("off.json")["Q51"], load("zero.json")["Q52"]
    table = {}
    for name in ("reference", "axial"):
        for conducting in (False, True):
            key = name+("_leaky" if conducting else "")
            a = next(r for r in prior["conducting" if conducting else "ideal"]
                     if r["material"] == name and r["law"] == "B")
            b = changed["groups"][key][2]
            check(b["material"] == name and b["law"] == "B" and b["fraction"] == .1, "cover changed")
            table[key] = dict(biased=record(mat, name, conducting, True, pkg["geometry"](), a),
                              neutral=record(mat, name, conducting, False, pkg["geometry"](45., 4.2), b))
    return ev["report"]("restcurves", ["off.json", "zero.json", "package.json", "dipoles.json", "coupled.json"],
                        first_slot=6, last_slot=8, dt_ms=.5, waves=table)


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "restcurves.json"))

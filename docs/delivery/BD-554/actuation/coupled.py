"""Q33. Static and transient screening under a common molecular and crosslinker inventory."""
from pathlib import Path
import runpy
import sys

ev = runpy.run_path(str(Path(__file__).resolve().with_name("evaluate.py")))
inv, pad = (ev["model"](k) for k in ("inventory", "pad"))
compare, check = pad["p"], pad["check"]


def point(f, *, density=1200., order=1., d_nm=0., extra_MPa=0., dipole=11.8):
    masses = ev["replay"]["envelope"]("inventory.json")["Q31"]["nominal"]["masses_kg_mol"]
    mat = inv["budget"](masses, dipole, density=density, fraction=f, order=order)
    y = mat["Y_MPa"]+extra_MPa
    check(0 <= extra_MPa <= 15. and .01 <= f <= .5, "unresolved added stiffness or fraction")
    state = compare["endpoint"](d_nm, polar=mat["P_C_m2"], modulus=y*1.e6)
    r = state["rating"]
    check(r is not None, "no shortening")
    return dict(f=f, density=density, order=order, d_nm=d_nm, extra_MPa=extra_MPa,
                Y_MPa=y, P_C_m2=mat["P_C_m2"], dipole_D=dipole, free=state["signed_free"],
                block_kPa=r["block_kPa"], capacity_J_m3=r["capacity_J_m3"],
                field_MVm=[state[k]["field_MVm"] for k in ("low", "high")],
                min_cm3=r["pad"]["min_cm3"], length_mm=r["pad"]["best_length_mm"],
                section_mm2=r["pad"]["best_section_mm2"], fixed_peak_mm=r["pad"]["fixed_peak_mm"])


def run(material, length=None, *, tau=5., adhesive=False, fine=False):
    y, p = material["Y_MPa"], material["P_C_m2"]
    r = pad["simulate"](length_mm=material["length_mm"] if length is None else length,
                        polar=p, d_nm=material["d_nm"], tau_ms=tau, modulus=y*1.e6,
                        surface=(.5, .5) if adhesive else None, fine=fine)
    last = r["cycles"][-1]
    cleared = all(x["exits_range_ms"] for x in r["cycles"][1:])
    last_time = [t for x in r["cycles"][-2:] for t in x["exits_range_ms"]]
    return dict(f=material["f"], Y_MPa=y, order=material["order"], extra_MPa=material["extra_MPa"],
                density=material["density"], **r, last_mm=last["peak_mm"], clears_all=cleared,
                last_exit_count=len(last_time), target=cleared and last["peak_mm"] >= 1.5
                and r["min_tension_kPa"] > 0., heat_W=last["angular_mJ"]*.01)


def study():
    sweep = [point(f/100.) for f in range(1, 51)]
    best = min(sweep, key=lambda r: r["min_cm3"])
    f = best["f"]
    fixed = max(sweep, key=lambda r: r["fixed_peak_mm"])
    weak, thin, stiffer, dense, light, mmff = changes = [
        point(f, **kw) for kw in (dict(order=.8), dict(d_nm=5.), dict(extra_MPa=5.), dict(density=1400.),
                                  dict(density=1000.), dict(dipole=ev["replay"]["envelope"]("inventory.json")
                                                            ["Q30"]["samples"][1]["primary_D"]))]
    near = point(.03, extra_MPa=compare["Y"]*1.e-6-sweep[2]["Y_MPa"])
    dynamic = [run(best, 65.), run(best), run(sweep[2], 65.), run(best, tau=1.), run(best, tau=20.),
               run(best, adhesive=True), run(weak), run(thin), run(stiffer), run(dense), run(near, 65.)]
    fine = [run(best, 65., fine=True), run(best, fine=True)]
    for r, ref in zip(dynamic[:2], fine, strict=True):
        check(abs(r["last_mm"]-ref["last_mm"]) < .0001 and r["clears_all"] == ref["clears_all"]
              and abs(r["heat_W"]-ref["heat_W"]) < .001, "refinement changed timing or closure")
    score = dict(low=sweep[2]["min_cm3"] > 5., interior=.2 < f < .45 and best["min_cm3"] < 3.,
                 fixed=fixed["fixed_peak_mm"] < 1.5, order=weak["min_cm3"] > 1.4*best["min_cm3"],
                 short=dynamic[0]["last_mm"] < 1.5,
                 long=dynamic[1]["last_mm"] >= 1.5 and not dynamic[1]["clears_all"])
    return ev["report"]("coupled", ["COUPLED_FORECAST.md", "inventory.json", "pad.json"],
                        Q33=dict(score=score, sweep=sweep, best=best, fixed=fixed, changes=changes+[near],
                                 dynamic=dynamic, fine=fine))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "coupled.json"))

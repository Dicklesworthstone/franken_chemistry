"""Q52. Same positive rail peak, with a mounting that rests at zero applied voltage."""
from pathlib import Path
import runpy
import sys

ev = runpy.run_path(str(Path(__file__).resolve().with_name("evaluate.py")))
pkg = ev["model"]("package")
micro = pkg["micro"]
net, graded, check, skin = (micro[k] for k in ("net", "graded", "check", "skin"))


def pulse(soft=.5625, firm=1.):
    drive = graded["pulse"](pkg["DURATION"], soft, firm)

    def unipolar(t):
        if t >= .6:
            return 0., 0.
        field, slope = drive(t)
        return .5*(field+net["AMP"]), .5*slope
    unipolar.knots = drive.knots
    return unipolar


def trial(mat, geo, name, conductive, law, fraction, *, fine=False, drive=None, plot=False, conduction=None):
    check(conduction is None or (conductive and conduction[2] == 30.), "inconsistent 50 nm interface")
    spec = ((1.e-9, 1.e-9, 30.) if conduction is None else conduction) if conductive else None
    result = micro["run"](mat, law, fraction, length=geo["active_mm"], volume=geo["active_cm3"],
                          pad_mass=geo["effective_pad_kg"], d_nm=5., fine=fine, conductors=spec,
                          drive=pulse() if drive is None else drive, rest=0., span=8,
                          wave_cycle="pair" if plot else None, **pkg["settings"]()[name])
    cycles = result["cycles"]
    row = micro["summary"](dict(result, cycles=cycles[:6]), mat["f"], law, fraction)
    row["equivalent_nm_at_3"] = row.pop("d_nm")
    row["physical_interlayer_nm"] = 50.
    if plot:
        row["plot"] = {k: [round(x, 6) for x in result["wave"][k]] for k in ("force_N", "load_mm")}
        row["plot"]["volts"] = [round(x*5., 6) for x in result["wave"]["applied_MVm"]]
    if not conductive:
        row["interlayer_MVm"] *= .1
    else:
        row["charge_error_C_m2"] = result["charge_error_C_m2"]
        row["joule_W"] = .0025*sum(c["active_mJ"]+c["passive_mJ"] for c in cycles[1:5])
        row["q_history_mC_m2"] = [c["free_mC_m2"] for c in cycles]
    tail = cycles[6:]
    low = min(c["min_gap_um"] for c in tail)
    R = skin["radius"](tail[-1]["end_um"], tail[-1]["end_m_s"])
    clean = all(not c["enters_ms"] and not c["enters_range_ms"] for c in tail)
    idle = clean and low > result["edge_um"] and R <= 10.
    check(all(c["gross_mJ"] == c["returned_mJ"] == 0. for c in tail), "nonzero work at zero volts")
    return dict(**row, material=name, conductive=conductive, sixth=cycles[5], idle=bool(idle), tail=tail,
                min_idle_gap_um=low, final_radius_um=R, final_q_mC_m2=tail[-1].get("free_mC_m2", 0.),
                peak_error_J=max(abs(c["balance_J"]) for c in cycles))


def study():
    mat = net["source"]()[.32]
    compact = pkg["geometry"]()
    large = pkg["geometry"](2.*pkg["LENGTH"], 4.*pkg["V"])
    fine = []

    def case(geo, name, conductive, law, fraction):
        a = trial(mat, geo, name, conductive, law, fraction)
        if geo is large or law == "bare" or a["strict"]:
            b = trial(mat, geo, name, conductive, law, fraction, fine=True)
            skin["resolved"](a, b)
            check(a["idle"] == b["idle"] and abs(a["min_idle_gap_um"]-b["min_idle_gap_um"]) < .1
                  and abs(a["final_radius_um"]-b["final_radius_um"]) < .1
                  and abs(a["final_q_mC_m2"]-b["final_q_mC_m2"]) < .001
                  and abs(a["source95_W"]-b["source95_W"]) < .00001,
                  "idle or power not resolved")
            fine.append(b)
        return a

    small = [case(compact, "reference", False, k, f) for k, f in (("bare", 0.), ("B", .1))]
    groups = {}
    for name in ("reference", "axial"):
        for cond in (False, True):
            key = name+("_leaky" if cond else "")
            groups[key] = [case(large, name, cond, law, f) for law, f in pkg["PRIMARY"]]
    full = case(large, "reference", False, "B", 1.)

    def miss(row):
        return any(not s["stroke"] for s in row["states"] if s["level"] == "firm")

    nominal, conducting = (groups[key][-1] for key in ("reference", "reference_leaky"))
    score = dict(small=all(map(miss, small)), reference=all(r["strict"] for r in groups["reference"]),
                 axial=any(map(miss, groups["axial"])), idle=all(r["idle"] for r in sum(groups.values(), [])),
                 full=not full["strict"], power=.3 < nominal["source95_W"] < .65,
                 conductive=abs(conducting["peak_mm"]/nominal["peak_mm"]-1.) < .05
                 and abs(conducting["final_q_mC_m2"]) > .1)
    return ev["report"]("zero", ["ZERO_FORECAST.md", "off.json", "package.json", "dipoles.json", "coupled.json"],
                        Q52=dict(score=score, compact=compact, large=large, small=small,
                                 groups=groups, full=full, fine=fine))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "zero.json"))

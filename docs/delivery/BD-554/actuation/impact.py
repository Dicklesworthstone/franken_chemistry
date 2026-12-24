"""Q39. Local dissipation on approach with separate heat and contact-event tests."""
from pathlib import Path
import runpy
import sys

ev = runpy.run_path(str(Path(__file__).resolve().with_name("evaluate.py")))
clearance = ev["model"]("clearance")
pad, laws, check = (clearance[k] for k in ("pad", "LAWS", "check"))


def trial(mat, law, alpha, *, fine=False, gap=250., b=2., width=20., d_nm=0., tau=5., length=35., scale=1.):
    return pad["simulate"](modulus=mat["Y_MPa"]*1.e6/3., shear=True, track=True, impact=alpha,
                           polar=mat["P_C_m2"]*scale, d_nm=d_nm, length_mm=length, tau_ms=tau,
                           surface=laws[law], width_um=width, damping=b, gap_um=gap, fine=fine, span=5)


def case(mat, law, alpha, **settings):
    result = trial(mat, law, alpha, **settings)
    cycle = result["cycles"][-2]
    states = clearance["events"](result["cycles"])
    return dict(law=law, alpha_s_m=alpha, settings=settings, states=states, cleared=all(r["clean"] for r in states),
                peak_mm=cycle["peak_mm"], peak_N=cycle["peak_compression_N"],
                compression_uJ=cycle.get("compression_uJ", 0.), opening_uJ=cycle["opening_mJ"]*1000.,
                gross_mJ=cycle["gross_mJ"], returned_mJ=cycle["returned_mJ"], angular_mJ=cycle["angular_mJ"],
                load_mJ=cycle["to_load_mJ"], field_MVm=result["peak_abs_field_MVm"],
                interlayer_MVm=result.get("interlayer_MVm"),
                max_error_J=max(abs(c["balance_J"]) for c in result["cycles"]))


def study():
    load = ev["replay"]["envelope"]
    mat = load("coupled.json")["Q33"]["best"]
    past = [r for r in load("clearance.json")["Q38"]["cases"] if r["damping"] == 2. and r["gap_um"] == 250.]
    rows, fine, ok = {}, [], []
    for alpha in (0., 5., 20., 80.):
        batch = rows[alpha] = [case(mat, law, alpha) for law in laws]
        if all(r["cleared"] for r in batch):
            ok.append(alpha)
        if alpha in ok or alpha == 20.:
            for row in batch:
                ref = case(mat, row["law"], alpha, fine=True)
                clearance["resolved"](row, ref)
                check(abs(ref["compression_uJ"]-row["compression_uJ"]) < .01
                      and abs(ref["peak_N"]-row["peak_N"]) < .01, "impact energy or force unresolved")
                fine.append(ref)
    for old, replay in zip(past, rows[0.], strict=True):
        check(old["law"] == replay["law"], "surface order changed")
        clearance["resolved"](old, replay)
    main = rows[20.]
    score = dict(one=all(len(s["entries_ms"]) == len(s["departures_ms"]) == 1
                         for r in main[:2] for s in r["states"]),
                 common=any(alpha > 0 for alpha in ok),
                 amplitude=all(abs(x["peak_mm"]/y["peak_mm"]-1.) <= .01
                               for x, y in zip(main, rows[0.], strict=True)),
                 heat=max(r["compression_uJ"] for r in main) < 20.,
                 force=rows[80.][0]["peak_N"] > 1.05*rows[0.][0]["peak_N"])
    return ev["report"]("impact", ["IMPACT_FORECAST.md", "clearance.json", "coupled.json"],
                        Q39=dict(score=score, common_s_m=ok, cases=sum(rows.values(), []), fine=fine))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "impact.json"))

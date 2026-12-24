"""Q47. Stress the selected 70 ms drive with independent, predeclared material changes."""
from pathlib import Path
import runpy
import sys

ev = runpy.run_path(str(Path(__file__).resolve().with_name("evaluate.py")))
micro = ev["model"]("microstack")
check = micro["check"]
load = ev["replay"]["envelope"]


def mass():
    row = load("microstack.json")["Q45"]["geometry"]
    n, a = row["layers"], row["layer_area_mm2"]*1.e-6
    active = 1200.*n*a*5.e-6
    electrodes = 2700.*(n+1)*a*row["metal_nm"]*1.e-9
    spacer = 2000.*n*a*2*5.e-9
    x = active+electrodes+spacer
    check(abs(n*a*5.e-6-.6e-6) < 1.e-14, "different volume")
    return dict(active_kg=active, electrodes_kg=electrodes, interfaces_kg=spacer, total_kg=x,
                effective_pad_kg=micro["graded"]["pad"]["MP"]+x/3.)


def near(row):
    return any(abs(s["R_um"]-10.) < .2 or
               min(abs(s["peak_mm"]-t) for t in ((1.5,) if s["level"] == "firm" else (.70, 1.15))) < .005
               for s in row["states"])


def study():
    material = micro["net"]["source"]()[.32]
    saved = load("cadence.json")["Q46"]
    check(saved["choice_ms"] == 70. and saved["options"][0]["duration_ms"] == 70., "pulse selection changed")
    parent = load("dipoles.json")["Q32"]["rows"][0]
    check(parent["name"] == "RFM-5", "parent changed")
    norm, axis = parent["norm_D"]/11.8, parent["axial_D"]/11.8
    extra = mass()
    m = extra["effective_pad_kg"]
    trials = dict(nominal={}, norm=dict(order=norm), axial=dict(order=axis), chain=dict(r=1.45),
                  lag=dict(tau=6.), gap=dict(gap=275.), cover={}, mass=dict(pad_mass=m),
                  combined=dict(pad_mass=m, order=norm, r=1.45, tau=6.))
    result, fine, passes = {}, [], {}
    for label, kw in trials.items():
        batch = []
        for law, base in micro["SURFACES"]:
            if base == 1.:
                continue
            frac = base*2 if label == "cover" else base
            row = micro["case"](material, law, frac, duration=70., **kw)
            if label == "nominal":
                old = next(t for t in saved["groups"][0] if t["law"] == law and t["fraction"] == base)
                ev["replay"]["compare"](ev["replay"]["canonical"](row), old, "selected pulse")
            if label in ("mass", "combined") or near(row):
                ref = micro["case"](material, law, frac, duration=70., fine=True, **kw)
                micro["skin"]["resolved"](row, ref)
                fine.append(dict(trial=label, result=ref))
            batch.append(row)
        result[label] = batch
        passes[label] = all(r["strict"] for r in batch)

    def fails(r, command=None):
        return any(not s["stroke"] for s in r["states"] if command is None or s["level"] == command)

    score = dict(norm=not any(fails(r) for r in result["norm"]), axial=fails(result["axial"][0], "firm"),
                 chain=fails(result["chain"][0]), lag=not result["lag"][2]["strict"], gap=passes["gap"],
                 cover=any(not r["strict"] for r in result["cover"][1:]), mass=passes["mass"],
                 combined=all(fails(result["combined"][0], cmd) for cmd in ("soft", "firm")))
    return ev["report"]("margin", ["MARGIN_FORECAST.md", "cadence.json", "dipoles.json", "microstack.json",
                                  "coupled.json"], Q47=dict(score=score, changes=trials, mass=extra,
                                                           common=passes, groups=result, fine=fine))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "margin.json"))

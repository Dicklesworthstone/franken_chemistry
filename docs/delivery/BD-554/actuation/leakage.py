"""Q50. Track free charge in addition to polarization. Conduction on either side is independent."""
from pathlib import Path
import runpy
import sys

ev = runpy.run_path(str(Path(__file__).resolve().with_name("evaluate.py")))
micro = ev["model"]("microstack")
check = micro["check"]


def extract(row):
    study = micro["skin"]["inspect"](row)
    cycles = row["cycles"]
    active, passive = (sum(x[k] for x in cycles[1:-1])*.0025 for k in ("active_mJ", "passive_mJ"))
    return dict(**study, active_W=active, passive_W=passive, q_history=[x["free_mC_m2"] for x in cycles],
                peak_error_J=max(abs(x["balance_J"]) for x in cycles),
                total_charge_error_C_m2=row["charge_error_C_m2"],
                active_sigma=row["active_sigma"], passive_sigma=row["passive_sigma"],
                kappa=row["kappa"], d_nm=row["passive_nm_each"], fine=row["fine"])


def resolve(a, b):
    micro["skin"]["resolved"](a, b)
    check(abs(a["source95_W"]-b["source95_W"]) < .00001 and
          abs(a["passive_W"]-b["passive_W"]) < .00001 and abs(a["active_W"]-b["active_W"]) < .00001
          and max(abs(x-y) for x, y in zip(a["q_history"], b["q_history"], strict=True)) < .001,
          "uncertain loss or interface history")


def study():
    load = ev["replay"]["envelope"]
    source = micro["net"]["source"]()[.32]
    initial = load("cadence.json")["Q46"]["groups"][0][-1]
    prediction = load("stack.json")["Q48"]["fine"][0]["layer"]["test_power_W"]
    choices = dict(zero=(0., 0., 3.), weak=(1.e-10, 1.e-10, 3.), active=(1.e-9, 0., 3.),
                   passive=(0., 1.e-9, 3.), equal=(1.e-9, 1.e-9, 3.), fast=(0., 1.e-8, 3.),
                   thick=(1.e-9, 1.e-9, 30.), thick_fast=(1.e-9, 1.e-8, 30.))
    rows, fine = {}, {}
    for k, spec in choices.items():
        for flag, group in ((False, rows), (True, fine)):
            row = micro["run"](source, "B", .1, duration=70., conductors=spec, fine=flag)
            group[k] = extract(row)
        resolve(rows[k], fine[k])
    micro["skin"]["resolved"](initial, rows["zero"])
    check(abs(rows["zero"]["source95_W"]-initial["source95_W"]) < .00001, "lossless control changed")
    # With d, permittivity and conductivity scaled together, both the series
    # capacitance and conductance are invariant. Compare contact and power.
    resolve(rows["equal"], rows["thick_fast"])
    a, b = rows["passive"], rows["equal"]
    score = dict(heat=a["passive_W"] < .9*prediction,
                 motion=abs(a["peak_mm"]/initial["peak_mm"]-1.) < .05,
                 power=b["source95_W"] > initial["source95_W"]+.030,
                 drift=not rows["fast"]["strict"], thickness=rows["thick"]["passive_W"] < .5*b["passive_W"],
                 stored=abs(rows["active"]["q_history"][-1]) > .5)
    return ev["report"]("leakage", ["LEAKAGE_FORECAST.md", "stack.json", "cadence.json", "coupled.json"],
                        Q50=dict(score=score, frozen_W=prediction, cases=rows, fine=fine))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "leakage.json"))

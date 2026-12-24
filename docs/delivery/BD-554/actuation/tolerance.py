"""Q41. Held-out geometric and material changes at the Q39 contact setting."""
from pathlib import Path
import runpy
import sys

ev = runpy.run_path(str(Path(__file__).resolve().with_name("evaluate.py")))
impact = ev["model"]("impact")
check = impact["check"]


def study():
    load = ev["replay"]["envelope"]
    mat = load("coupled.json")["Q33"]["best"]
    check(load("impact.json")["Q39"]["common_s_m"] == [80.], "reference impact setting changed")
    control = [dict(gap=gap, b=b, width=w) for gap in (235., 265.) for b, w in ((1.8, 18.), (2.2, 22.))]
    varied = [dict(d_nm=5.), dict(scale=.9), dict(tau=7.5), dict(d_nm=5., scale=.9, tau=7.5, length=40.)]
    cases, common, fine = [], [], []
    for i, settings in enumerate(control+varied):
        batch = [impact["case"](mat, law, 80., **settings) for law in impact["laws"]]
        ok = all(x["cleared"] for x in batch)
        if i in (0, 4, 7):
            for row in batch:
                ref = impact["case"](mat, row["law"], 80., **settings, fine=True)
                impact["clearance"]["resolved"](row, ref)
                fine.append(ref)
        cases.append(batch)
        common.append(ok)
    score = dict(geometry=sum(common[:4]) >= 3, interlayer=not common[4],
                 field=min(x["interlayer_MVm"] for x in cases[4]) > 100.,
                 polar=cases[5][0]["peak_mm"] < 1.5, delay=not common[6],
                 height=cases[7][0]["peak_mm"] >= 1.5, combined=not common[7])
    return ev["report"]("tolerance", ["TOLERANCE_FORECAST.md", "impact.json", "coupled.json"],
                        Q41=dict(score=score, common=common, groups=cases, fine=fine))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "tolerance.json"))

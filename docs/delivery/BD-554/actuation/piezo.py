"""Q196–199. Charge crossing moving surfaces, free strain and finite signed-field checks on the uncut CN cells."""
from pathlib import Path
import runpy
import sys

import numpy as np

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
pz = ev["model"]("piezoelectric")
lp, check, zero = pz["lp"], pz["check"], pz["ZERO"]


def results():
    refs = lp["cr"]["load"]("vibration.json")["Q192"]["rows"]
    for sample, ref in zip(lp["selected"](), refs, strict=True):
        system = pz["problem"](sample)
        h, a = pz["curvature"](system, zero, np.zeros(3), .5e-5)
        r, b = pz["curvature"](system, zero, np.zeros(3), 1.e-5)
        change = np.max(abs(h-r))
        check(np.linalg.eigvalsh(h)[0] > 1.e-5 and change < .01, "uncertain elastic curvature")
        t = pz["report"](sample, system, h, True, ref)
        yield dict(**t, asymmetry=max(a, b), change=change)


def scores(rows):
    polar, anti = rows[::2], rows[1::2]
    pairs = list(zip(polar, anti, strict=True))
    q196 = dict(positive=all(t["elastic_GPa"][0] > 0. for t in rows),
                soft=any(t["elastic_GPa"][0] < .5 for t in rows),
                large=all(t["elastic_GPa"][-1] > 5. for t in rows),
                loss=any(t["elastic_GPa"][0]*2. <= t["fixed_GPa"][0] for t in rows),
                stiffer=all(a["elastic_GPa"][0] < b["elastic_GPa"][0] for a, b in pairs[:2]))
    q197 = dict(cancel=all(t["proper"][0] < 1.e-5 for t in anti),
                present=all(t["proper"][0] > .01 for t in polar),
                metric=any(abs(t["density"][0]/t["proper"][0]-1.) > .25 for t in polar),
                motion=any(t["proper"][0] >= 2.*t["locked"][0] for t in polar),
                strong=any(t["free"][0] > 10. for t in polar))
    q198 = dict(short=all(t["travel_mm"] < .05 for t in rows),
                force=any(t["blocked_MPa"] > .2 for t in rows),
                work=all(t["work_mJ"] < .933 for t in rows),
                coupling=all(t["coupling"] < .1 for t in rows),
                charge=all(t["work_mJ"] > u["work_mJ"] for t, u in zip(polar[::2], polar[1::2], strict=True)))
    applied = [t["levels"] for t in rows]
    def ok(t):
        return "failure" not in t
    full = [b for _, b in applied]
    complete = all(ok(t) for points in applied for t in points)
    q199 = dict(stable=complete, tangent=all(ok(t) and t["relative"] < .02 for t in full[::2]),
                odd=all(ok(t) and t["odd"] < 1.e-7 for t in full[1::2]),
                even=any(ok(t) and t["even"] > 1.e-7 for t in full[1::2]),
                quadratic=complete and all(a["even"] > 0. and 3.8 <= b["even"]/a["even"] <= 4.2 for a, b in applied))
    return q196, q197, q198, q199


def study():
    rows = list(results())
    check(len(rows) == 8, "incomplete electromechanical comparison")
    a, b, c, d = scores(rows)
    return ev["report"]("piezo", pz["INPUTS"], Q196=dict(score=a, rows=rows), Q197=dict(score=b),
                        Q198=dict(score=c), Q199=dict(score=d))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "piezo.json"))

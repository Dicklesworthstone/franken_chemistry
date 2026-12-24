"""Q38. One contact, one release, a finite open interval and a common set of controls."""
from math import cos, pi, sqrt
from pathlib import Path
import runpy
import sys

import numpy as np

ev = runpy.run_path(str(Path(__file__).resolve().with_name("evaluate.py")))
pad = ev["model"]("pad")
p, check = pad["p"], pad["check"]
KP, KL, SERIES, PRE, AMP, RETURN = (pad[k] for k in ("KP", "KL", "SERIES", "PRE", "AMP", "RETURN"))
LAWS = {"bare": (0., 0.), "A": (.5, .5), "B": (.25, 1.)}


def stationary(mat, gap_um, law):
    """Low field only. The elastic actuator resists rather than aiding inward displacement."""
    width, gap = 20.e-6, gap_um*1.e-6
    check(width < gap <= .0006 and law in LAWS, "bad reference")
    a = LAWS[law][0]*1.e-6
    length = .035
    area = pad["VOLUME"]/length
    modulus, polar = mat["Y_MPa"]*1.e6/3., mat["P_C_m2"]
    state = p["tilted"](polar, 0., -AMP, PRE, shear=True)
    grad = .2*cos(2.*state["theta_deg"]*pi/180.)
    compliance = 1./modulus+grad**2/(state["curvature_MPa"]*1.e6)
    actuator = area*(1./compliance+RETURN)/length
    kp = KP+1./(1./actuator+1./SERIES)

    def critical(k):
        return k*KL/(k+KL)*width*(sqrt(gap)+sqrt(gap-width))**2/6.

    # At each relative position hypothesize a static state. Force balance then
    # determines both actual body positions and the required actuator force.
    # Check compatibility with its independent nonlinear static law.
    mismatch = []
    for s in np.linspace(0., 1., 401):
        adhesion = a*6.*s*(1.-s)/width
        y = -adhesion/KL
        x = gap-width+s*width+y
        force = KP*x-adhesion
        coord = (x+force/SERIES)/length
        stress = PRE+force/area+RETURN*coord
        reply = p["tilted"](polar, 0., -AMP, stress, shear=True)
        actual = area*(modulus*(reply["strain"]-state["strain"])-(modulus+RETURN)*coord)
        mismatch.append(actual-force)
    return dict(law=law, gap_um=gap_um, drive_stiffness_N_m=kp-KP,
                lower_critical_uJ=critical(KP)*1.e6, tangent_critical_uJ=critical(kp)*1.e6,
                max_residual_N=max(mismatch), min_residual_N=min(mismatch),
                excluded=critical(KP) > a and max(mismatch) < 0.)


def events(cycles):
    """Measure the open interval to the next inward edge, including period wrap."""
    arrivals = [i*100.+t for i, c in enumerate(cycles) for t in c["enters_range_ms"]]
    out = []
    for i, c in enumerate(cycles[1:-1], 1):
        one = all(len(c[key]) == 1 for key in ("enters_range_ms", "enters_ms", "leaves_ms", "exits_range_ms"))
        clear = []
        for t in c["exits_range_ms"]:
            current = 100.*i+t
            following = min((a for a in arrivals if a > current), default=None)
            if following is not None:
                clear.append(following-current)
        ok = one and len(clear) == 1 and clear[0] >= 5. and c["peak_mm"] >= 1.5
        out.append(dict(cycle=i+1, peak_mm=c["peak_mm"], entries_ms=c["enters_ms"],
                        departures_ms=c["leaves_ms"], starts_ms=c["enters_range_ms"], ends_ms=c["exits_range_ms"],
                        min_gap_um=c["min_gap_um"], max_gap_um=c["max_gap_um"], clear_ms=clear, clean=bool(ok)))
    return out


def case(mat, b, gap_um, law, *, fine=False, length=35., d_nm=0., tau=5., width=20., wave=False):
    row = pad["simulate"](modulus=mat["Y_MPa"]*1.e6/3., shear=True, track=True, wave=wave,
                          polar=mat["P_C_m2"], d_nm=d_nm, length_mm=length, tau_ms=tau,
                          surface=LAWS[law], width_um=width, damping=b, gap_um=gap_um, fine=fine, span=5)
    last = row["cycles"][-2]
    states = events(row["cycles"])
    summary = dict(law=law, damping=b, gap_um=gap_um, height_mm=length, d_nm=d_nm, tau_ms=tau,
                   width_um=width, fine=fine, peak_mm=last["peak_mm"], heat_W=last["angular_mJ"]*.01,
                   gross_mJ=last["gross_mJ"], returned_mJ=last["returned_mJ"],
                   load_mJ=last["to_load_mJ"], min_shear_kPa=row["min_shear_kPa"],
                   max_error_J=max(abs(c["balance_J"]) for c in row["cycles"]), states=states,
                   cleared=all(s["clean"] for s in states))
    if wave:
        return summary, row["wave"]
    return summary


def resolved(a, b):
    check(a["cleared"] == b["cleared"] and abs(a["peak_mm"]-b["peak_mm"]) < .0001,
          "refinement changed the decision")
    for early, fine in zip(a["states"], b["states"], strict=True):
        check(early["clean"] == fine["clean"], "uncertain individual decision")
        for key in ("entries_ms", "departures_ms", "starts_ms", "ends_ms", "clear_ms"):
            x, y = early[key], fine[key]
            check(len(x) == len(y) and np.allclose(x, y, rtol=0., atol=.01), "inconsistent opening events")


def study():
    mat = ev["replay"]["envelope"]("coupled.json")["Q33"]["best"]
    bounds = [stationary(mat, g, law) for g in (100., 250.) for law in ("A", "B")]
    data, common, fine = [], [], []
    for b in (2., 4.):
        for gap in (100., 175., 250., 325.):
            row = [case(mat, b, gap, law) for law in LAWS]
            data.extend(row)
            ok = all(r["cleared"] for r in row)
            common.append(dict(damping=b, gap_um=gap, clean=ok))
            if ok or (b == 2. and gap in (100., 250.)):
                for r in row:
                    ref = case(mat, b, gap, r["law"], fine=True)
                    resolved(r, ref)
                    fine.append(ref)
    short = [r for r in data if r["damping"] == 2. and r["gap_um"] == 100. and r["law"] != "bare"]
    main = [s for r in data if r["damping"] == 2. and r["gap_um"] == 250. for s in r["states"]]
    score = dict(small=any(not r["cleared"] for r in short),
                 static=all(r["excluded"] for r in bounds if r["gap_um"] == 250.),
                 enough=min(s["peak_mm"] for s in main) >= 1.5, bounce=any(len(s["entries_ms"]) > 1 for s in main),
                 common=any(r["clean"] for r in common))
    return ev["report"]("clearance", ["CLEARANCE_FORECAST.md", "shear.json", "shoulder.json"],
                        Q38=dict(score=score, bounds=bounds, grid=common, cases=data, fine=fine))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "clearance.json"))

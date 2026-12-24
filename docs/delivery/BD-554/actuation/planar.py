"""Q34. A scalar end-to-end response with a field in the plane of the fixed ring."""
from math import cos, radians, sin
from pathlib import Path
import runpy
import sys

import numpy as np
from scipy.special import softmax

ev = runpy.run_path(str(Path(__file__).resolve().with_name("evaluate.py")))
film = ev["model"]("film")
anchor, drive = film["anchor"], film["drive"]
check, D, KT, CELL = (anchor[k] for k in ("check", "D", "KT", "CELL"))
NAMES = ("N2-35", "N2-34", "N1-35", "Ph-35")


def read():
    rows = anchor["read"]("planar_terminals.json", "planar_identities.json", NAMES)
    for name, row in rows.items():
        check(row["ends"] == [3, 17 if name == "N2-34" else 18] and row["torsion"] == [6, 7, 8, 9],
              "unrecognized terminal pair")
    rows["N2-45"] = anchor["load"]()["N2-45"]
    return rows


def features(grid, direction=0., alternate=False, span=None):
    check(-180. <= direction <= 180., "bad field orientation")
    length = film["mean_span"](grid, 0.) if span is None else span
    angle, energy, strain, normal = anchor["coordinates"](grid, 0., alternate, length)
    key = "alternate_D" if alternate else "mu_D"
    positive = np.array([r[key][1] for r in grid["samples"]])
    moment = cos(radians(direction))*D*np.r_[positive[::-1], positive]+sin(radians(direction))*normal
    check(np.isfinite(moment).all(), "unresolved in-plane dipole")
    return angle, energy, strain, moment


def case(row, *, fine=False, diffusion=1.e4, direction=0., alternate=False, finite=False, y=15.e6,
         tension=5.e4, volume=1.):
    g = row["grids"][int(fine)]
    angle, u, strain, moment = f = features(g, direction, alternate)
    w = softmax(-u)
    check(abs(w@strain+1.) < 1.e-10 and .5 <= volume <= 5., "incorrect mean span or volume")
    cov = ((strain+1.)*w)@(moment-w@moment)/KT
    a, b, chi = drive["susceptibility"](angle, u, strain, moment, False, diffusion, 10., y, tension, CELL*volume)
    r = dict(name=row["name"], bins=g["bins"], angle_deg=direction, span_A=film["mean_span"](g, 0.),
             zero_pm_V=cov*1.e12, half=False, diffusion=diffusion, alternate=alternate, Y_MPa=y*1.e-6,
             cell_nm3=volume, hz=10., **drive["ports"](a, b, chi, 10., tension))
    if finite:
        r["finite"] = drive["finite_response"](*f, r, volume=CELL*volume)
    return r


def study():
    rows = read()
    rows0 = [case(r, finite=r["name"] == "N2-35") for r in rows.values()]
    normal, fine, other = [[case(r, **params) for r in rows.values()] for params in
                           (dict(direction=90.), dict(fine=True), dict(alternate=True))]
    m = rows["N2-35"]
    changes = [case(m, **params) for params in (dict(diffusion=100.), dict(diffusion=1.e3),
               dict(diffusion=1.e5), dict(volume=2.), dict(y=1.e6), dict(direction=45.), dict(direction=180.),
               dict(tension=2.5e5), dict(fine=True, finite=True))]
    control = rows["N2-45"]
    base = anchor["case"](control, span=film["mean_span"](control["grids"][0]))
    main = rows0[0]
    zero = main["zero_pm_V"]
    score = dict(derivative=abs(zero) > 150.,
                 placement=abs(zero) >= 10*max(abs(x["zero_pm_V"]) for x in (rows0[1], rows0[-1])),
                 null=all(abs(r["zero_pm_V"]) < .01 for r in normal),
                 power=main["output_J_m3"] > 100. and main["min_tension_kPa"] > 0,
                 weaker=main["output_J_m3"] < base["output_J_m3"], sign=other[0]["zero_pm_V"]*zero > 0.)
    return ev["report"]("planar", ["PLANAR_FORECAST.md", "planar_terminals.json", "planar_identities.json",
                                  "anchor.json"], Q34=dict(score=score, cases=rows0, normal=normal, fine=fine,
                                                          alternate=other, sensitivity=changes, reference=base))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "planar.json"))

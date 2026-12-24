"""Q67. Close the equilibrium population, field, Hertz contact, load and mounting on one static path."""
from pathlib import Path
import runpy
import sys

import numpy as np
from scipy.optimize import brentq

ev = runpy.run_path(str(Path(__file__).resolve().with_name("evaluate.py")))
d, app = (ev["model"](k) for k in ("domains", "ordinary"))
check, net, z, load = (d[k] for k in ("check", "net", "SERIES", "load"))
P, K, S, KP, KL, L, GAP, H, V = (app[k] for k in
    ("PRE", "RETURN", "SERIES", "KP", "KL", "LENGTH", "GAP", "H", "VOLUME"))
AREA = V/L


def reaction(travel):
    """Invert the bare Hertz contact even through first touch. Travel includes the series extension."""
    a, b = 1.+KP/S, 1.+(KP+KL)/S
    over = travel-a*GAP
    if over <= 0.:
        return KP*travel/a, KP/a, 0.
    def y(delta):
        return (5./KL)*(delta/.00025)**1.5
    delta = brentq(lambda x: a*x+b*y(x)-over, 0., over, xtol=1.e-17)
    slope = 1.5*y(delta)/delta
    force = KP*(GAP+delta+y(delta))+KL*y(delta)
    derivative = (KP+(KP+KL)*slope)/(a+b*slope)
    check(abs(travel-GAP-delta-y(delta)-force/S) < 1.e-11 and derivative > 0., "contact inversion failed")
    return force, derivative, y(delta)


def state(law, n, dipole, order, start, mount, u):
    g, field = start
    for _ in range(15):
        row = d["average"](law, n, g, field, order, dipole)
        if mount is None:
            f, df, y, travel = 0., 0., 0., 0.
        else:
            travel = (g-mount)*L
            f, df, y = reaction(travel)
            df = df*L/AREA+K
        a = row["stress"]+P+f/AREA+K*travel/L
        b = field+z*row["D"]-u
        err = max(abs(a), abs(b))
        check(row["eps"] > 0. and row["stack_M"]+df > 0., "unstable equilibrium point")
        if err < 1.e-5:
            return dict(gamma=g, field_MVm=field*1.e-6, u_MVm=u*1.e-6, charge=row["D"], x=row["x"], z=row["z"],
                        tangent_MPa=(row["stack_M"]+df)*1.e-6, compliance=row["stack_eps"]/d["EPS"],
                        force_N=f, receiver_mm=y*1000., travel_mm=travel*1000., residual=err)
        jac = [[row["M"]+df, -row["e"]], [z*row["e"], 1.+z*row["eps"]]]
        dg, de = np.linalg.solve(jac, [-a, -b])
        g, field = g+dg, field+de
    raise ValueError("no locally resolved equilibrium")


def path(law, n, dipole, voltage, order, steps):
    check(law in d["LAWS"] and 0. < voltage <= 50. and type(steps) is int and 1 <= steps <= 24,
          "unregistered material or drive")
    row = state(law, n, dipole, order, (-.02, 0.), None, 0.)
    mounted = row["gamma"]
    rows = [row]
    for u in np.linspace(0., voltage/H, steps+1)[1:]:
        start = (row["gamma"], row["field_MVm"]*1.e6)
        row = state(law, n, dipole, order, start, mounted, u)
        rows.append(row)
    return rows


def deterministic():
    spec = net["specimen"](net["source"]()[.32], 1.5, d_nm=5.)
    mount = net["state"](**spec, stress=P, applied=0.)["shear"]
    def error(increment):
        f = reaction(increment*L)[0]
        return increment+mount-net["state"](**spec, stress=P+K*increment+f/AREA, applied=50./H)["shear"]
    travel = brentq(error, 0., .12, xtol=1.e-13)
    f, _, y = reaction(travel*L)
    check(abs(app["force_point"](y)["required_N"]-f) < 1.e-8, "deterministic contact mismatch")
    return dict(mount=mount, increment=travel, mm=y*1000., force_N=f)


def study():
    groups = {}
    axial = load("dipoles.json")["Q32"]["rows"][0]["axial_D"]
    firm = load("match.json")["Q59"]["soft_firm_V"][1]
    variants = [("reference", "polar", 11.8, 50.), ("sector", "sector", 11.8, 50.),
                ("matched", "polar", 11.8, firm), ("axial", "polar", axial, 50.)]
    for name, law, moment, volt in variants:
        rows = []
        for n in d["SIZES"]:
            coarse = path(law, n, moment, volt, 64, 6)
            fine = path(law, n, moment, volt, 128, 12)
            error = max(abs(a["receiver_mm"]-b["receiver_mm"]) for a, b in zip(coarse, fine[::2], strict=True))
            check(error < .002 and min(r["tangent_MPa"] for r in fine) > 0., "stroke or stability unresolved")
            rows.append(dict(N=n, error_mm=error, mm=fine[-1]["receiver_mm"], path=fine))
        first = next((r["N"] for r in rows if r["mm"] >= 1.5), None)
        groups[name] = dict(moment=moment, voltage=volt, law=law, first=first, cases=rows)
    ref, sector, match, other = groups.values()
    limit = deterministic()
    score = dict(single=max(g["cases"][0]["mm"] for g in groups.values()) < 1.5,
                 threshold=ref["first"] in (8, 16, 32),
                 smaller=ref["first"] is not None and match["first"] is not None and match["first"] > ref["first"],
                 quantum=other["first"] is not None and other["first"] <= 128,
                 sector=sector["cases"][2]["mm"]-ref["cases"][2]["mm"] >= .15,
                 limit=abs(ref["cases"][-1]["mm"]-limit["mm"]) < .05)
    return ev["report"]("domain_pad", ["DOMAIN_FORECAST.md", "domains.json", "dipoles.json", "coupled.json",
                                       "match.json", "ordinary.json", "zero.json", "inventory.json"],
                        Q67=dict(score=score, deterministic=limit, groups=groups))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "domain_pad.json"))

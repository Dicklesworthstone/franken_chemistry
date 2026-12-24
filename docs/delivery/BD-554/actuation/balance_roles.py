"""Q93. Combine a prolate role and a moving-support J3 role at equal local field and shear."""
from fractions import Fraction
from pathlib import Path
import runpy
import sys

import numpy as np

ev = runpy.run_path(str(Path(__file__).resolve().with_name("evaluate.py")))
pair, support = (ev["model"](name) for name in ("pair", "support"))
check, mat, EPS, Z = (pair[k] for k in ("check", "base", "EPS", "Z"))
load, mean, field, charge = (support[k] for k in ("load", "mean", "FIELD", "CHARGE"))


def pendant(axis):
    p = mat["sites"]*axis*charge
    m = mat["A"]-mat["B"]**2/mat["C"]
    e = mat["B"]*p/mat["C"]
    dielectric = 3.*EPS+p*p/mat["C"]
    check(m > 0. and p > 0., "unresolved prolate region")
    return np.array([m, e, dielectric, p])


def supported(grid, density, moments, index, ratio):
    u, d, target, _ = support["system"](grid)
    spring = 3.*support["p"]["RT"]*ratio/100./4.184
    y, work = support["solve"](u, d, target, spring)
    control, shear = support["measure"](y, work, moments, density)
    j = 11+2*index
    p = density*charge*moments[index]
    e = density*charge*mean(y[j:j+2, :2])
    dielectric = 3.*EPS+density*charge*field*1.e-6*mean(y[j:j+2, j-5:j-3])
    m = mean(work[:2, :2])*density*4184.
    check(p > 0. and dielectric >= 3.*EPS and m > 0.
          and abs(shear[("mmff","alternate")[index]]["e_mC_m2"]-1.e3*e) < .0001, "support response failed")
    return np.array([m, e, dielectric, p]), control["rms_rad"]


def combine(first, second, fraction, sign=-1.):
    check(0. <= fraction <= 1. and sign in (-1., 0., 1.), "invalid parallel region comparison")
    m, e, eps, p = (1.-fraction)*first+fraction*second*np.array([1., sign, 1., sign])
    scale = (1.-fraction)*first[3]+fraction*second[3]
    check(scale > 0. and eps > 0. and m > 0., "nonpositive reference")
    factor = 1./(1.+Z*eps)
    rail = e*factor
    mech = m+Z*factor*e*e
    # Independent unit strain and field tests across the passive layers.
    def force(gamma, u):
        active = (u-Z*gamma*e)/(1.+Z*eps)
        return m*gamma-active*e, eps*active+e*gamma
    g, direct = force(1., 0.)
    converse, cap = force(0., 1.)
    check(abs(g-mech) < 1.e-7 and abs(direct+converse) < 1.e-10 and abs(cap-eps*factor) < 1.e-20,
          "reciprocity or series boundary failed")
    return dict(f=fraction, rest_mC_m2=p*1.e3, imbalance=abs(p)/scale,
                active_e=e*1.e3, rail_e=rail*1.e3, active_M=m*1.e-6, rail_M=mech*1.e-6,
                relative=eps/EPS, rail_relative=eps*factor/EPS, rail_pm_V=rail*1.e12/mech)


def study():
    density = 1200./(float(Fraction(ev["model"]("junction")["read"]()["J3"]["mass"]["hi"]))*1.e-3)
    grid = load("support_scan.json")["rows"]
    pins = load("pins.json")["rows"]
    control = load("support.json")["Q64"]
    records = []
    fixed = None
    for src, old in zip(grid, control["rows"], strict=True):
        seed = src["seed"]
        def axis(name):
            return next(r["axial_eA"] for r in pins if r["name"] == name and r["seed"] == seed)
        for i, name in enumerate(("mmff", "alternate")):
            a = pendant(axis("RFM-5")[i])
            for ratio, item in zip(support["SCALES"], old["cases"], strict=True):
                b, rms = supported(src["grid"][-1], density, axis("J3"), i, ratio)
                check(old["seed"] == seed and abs(b[1]*1.e3*control["junction_mol_m3"]/density-
                      item[name]["e_mC_m2"]) < 1.e-7, "different molecular comparison")
                f = a[3]/(a[3]+b[3])
                if fixed is None:
                    fixed = f
                result = combine(a, b, f)
                check(abs(result["rest_mC_m2"]) < 1.e-10, "uncancelled matching moment")
                records.append(dict(seed=seed, charge=name, ratio=ratio, rms=rms, balanced=result,
                                    fixed=combine(a, b, fixed), same=combine(a, b, f, 1.),
                                    inactive=combine(a, b, f, 0.), first=a.tolist(), second=b.tolist()))
    balanced = [r["balanced"] for r in records]
    score = dict(fraction=all(.3 <= b["f"] <= .65 for b in balanced),
                 mismatch=max(r["fixed"]["imbalance"] for r in records) > .05,
                 reversal=all(abs(r["balanced"]["rail_e"]) > abs(r["same"]["rail_e"]) for r in records),
                 response=max(abs(b["rail_e"]) for b in balanced) > 10.,
                 simultaneous=not any(r["rms"] <= .3 and abs(r["balanced"]["rail_e"]) >= 10. and
                                      abs(r["balanced"]["rail_pm_V"]) >= 5000. for r in records),
                 series=any(abs(r["balanced"]["rail_e"]/r["balanced"]["active_e"]) < .9
                            for r in records if r["ratio"] == 1.))
    return ev["report"]("balance-roles", ["TWIN_FORECAST.md", "support.json", "support_scan.json", "pins.json",
                                         "junctions.json", "junction_identities.json", "pair.json",
                                         "coupled.json", "inventory.json"],
                        Q93=dict(score=score, fixed=fixed, density=density, cases=records))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "balance_roles.json"))

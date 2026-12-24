"""Q36–37. Start in-plane. Count shear, series layers, interlayer field and actual cyclic loss."""
from math import ceil
from pathlib import Path
import runpy
import sys

ev = runpy.run_path(str(Path(__file__).resolve().with_name("evaluate.py")))
pad = ev["model"]("pad")
p, check = pad["p"], pad["check"]
EPS, PRE, AMP = (p[k] for k in ("EPS", "PRE", "AMP"))
T = .1
THICKNESS = 5.e-6


def geometry(height_mm, volume_cm3, d_nm, metal_nm=100.):
    """Active volume unchanged. Round up the number of actual mechanical plates."""
    check(height_mm > 0 and volume_cm3 > 0 and 0 <= d_nm <= 100 and 0 <= metal_nm <= 1000,
          "bad stack dimensions")
    count = ceil(height_mm*.001/THICKNESS)
    area = volume_cm3*1.e-6/(count*THICKNESS)
    return dict(layers=count, layer_area_mm2=area*1.e6, dielectric_area_m2=count*area,
                metal_nm=metal_nm, total_height_mm=count*THICKNESS*1000.+(2*count*d_nm+(count+1)*metal_nm)*1.e-6,
                all_layers_yield_9999=.9999**count, per_layer_for_90pct=.9**(1./count))


def endpoint(mat, d_nm, shear):
    y = mat["Y_MPa"]*1.e6/(3 if shear else 1)
    polar = mat["P_C_m2"]
    r = p["endpoint"](d_nm, polar=polar, name="shear" if shear else "axial", modulus=y, shear=shear)
    low, high = r["low"], r["high"]
    max_d = max(abs(x["D_C_m2"]) for x in (low, high))
    ratio = p["series"](d_nm)
    # Electrical polarity alternates across adjacent plates. At facing direction a = -1,
    # stress is the same but the field sign is exchanged.
    a, b = [p["tilted"](polar, ratio, sign*AMP, PRE, shear=shear)["strain"] for sign in (1., -1.)]
    mismatch = .5*(high["strain"]+b)-.5*(low["strain"]+a)
    task = r["rating"]["pad"]
    return dict(mode=r["name"], d_nm=d_nm, P_C_m2=polar, elastic_MPa=y/1.e6, free=r["signed_free"],
                low=low, high=high, max_interlayer_MVm=max_d/(3.*EPS*1.e6) if d_nm else None,
                mismatch_change=mismatch, pad=task,
                stack=geometry(task["best_length_mm"], task["min_cm3"], d_nm) if shear else None)


def floor(theta_span, net_angle, viscosity, volume=pad["VOLUME"], period=T):
    """Cauchy–Schwarz, charging only unavoidable angular excursion including open cycles."""
    check(0 <= abs(net_angle) <= theta_span+1.e-12 and min(viscosity, volume, period) > 0, "invalid excursion")
    return viscosity*volume*(2.*theta_span-abs(net_angle))**2/period


def dynamic(mat, d_nm=0., length=50., tau=5., adhesion=0., polar=None, fine=False):
    r = pad["simulate"](modulus=mat["Y_MPa"]*1.e6/3., shear=True,
                        polar=mat["P_C_m2"] if polar is None else polar, d_nm=d_nm, length_mm=length,
                        tau_ms=tau, surface=(adhesion, adhesion), fine=fine)
    last = r["cycles"][-1]
    cost = floor(last["angle_pp_rad"], last["angle_net_rad"], p["K"]*tau*.001)
    check(cost*1.e3 <= last["angular_mJ"]+.00001 and last["strain_pp"] <= .2*last["angle_pp_rad"]+1.e-10,
          "angular floor or shear slope violated")
    return dict(**r, stack=geometry(length, 5., d_nm), last_mm=last["peak_mm"],
                clears=all(c["exits_range_ms"] for c in r["cycles"][1:]),
                angular_floor_mJ=cost*1000, heat_W=last["angular_mJ"]*.01)


def study():
    mat = ev["replay"]["envelope"]("coupled.json")["Q33"]["best"]
    ss, aa = ([endpoint(mat, d, s) for d in (0., 5., 20., 50.)] for s in (True, False))
    a, b = ss[:2]
    ratio = aa[1]["max_interlayer_MVm"]/b["max_interlayer_MVm"]
    scored = dict(field=ratio > 4., travel=b["pad"]["fixed_peak_mm"] > 2*aa[1]["pad"]["fixed_peak_mm"],
                  penalty=ss[-1]["pad"]["fixed_peak_mm"] >= .6*a["pad"]["fixed_peak_mm"],
                  layers=a["stack"]["layers"] > 5000, cancels=abs(a["mismatch_change"]) < .01*a["free"])
    params = (dict(), dict(d_nm=50.), dict(adhesion=.5), dict(polar=0.), dict(d_nm=5.), dict(d_nm=20.),
              dict(length=25.), dict(length=35.), dict(tau=1.), dict(tau=20.))
    rows = [dynamic(mat, **kw) for kw in params]
    fine = [dynamic(mat, fine=True, **kw) for kw in params[:3]]
    for coarse, ref in zip(rows[:3], fine, strict=True):
        check(coarse["clears"] == ref["clears"] and abs(coarse["last_mm"]-ref["last_mm"]) < .0001
              and abs(coarse["heat_W"]-ref["heat_W"]) < .0001, "refinement changed outcome")
    base, layer, sticky, blank = rows[:4]
    score = dict(pad=base["last_mm"] > 1.5 and base["clears"], loss=base["heat_W"] > 1.,
                 films=layer["last_mm"] < .9*base["last_mm"], skin=not sticky["clears"],
                 apolar=blank["last_mm"] < .01)
    return ev["report"]("shear", ["SHEAR_FORECAST.md", "coupled.json"],
                        Q36=dict(score=scored, shear=ss, axial=aa, interlayer_ratio=ratio),
                        Q37=dict(score=score, cases=rows, fine=fine))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "shear.json"))

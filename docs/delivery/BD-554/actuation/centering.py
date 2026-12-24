"""Conditional motion of a stack with a mounting offset. MPa, MV/m, micrometres at the electrode."""
from functools import lru_cache
from pathlib import Path
import runpy

import numpy as np
from scipy.interpolate import CubicHermiteSpline

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
sp = ev["model"]("strain_path")
st, cr, check, SLIP, ps = (sp[t] for t in ("st", "cr", "check", "SLIP", "ps"))
reg, pv = st["reg"], st["pv"]
fr = pv["fr"]
H, Z, PRE, STEP = (reg[k] for k in ("H", "Z", "PRESSURE", "STEP"))
app = fr["ex"]["app"]
L0 = app["L"]
STROKE = STEP*L0
K = app["K"]*app["AREA"]/L0
INPUTS = [*sp["INPUTS"], "strain_path.json", "CENTER_FORECAST.md"]


def materials():
    item = cr["fill"]["selected"]()
    root = st["build"](item)
    units = reg["roll"](item["tensor"], np.arctan2(*root["rotation"][:, 0][::-1]))
    values = []
    for row in cr["load"]("strain_path.json")["Q174"]["rows"]:
        if row["law"] != "buffered":
            continue
        cases = row["fine"]
        q = np.array([.5*np.log1p(t["gamma"]**2) for t in cases])
        slope = np.array([t["weighted_T"] for t in cases])
        curvature = np.array([t["weighted_C"] for t in cases])
        fit = CubicHermiteSpline(q, slope-slope[0], curvature, extrapolate=False)
        values.append(dict(code=row["code"], model=row["model"], unit=units[sp["MODELS"].index(row["model"])],
                           case=root["case"], T=slope[0], fit=fit, integral=fit.antiderivative()))
    check(len(values) == 4, "incomplete buffered data")
    return values


def refined():
    """Check interpolated stresses against eight new exact, uniform, relaxed solutions."""
    pr = sp["pr"]
    item = cr["fill"]["selected"]()
    root = st["build"](item)
    weight = .5*root["case"]["v"]*ps["KTA"]/root["body"]["volume"]
    exact = [t for t in cr["load"]("neighborhood.json")["Q168"]["rows"]
             if t["code"].startswith("A") and t["law"] == "buffered"]
    results = []
    for law, t in zip(materials(), exact, strict=True):
        check(t["code"] == law["code"] and t["model"] == law["model"], "mismatched controls")
        strip = st["array"](root, law["code"])
        i = sp["MODELS"].index(t["model"])
        pose = np.array(t["fine"]["turn"]), np.array(t["fine"]["translation"])
        def factory(q, unit=strip, choice=i):
            return pr["system"](item, root, unit, "buffered", choice, pr["SIZES"][1], q)
        for g in (.02, .05):
            q = .5*np.log1p(g*g)
            pt = sp["jet"](factory, pose, q)
            calculated = (weight*pt["slope"]-law["T"])*g/(1.+g*g)
            fitted = float(law["fit"](q))*g/(1.+g*g)
            results.append(dict(code=law["code"], model=t["model"], gamma=g, extra_kPa=calculated*1000.,
                                fit_kPa=fitted*1000., error_kPa=abs(calculated-fitted)*1000.))
    return results


def energy(law, slip, g, residual=0., axial=True):
    check(np.max(abs(g)) <= .100000000001 and slip >= 0., "shear beyond relaxed interpolation")
    g = np.asarray(g)
    q = .5*np.log1p(g*g)
    slope = law["fit"](q)+residual
    curvature = law["fit"](q, 1)
    u = law["integral"](q)+residual*q
    a, b = g/(1.+g*g), (1.-g*g)/(1.+g*g)**2
    setup = law["case"] if axial else dict(law["case"], B=0.)
    y, s, h = pv["mechanics"](g, setup, slip)
    return y+u, s+slope*a, h+curvature*a*a+slope*b


def mount_pressure(law, slip, g, residual=0., axial=True):
    (p, dp, _), (c, dc, _), _ = reg["material"](law["unit"], g, law["case"]["phi"])
    e = -Z*p/(1.+Z*c)
    return PRE+energy(law, slip, g, residual, axial)[1]-dp*e-.5*dc*e**2


def mount(law, slip, b, residual=0., axial=True):
    """Vectorized zero-rail force balance for the actual preloaded spring."""
    b, residual = np.broadcast_arrays(b, residual)
    left, right = np.full(b.shape, -.1), np.zeros(b.shape)
    check(np.min(mount_pressure(law, slip, right, residual, axial)-b) >= -1.e-10
          and np.max(mount_pressure(law, slip, left, residual, axial)-b) < 0., "unbracketed preload")
    for _ in range(44):
        mid = .5*(left+right)
        low = mount_pressure(law, slip, mid, residual, axial) < b
        left = np.where(low, mid, left)
        right = np.where(low, right, mid)
    return .5*(left+right)


@lru_cache(maxsize=16)
def fixture(n):
    check(8 <= n <= 8192, "bad path size")
    distance = np.linspace(0., STROKE, n+1)
    force, slope, travel = np.array([app["reaction"](x) for x in distance]).T
    check(abs(travel[-1]-.0015) < 1.e-10, "target changed")
    return distance, force, slope, travel


def path(law, slip, volume, length, bias, residual=0., n=64, axial=True, start=None):
    """Length in metres, active volume in m³, bias and residual in MPa. Last dimension is time order."""
    check(volume > 0. and length > 0., "nonpositive assembly")
    area = volume/length
    d, force, slope, travel = fixture(n)
    if start is None:
        start = mount(law, slip, bias, residual, axial)
    g = np.asarray(start)[..., None]+d/length
    stored, stress, mechanical = energy(law, slip, g, np.asarray(residual)[..., None], axial)
    (p, dp, ddp), (cap, dc, ddc), normal = reg["material"](law["unit"], g, law["case"]["phi"])
    need = stress+PRE-np.asarray(bias)[..., None]+(K*d+force)*1.e-6/area
    disc = dp*dp+2.*dc*need
    check(np.min(disc) > 0. and np.min(dp) > 0., "unreachable stroke")
    field = 2.*need/(dp+np.sqrt(disc))
    disp = p+cap*field
    v = H*(field+Z*disp)
    tangent = mechanical-ddp*field-.5*ddc*field**2+Z*(dp+dc*field)**2/(1.+Z*cap)
    total = tangent+(K+slope)*(1.e-6*length/area)
    local = np.max(np.hypot(reg["lateral"](normal, field), field), axis=0)
    # The largest singular value of the two-by-two displacement gradient.
    # Compute by hand for large grids, with a full SVD as an independent test.
    case = law["case"]
    z = pv["distortion"](g, True)
    norm = np.sum(z*z, axis=(-2, -1))
    determinant = z[..., 0, 0]*z[..., 1, 1]-z[..., 1, 0]*z[..., 0, 1]
    disk = case["r"]/case["h"]*np.sqrt(.5*(norm+np.sqrt(np.maximum(norm*norm-4.*determinant**2, 0.))))
    check(np.max(abs(v[..., 0])) < 1.e-6 and np.max(abs(need-dp*field-.5*dc*field**2)) < 1.e-8
          and np.min(cap) > 0. and np.min(disk) >= 0., "force, capacitance or voltage imbalance")
    maximum, minimum = lambda a: np.max(a, axis=-1), lambda a: np.min(a, axis=-1)
    stable = (minimum(total) > 0.) & (tangent[..., 0] > 0.) & (minimum(np.diff(v, axis=-1)) > 0.)
    motion = (stable & (maximum(abs(g)) <= .10) & (STROKE/length <= .05) & (minimum(v) >= -1.e-6)
              & (maximum(disk) <= .20) & (maximum(disk)*case["Gp"] <= 100.))
    limits = motion & (maximum(v) <= 50.) & (maximum(local) <= 10.)
    unit_energy = stored+.5*(cap*field**2+Z*disp**2)
    return dict(voltage=maximum(v), peak=maximum(local), stable=stable, structural=motion, allowed=limits,
                surface=maximum(disk), g=g, field=field, terminal=v, D=disp, internal=unit_energy,
                stability=minimum(total), min_tangent=minimum(tangent))


def work(law, slip, volume, length, bias, n):
    t = path(law, slip, volume, length, bias, n=n)
    g, v, d = t["g"], t["terminal"], t["D"]
    area = volume/length
    distance, force, _, y = fixture(n)
    q = .5*np.log1p(g*g)
    s = 1.e9*volume
    counter = -law["T"]*q*s
    stored = s*t["internal"]
    spring = .5*K*(distance-bias*1.e6*area/K)**2*1000.
    pressure = 1.e9*PRE*distance*area
    pad = distance-force/app["S"]
    delta = np.maximum(0., pad-y-app["GAP"])
    receiver = .5*app["KL"]*y*y*1000.
    contact = 1000.*(.5*app["KP"]*pad**2+.4*delta*app["KL"]*y+.5*force**2/app["S"])+receiver
    electrical = s*np.trapezoid(v,d)/H
    change = lambda x: x[-1]-x[0]
    mechanical = pressure[-1]+change(spring)+contact[-1]
    return dict(electrical=electrical, spring_start=spring[0], spring_end=spring[-1],
                released=-change(spring), preload=pressure[-1], receiver=receiver[-1], contact_total=contact[-1],
                layer_change=change(stored), counterterm=change(counter), counter_range=np.ptp(counter),
                residual=electrical-change(stored)-mechanical)

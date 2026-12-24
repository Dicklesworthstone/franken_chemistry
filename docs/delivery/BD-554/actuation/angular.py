"""Q7. Overdamped equilibrium-preserving angular diffusion on relaxed energy profiles.

The coordinate, bare drag, marker, gates and tilt are hypotheses. The supplied MMFF
profiles are used as potentials, never free energies measured in a solid.
"""
from math import isfinite, pi
from pathlib import Path
import runpy

import numpy as np
from scipy.interpolate import PchipInterpolator
from scipy.special import exprel, rel_entr, softmax

HERE = Path(__file__).resolve().parent
pickup = runpy.run_path(str(HERE / "pickup.py"))
switch = runpy.run_path(str(HERE / "switching.py"))
KT, CELL, D, NA = (pickup[k] for k in ("KT", "CELL", "D", "NA"))
check = switch["check"]


def event_kernel(u, dphi, diffusion, closed):
    """Exponentially fitted face flux with reversible nearest-neighbor rates."""
    eq = softmax(-u)
    rows = np.arange(len(u) if closed else len(u)-1)
    cols = (rows+1) % len(u)
    event = np.zeros((len(u), len(u)))
    jump = u[cols] - u[rows]
    event[rows, cols] = 1/exprel(jump)
    event[cols, rows] = 1/exprel(-jump)
    rate = 1.01 * event.sum(axis=1).max()
    event /= rate
    np.fill_diagonal(event, 1-event.sum(axis=1))
    flux = eq[:, None]*event
    check(abs(flux - flux.T).max() < 1.e-12, "angular detailed balance failed")
    return eq, event, rate*diffusion/dphi**2


def step(u, dphi, dt, diffusion, closed):
    eq, event, rate = event_kernel(u, dphi, diffusion, closed)
    transition = switch["propagate"](event, dt*rate)
    check(abs(eq @ transition - eq).max() < 1.e-9, "stationary law changed")
    return eq, transition


def profile_grid(row, restricted, count, angle, alternate, bias_kT, interpolant):
    check(isinstance(count, int) and count % 4 == 0 and 24 <= count <= 480, "invalid angular grid")
    check(isfinite(angle) and isfinite(bias_kT), "invalid geometry")
    dphi = 2*pi/count
    n = count//2 if restricted else count
    phi = (np.arange(n) - n/2 + .5) * dphi
    theta = phi + np.deg2rad(angle)
    samples = pickup["profile"](row)["relaxed_kJ_mol"]
    grid = np.arange(0., 181., 15.)
    degrees = np.abs(np.rad2deg(phi))
    if interpolant == "cubic":
        potential = PchipInterpolator(grid, samples)(degrees)
    elif interpolant == "linear":
        potential = np.interp(degrees, grid, samples)
    else:
        raise ValueError("unknown angular interpolation")
    u = potential * (1000/NA/KT) - bias_kT*np.cos(phi)
    strain = row["radius_A"] / pickup["LENGTH_A"] * np.cos(theta)
    moment = D*row["alternate_D" if alternate else "radial_D"]*np.sin(theta)
    return dphi, u, strain, moment


def cycle(row, *, restricted, count=120, angle=45., diffusion=1.e4, stress=20000., hz=10.,
          modulus=15.e6, alternate=False, bias_kT=0., interpolant="cubic"):
    check(all(isfinite(v) for v in (diffusion, stress, hz, modulus)) and
          diffusion > 0 and stress >= 0 and hz > 0 and modulus > 0, "invalid rate, stress or modulus")
    dphi, u, strain, moment = profile_grid(row, restricted, count, angle, alternate, bias_kT, interpolant)
    lo, down = step(u + 10.e6*moment/KT, dphi, .5/hz, diffusion, not restricted)
    hi, up = step(u + (stress*CELL*strain-20.e6*moment)/KT, dphi, .5/hz, diffusion, not restricted)
    before, after = switch["periodic"](up, down)
    delta = after - before
    static = float((hi-lo) @ strain)
    swing = float(delta @ strain)
    input_density = float(30.e6*(delta @ moment)/CELL)
    transformation = stress*swing
    penalty = stress**2/modulus

    def kl(p, q):
        return float(rel_entr(np.maximum(p, 0.), q).sum())
    loss = (kl(before, hi)-kl(after, hi)+kl(after, lo)-kl(before, lo))*KT/CELL
    check(loss > -1.e-5 and abs(input_density-transformation-loss) < 1.e-4, "angular energy imbalance")
    # Unbiased derivative, including the covariance cancellation across available wells.
    w = softmax(-u)
    slope = float((strain - w@strain) @ (w*(moment-w@moment))/KT)
    return dict(name=row["name"], half=restricted, angle_deg=angle, bins_per_turn=count, hz=hz,
                diffusion_rad2_s=diffusion, stress_kPa=stress/1000, Y_MPa=modulus/1.e6, alternate=alternate,
                interpolant=interpolant, bias_kT=bias_kT, static=static, periodic=swing,
                first=float((lo@up-lo) @ strain), slope_pm_V=slope*1.e12,
                input_J_m3=input_density, angular_heat_J_m3=loss, mechanical_J_m3=transformation,
                engagement_J_m3=penalty, delivered_J_m3=transformation-penalty)


def study(data):
    rows = {r["name"]: r for r in data["records"]}
    d, a, m = "2,3-CN", "N2-2,3-CN", "3-CN"
    base = {(k, half): cycle(rows[k], restricted=half)
            for k in [d, a, m, "3-CN-5-NH2", "N2-3-CN", "4-CN"] for half in (False, True)}
    d0, a0, ag, mg = base[d, False], base[a, False], base[a, True], base[m, True]
    score = dict(crowded=d0["static"] > 0 and d0["periodic"] < .1*d0["static"],
                 mobile=ag["static"] > 0 and ag["periodic"] > .9*ag["static"],
                 gate_gain=ag["delivered_J_m3"]-a0["delivered_J_m3"] > 20.,
                 gate_beats_meta=ag["delivered_J_m3"] > max(0., mg["delivered_J_m3"]))
    sensitivities = [
        cycle(rows[k], restricted=half, **case)
        for k, half in ((d, False), (a, False), (a, True), (m, True))
        for case in ({"count": 60}, {"count": 240}, {"interpolant": "linear"}, {"alternate": True},
                     {"diffusion": 1.e2}, {"diffusion": 1.e6}, {"angle": -45.}, {"stress": 0.})
    ]
    soft = [cycle(rows[a], restricted=False, bias_kT=b) for b in (.5, 1., 2., 3., 4., 6.)]
    return dict(cases=list(base.values()), score=score, sensitivity=sensitivities, soft_bias=soft)

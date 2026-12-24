"""Q58. The ordinary nonlinear dielectric on the same two bodies, contact and active volume."""
from math import cos, pi, sin
from pathlib import Path
import runpy
import sys

import numpy as np
from scipy.integrate import solve_ivp

ev = runpy.run_path(str(Path(__file__).resolve().with_name("evaluate.py")))
model = ev["model"]("ordinary")
zero, pad, check, gap, volume, length, h = (model[k] for k in ("zero", "pad", "check", "GAP", "VOLUME", "LENGTH", "H"))
kp, kl, series, ml, bl = (pad[k] for k in ("KP", "KL", "SERIES", "ML", "BL"))
skin = zero["skin"]
surface = pad["contact"]["surface"]
area = volume/length
load = ev["replay"]["envelope"]
tau, damping, impact = .005, 2., 80.
body = zero["pkg"]["geometry"](45., 4.2)["effective_pad_kg"]


def command(slot, time, limit, root, soft=.75):
    """Local time from 0 to 60 ms in a powered segment, signed derivative from that side."""
    check(0 <= slot < 6 and -1.e-10 <= time <= .06000001 and 0. < limit <= 6.e7, "outside drive")
    f = pi/.06
    check(0. < soft < 1., "out of range soft ratio")
    a = soft if slot % 2 == 0 else 1.
    shape = a*sin(f*time)
    slope = a*f*cos(f*time)
    if root:
        return limit*shape, limit*slope
    return limit*shape*shape, 2.*limit*shape*slope


def solve(c, limit, root, branch, law, fraction, fine=False, *, plot=False, port=False, soft=.75):
    check(law in zero["graded"]["laws"] and 0. <= fraction <= 1. and 0. <= branch <= .5
          and type(root) is bool, "unknown waveform, relaxation or cover")
    w, opening = (q*1.e-6*fraction for q in zero["graded"]["laws"][law])
    width = 20.e-6
    reach = width if w+opening else 0.
    yv = 3.*c["G"]*branch
    eps = c["eps"]
    pressure, tangent = model["pressure"], model["tangent"]
    n = 10000 if fine else 5000
    ts = np.linspace(0., .8, 8*n+1)
    output = np.empty((13, len(ts)))
    output[:, 0] = 0.
    field = np.zeros(len(ts))

    def hit(t, state):
        return state[0]-state[2]-gap

    def edge(t, state):
        return hit(t, state)+width

    enters, leaves, starts, exits = [], [], [], []

    def dynamics(state, e, slope):
        x, u, y, v, s, a = state[:6]
        lam = c["stretch"]-s
        secant = tangent(c, lam, e)
        check(abs(s) < .25 and lam > 0. and secant > 0., "unsupported instability or excessive strain")
        da = (s-a)/tau
        force = area*(pressure(c, lam, s, e)-yv*(s-a))
        # Differentiate F = series*(L*s-x), then check the undifferentiated equation at every sample.
        ds = (series*u+area*(2.*eps*e*slope/lam**3+yv*da))/(series*length+area*(secant+yv))
        p = volume*e*eps*(slope/lam**2+2.*e*ds/lam**3)
        delta, vel = x-y-gap, u-v
        r, _, loss = surface(delta, vel, w, opening, width)
        extra = impact*max(vel, 0.)*r if delta > 0. else 0.
        r += extra
        return (u, (force-kp*x-damping*u-r)/body, v, (r-kl*y-bl*v)/ml, ds, da,
                yv*volume*da*da*tau, damping*u*u+bl*v*v, loss, extra*vel,
                max(p, 0.), max(-p, 0.), r*v)

    def storage(state):
        x, u, y, v, s, a = state[:6]
        interface = surface(x-y-gap, u-v, w, opening, width)[1]
        # Called only at slot edges with zero field.
        material = model["potential"](c, s, 0.)+.5*yv*(s-a)**2
        mechanical = .5*(body*u*u+ml*v*v+kp*x*x+kl*y*y+series*(length*s-x)**2)
        return volume*material+mechanical+interface

    for k in range(8):
        base = k*n
        ranges = [(base, base+n, False)] if k >= 6 else [
            (base, base+3*n//5, True), (base+3*n//5, base+n, False)]
        for left, right, active in ranges:
            def drive(t):
                return command(k, t-ts[base], limit, root, soft) if active else (0., 0.)
            sub = ts[left:right+1]
            sol = solve_ivp(lambda t, x: dynamics(x, *drive(t)), (sub[0], sub[-1]), output[:, left],
                            method="DOP853", events=(hit, edge), t_eval=sub, max_step=.0001 if fine else .0002,
                            rtol=1.e-10 if fine else 1.e-9, atol=1.e-13 if fine else 1.e-12)
            check(sol.success, "dielectric solution incomplete")
            output[:, left:right+1] = sol.y
            if active:
                field[left:right+1] = [drive(t)[0] for t in sub]
                field[left] = field[right] = 0.
            for j, (tin, tout) in enumerate(((enters, leaves), (starts, exits))):
                for t, row in zip(sol.t_events[j], sol.y_events[j], strict=True):
                    if t > sub[0]:
                        (tin if row[1] > row[3] else tout).append(t)
    x, u, y, v, s, a = output[:6]
    lam = c["stretch"]-s
    volts = field*h
    charge = volume/h*eps*field/lam**2
    f = area*(pressure(c, lam, s, field)-yv*(s-a))
    error = max(abs(f-series*(length*s-x)))
    check(error < 1.e-7, "series constraint drift")
    gaps = gap-x+y
    peak = 5.*(np.maximum(-gaps, 0.)/.00025)**1.5*(1.+impact*np.maximum(u-v, 0.))
    for threshold, n1, n2 in ((0., enters, leaves), (width, starts, exits)):
        check(np.count_nonzero(np.diff(gaps < threshold)) == len(n1)+len(n2), "missed event")

    def local(seq, k):
        return [1000*(t-ts[n*k]) for t in seq if ts[k*n] <= t < ts[(k+1)*n]]

    cycles = []
    for k in range(8):
        i, j = k*n, (k+1)*n
        sl = slice(i, j+1)
        relax, viscous, lost, comp, gross, returned, work = output[6:, j]-output[6:, i]
        gain = .5*(kl*(y[j]**2-y[i]**2)+ml*(v[j]**2-v[i]**2))
        stored = storage(output[:, j])-storage(output[:, i])
        residual = gross-returned-stored-relax-viscous-lost-comp
        increment = np.diff(charge[sl])
        loop = .5*(volts[sl][:-1]+volts[sl][1:])@increment
        check(abs(residual) < 1.e-8 and abs(loop-gross+returned) < 3.e-6
              and min(relax, viscous, lost, comp, gross, returned, work-gain) >= -1.e-9,
              "dielectric power closure or load passivity")
        cycles.append(dict(peak_mm=max(y[sl])*1000., peak_compression_N=max(peak[sl]),
                           enters_ms=local(enters, k), leaves_ms=local(leaves, k),
                           enters_range_ms=local(starts if reach else enters, k),
                           exits_range_ms=local(exits if reach else leaves, k),
                           min_gap_um=min(gaps[sl])*1.e6, max_gap_um=max(gaps[sl])*1.e6,
                           end_gap_um=gaps[j]*1.e6, end_um=y[j]*1.e6, end_m_s=v[j], peak_A=max(abs(increment))*n*10.,
                           span_mC=np.ptp(charge[sl])*1.e3, variation_mC=np.sum(abs(increment))*1.e3,
                           gross_mJ=gross*1.e3, returned_mJ=returned*1.e3, to_load_mJ=work*1.e3,
                           stored_mJ=stored*1.e3, angular_mJ=0., branch_mJ=relax*1.e3, opening_mJ=lost*1.e3,
                           compression_uJ=comp*1.e6, viscous_mJ=viscous*1.e3, balance_J=residual,
                           loop_error_J=loop-gross+returned))
    active = max(abs(field)*eps/(c["k"]*model["EPS"]*lam))*1.e-6
    summary = skin["inspect"](dict(cycles=cycles[:6], edge_um=reach*1.e6, peak_abs_field_MVm=active,
                                   interlayer_MVm=active*c["k"]/30.))
    if plot:
        cut = slice(3*n, 5*n+1, n//200)
        summary["plot"] = {k: z[cut].round(6).tolist() for k, z in
                           (("force_N", peak), ("load_mm", y*1.e3), ("volts", volts))}
    if port:
        rate = np.zeros_like(field)
        for k in range(6):
            i, j = k*n, k*n+3*n//5
            rate[i+1:j] = [command(k, t-ts[i], limit, root, soft)[1] for t in ts[i+1:j]]
        # Current at the precise cut is immaterial for power because V=0.
        ds = (series*u+area*(2.*eps*field*rate/lam**3+yv*(s-a)/tau))/(
            series*length+area*(tangent(c, lam, field)+yv))
        current = volume/h*eps*(rate/lam**2+2.*field*ds/lam**3)
        window = slice(n, 5*n+1)
        summary["port"] = dict(step=.1/n, volts=volts[window], q=charge[window], amps=current[window],
                               stretch=lam[window], dielectric=eps, eps_active=c["k"]*model["EPS"])
    for part, row in zip(summary["states"], cycles[1:5], strict=True):
        part["branch_mJ"] = row["branch_mJ"]
        part["heat_mJ"] = row["branch_mJ"]
    last = cycles[-1]
    idle = (all(r["min_gap_um"] > reach*1.e6 and not r["enters_ms"] and not r["enters_range_ms"] for r in cycles[6:])
            and skin["radius"](last["end_um"], last["end_m_s"]) <= 10.)
    return dict(**summary, k=c["k"], root=root, branch=branch, law=law, fraction=fraction, fine=fine,
                rated_rail_V=h*limit, reference_MVm=limit*1.e-6, max_incremental_strain=max(s),
                min_tangent_kPa=min(tangent(c, lam, field))*.001, force_error_N=error,
                max_balance_J=max(abs(r["balance_J"]) for r in cycles),
                max_loop_error_J=max(abs(r["loop_error_J"]) for r in cycles),
                branch_W=.0025*sum(x["branch_mJ"] for x in cycles[1:5]), idle=idle, last=cycles[5:])


def study():
    high = load("ordinary.json")["Q57"]["dynamic"]
    source = load("zero.json")["Q52"]["groups"]["reference"][2]
    groups, fine = {}, []
    settings = (("low", 3., 50., False, .3), ("low_root", 3., 50., True, .3),
                ("high", 3., high[0]["rail_V"], False, .3), ("high_root", 3., high[0]["rail_V"], True, .3),
                ("elastic", 3., high[0]["rail_V"], True, 0.), ("other", 8., high[1]["rail_V"], True, .3))
    for name, k, volts, root, relax in settings:
        cover = list(zero["pkg"]["PRIMARY"])
        if name == "high_root":
            cover.append(("B", 1.))
        group = groups[name] = []
        for law, fraction in cover:
            c = model["specimen"](k=k)
            args = c, volts/h, root, relax, law, fraction
            a = solve(*args)
            group.append(a)
            b = solve(*args, fine=True)
            skin["resolved"](a, b)
            check(a["idle"] == b["idle"] and abs(a["source95_W"]-b["source95_W"]) < .00001
                  and abs(a["load_W"]-b["load_W"]) < 2.e-8 and abs(a["branch_W"]-b["branch_W"]) < 1.e-7,
                  "unresolved ordinary dielectric")
            fine.append(dict(name=name, result=b))
    primary = groups["high_root"][:3]
    a, other = primary[0], groups["other"][0]
    score = dict(low=max(groups[k][0]["peak_mm"] for k in ("low", "low_root")) < .50,
                 soft=groups["high"][0]["states"][3]["peak_mm"] < .70,
                 levels=all(s["stroke"] for s in a["states"]),
                 strict=not all(q["strict"] for q in primary), idle=all(q["idle"] for q in primary),
                 match=abs(a["source95_W"]/other["source95_W"]-1.) < .005 and
                 all(abs(s["peak_mm"]/t["peak_mm"]-1.) < .005 for s, t in zip(a["states"], other["states"], strict=True)),
                 cost=primary[2]["source95_W"] < .5*source["source95_W"])
    return ev["report"]("ordinary_pad", ["ORDINARY_FORECAST.md", "ordinary.json", "zero.json"],
                        Q58=dict(score=score, settings=settings, groups=groups, fine=fine))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "ordinary_pad.json"))

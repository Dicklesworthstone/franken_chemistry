"""Timed CN strip path with the same Hertz receiver, spring, gap and electrical boundary as the static path."""
from functools import lru_cache
from math import cos, pi, sin
from pathlib import Path
import runpy

import numpy as np
from scipy.integrate import solve_ivp
from scipy.interpolate import CubicHermiteSpline

D = Path(__file__).resolve().parent
ev = runpy.run_path(str(D/"evaluate.py"))
en, app = (ev["model"](k) for k in ("centering", "ordinary_pad"))
reg, check, H, Z, PRE, K, ps, load = (en[k] if k != "load" else en["cr"][k]
                                    for k in ("reg", "check", "H", "Z", "PRE", "K", "ps", "load"))
skin, surface, gap, kp, kl, ml, bl, series, impact, damping = (app[k] for k in
    ("skin", "surface", "gap", "kp", "kl", "ml", "bl", "series", "impact", "damping"))
INPUTS = [*en["INPUTS"], "center.json", "match.json", "piezo.json", "TAPPED_FORECAST.md"]
RESP = .005
TARGET = load("match.json")["Q59"]["rows"][2]["ordinary"]
FIRM, SOFT = [t["mm"] for t in TARGET["peaks"][-2:]]


def static(case, travel_mm):
    """Static inverse with Hertz compression and no attractive cover."""
    sol, slip, area = case["law"], case["slip"], case["area"]
    block = app["model"]["force_point"](travel_mm*.001)
    g = case["mount"]+block["travel_m"]/case["length"]
    stress = en["energy"](sol, slip, g)[1]
    (p, dp, _), (c, dc, _), _ = reg["material"](sol["unit"], g, sol["case"]["phi"])
    need = stress+PRE-case["bias"]+(K*block["travel_m"]+block["required_N"])*1.e-6/area
    e = 2.*need/(dp+np.sqrt(dp*dp+2.*dc*need))
    return H*(e+Z*(p+c*e))


def spline(law, slip):
    """Three scalar laws and their derivatives. Use the original functions again for checking forces and energy."""
    nodes = np.linspace(-.1, .1, 1001)
    _, stress, tangent = en["energy"](law, slip, nodes)
    a, b, _ = reg["material"](law["unit"], nodes, law["case"]["phi"])
    coefficients = []
    for y, g in ((stress, tangent), (a[0], a[1]), (b[0], b[1])):
        coefficients.append(CubicHermiteSpline(nodes, y, g).c)
    coeff = np.hstack([c.T for c in coefficients]).tolist()
    def values(g):
        k = min(999, max(0, int((g+.1)*5000.)))
        t = (g+.1)-.0002*k
        a, b, c, d, e, f, h, i, j, m, n, p = coeff[k]
        return (((a*t+b)*t+c)*t+d, (3.*a*t+2.*b)*t+c, ((e*t+f)*t+h)*t+i,
                (3.*e*t+2.*f)*t+h, 6.*e*t+2.*f, ((j*t+m)*t+n)*t+p, (3.*j*t+2.*m)*t+n, 6.*j*t+2.*m)
    return values


@lru_cache(maxsize=1)
def cases():
    doc = load("center.json")["Q177"]["settings"]
    laws = en["materials"]()
    options = []
    for i in (0, 3):
        t, b = doc[i], doc[i]["best"]
        v, length, bias = t["volume_cm3"]*1.e-6, b["length_mm"]*.001, b["bias_kPa"]*.001
        geo = app["zero"]["pkg"]["geometry"](b["length_mm"], t["volume_cm3"])
        check(geo["layers"] == b["layers"] and b["passes"]["count"] > 0, "different geometry")
        for law, state in zip(laws, t["cases"], strict=True):
            check(state["allowed"] and (law["code"], law["model"]) == (state["code"], state["model"]),
                  "initial load does not match")
            item = dict(law=law, slip=t["slip"], volume=v, area=v/length, length=length, bias=bias,
                        mount=state["mount"], pad_mass=geo["effective_pad_kg"], geo=geo, values=spline(law, t["slip"]))
            pair = [float(static(item, y)) for y in (.811, 1.5)]
            check(abs(state["voltage"]-pair[1]) < 1.e-6, "wrong static inversion")
            options.append(dict(**item, nominal=pair))
    return options


def params(index):
    c = cases()[index]
    return dict(index=index, code=c["law"]["code"], model=c["law"]["model"], slip=c["slip"],
                geometry=c["geo"], bias_kPa=c["bias"]*1000., mount=c["mount"], static=c["nominal"])


def drive(time, peak):
    wave = 2.*pi/.06
    return .5*peak/H*(1.-cos(wave*time)), .5*peak/H*wave*sin(wave*time)


def evolution(c, branch, adhesion, opening, sigma=0.):
    """Differentiate the force constraint in time and check it independently at every output sample."""
    values = c["values"]
    length, area, body, volume = c["length"], c["area"], c["pad_mass"], c["volume"]
    support = (K+series)*length*1.e-6/area
    pressure = series*1.e-6/area
    mount = c["mount"]
    eps = 30.*reg["EPS"]
    check(0. <= sigma <= 1.e-8 and abs(Z*eps-.02) < 1.e-12, "unknown conduction state")
    def system(y, u, rate):
        x, dx, z, dz, g, lag = y[:6]
        _, k, p, dp, ddp, cap, dc, ddc = values(g)
        divisor = 1.+Z*cap
        free = y[13] if sigma else 0.
        e = (u-Z*(p+free))/divisor
        if sigma:
            ep = (p+cap*e+free)/eps
            active, passive = 1.e6*sigma*e, 1.e7*sigma*ep
            dfree = active-passive
            rate -= Z*dfree
        coupling = dp+dc*e
        tangent = k-ddp*e-.5*ddc*e*e+Z*coupling**2/divisor
        memory = (g-lag)/RESP if branch else 0.
        dg = (pressure*dx+branch*memory+coupling*rate/divisor)/(tangent+branch+support)
        current = (cap*rate+coupling*dg)/divisor
        if sigma:
            current += active
        power = volume*1.e6*u*current
        force = series*(length*(g-mount)-x)
        delta, speed = x-z-gap, dx-dz
        r, _, loss = surface(delta, speed, adhesion, opening, 20.e-6)
        extra = impact*max(speed, 0.)*r if delta > 0. else 0.
        r += extra
        out = (dx, (force-kp*x-damping*dx-r)/body, dz, (r-kl*z-bl*dz)/ml, dg, memory,
               volume*1.e6*branch*RESP*memory**2, damping*dx**2+bl*dz**2, loss, extra*speed,
               max(power, 0.), max(-power, 0.), r*dz)
        if sigma:
            return out+(dfree, volume*1.e6*active*e, .02*volume*1.e6*passive*ep, active, passive)
        return out
    return system


def integrate(c, branch, adhesion, opening, peaks, fine, sigma=0.):
    n = 10000 if fine else 5000
    clock = np.linspace(0., .8, 8*n+1)
    signals = np.zeros((18 if sigma else 13, len(clock)))
    signals[4:6, 0] = c["mount"]
    volts = np.zeros(len(clock))
    system = evolution(c, float(branch), adhesion, opening, sigma)
    records = [[[], []], [[], []]]
    for k in range(8):
        i, cut, j = k*n, k*n+3*n//5, (k+1)*n
        for a, b, on in ([(i, j, False)] if k >= 6 else [(i, cut, True), (cut, j, False)]):
            times = clock[a:b+1]
            def rhs(time, y):
                command = drive(time-clock[i], peaks[k % 2]) if on else (0., 0.)
                return system(y, *command)
            sol = solve_ivp(rhs, (times[0], times[-1]), signals[:, a],
                            method="DOP853", t_eval=times, max_step=.0001 if fine else .0002,
                            rtol=1.e-10 if fine else 1.e-9, atol=1.e-13 if fine else 1.e-12,
                            events=[lambda time, y, off=off: y[0]-y[2]-gap+off for off in (0., 20.e-6)])
            check(sol.success, "centered path incomplete")
            signals[:, a:b+1] = sol.y
            if on:
                volts[a+1:b] = .5*peaks[k % 2]*(1.-np.cos(2.*pi/.06*(clock[a+1:b]-clock[i])))
            for groups, hits, states in zip(records, sol.t_events, sol.y_events, strict=True):
                for t, state in zip(hits, states, strict=True):
                    if t > times[0]:
                        groups[0 if state[1] > state[3] else 1].append(t)
    return n, clock, signals, volts, records


def evaluate(c, branch, signals, volts):
    """Independent force, dielectric, stability and storage calculation at all supplied points."""
    x, dx, z, dz, g, lag = signals[:6]
    law, l, v, area = (c[k] for k in ("law", "length", "volume", "area"))
    value, stress, stiffness = en["energy"](law, c["slip"], g)
    (p, dp, ddp), (cap, dc, ddc), transverse = reg["material"](law["unit"], g, law["case"]["phi"])
    conductive = len(signals) == 18
    check(conductive or len(signals) == 13, "lost electrical variables")
    free = signals[13] if conductive else 0.
    e = (volts/H-Z*(p+free))/(1.+Z*cap)
    d = p+cap*e+free
    # Current across an outer conductor includes the passive layer's conduction.
    terminal = d+signals[17] if conductive else d
    if conductive:
        check(np.max(abs(terminal-(p+cap*e+signals[16]))) < 1.e-10, "incompatible currents")
    local = np.max(np.hypot(reg["lateral"](transverse, e), e))
    move = l*(g-c["mount"])
    spring = .5*K*(move-c["bias"]*1.e6*area/K)**2
    elastic = stress+PRE-c["bias"]-dp*e-.5*dc*e*e+branch*(g-lag)
    force = elastic*1.e6*area+K*move+series*(move-x)
    error = np.max(abs(force))
    layer = v*1.e6*(value+PRE*(g-c["mount"])+.5*(cap*e**2+Z*d*d+branch*(g-lag)**2))
    stored = layer+spring+.5*(c["pad_mass"]*dx**2+ml*dz**2+kp*x*x+kl*z*z+series*(move-x)**2)
    slope = stiffness-ddp*e-.5*ddc*e**2+Z*(dp+dc*e)**2/(1.+Z*cap)
    disk = en["pv"]["distortion"](g, True)
    norm = np.sum(disk*disk, axis=(-2, -1))
    det = disk[:, 0, 0]*disk[:, 1, 1]-disk[:, 0, 1]*disk[:, 1, 0]
    max_disk = law["case"]["r"]/law["case"]["h"]*np.sqrt(np.max(.5*(norm+np.sqrt(np.maximum(norm**2-4.*det**2, 0.)))))
    check(error < 1.e-5 and min(slope) > 0. and np.max(abs(H*(e+Z*d)-volts)) < 1.e-8,
          "lost mechanical constraint or electric state")
    valid = np.max(abs(g)) <= .10 and np.max(abs(g-c["mount"])) <= .05 and max_disk <= .20
    limits = (valid and max_disk*law["case"]["Gp"] <= 100. and local <= 10. and max(volts) <= 50.)
    return dict(error=error, limits=bool(limits), max_disk=max_disk, local=local,
                passive=np.max(abs(d))/(30.*reg["EPS"]), stored=stored, q=terminal*v/(H*1.e-6), spring=spring,
                excursion=np.max(abs(g-c["mount"])), minimum=np.min(slope))


def summary(c, branch, cover, peaks, data, plot):
    n, clock, signals, volts, records = data
    adhesion, opening = cover
    reach = 20.e-6 if adhesion+opening else 0.
    x, dx, z, dz, g = signals[:5]
    result = evaluate(c, branch, signals, volts)
    stored, charge, spring = (result.pop(k) for k in ("stored", "q", "spring"))
    gap_trace = gap-x+z
    compression = 5.*(np.maximum(0., -gap_trace)/.00025)**1.5*(1.+impact*np.maximum(0., dx-dz))
    event_error = []
    for offset, group in zip((0., 20.e-6), records, strict=True):
        missed = sum(map(len, group))-np.count_nonzero(np.diff(gap_trace < offset))
        event_error.append(int(missed))
        check(missed == 0, "unresolved crossing between samples")
    cycles = []
    for k in range(8):
        i, j = k*n, (k+1)*n
        region = slice(i, j+1)
        for a in ([i, j] if i == 0 else [j]):
            stored[a] += surface(-gap_trace[a], dx[a]-dz[a], adhesion, opening, 20.e-6)[1]
        heat, visc, loss, comp, gross, returned, work = signals[6:13, j]-signals[6:13, i]
        active, passive = signals[14:16, j]-signals[14:16, i] if len(signals) == 18 else (0., 0.)
        change = stored[j]-stored[i]
        balance = gross-returned-heat-visc-loss-comp-change-active-passive
        load_gain = .5*(kl*(z[j]**2-z[i]**2)+ml*(dz[j]**2-dz[i]**2))
        q = charge[region]
        dq = np.diff(q)
        loop = np.sum(.5*(volts[i:j]+volts[i+1:j+1])*dq)
        check(abs(balance) < 1.e-8 and abs(loop-gross+returned) < 3.e-6 and
              min(heat, visc, loss, comp, gross, returned, work-load_gain, active, passive) >= -1.e-9,
              "power or work mismatch")
        def local(group):
            return [[1.e3*(time-clock[i]) for time in seq if clock[i] <= time < clock[j]] for seq in group]
        starts, stops = local(records[0])
        edge, exits = local(records[1] if reach else records[0])
        cycles.append(dict(peak_mm=max(z[region])*1000., peak_compression_N=max(compression[region]),
                           enters_ms=starts, leaves_ms=stops, enters_range_ms=edge, exits_range_ms=exits,
                           min_gap_um=min(gap_trace[region])*1.e6, max_gap_um=max(gap_trace[region])*1.e6,
                           end_gap_um=gap_trace[j]*1.e6, end_um=z[j]*1.e6, end_m_s=dz[j], peak_A=max(abs(dq))*n*10.,
                           span_mC=np.ptp(q)*1.e3, variation_mC=np.sum(abs(dq))*1.e3, gross_mJ=gross*1.e3,
                           returned_mJ=returned*1.e3, to_load_mJ=work*1.e3, stored_mJ=change*1.e3, angular_mJ=heat*1.e3,
                           opening_mJ=loss*1.e3, compression_uJ=comp*1.e6, viscous_mJ=visc*1.e3,
                           spring_change_mJ=1.e3*(spring[j]-spring[i]), spring_range_mJ=1.e3*np.ptp(spring[region]),
                           balance_J=balance, loop_error_J=loop-gross+returned))
    info = skin["inspect"](dict(cycles=cycles[:6], edge_um=reach*1.e6, peak_abs_field_MVm=result["local"],
                                interlayer_MVm=result["passive"]))
    if len(signals) == 18:
        for k, record in enumerate(cycles):
            segment = (signals[14:16, (k+1)*n]-signals[14:16, k*n])*1.e3
            record.update(active_mJ=segment[0], passive_mJ=segment[1])
        for state, record in zip(info["states"], cycles[1:5], strict=True):
            state.update(active_mJ=record["active_mJ"], passive_mJ=record["passive_mJ"])
        info["startup"].update(active_mJ=cycles[0]["active_mJ"], passive_mJ=cycles[0]["passive_mJ"])
        a, p = (signals[14:16, 5*n]-signals[14:16, n])/.4
        info.update(active_W=a, passive_W=p, free_mC_m2=(1.e3*signals[13, ::n]).tolist(),
                    peak_free_mC_m2=1.e3*max(abs(signals[13])), idle_J=sum(signals[14:16, -1]-signals[14:16, 6*n]))
    rest = (all(r["min_gap_um"] > reach*1.e6 and not r["enters_ms"] and not r["enters_range_ms"] and
                r["gross_mJ"] == r["returned_mJ"] == 0. for r in cycles[6:])
            and skin["radius"](cycles[-1]["end_um"], cycles[-1]["end_m_s"]) <= 10.)
    gross, returned = [sum(t[k] for t in info["states"])*.0025 for k in ("gross_mJ", "returned_mJ")]
    mismatch = max(abs(r["peak_mm"]-ref["mm"]) for r, ref in zip(info["states"], TARGET["peaks"], strict=True))
    passes = rest and info["strict"] and result["limits"]
    check(abs(gross-.95*returned-info["source95_W"]) < 1.e-9, "inconsistent supply")
    if plot:
        s = slice(3*n, 5*n+1, n//200)
        result["waves"] = {k: w[s].round(7).tolist() for k, w in
                           (("y_mm", 1000.*z), ("v", volts), ("gap_um", 1.e6*gap_trace),
                            ("spring_mJ", 1000.*spring), ("charge_mC", 1000.*charge), ("shear", g))}
    return dict(**result, **info, idle=bool(rest), passes=bool(passes), match=bool(passes and mismatch <= .002),
                mismatch=mismatch, gross_W=gross, returned_W=returned, net_W=gross-returned,
                max_closure_J=max(abs(t["balance_J"]) for t in cycles),
                max_loop_J=max(abs(t["loop_error_J"]) for t in cycles),
                spring_drift_mJ=1000.*(spring[-1]-spring[0]), spring0_mJ=spring[0]*1000.,
                spring_range_mJ=max(t["spring_range_mJ"] for t in cycles), missed=event_error,
                levels=list(peaks), branch_MPa=branch, tail=cycles[5:])


def solve(index, levels=None, branch=0., law="B", fraction=.1, *, fine=False, plot=False):
    check(type(index) is int and 0 <= index < 8 and 0. <= branch <= 1. and law in app["zero"]["graded"]["laws"]
          and 0. <= fraction <= 1., "invalid stack or contact")
    c = cases()[index]
    peaks = c["nominal"] if levels is None else [float(x) for x in levels]
    check(len(peaks) == 2 and 0. < peaks[0] < peaks[1] <= 50., "wrong two levels")
    cover = [a*1.e-6*fraction for a in app["zero"]["graded"]["laws"][law]]
    data = integrate(c, branch, *cover, peaks, fine)
    return dict(index=index, law=law, fraction=fraction, fine=fine,
                **summary(c, branch, cover, peaks, data, plot))


def compare(a, b):
    skin["resolved"](a, b)
    check(a["idle"] == b["idle"] and a["limits"] == b["limits"] and a["match"] == b["match"]
          and abs(a["source95_W"]-b["source95_W"]) < .00001 and abs(a["load_W"]-b["load_W"]) < 2.e-8,
          "unresolved power, idle or qualification")
    return dict(stroke_mm=max(abs(s["peak_mm"]-t["peak_mm"]) for s, t in zip(a["states"], b["states"], strict=True)),
                source_W=abs(a["source95_W"]-b["source95_W"]), load_W=abs(a["load_W"]-b["load_W"]),
                closure_J=a["max_closure_J"], loop_J=a["max_loop_J"])


def resolved(index, levels=None, branch=0., law="B", fraction=.1, *, plot=False, coarse=None):
    if coarse is None:
        coarse = solve(index, levels, branch, law, fraction)
    fine = solve(index, levels, branch, law, fraction, fine=True, plot=plot)
    return dict(**fine, refinement=compare(coarse, fine))


def pair_peaks(r):
    return np.array([r["states"][3]["peak_mm"], r["states"][2]["peak_mm"]])


def tune(index):
    initial = solve(index)
    control = resolved(index, coarse=initial)
    trial = initial
    target = np.array([SOFT, FIRM])
    trace = []
    for iteration in range(6):
        error = pair_peaks(trial)-target
        levels = np.array(trial["levels"])
        row = dict(step=iteration, levels=levels.tolist(), peaks=pair_peaks(trial).tolist(),
                   error=error.tolist(), mismatch=trial["mismatch"])
        trace.append(row)
        if trial["mismatch"] < .0002 or iteration == 5:
            break
        # One trial changing both pulse heights. Their slopes are approximate
        # because the two slots are coupled. The whole history is solved again.
        delta = -.25
        other = solve(index, levels+delta)
        slope = (pair_peaks(other)-pair_peaks(trial))/delta
        check(np.min(slope) > 0., "nonmonotone tuning response")
        row["slope"] = slope.tolist()
        nxt = np.minimum(50., levels-error/slope)
        if np.max(abs(nxt-levels)) < 1.e-6:
            break
        trial = solve(index, nxt)
    return dict(params=params(index), nominal=control, trace=trace,
                tuned=resolved(index, trial["levels"], plot=True, coarse=trial))

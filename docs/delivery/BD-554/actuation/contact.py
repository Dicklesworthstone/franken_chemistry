"""Q15. Recontact under a specified finite-range interface and a two-track load witness."""
from itertools import product
from math import cos, isfinite, pi, sin, sqrt

import numpy as np
from scipy.integrate import solve_ivp

EPS_AREA = 2.65626e-9
GAP, REST = 1.e-4, .010
MP, ML = .009, .001
KP, KL = 355.55556, 829.23123
BL = .1


def surface(delta, velocity, adhesion, loss, width):
    """Return conservative + dissipative reaction, stored potential and heat rate, in SI."""
    s = max(0., min(1., 1.+delta/width))
    slope = 6.*s*(1.-s)/width
    compress = max(0., delta)
    elastic = 5.*(compress/.00025)**1.5
    potential = elastic*compress/2.5 - adhesion*s*s*(3.-2.*s)
    opening = max(0., -velocity)
    dissipative = -loss*slope*opening/(opening+.001)
    return elastic-adhesion*slope+dissipative, potential, dissipative*velocity


def command(profile):
    """Microsecond knots and normalized charge. Scaled hold has the shoulder's integral of Q²."""
    if profile == "shoulder":
        return (0, 20000, 27500, 45000, 100000), (0., 1., .875, 0., 0.)
    if profile not in ("hold", "scaled"):
        raise ValueError("unknown discharge")
    a = 1. if profile == "hold" else sqrt((20.+7.5*(1.+.875+.875**2)+17.5*.875**2)/55.)
    return (0, 20000, 25000, 45000, 100000), (0., a, a, 0., 0.)


def pulses(damping, adhesion_uJ=.5, loss_uJ=.5, width_um=20., fine=False, *, profile="hold",
           gap_um=100., details=False):
    if not (all(isfinite(x) for x in (damping, adhesion_uJ, loss_uJ, width_um)) and
            .2 <= damping <= 10 and 0 <= adhesion_uJ <= 3 and 0 <= loss_uJ <= 3
            and 60 <= gap_um <= 150 and 5 <= width_um < gap_um
            and (details or (profile == "hold" and gap_um == 100.))):
        raise ValueError("outside contact screen")
    gap = gap_um/1.e6
    times_us, levels = command(profile)
    adhesion, loss, width = (x*1.e-6 for x in (adhesion_uJ, loss_uJ, width_um))

    def touch(t, state):
        return state[0]-state[2]-gap

    def edge(t, state):
        return touch(t, state)+width

    initial = np.zeros(8)
    records = []
    step = 5 if fine else 10
    for charge in (75.e-6, 100.e-6):
        chunks, ticks = [], []
        hits, departures, escapes = [], [], []
        for start, end, f0, f1 in zip(times_us, times_us[1:], levels, levels[1:]):
            q0, q1 = f0*charge, f1*charge
            duration = (end-start)*1.e-6
            current = (q1-q0)/duration

            def slope(t, state):
                x, u, y, v = state[:4]
                q = q0+t*current
                r, _, interface = surface(x-y-gap, u-v, adhesion, loss, width)
                a = (q*q/(2*EPS_AREA) - KP*x - damping*u - r)/MP
                b = (r-KL*y-BL*v)/ML
                power = current*q*(REST-x)/EPS_AREA
                return u, a, v, b, damping*u*u+BL*v*v, interface, max(0., power), max(0., -power)

            times = np.linspace(0., duration, (end-start)//step+1)[1:]
            sol = solve_ivp(slope, (0., duration), initial, method="DOP853", t_eval=times,
                            events=(touch, edge) if details else None,
                            max_step=.0001 if fine else .0002, rtol=2.e-10 if fine else 2.e-9,
                            atol=1.e-13 if fine else 1.e-12)
            if not sol.success:
                raise ValueError("unresolved contact integration")
            if details:
                for i, (ts, states) in enumerate(zip(sol.t_events, sol.y_events, strict=True)):
                    for t, state in zip(ts, states, strict=True):
                        if abs(state[1]-state[3]) < 1.e-9:
                            raise ValueError("unresolved tangency")
                        if t == 0. and start:
                            continue
                        at = start*.001+t*1000
                        if i == 0:
                            (hits if state[1] > state[3] else departures).append(at)
                        elif state[1] < state[3]:
                            escapes.append(at)
            chunks.append(sol.y[:4])
            ticks.append(np.arange(start+step, end+1, step))
            initial = sol.y[:, -1]
        x, _, y, _ = np.hstack(chunks)
        if np.max(x) >= REST:
            raise ValueError("capacitor gap collapsed")
        us = np.concatenate(ticks)
        delta = x-y-gap
        contact = delta > 0.
        entries = us[contact & ~np.r_[False, contact[:-1]]]
        force = 5*(np.maximum(delta, 0.)/.00025)**1.5
        if not np.any(contact):
            raise ValueError("no contact in model")
        records.append(dict(charge_uC=round(charge*1e6), peak_mm=float(y.max())*1000,
                            peak_time_ms=float(us[np.argmax(y)])*.001, entries_ms=(entries*.001).tolist(),
                            last_compression_ms=float(us[contact][-1])*.001,
                            last_interaction_ms=float(us[delta > -width][-1])*.001
                            if adhesion+loss else float(us[contact][-1])*.001,
                            post_charge_contacts=int(np.sum(entries > 45000)),
                            post_charge_peak_N=float(force[us > 45000].max()), residual_um=float(y[-1])*1.e6))
        if details:
            reach = width if adhesion+loss else 0.
            records[-1].update(actual_peak_uC=charge*max(levels)*1.e6, hits_ms=hits, departures_ms=departures,
                               exits_ms=escapes if reach else departures, inside_at_end=bool(delta[-1] > -reach),
                               min_clearance_um=-float(np.max(delta[us >= 45000]))*1.e6,
                               post_charge_contacts=sum(t > 45. for t in hits))
    x, u, y, v, heat, interface, incoming, returned = initial
    stored = .5*(MP*u**2+ML*v**2+KP*x**2+KL*y**2) + surface(x-y-gap, u-v, adhesion, loss, width)[1]
    residual = incoming-returned-heat-interface-stored
    if not isfinite(residual) or abs(residual) > 2.e-9 or interface < -1.e-12:
        raise ValueError("two-pulse energy mismatch")
    return dict(**(dict(profile=profile, gap_um=gap_um) if details else {}),
                damping_Ns_m=damping, adhesion_uJ=adhesion_uJ, loss_uJ=loss_uJ, width_um=width_um,
                dt_us=step, pulses=records, gross_mJ=float(incoming*1000), returned_mJ=float(returned*1000),
                heat_mJ=float(heat*1000), opening_uJ=float(interface*1.e6), remaining_nJ=float(stored*1.e9),
                residual_J=float(residual), terminal=[float(z) for z in (x, u, y, v)])


def witness(split=.9, drift=.05, mismatch=0., swelling_um=0.):
    """Nominal +π/2 and −π/2 patterned tracks. δ in pitches. Error is per quadrature in µm."""
    if not 0 <= split <= 1 or not -0.25 < drift < .25 or not -0.25 < drift+mismatch < .25:
        raise ValueError("force split or phase out of the signed detection range")
    ratio, full = 323./7129.4175, 176.58
    first = full*split
    h1, h2 = 4-ratio*first, 4-ratio*(full-first)
    def phase(d):
        return complex(cos(2*pi*d), sin(2*pi*d))

    plus = h1+swelling_um + 1j*h2*phase(drift)
    minus = h1+swelling_um - 1j*h2*phase(drift+mismatch)
    force = lambda h: (4.-h)/ratio
    errors = [force(((plus+minus).real+a+b)/2)-first for a, b in product((-.1, .1), repeat=2)]
    diff = (plus-minus)/2j
    return dict(split=split, drift=drift, mismatch=mismatch, swelling_um=swelling_um, first_N=first,
                single_error_N=force(plus.real)-first, paired_error_N=force((plus+minus).real/2)-first,
                paired_max_error_N=max(map(abs, errors)), second_magnitude_um=abs(diff),
                phase_unresolved=abs(diff) <= sqrt(2)*.1)


def study():
    blank = [pulses(b, 0., 0.) for b in (1., 2.)]
    skin = [pulses(b) for b in (1., 2.)]
    detail = [pulses(1., .5, 0.), pulses(1., 0., .5), pulses(1., .05, .05), pulses(1., 1., 1.)]
    fast, damped = [r["pulses"][1] for r in skin]
    pair = witness()
    scores = dict(small_peak_change=abs(fast["peak_mm"]-blank[0]["pulses"][1]["peak_mm"]) < .05,
                  second_touch=fast["post_charge_contacts"] >= 1,
                  stronger_second=fast["post_charge_peak_N"] > .054,
                  no_damped=damped["post_charge_contacts"] == 0,
                  aliases=abs(pair["single_error_N"]) > 15., paired=pair["paired_max_error_N"] < 3.)
    return dict(score=scores, control=blank, skin=skin, fine=[pulses(b, fine=True) for b in (1., 2.)],
                sensitivity=detail, tracks=[pair, witness(mismatch=.02), witness(swelling_um=.25),
                                            witness(split=.5)])

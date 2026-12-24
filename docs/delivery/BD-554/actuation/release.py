"""Q13. Hybrid unilateral sensitivity test with energy removed at release.

Piecewise analytic harmonic solutions. No force impulse at engagement, separation,
or re-arming. No physical interpretation of the equivalent beyond the stated test.
"""
import math
from pathlib import Path
import runpy

import numpy as np
from scipy.optimize import brentq

bridge = runpy.run_path(str(Path(__file__).with_name("bridge.py")))
MASS = bridge["MASS"]
strip = bridge["strip"]
TARGET = strip["TARGET"]
CONTACT = strip["LOADED"] - strip["PASSIVE"]
NODES, WEIGHTS = np.polynomial.legendre.leggauss(16)


def run(eq, gap=0., dt=.000125, periods=10):
    if not (0 <= gap <= .001 and 1.e-5 <= dt <= .0005 and 1 <= periods <= 20):
        raise ValueError("unsupported gap, resolution or duration")
    b = eq["damping_Ns_m"]
    k0 = eq["stiffness_N_m"]-CONTACT
    w, phase, amp = 2*math.pi*eq["hz"], eq["phase_rad"], eq["amplitude_N"]
    decay = b/(2*MASS)
    if k0 <= MASS*decay**2 or b <= 0 or amp <= 0 or w <= 0:
        raise ValueError("test requires an underdamped equilibrium with positive source and stiffness")
    end = periods/eq["hz"]
    start, x, v, incoming, heat = 0., 0., 0., 0., 0.
    state = "contact" if gap == 0 else "armed"
    events = []
    peak = 0.
    minimum = 0.
    min_force = math.inf
    while start < end - 1.e-12:
        if len(events) > 1000:
            raise ValueError("too many contact transitions")
        k = k0 + (CONTACT if state == "contact" else 0.)
        center = (amp + (CONTACT*gap if state == "contact" else 0.))/k
        frequency = math.sqrt(k/MASS - decay**2)
        harmonic = amp*np.exp(1j*(w*start+phase))/(k - MASS*w**2 + 1j*w*b)
        a = x-center-harmonic.imag
        c = (v-w*harmonic.real+decay*a)/frequency
        natural = a-1j*c
        pole = -decay + 1j*frequency

        def solution(h):
            transient = natural*np.exp(pole*h)
            steady = harmonic*np.exp(1j*w*h)
            return (center+transient.real+steady.imag, (pole*transient).real+w*steady.real)

        # Guard both directions when attached. A detached load cannot push on the returning body.
        timeline = np.linspace(0., end-start, math.ceil((end-start)/dt)+1)[1:]
        y, _ = solution(timeline)
        if state == "contact":
            hits = np.flatnonzero((y <= gap) | (y >= gap+TARGET))
        elif state == "armed":
            hits = np.flatnonzero(y >= gap)
        else:
            hits = np.flatnonzero(y <= 0.)
        h = end-start
        stop = len(timeline)
        if len(hits):
            stop = int(hits[0])
            level = gap
            event = "engage"
            if state == "detached":
                level, event = 0., "rearm"
            elif state == "contact":
                if y[stop] >= gap+TARGET:
                    level, event = gap+TARGET, "release"
                else:
                    event = "separate"
            low = timeline[stop-1] if stop else 0.
            h = brentq(lambda t: solution(t)[0]-level, low, timeline[stop], xtol=1.e-15)
            if h < 1.e-11:
                raise ValueError("ambiguous grazing contact")
        # Gauss quadrature on <=5 ms subintervals is independent of the event bracket grid.
        parts = math.ceil(h/.005)
        nodes = (np.arange(parts)[:, None]+.5+.5*NODES)*h/parts
        _, speeds = solution(nodes)
        force = amp*(1+np.sin(w*(nodes+start)+phase))
        incoming += float(np.sum((force*speeds)@WEIGHTS)*h/(2*parts))
        heat += float(np.sum((b*speeds**2)@WEIGHTS)*h/(2*parts))
        x, v = solution(h)
        # Diagnostic only. Transform the net actuator force at the tip back
        # to a strip path balanced by a constant preload on 100 mm².
        tcheck = np.linspace(0., h, max(2, stop+2))
        yc, vc = solution(tcheck)
        f = amp*(1+np.sin(w*(tcheck+start)+phase))
        f -= (k0-strip["PASSIVE"])*yc + (b-bridge["DAMPING"])*vc
        min_force = min(min_force, float(np.min(f))*strip["G"]/strip["ETA"])
        peak = max(peak, float(x), float(np.max(y[:stop], initial=0.)))
        minimum = min(minimum, float(x), float(np.min(y[:stop], initial=0.)))
        start += h
        if len(hits):
            events.append(dict(kind=event, s=float(start), x_mm=float(1000*x), velocity_m_s=float(v)))
            state = {"engage": "contact", "separate": "armed", "release": "detached", "rearm": "armed"}[event]
        else:
            break
    releases = [r["s"] for r in events if r["kind"] == "release"]
    exported = .5 * CONTACT*TARGET**2 * len(releases)
    stored = .5 * (MASS*v**2+k0*x**2+(CONTACT*(x-gap)**2 if state == "contact" else 0.))
    balance = incoming - heat - exported - stored
    if not math.isfinite(balance) or abs(balance) > 1.e-9:
        raise ValueError("unresolved release energy balance")
    return dict(name=eq["name"], gap_um=gap*1.e6, bracket_us=dt*1.e6, periods=periods, count=len(releases),
                release_s=releases, events=events, peak_mm=peak*1.e3, min_mm=minimum*1.e3,
                final=state, min_balanced_N=5.+min_force, required_bias_kPa=max(0., -min_force)*10.,
                input_mJ=incoming*1.e3, heat_mJ=heat*1.e3, detached_mJ=exported*1.e3,
                stored_mJ=float(stored)*1.e3, residual_J=float(balance))


def study(data):
    source = [eq for eq in data["cases"] if eq["name"] != "fine"]
    cases = [run(eq) for eq in source]
    reference, close, soft = cases
    scores = dict(reference_none=reference["count"] == 0, soft_none=soft["count"] == 0,
                  close_releases=close["count"] >= 1, close_misses=close["count"] < 10)
    return dict(score=scores, cases=cases, gap=[run(source[1], gap=x*1.e-6) for x in (25., 50., 100.)],
                coarse=[run(eq, dt=.00025) for eq in source])

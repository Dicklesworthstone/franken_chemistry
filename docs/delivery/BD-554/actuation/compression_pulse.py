"""Two mass, fixed charge-density pulse with a mechanical law shared across both commands."""
from bisect import bisect_right
from fractions import Fraction
from math import isfinite, pi, sqrt
from pathlib import Path
import runpy

import numpy as np
from scipy.integrate import solve_ivp

HERE = Path(__file__).resolve().parent
ev = runpy.run_path(str(HERE/"evaluate.py"))
m = ev["model"]("compression")
G, END, S, SOFT, UNIT, require, residual = (m[k] for k in ("G", "END", "S", "SOFT", "UNIT", "require", "residual"))
dma = runpy.run_path(str(HERE.parents[1]/"FW-82"/"dma.py"))
F = Fraction
OMEGA = 20.*pi
GAP = m["GAP"]
LOAD_MASS, LOAD_DRAG = .001, .1
LEVELS = (.75, 1.)
SEGMENTS = ((0., .020, 0., 1.), (.020, .025, 1., 1.), (.025, .045, 1., 0.), (.045, .100, 0., 0.))


def modes(kind, amplitude):
    """(10 Hz angular frequency times relaxation time, modulus in Pa)."""
    require(type(amplitude) is int and 0 <= amplitude <= 30000, "invalid modal weight")
    if kind == "elastic" and amplitude == 0:
        return ()
    require(kind in ("one", "two") and amplitude > 0, "unknown or empty relaxation spectrum")
    if kind == "one":
        return ((F(1), F(amplitude)),)
    # At the reference frequency the loss coefficients are both 10/101,
    # and the storage coefficients are 1/101 and 100/101.
    return ((F(1, 10), F(101, 22)*amplitude), (F(10), F(101, 220)*amplitude))


def moduli(spectrum, hz):
    """Reuse the FW-82 linear response exactly in frequency-ratio coordinates."""
    require(type(hz) is int and hz > 0, "need a positive frequency")
    rows = dma["response"](F(hz, 10), [w for w, _ in spectrum])
    values = [F(15000), *(p for _, p in spectrum)]
    return [sum(x*y for x, y in zip(row, values, strict=True)) for row in rows]


def cases():
    row = ev["replay"]["envelope"]("compression_study.json")["Q216"]
    return {z["name"]: m["Law"](tuple(row["cuts"]), tuple(z["shares"])) for z in row["rows"]}


def resistance(law):
    """Cache V' at each cut. Extension is tensile on outward rebound."""
    if law is None:
        return lambda c: (19000./3.)*(c**-2-c)
    left = [(law.split(x)[1], residual(x)[1]) for x in law.cuts[:-1]]
    def vprime(x, p):
        i = min(len(left)-1, bisect_right(law.cuts, x)-1)
        offset, start = left[i]
        return offset+law.shares[i]*(p-start)
    def stress(c):
        if c >= 1.:
            return G*(c**-2-c)-residual(c)[1]
        a, b = c**(-.5), c**-2
        pa, pb = residual(a)[1], residual(b)[1]
        return G*(c**-2-c)+(pa-vprime(a, pa))*a**3+vprime(b, pb)/c**3
    for c in np.linspace(END, 1., 17):
        require(abs(law.compression(c)-stress(c)) < 1.e-6, "changed piecewise stress")
    return stress


def elastic_energy(law, c):
    if law is None:
        return 19000./6.*(c-1.)**2*(c+2.)/c
    return law.energy(np.diag([1./sqrt(c), 1./sqrt(c), c]))


def normal(d):
    return 5.*(max(0., d)/.00025)**1.5


def contacts(start_gap, end_gap, hits, exits):
    """Check crossings even when the preceding command has failed to release."""
    require(min(abs(start_gap), abs(end_gap)) > 1.e-10, "contact unresolved at a slot boundary")
    engaged = start_gap < 0.
    for _, entering in sorted([(t, True) for t in hits]+[(t, False) for t in exits]):
        require(entering != engaged, "inconsistent contact sequence")
        engaged = entering
    require(engaged == (end_gap < 0.), "unresolved contact at end")
    return int(start_gap < 0.)+len(hits)


def run(law, layers, units, spectrum=(), moving=1./3., drag=3., *, fine=False, samples=False, gap_m=GAP, pairs=1):
    height, _ = m["geometry"](layers, gap_m)
    require(type(pairs) is int and 1 <= pairs <= 6 and gap_m > 0., "invalid command train or clearance")
    require(type(units) is int and 1 <= units <= 20 and 0. <= moving <= 1. and
            isfinite(drag) and drag > 0., "invalid moving mass, volume or damping")
    volume = UNIT*units
    mass, area = .009+1000.*volume*moving, volume/height
    stress = resistance(law)
    rates = [(OMEGA/float(w), float(p)) for w, p in spectrum if w > 0 and p > 0]
    require(len(rates) == len(spectrum) <= 2 and all(isfinite(w+p) for w, p in rates),
            "need at most two positive finite modes")

    def storage(z, level):
        x, u, y, v = z[:4]
        c = 1.-x/height
        d = x-y-gap_m
        internal = sum(p*(x/height-r)**2 for (_, p), r in zip(rates, z[10:], strict=True))
        return (.5*(mass*u*u+LOAD_MASS*v*v+SOFT*y*y) + normal(d)*d/2.5
                + volume*(elastic_energy(law, c)+.5*(internal+S*level**2*c*c)))

    def integrate(z, start, end, a, b):
        rate = (b-a)/(end-start)
        def rhs(t, q):
            x, u, y, v = q[:4]
            charge = a+(t-start)*rate
            c = 1.-x/height
            contact = normal(x-y-gap_m)
            extra = heat = 0.
            memory = []
            for i, (r, p) in enumerate(rates):
                diff = x/height-q[10+i]
                extra += p*diff
                heat += p*r*diff*diff
                memory.append(r*diff)
            electric = area*S*charge*charge*c
            power = volume*S*charge*c*c*rate
            return [u, (electric-area*(stress(c)+extra)-drag*u-contact)/mass,
                    v, (contact-SOFT*y-LOAD_DRAG*v)/LOAD_MASS,
                    max(power, 0.), max(-power, 0.), drag*u*u, LOAD_DRAG*v*v, volume*heat,
                    electric*u, *memory]
        # Localize gap crossings, extrema of receiver/gap and pad displacement.
        events = [lambda t, q: gap_m+q[2]-q[0], lambda t, q: q[3],
                  lambda t, q: q[3]-q[1], lambda t, q: q[1]]
        sol = solve_ivp(rhs, (start, end), z, method="DOP853", events=events, dense_output=samples,
                        rtol=2.e-10 if fine else 2.e-8, atol=2.e-13 if fine else 2.e-11,
                        max_step=.00005 if fine else .0001)
        require(sol.success, "pulse solver did not converge")
        return sol

    z = np.zeros(10+len(rates))
    slots, curves = [], []
    residuals = []
    for peak in LEVELS*pairs:
        hits, exits = [], []
        start_gap = gap_m+z[2]-z[0]
        peak_y = max_x = 0.
        gap = np.inf
        for start, end, a, b in SEGMENTS:
            sol = integrate(z, start, end, a*peak, b*peak)
            z = sol.y[:, -1]
            stored = storage(z, b*peak)
            residuals.append(abs(z[4]-z[5]-sum(z[6:9])-stored))
            residuals.append(abs(z[4]-z[5]-z[9]-.5*volume*S*(b*peak*(1.-z[0]/height))**2))
            if samples:
                times = np.linspace(start, end, round((end-start)*2000)+1)
                for t, (x, _, y) in zip(times[:-1], sol.sol(times[:-1])[:3].T, strict=True):
                    curves.append([y*1000., (gap_m+y-x)*1.e6])
            for t, state in zip(sol.t_events[0], sol.y_events[0], strict=True):
                require(abs(state[1]-state[3]) > 1.e-7, "grazing contact unresolved")
                edge = hits if state[1] > state[3] else exits
                if not edge or abs(edge[-1]-1000.*t) > 1.e-8:
                    edge.append(1000.*t)
            peak_y = max(peak_y, max(sol.y[2]), *(q[2] for q in sol.y_events[1]))
            max_x = max(max_x, max(sol.y[0]), *(q[0] for q in sol.y_events[3]))
            if start >= .045:
                gap = min(gap, min(gap_m+sol.y[2]-sol.y[0]), *(gap_m+q[2]-q[0] for q in sol.y_events[2]))
        require(1.-max_x/height >= END, f"peak compression outside fit at c={1.-max_x/height:.9g}")
        end_gap = gap_m+z[2]-z[0]
        count = contacts(start_gap, end_gap, hits, exits)
        slots.append(dict(peak_mm=peak_y*1000., clearance_um=gap*1.e6, hits_ms=hits, exits_ms=exits,
                          pad_mm=max_x*1000., end_um=z[2]*1.e6, end_velocity_m_s=z[3],
                          contacts=count, start_gap_um=start_gap*1.e6, end_gap_um=end_gap*1.e6,
                          clean=start_gap > 0. and count == 1 and gap > 0.))
    require(max(residuals) < 1.e-7, "electrical or mechanical work balance failed")
    result = dict(slots=slots, meets=all(x["clean"] for x in slots) and
                  all(s["peak_mm"] >= 1.5 for s in slots[1::2]),
                  gross_mJ=z[4]*1000., returned_mJ=z[5]*1000., net_mJ=(z[4]-z[5])*1000.,
                  pad_mJ=z[6]*1000., load_mJ=z[7]*1000., internal_mJ=z[8]*1000.,
                  stored_mJ=stored*1000., source95_mJ=(z[4]-.95*z[5])*1000., error_J=max(residuals))
    if samples:
        curves.append([z[2]*1000., (gap_m+z[2]-z[0])*1.e6])
        result["samples_mm_um"] = np.round(curves, 6).tolist()
    return result


def compare(before, after):
    changes = []
    for a, b in zip(before["slots"], after["slots"], strict=True):
        require(a["clean"] == b["clean"] and a["contacts"] == b["contacts"]
                and (a["peak_mm"] >= 1.5) == (b["peak_mm"] >= 1.5)
                and (a["clearance_um"] > 0.) == (b["clearance_um"] > 0.)
                and a["end_gap_um"]*b["end_gap_um"] > 0. and len(a["hits_ms"]) == len(b["hits_ms"])
                and len(a["exits_ms"]) == len(b["exits_ms"]), "contact count changed on refinement")
        changes.extend([abs(a["peak_mm"]-b["peak_mm"]), abs(a["clearance_um"]-b["clearance_um"])*.001,
                        abs(a["end_gap_um"]-b["end_gap_um"])*.001])
        for key in ("hits_ms", "exits_ms"):
            require(all(abs(u-v) < .005 for u, v in zip(a[key], b[key], strict=True)),
                    "contact time changed on refinement")
    require(before["meets"] == after["meets"] and max(changes) < .002, "unresolved peak or release")
    return max(changes)

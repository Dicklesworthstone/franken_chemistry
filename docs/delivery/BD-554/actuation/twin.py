"""Q91–92. Finite opposed rotations under the reference unilateral load. One installation per history."""
from math import cos, pi, sin
from pathlib import Path
import runpy
import sys

import numpy as np
from scipy.integrate import solve_ivp

ev = runpy.run_path(str(Path(__file__).resolve().with_name("evaluate.py")))
pair, match = (ev["model"](k) for k in ("pair_pad", "match"))
app, check, skin, load = (match[k] for k in ("ordinary", "check", "skin", "load"))
G, K, Z, EPS, L, V, H, AREA, PRE, RETURN = (pair[k] for k in ("G", "K", "Z", "EPS", "L", "V", "H", "AREA",
                                                            "PRE", "RETURN"))
body, gap, kp, kl, ml, bl, series, impact, damping, surface = (app[k] for k in
    ("body", "gap", "kp", "kl", "ml", "bl", "series", "impact", "damping", "surface"))
drag = pair["m"]["base"]["eta"]
DEFAULT = (28.125, 50.)


def command(t, k, peaks):
    phase = (2*pi/.06)*t
    top = peaks[k % 2]/H
    return .5*top*(1.-cos(phase)), (pi/.06)*top*sin(phase)


def actuator(mat, mount):
    """Eliminate shear and the series electrical boundary at the current angles and pad coordinate."""
    (r, s), (a, b), (p, q), lock = mat
    r, s, a, b, p, q = map(float, (r, s, a, b, p, q))
    stiffness = RETURN+series*L/AREA

    def evaluate(x, first, second, u, rate, *, vector=False):
        c, t = (np.cos, np.sin) if vector else (cos, sin)
        ca, sa, cb, sb = c(first), t(first), c(second), t(second)
        A = .5*G*(2.-a*ca*ca-b*cb*cb)
        B = .5*G*(a*ca*sa+b*cb*sb)
        g = (B-PRE+stiffness*mount+x*series/AREA)/(A+stiffness)
        force = series*(L*(g-mount)-x)
        perm = EPS*(3.+2.5*(sa*sa+sb*sb))
        pol = .5*(p*sa+q*sb)
        field = (u-Z*pol)/(1.+Z*perm)
        charge = pol+perm*field
        internal = .5*lock*t(first-second)
        torque_a = G*a*((r-1.+g*g)*sa*ca-g*(ca*ca-sa*sa))+(K-5*EPS*field**2)*sa*ca-p*ca*field
        torque_b = G*b*((s-1.+g*g)*sb*cb-g*(cb*cb-sb*sb))+(K-5*EPS*field**2)*sb*cb-q*cb*field
        da, db = -(torque_a+internal)/drag, -(torque_b-internal)/drag
        dq = (perm*rate+.5*(p*ca*da+q*cb*db)+5.*EPS*field*(sa*ca*da+sb*cb*db))/(1.+Z*perm)
        if vector:
            residual = force+AREA*(A*g-B+PRE+RETURN*(g-mount))
            return g, field, charge, da, db, residual
        return da, db, force, V*u*dq, V*.5*drag*(da*da+db*db)
    return evaluate


def solve(mat, law="B", fraction=.1, *, peaks=DEFAULT, fine=False, plot=False):
    check(law in app["zero"]["graded"]["laws"] and 0. <= fraction <= 1.
          and len(peaks) == 2 and 0. < peaks[0] <= peaks[1] <= 50., "unknown pulse or contact")
    adhesion, opening = [a*1.e-6*fraction for a in app["zero"]["graded"]["laws"][law]]
    reach = 20.e-6 if adhesion+opening else 0.
    start, _ = pair["equilibrium"](mat, np.zeros(3), None, 0.)
    mount = start[0]
    active = actuator(mat, mount)

    def stored(y):
        x, u, z, v, t, w = y[:6]
        g = active(x, t, w, 0., 0., vector=True)[0]
        elastic = pair["film"](mat, np.array([g, t, w]), 0.)[0]+PRE*g+.5*RETURN*(g-mount)**2
        return (V*elastic+.5*(body*u*u+ml*v*v+kp*x*x+kl*z*z+series*(L*(g-mount)-x)**2)
                +surface(x-z-gap, u-v, adhesion, opening, 20.e-6)[1])

    def system(y, e, rate):
        x, u, z, v, t, w = y[:6]
        da, db, force, power, heat = active(x, t, w, e, rate)
        delta, speed = x-z-gap, u-v
        r, _, loss = surface(delta, speed, adhesion, opening, 20.e-6)
        extra = impact*max(speed, 0.)*r if delta > 0. else 0.
        r += extra
        return (u, (force-kp*x-damping*u-r)/body, v, (r-kl*z-bl*v)/ml, da, db, heat,
                damping*u*u+bl*v*v, loss, speed*extra, max(power, 0.), max(-power, 0.), r*v)

    n = 10000 if fine else 5000
    clock = np.linspace(0., .8, 8*n+1)
    offsets = [0., 20.e-6]
    records = [[[], []], [[], []]]
    signals = np.zeros((13, len(clock)))
    signals[4:6, 0] = start[1:]
    volts = np.zeros(len(clock))
    for k in range(8):
        i, cut, j = k*n, k*n+3*n//5, (k+1)*n
        intervals = [(i, j, False)] if k >= 6 else [(i, cut, True), (cut, j, False)]
        for a, b, on in intervals:
            ts = clock[a:b+1]
            def pulse(time):
                return command(time-clock[i], k, peaks) if on else (0., 0.)
            sol = solve_ivp(lambda time, y: system(y, *pulse(time)), (ts[0], ts[-1]), signals[:, a],
                            method="DOP853", t_eval=ts, max_step=.0001 if fine else .0002,
                            rtol=1.e-10 if fine else 1.e-9, atol=1.e-13 if fine else 1.e-12,
                            events=[lambda time, y, z=z: y[0]-y[2]-gap+z for z in offsets])
            check(sol.success, "incomplete paired motion")
            signals[:, a:b+1] = sol.y
            if on:
                volts[a+1:b] = [H*pulse(t)[0] for t in ts[1:-1]]
            for group, times, events in zip(records, sol.t_events, sol.y_events, strict=True):
                for t, event in zip(times, events, strict=True):
                    if t > ts[0]:
                        group[0 if event[1] > event[3] else 1].append(t)
    x, u, z, v, t, w = signals[:6]
    g, f, q, da, db, residual = active(x, t, w, volts/H, 0., vector=True)
    error = np.max(abs(residual))
    check(error < 1.e-7 and np.max(abs(g)) < .40 and np.max(abs(t)) < .6 and np.max(abs(w)) < .6,
          "series balance or angular limits failed")
    gaps = gap-x+z
    compression = 5.*(np.maximum(0., -gaps)/.00025)**1.5*(1.+impact*np.maximum(0., u-v))
    for y, group in zip(offsets, records, strict=True):
        check(np.count_nonzero(np.diff(gaps < y)) == sum(map(len, group)), "lost contact event")
    cycles = []
    for k in range(8):
        i, j = k*n, (k+1)*n
        region = slice(i, j+1)
        heat, visc, loss, comp, gross, returned, work = signals[6:, j]-signals[6:, i]
        change = stored(signals[:, j])-stored(signals[:, i])
        balance = gross-returned-heat-visc-loss-comp-change
        load_gain = .5*(kl*(z[j]**2-z[i]**2)+ml*(v[j]**2-v[i]**2))
        charge = q[region]*(V/H)
        dq = np.diff(charge)
        loop = (.5*(volts[i:j]+volts[i+1:j+1]))@dq
        check(abs(balance) < 1.e-8 and abs(loop-gross+returned) < 3.e-6 and
              min(heat, visc, loss, comp, gross, returned, work-load_gain) >= -1.e-9, "power or work mismatch")
        def local(group):
            return [[1.e3*(time-clock[i]) for time in seq if clock[i] <= time < clock[j]] for seq in group]
        starts, stops = local(records[0])
        edge, exits = local(records[1] if reach else records[0])
        cycles.append(dict(peak_mm=max(z[region])*1000., peak_compression_N=max(compression[region]),
                           enters_ms=starts, leaves_ms=stops, enters_range_ms=edge, exits_range_ms=exits,
                           min_gap_um=min(gaps[region])*1.e6, max_gap_um=max(gaps[region])*1.e6,
                           end_gap_um=gaps[j]*1.e6, end_um=z[j]*1.e6, end_m_s=v[j], peak_A=max(abs(dq))*n*10.,
                           span_mC=np.ptp(charge)*1.e3, variation_mC=np.sum(abs(dq))*1.e3, gross_mJ=gross*1.e3,
                           returned_mJ=returned*1.e3, to_load_mJ=work*1.e3, stored_mJ=change*1.e3, angular_mJ=heat*1.e3,
                           opening_mJ=loss*1.e3, compression_uJ=comp*1.e6, viscous_mJ=visc*1.e3,
                           balance_J=balance, loop_error_J=loop-gross+returned))
    summary = skin["inspect"](dict(cycles=cycles[:6], edge_um=reach*1.e6, peak_abs_field_MVm=max(abs(f))*1.e-6,
                                   interlayer_MVm=max(abs(q))*1.e-6/(30.*EPS)))
    rest = (all(r["min_gap_um"] > reach*1.e6 and not r["enters_ms"] and not r["enters_range_ms"] and
                r["gross_mJ"] == r["returned_mJ"] == 0. for r in cycles[6:])
            and skin["radius"](cycles[-1]["end_um"], cycles[-1]["end_m_s"]) <= 10.)
    if plot:
        selection = slice(3*n, 5*n+1, n//200)
        summary["plot"] = {k: x[selection].round(6).tolist() for k, x in
                           (("force_N", compression), ("load_mm", z*1.e3), ("volts", volts),
                            ("angle1_rad", t), ("angle2_rad", w), ("shear", g))}
    return dict(**summary, law=law, fraction=fraction, soft_firm_V=peaks, fine=fine, idle=rest,
                force_residual_N=error, closure_J=max(abs(c["balance_J"]) for c in cycles),
                loop_error_J=max(abs(c["loop_error_J"]) for c in cycles), tail=cycles[5:],
                max_angles_rad=[max(abs(t)), max(abs(w))])


def resolved(mat, law, frac, peaks=DEFAULT, plot=False):
    a = solve(mat, law, frac, peaks=peaks)
    b = solve(mat, law, frac, peaks=peaks, fine=True, plot=plot)
    skin["resolved"](a, b)
    check(a["idle"] == b["idle"] and abs(a["source95_W"]-b["source95_W"]) < 1.e-5
          and abs(a["load_W"]-b["load_W"]) < 2.e-8, "unresolved paired power or idle")
    b["refinement"] = dict(mm=match["error"](a, b), source_W=abs(a["source95_W"]-b["source95_W"]))
    return b


def experiment():
    mat = pair["material"]
    electronic = load("dipoles.json")["Q32"]["rows"][0]["axial_D"]
    variants = dict(primary=mat(0.), control=mat(0., shape="identical", signs="same"),
                    half=mat(.5), axial=mat(0., electronic/11.8), dilute=mat(0., 9./16.),
                    identical=mat(0., shape="identical"))
    results = {name: resolved(m, "B", .1) for name, m in variants.items()}
    results.update(bare=resolved(mat(0.), "bare", 0.), weakA=resolved(mat(0.), "A", .1),
                   fullB=resolved(mat(0.), "B", 1.))
    prior = load("zero.json")["Q52"]["groups"]["reference"][2]
    skin["resolved"](results["control"], prior)
    check(abs(results["control"]["source95_W"]-prior["source95_W"]) < 1.e-5,
          "one-angle power not reproduced")
    p = results["primary"]
    score = dict(nominal=p["strict"] and p["idle"], full=not results["fullB"]["strict"],
                 lock=results["half"]["peak_mm"] < 1.5, axial=results["axial"]["peak_mm"] < 1.5,
                 dilution=results["dilute"]["peak_mm"] < 1.1,
                 opposite=all(not r["entries_ms"] for r in results["identical"]["states"]))
    return dict(score=score, results=results)


def match_levels():
    old = next(x for x in load("match.json")["Q59"]["rows"] if x["law"] == "B")
    ref = old["ordinary"]
    target = [p["mm"] for p in ref["peaks"]]
    peaks = [26., 46.]
    mat = pair["material"](0.)
    trials = []
    for _ in range(6):
        row = solve(mat, peaks=peaks)
        values = [s["peak_mm"] for s in row["states"]]
        err = max(abs(x-y) for x, y in zip(values, target, strict=True))
        trials.append(dict(volts=peaks, error_mm=err, peaks_mm=values))
        if err <= .0002:
            break
        peaks = [min(50., v+(target[i]-values[i])/.043) for v, i in zip(peaks, (3, 2), strict=True)]
    fixed = trials[-1]["volts"]
    results = [resolved(mat, law, frac, fixed, law == "B") for law, frac in app["zero"]["pkg"]["PRIMARY"]]
    q = match["account"](results[2])
    error = max(abs(p["mm"]-v) for p, v in zip(q["peaks"], target, strict=True))
    crossover = (ref["gross_W"]-q["gross_W"])/(ref["returned_W"]-q["returned_W"])
    work = abs(q["load_W"]/ref["load_W"]-1.)
    score = dict(matched=error <= .002 and max(fixed) < 50., strict=all(x["strict"] and x["idle"] for x in results),
                 power=q["source95_W"] >= 1.1*old["polar"]["source95_W"], gross=q["gross_W"] < ref["gross_W"],
                 crossover=0. <= crossover < .5, load=work < .10)
    return dict(score=score, trials=trials, results=results, pair=q, mismatch_mm=error, crossover=crossover,
                load_difference=work)


def study():
    return ev["report"]("twin", ["TWIN_FORECAST.md", "pair_pad.json", "zero.json", "match.json", "dipoles.json",
                                  "coupled.json", "inventory.json", "ordinary.json"],
                        Q91=experiment(), Q92=match_levels())


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "twin.json"))

"""Q28. Direct polar film with a series spring, return, finite contact and explicit energy ledger."""
from math import cos, isfinite, pi, sin, sqrt
from pathlib import Path
import runpy
import sys
from types import SimpleNamespace

import numpy as np
from scipy.integrate import solve_ivp

ev = runpy.run_path(str(Path(__file__).with_name("evaluate.py")))
p = ev["model"]("compare")
contact = ev["model"]("contact")
Y, K, EPS, PRE, AMP, RETURN = [p[k] for k in ("Y", "K", "EPS", "PRE", "AMP", "RETURN")]
MP, ML, KP, KL, BL, GAP = (contact[k] for k in ("MP", "ML", "KP", "KL", "BL", "GAP"))
SERIES, VOLUME, W = 1.e5, 5.e-6, 2.*pi*10
check = p["anchor"]["check"]


def simulate(*, d_nm=0., length_mm=50., damping=2., surface=None, fine=False, wave=False,
             polar=.05, tau_ms=5., span=4, width_um=20., modulus=Y, shear=False,
             gap_um=100., track=False, impact=0., command=None, volume_cm3=5., wave_cycle=None, chain=None,
             pad_mass=MP, dense_wave=False, conductors=None, rest=-AMP):
    if surface is None:
        surface = (0., 0.)
    if not (0. <= d_nm <= 100 and 20 <= length_mm <= 200 and .5 <= damping <= 5. and
            0. <= polar <= .06 and .5 <= tau_ms <= 100 and 2 <= span <= 8 and 5 <= width_um <= 60
            and 1.e5 <= modulus <= 1.e8 and all(0. <= val <= 3. for val in surface)
            and width_um < gap_um <= 600. and (track or gap_um == 100.)
            and 0. <= impact <= 100. and (track or impact == 0.)
            and .1 <= volume_cm3 <= 10. and (track or (volume_cm3 == 5. and command is None))
            and (wave_cycle is None or (wave and wave_cycle == "pair" and span in (6, 8))
                 or (wave and wave_cycle == "finish" and span == 8)
                 or (wave and type(wave_cycle) is int and 1 <= wave_cycle <= span))
            and (chain is None or (track and shear)) and .005 <= pad_mass <= .03
            and (rest == -AMP or (rest == 0. and command is not None and chain is not None))
            and (not dense_wave or wave)):
        raise ValueError("outside comparison ranges")
    volume = VOLUME if volume_cm3 == 5. else volume_cm3*1.e-6
    if command is not None:
        check(command(0.) == (rest, 0.), "command must start at installed rest")
    gap = gap_um/1.e6
    adhesion, opening_loss = [1.e-6*q for q in surface]
    width = width_um*1.e-6
    ratio = p["series"](d_nm)
    if conductors is not None:
        active_sigma, passive_sigma, kappa = conductors
        check(command is not None and ratio > 0. and shear and chain is not None and 1 <= kappa <= 100
              and 0. <= active_sigma <= 1.e-7 and 0. <= passive_sigma <= 1.e-7, "invalid conduction model")
    length = length_mm*.001
    area = volume/length
    eta = tau_ms*.001*K
    tilt = 0. if shear else p["TILT"]
    if chain is None:
        low = p["tilted"](polar, ratio, -AMP, PRE, shear=shear)
        natural = low["strain"]
        initial_theta = low["theta_deg"]*pi/180.
    else:
        low = chain.reference(modulus, polar, ratio, rest, PRE)
        natural, initial_theta = low["shear"], low["theta_rad"]
    denom = 1.+area*(modulus+RETURN)/(length*SERIES)

    def shear_force(s, c, x):
        # Total shear = natural + (x+force/SERIES)/length.
        # Eliminate the series spring from dW/dgamma+stress=0 exactly.
        stiff = modulus*(1.-chain.a*c*c)
        free = modulus*chain.a*s*c-stiff*natural-PRE
        return area*(free-(stiff+RETURN)*x/length)/(1.+area*(stiff+RETURN)/(length*SERIES))

    def evaluate(t, state):
        theta, x, u, y, v = state[:5]
        external, slope = (-AMP*cos(W*t), None) if command is None else command(t)
        # q = D_passive - D_active. In the lossless limit this remains zero.
        q = state[-4] if conductors is not None else 0.
        effective = external-ratio*q/EPS if conductors is not None else external
        internal, d, e, de, g = p["director_state"](theta, effective, ratio, polar, shear=shear)
        if chain is None:
            force = area*(modulus*(e-natural)-(modulus+RETURN)*x/length)/denom
        else:
            force = shear_force(sin(theta), cos(theta), x)
        coordinate = (x+force/SERIES)/length
        stress = PRE+force/area+RETURN*coordinate
        torque = stress*de if chain is None else chain.energy(theta, natural+coordinate, modulus)[2]
        theta_dot = -(g+torque)/eta
        er = 3.+5.*sin(theta)**2
        dp = polar*cos(theta)+EPS*internal*10.*sin(theta)*cos(theta)
        charging = EPS*er*AMP*W*sin(W*t) if slope is None else EPS*er*slope
        current = (dp*theta_dot + charging)/(1.+ratio*er)
        electrical = ()
        if conductors is not None:
            passive = (d+q)/(EPS*kappa)
            dq = active_sigma*internal-passive_sigma*passive
            current += active_sigma*internal-er*ratio*dq/(1.+ratio*er)
            electrical = (dq, volume*active_sigma*internal**2,
                          volume*ratio*kappa*passive_sigma*passive**2, current)
        power = external*current*volume
        r, interface, loss = contact["surface"](x-y-gap, u-v, adhesion, opening_loss, width)
        extra = impact*max(u-v, 0.)*r if impact and x-y-gap > 0. else 0.
        return (theta_dot, force, r+extra, loss, power, stress, internal, d+q, er, interface, coordinate,
                extra*(u-v), electrical)

    def rhs(t, state):
        _, x, u, y, v = state[:5]
        terms = evaluate(t, state)
        dt, f, r, loss, power = terms[:5]
        rates = (dt, u, (f-KP*x-damping*u-r)/pad_mass, v, (r-KL*y-BL*v)/ML,
                 eta*volume*dt*dt, damping*u*u+BL*v*v, loss, max(power, 0.), max(-power, 0.), r*v)
        return rates+((terms[11],) if impact else ())+terms[12]

    def storage(t, state):
        theta, x, u, y, v = state[:5]
        _, f, _, _, _, stress, field, d, er, potential, coord, _, _ = evaluate(t, state)
        electric = .5*(EPS*er*field**2+ratio*d*d/EPS)
        orient = .5*K*sin(theta-tilt)**2
        material = .5*stress**2/modulus if chain is None else chain.energy(theta, natural+coord, modulus)[0]
        elastic = material+PRE*coord+.5*RETURN*coord*coord
        bodies = .5*(pad_mass*u*u+ML*v*v+KP*x*x+KL*y*y+f*f/SERIES)
        return volume*(electric+orient+elastic)+bodies+potential

    def switch(t, state):
        return state[1]-state[3]-gap

    def edge(t, state):
        return switch(t, state)+width

    initial = np.zeros((12 if impact else 11)+(4 if conductors is not None else 0))
    initial[0] = initial_theta
    n = 10000 if fine else 5000
    time = np.linspace(0., span*.1, span*n+1)
    # Stop exactly at each change of waveform. Even a continuous drive with
    # continuous slope can lose the work tolerance when higher derivatives jump.
    knots = [0, span*n]
    if command is not None:
        knots = sorted({k*n for k in range(span+1)} |
                       {k*n+round(n*f) for k in range(span) for f in command.knots})
        check(all(0 < f <= 1 and abs(n*f-round(n*f)) < 1.e-9 for f in command.knots),
              "drive knot not on sample grid")
    pieces = []
    for a, b in zip(knots, knots[1:]):
        start = initial if not pieces else pieces[-1].y[:, -1]
        seg = solve_ivp(rhs, (time[a], time[b]), start, method="DOP853", t_eval=time[a:b+1],
                        events=(switch, edge), max_step=.0001 if fine else .0002,
                        rtol=1.e-10 if fine else 1.e-9, atol=1.e-13 if fine else 1.e-12)
        check(seg.success, "failed to solve complete polar trajectory")
        pieces.append(seg)
    sol = pieces[0]
    if len(pieces) > 1:
        def joined(k):
            events = [(t, s) for i, part in enumerate(pieces)
                      for t, s in zip(part.t_events[k], part.y_events[k], strict=True)
                      if i == 0 or t > part.t[0]]
            return [t for t, _ in events], [s for _, s in events]
        grouped = [joined(k) for k in range(2)]
        sol = SimpleNamespace(success=True, y=np.hstack([sol.y]+[r.y[:, 1:] for r in pieces[1:]]),
                              t_events=[r[0] for r in grouped], y_events=[r[1] for r in grouped])
    check(sol.success and np.max(abs(sol.y[0]-tilt)) < pi/2, "unsupported polar trajectory")
    theta, x, u, y, v = sol.y[:5]
    # Vector form for reporting. Numerical integration uses the scalar equations above.
    if chain is None:
        strain = .1*np.sin(2.*theta) if shear else .1*(np.sin(theta)**2-.5)
        force = area*(modulus*(strain-natural)-(modulus+RETURN)*x/length)/denom
    else:
        force = shear_force(np.sin(theta), np.cos(theta), x)
        strain = natural+(x+force/SERIES)/length
    stress = PRE+force/area+RETURN*(x+force/SERIES)/length
    if chain is not None:
        s, c = np.sin(theta), np.cos(theta)
        residual = stress+modulus*((1.-chain.a*c*c)*strain-chain.a*s*c)
        check(np.max(abs(residual)) < .001 and abs(force[0]) < 1.e-8, "inconsistent shear balance")
    applied = -AMP*np.cos(W*time) if command is None else np.array([command(float(t))[0] for t in time])
    effective = applied-ratio*sol.y[-4]/EPS if conductors is not None else applied
    field = (effective-ratio*polar*np.sin(theta)/EPS)/(1.+ratio*(3.+5.*np.sin(theta)**2))
    touch = np.maximum(x-y-gap, 0.)
    peak = 5.*(touch/.00025)**1.5
    if impact:
        peak *= 1.+impact*np.maximum(u-v, 0.)
    releases = [float(t) for t, a in zip(sol.t_events[0], sol.y_events[0], strict=True) if a[2]-a[4] < 0.]
    contacts = [float(t) for t, a in zip(sol.t_events[0], sol.y_events[0], strict=True) if a[2]-a[4] > 0.]
    edges = [float(t) for t, a in zip(sol.t_events[1], sol.y_events[1], strict=True) if a[2]-a[4] < 0.]
    def local(events, i):
        return [(t-.1*i)*1000 for t in events if .1*i <= t < .1*(i+1)]
    cycles = []
    for i in range(span):
        a, b = n*i, n*(i+1)
        sl = slice(a, b+1)
        stored = storage(time[b], sol.y[:, b])-storage(time[a], sol.y[:, a])
        heat, damp, loss, gross, returned, work = sol.y[5:11, b]-sol.y[5:11, a]
        collision = sol.y[11, b]-sol.y[11, a] if impact else 0.
        balance = gross-returned-stored-heat-damp-loss-collision
        if conductors is not None:
            active_joule, passive_joule = sol.y[-3:-1, b]-sol.y[-3:-1, a]
            check(min(active_joule, passive_joule) >= -1.e-12, "negative Joule loss")
            balance -= active_joule+passive_joule
        load_gain = .5*(ML*(v[b]**2-v[a]**2)+KL*(y[b]**2-y[a]**2))
        check(abs(balance) < 1.e-8 and isfinite(balance) and min(gross, returned, heat, damp, loss) >= -1.e-10
              and collision >= -1.e-12 and work-load_gain >= -1.e-9,
              f"joint energy closure failed in cycle {i+1}, J: {balance=}, {heat=}, {damp=}, {loss=}, "
              f"{collision=}, {gross=}, {returned=}, load heat={work-load_gain}")
        cycles.append(dict(peak_mm=np.max(y[sl])*1.e3, trough_mm=np.min(y[sl])*1.e3, end_um=y[b]*1.e6,
                           peak_compression_N=np.max(peak[sl]), min_tension_kPa=np.min(stress[sl])*.001,
                           enters_ms=local(contacts, i), leaves_ms=local(releases, i),
                           exits_range_ms=local(edges, i) if adhesion+opening_loss else local(releases, i),
                           gross_mJ=gross*1.e3, returned_mJ=returned*1.e3, stored_mJ=stored*1.e3,
                           angular_mJ=heat*1.e3, viscous_mJ=damp*1.e3, opening_mJ=loss*1.e3,
                           to_load_mJ=work*1.e3, load_heat_mJ=(work-load_gain)*1.e3, balance_J=balance))
        if impact:
            cycles[-1]["compression_uJ"] = collision*1.e6
        if conductors is not None:
            cycles[-1].update(active_mJ=active_joule*1.e3, passive_mJ=passive_joule*1.e3,
                              free_mC_m2=sol.y[-4, b]*1.e3)
    result = dict(d_nm=d_nm, length_mm=length_mm, P_C_m2=polar, tau_ms=tau_ms, damping_Ns_m=damping,
                  adhesion_uJ=surface[0], opening_uJ=surface[1], width_um=width_um, fine=fine,
                  min_tension_kPa=np.min(stress)*.001, peak_abs_field_MVm=np.max(abs(field))*1.e-6,
                  peak_to_peak_angle_deg=np.ptp(theta)*180/pi, cycles=cycles)
    if pad_mass != MP:
        result["pad_mass_kg"] = pad_mass
    if track:
        if volume_cm3 != 5.:
            result["volume_cm3"] = volume_cm3
        if command is not None:
            # A stack of equal 5 µm active layers connected to parallel voltage rails.
            d_active = EPS*(3.+5.*np.sin(theta)**2)*field+polar*np.sin(theta)
            if conductors is not None:
                # Test the same terminal charge by integrating conduction and adding
                # displacement changes independently on either side of the interface.
                d_passive = d_active+sol.y[-4]
                passive = d_passive/(EPS*kappa)
                check(np.max(abs(field+ratio*kappa*passive-applied)) < .0001, "field mismatch")
                errors = []
                for d, j in ((d_active, active_sigma*field), (d_passive, passive_sigma*passive)):
                    transferred = np.cumsum(np.diff(time)*.5*(j[1:]+j[:-1]))+d[1:]-d[0]
                    errors.append(np.max(abs(transferred-sol.y[-1, 1:])))
                check(max(errors) < 3.e-7, "independent charge accounting failed")
                result.update(charge_error_C_m2=errors, interlayer_MVm=np.max(abs(passive))*1.e-6,
                              active_sigma=active_sigma, passive_sigma=passive_sigma, kappa=kappa,
                              passive_nm_each=d_nm*kappa/3.)
                charge = sol.y[-1]*volume/5.e-6
            else:
                charge = d_active*volume/5.e-6
            for i, row in enumerate(cycles):
                sl = slice(n*i, n*(i+1)+1)
                inc = np.diff(charge[sl])
                row.update(peak_A=np.max(abs(inc))*(10*n), variation_mC=np.sum(abs(inc))*1000,
                           end_m_s=v[n*(i+1)], end_gap_um=(gap-x[n*(i+1)]+y[n*(i+1)])*1.e6,
                           span_mC=np.ptp(charge[sl])*1.e3,
                           electrical_loop_mJ=(applied[sl][1:]+applied[sl][:-1])@inc*.0025)
                check(abs(row["electrical_loop_mJ"]-row["gross_mJ"]+row["returned_mJ"]) < .003,
                      "unresolved charge loop")
        if impact:
            result["impact_s_m"] = impact
        reach = width if adhesion+opening_loss else 0.
        onsets = [float(t) for t, a in zip(sol.t_events[1], sol.y_events[1], strict=True) if a[2]-a[4] > 0.]
        if reach == 0.:
            onsets = contacts
        for j, boundary in enumerate((gap, gap-reach)):
            delta = x-y-boundary
            inward = onsets if j else contacts
            outward = edges if j and reach else releases
            check(np.count_nonzero(np.diff(delta > 0)) == len(inward)+len(outward),
                  "sampled crossing count differs from events")
        gaps = gap-x+y
        result.update(gap_um=gap_um, edge_um=reach*1.e6)
        for i, row in enumerate(cycles):
            sl = slice(n*i, n*(i+1)+1)
            row["enters_range_ms"] = local(onsets, i)
            row["min_gap_um"] = np.min(gaps[sl])*1.e6
            row["max_gap_um"] = np.max(gaps[sl])*1.e6
    if shear:
        if chain is not None:
            result.update(step_ratio=chain.r, initial_strain=natural, max_shear_kPa=np.max(stress)*.001,
                          min_strain=np.min(strain), max_strain=np.max(strain),
                          residual_Pa=np.max(abs(residual)))
        # In the shear fixture this component can have either sign.
        result["min_shear_kPa"] = result.pop("min_tension_kPa")
        for i, row in enumerate(cycles):
            row["min_shear_kPa"] = row.pop("min_tension_kPa")
            row["angle_pp_rad"] = np.ptp(theta[n*i:n*(i+1)+1])
            row["angle_net_rad"] = theta[n*(i+1)]-theta[n*i]
            row["strain_pp"] = np.ptp(strain[n*i:n*(i+1)+1])
        if ratio and conductors is None:
            displacement = EPS*(3.+5.*np.sin(theta)**2)*field+polar*np.sin(theta)
            result["interlayer_MVm"] = np.max(abs(displacement))/(3.*EPS*1.e6)
    if wave:
        slot = span if wave_cycle is None else wave_cycle
        if slot == "finish":
            start, stop = 5, 8
        elif slot == "pair":
            start, stop = 3, 5
        else:
            start, stop = slot-1, slot
        ids = np.arange(n*start, n*stop+1, 1 if dense_wave else n//200)
        result["wave"] = dict(t_ms=np.linspace(0., 100.*(stop-start), len(ids)).tolist(), film_mm=(x[ids]*1.e3).tolist(),
                              load_mm=(y[ids]*1.e3).tolist(), force_N=peak[ids].tolist(),
                              stress_kPa=(stress[ids]/1000).tolist(), field_MVm=(field[ids]/1.e6).tolist())
        if command is not None:
            result["wave"].update(applied_MVm=(applied[ids]/1.e6).tolist(), port_mC=(charge[ids]*1.e3).tolist(),
                                  displacement_mC_m2=(d_active[ids]*1.e3).tolist(),
                                  gap_um=((gap-x[ids]+y[ids])*1.e6).tolist())
    return result


def study():
    settings = (dict(), dict(d_nm=50.), dict(surface=(.5, .5)), dict(d_nm=5.), dict(d_nm=20.),
                dict(length_mm=65.), dict(length_mm=80.), dict(tau_ms=20.), dict(polar=.005))
    results = [simulate(**kw, wave=i < 3) for i, kw in enumerate(settings)]
    fine = [simulate(**kw, fine=True) for kw in settings[:3]]
    for main, ref in zip(results[:3], fine, strict=True):
        for x, y in zip(main["cycles"], ref["cycles"], strict=True):
            check(abs(x["peak_mm"]-y["peak_mm"]) < .0001 and len(x["leaves_ms"]) == len(y["leaves_ms"])
                  and abs(x["min_tension_kPa"]-y["min_tension_kPa"]) < .1, "unresolved trajectory")
    base, layer = results[:2]
    x = base["cycles"][-1]["peak_mm"]
    score = dict(short=x < 1.5, tensile=base["min_tension_kPa"] > 0,
                 releases=all(r["leaves_ms"] for r in base["cycles"][1:]),
                 layer=layer["cycles"][-1]["peak_mm"] < x)
    return ev["report"]("pad", ["COMPARISON_FORECAST.md", "comparison.json", "challenge.json"],
                        Q28=dict(score=score, cases=results, fine=fine))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "pad.json"))

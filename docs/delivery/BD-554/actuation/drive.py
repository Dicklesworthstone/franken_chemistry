"""Q8. Passive, continuously engaged load. Phasors use exp(+i omega t).

Positive shortening is output. sigma = bias + B * d(shortening)/dt. The
constant bias and the series spring exchange zero work on a closed loop.
"""
from math import pi
from pathlib import Path
import runpy

import numpy as np
from scipy.integrate import solve_ivp
from scipy.special import exprel

grid = runpy.run_path(str(Path(__file__).with_name("angular.py")))
KT, CELL, check = (grid[key] for key in ("KT", "CELL", "check"))
BIAS, AMP, TENSION, Y, PERM = 5.e6, 15.e6, 5.e4, 15.e6, 3*8.8541878128e-12


def response(row, restricted, diffusion=1.e4, hz=10., count=120, alternate=False, bias_kT=0.,
             angle=45., modulus=Y, interpolant="cubic", tension=TENSION):
    """Solve the linearized master equation for both drives. Electrical background is lossless."""
    check(hz > 0 and diffusion > 0 and modulus > 0 and tension >= 0, "invalid harmonic settings")
    dphi, u, strain, moment = grid["profile_grid"](row, restricted, count, angle, alternate, bias_kT, interpolant)
    d, c, chi = susceptibility(dphi, u, strain, moment, restricted, diffusion, hz, modulus, tension)
    return dict(name=row["name"], half=restricted, diffusion=diffusion, hz=hz, bins=count,
                alternate=alternate, bias_kT=bias_kT, angle=angle, Y_MPa=modulus/1e6,
                interpolant=interpolant, **ports(d, c, chi, hz, tension))


def susceptibility(dphi, u, strain, moment, restricted, diffusion, hz, modulus, tension, volume=CELL, bias=BIAS):
    """Return the reciprocal coefficients for a specified angular energy and geometry."""
    check(hz > 0 and diffusion > 0 and modulus > 0 and tension >= 0 and volume > 0,
          "invalid harmonic settings")
    omega = 2*pi*hz
    levels = u + (tension*strain*volume - bias*moment) / KT
    p, event, rate = grid["event_kernel"](levels, dphi, diffusion, not restricted)
    q = (event - np.eye(len(p))) * rate
    # d(p Q)=0 at equilibrium. Project out the stationary direction explicitly.
    def perturbation(feature):
        eq = p*(feature - p@feature)/KT
        dyn = np.linalg.solve(1j*omega*np.eye(len(p)) - q.T, -q.T @ eq)
        return dyn - p*dyn.sum()

    electrical = perturbation(moment)
    mechanical = perturbation(-strain*volume)
    d = electrical @ strain
    c = 1/modulus - mechanical @ strain
    chi = PERM + electrical @ moment / volume
    check(abs(d + mechanical @ moment / volume) < 2.e-15 and c.real > 0 and chi.real > 0,
          "reciprocity or passivity error")
    return d, c, chi


def ports(d, c, chi, hz, tension, fixed_b=None):
    """Matched purely viscous load or a specified fixed load, no adaptive actuation."""
    check(hz > 0 and tension >= 0 and (fixed_b is None or fixed_b > 0), "invalid passive boundary")
    omega = 2*pi*hz
    b = 1 / (omega*abs(c)) if fixed_b is None else fixed_b
    motion = d * AMP / (1 + 1j*omega*b*c)
    stress = 1j * omega * b * motion
    displacement = chi*AMP - d*stress
    output = float(pi*omega*b*abs(motion)**2)
    net = float(-pi*AMP*displacement.imag)
    check(net >= output - 1.e-6 and net >= -1.e-6, "negative internal loss")
    # Integrate the positive and returned legs of E dD separately over a cycle.
    phase = np.exp(1j*(np.arange(16384)+.5)*(2*pi/16384))
    dw = (BIAS+AMP*phase.real) * (1j*displacement*phase).real * (2*pi/len(phase))
    positive = float(np.maximum(dw, 0.).sum())
    returned = float(-np.minimum(dw, 0.).sum())
    check(abs(positive - returned - net) < 1.e-6, "terminal integral mismatch")
    slack = float(tension - abs(stress)) < 0
    return dict(tension_kPa=tension/1000, slack=slack, B_Pa_s=float(b),
                d_pm_V=[float(d.real)*1.e12, float(d.imag)*1.e12],
                compliance_Pa_inv=[float(c.real), float(c.imag)],
                epsilon_F_m=[float(chi.real), float(chi.imag)],
                min_tension_kPa=float(tension-abs(stress))/1000, travel_pp=float(2*abs(motion)),
                output_J_m3=output, net_J_m3=net, gross_J_m3=positive, returned_J_m3=returned,
                eta_ideal=output/net if net > 1.e-8 else None, eta_95=output/(net+.05*returned),
                conductivity_for_equal_loss_S_m=net*hz/(BIAS**2+.5*AMP**2),
                recovery_for_half_ideal=1-net/returned if returned > net else 0.)


def nonlinear(row, linear, *, points=2048, tol=2.e-8):
    """Independent finite-amplitude ODE using the preselected damper and a sinusoidal drive."""
    half = linear["half"]
    dphi, u, strain, moment = grid["profile_grid"](row, half, linear["bins"], linear["angle"],
                                                 linear["alternate"], linear["bias_kT"], linear["interpolant"])
    return finite_response(dphi, u, strain, moment, linear, points=points, tol=tol)


def finite_response(dphi, u, strain, moment, linear, *, points=2048, tol=2.e-8, volume=CELL):
    """Evolve population and motion simultaneously at fixed load and finite field amplitude."""
    half = linear["half"]
    omega = 2*pi*linear["hz"]
    tension, modulus, b = linear["tension_kPa"]*1e3, linear["Y_MPa"]*1.e6, linear["B_Pa_s"]
    levels = u + (tension*strain*volume - BIAS*moment)/KT
    p = grid["softmax"](-levels)
    offset = float(p @ strain)
    face = np.arange(len(u)-1 if half else len(u))
    other = (face+1) % len(u)
    step, dm, du = (v[other]-v[face] for v in (strain, moment, u))
    rate = linear["diffusion"]/dphi**2

    def rhs(t, state):
        pop = state[:-1]
        force = modulus*(pop @ strain - offset - state[-1])
        e = BIAS + AMP*np.sin(t)
        jump = du + ((tension+force)*volume*step - e*dm)/KT
        flux = rate*(pop[face]/exprel(jump) - pop[other]/exprel(-jump))
        deriv = np.zeros_like(state)
        deriv[face] -= flux
        deriv[other] += flux
        deriv[-1] = force / b
        return deriv/omega

    phase = np.linspace(0., 2*pi, points+1)
    values = np.r_[p, 0.]
    for periods in range(1, 13):
        solution = solve_ivp(rhs, (0., 2*pi), values, method="BDF", t_eval=phase, max_step=.12,
                             atol=tol*1.e-3, rtol=tol)
        check(solution.success, "time-dependent angular solver failed")
        residual = np.max(abs(values - solution.y[:, -1]))
        values = solution.y[:, -1]
        if residual < tol:
            break
    check(residual < tol, "nonperiodic motion")
    population, x = solution.y[:-1], solution.y[-1]
    check(np.min(population) >= -tol and np.max(abs(population.sum(axis=0)-1)) < 1.e-7, "population drift")
    dynamic = modulus*(strain @ population - offset - x)
    field = BIAS + AMP*np.sin(phase)
    displacement = PERM*field + moment @ population / volume
    dw = .5*(field[1:]+field[:-1])*np.diff(displacement)
    absorbed = float(np.trapezoid(dynamic**2, phase) / (b*omega))
    integral = float(.5*(dynamic[1:]+dynamic[:-1]+2*tension) @ np.diff(x))
    net = float(dw.sum())
    check(net >= absorbed - .01 and abs(absorbed-integral) < .01, "mechanical loop did not close")
    return dict(name=linear["name"], half=half, cycles=periods, B_Pa_s=b, closure=float(residual),
                points=points, tol=tol, travel_pp=float(np.ptp(x)), min_tension_kPa=float(tension+dynamic.min())/1e3,
                output_J_m3=absorbed, work_integral_J_m3=integral, net_J_m3=net,
                gross_J_m3=float(np.maximum(dw, 0.).sum()), returned_J_m3=float(-np.minimum(dw, 0.).sum()),
                eta_95=absorbed/(net-.05*float(np.minimum(dw, 0.).sum())),
                work_relative_to_linear=absorbed/linear["output_J_m3"])


def study(data):
    rows = {r["name"]: r for r in data["records"]}
    d, a, m = "2,3-CN", "N2-2,3-CN", "3-CN"
    cases = {(k, half): response(rows[k], half)
             for k in (d, a, m, "3-CN-5-NH2", "N2-3-CN", "4-CN") for half in (False, True)}
    ag, mg = cases[a, True], cases[m, True]
    scores = dict(power=not ag["slack"] and ag["output_J_m3"] > 50 and ag["net_J_m3"] < 2000,
                  recovery=ag["eta_95"] < .5*ag["eta_ideal"],
                  meta_beats_double=cases[m, False]["output_J_m3"] > cases[d, False]["output_J_m3"],
                  meta_efficiency=mg["eta_95"] > ag["eta_95"])
    audit = [nonlinear(rows[k], cases[k, True]) for k in (a, m)]
    compare = [response(rows[k], True, **change) for k in (a, m) for change in
               ({"count": 240}, {"alternate": True}, {"diffusion": 100.}, {"diffusion": 1.e6},
                {"modulus": 1.e6}, {"interpolant": "linear"}, {"tension": 2.e4})]
    return dict(score=scores, cases=list(cases.values()), nonlinear=audit, sensitivity=compare)

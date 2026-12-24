"""Axial travel and interfacial shear during the 60 s holding task.

Equal elastic adherends. The interface alone has standard-linear-solid relaxation.
Traction is linear in slip, bilateral and spatially uniform in constitutive parameters.
No extrapolation beyond first slip/debonding, no contact, strength or retention fit.
"""
from math import expm1, isfinite, log, pi, sqrt, tanh

from scipy.optimize import brentq

LOAD = 176.58       # N
LAP = .020          # m
WIDTH = .020        # m
K = 7129.           # N per unit strain, each bar
STRAP = 2.e5        # N/m separate series component
LIMIT = .04 * pi/90
AXIAL = LOAD * LAP / (2*K)
REMAINDER = LIMIT - LOAD / STRAP - AXIAL


def factors(z):
    return 1/(z*tanh(z)), z/tanh(z)


def modes(z, ratio, seconds, tau=10., count=128):
    """Step slip / AXIAL and edge shear / mean. Bound the omitted modal weight.

    In the Laplace domain replace z² by z²(s+r/tau)/(s+1/tau). Expand coth(z)/z
    and z*coth(z) in q=(n*pi)². Each term approaches its relaxed value at a
    distinct rate (q+r*z²)/(q+z²)/tau. No finite element mesh or time step.
    """
    if not (all(isfinite(v) for v in (z, ratio, seconds, tau)) and 0.01 <= z <= 40.
            and .001 <= ratio <= 1 and seconds >= 0 and tau > 0 and 1 <= count <= 4096):
        raise ValueError("outside positive lap, time or convergence domain")
    start_c, start_p = factors(z)
    if ratio == 1 or seconds == 0:
        return start_c, start_p, 0., 0.
    end_c, end_p = factors(z * sqrt(ratio))
    remaining_c, remaining_p = end_c-start_c, start_p-end_p
    c, p = start_c, start_p
    a = z*z

    def response(q):
        return -expm1(-seconds/tau * ((q + ratio*a)/(q+a)))

    for n in range(count+1):
        q = (pi*n)**2
        weight = (1. if n == 0 else 2.) * a*(1-ratio) / ((q+a)*(q+ratio*a))
        f = response(q)
        c += weight*f
        p -= q*weight*f
        remaining_c -= weight
        remaining_p -= q*weight
    # Omitted weights are nonnegative. Their exact sum follows from the static limits.
    low, high = response((pi*(count+1))**2), -expm1(-seconds/tau)
    mid, err = (high+low)/2, (high-low)/2
    return (c + mid*remaining_c, p - mid*remaining_p,
            err*abs(remaining_c), err*abs(remaining_p))


def lap(z, ratio, seconds, tau=10.):
    c, p, err_c, err_p = modes(z, ratio, seconds, tau)
    slip = AXIAL*c
    total = LOAD/STRAP + AXIAL + slip
    return dict(z=z, ratio=ratio, seconds=seconds, tau_s=tau, end_slip_mm=1000*slip,
                total_mm=total*1000, margin_um=(LIMIT-total)*1.e6,
                edge_over_mean=p, edge_MPa=p*LOAD/(WIDTH*LAP)*1.e-6,
                tail_slip_nm=err_c*AXIAL*1.e9, tail_ratio=err_p)


def threshold(ratio, time):
    z = brentq(lambda x: lap(x, ratio, time)["margin_um"], .05, 30.)
    p = factors(z)[1]
    return dict(ratio=ratio, at_s=time, z_min=z, stiffness_N_m2=2*K*z*z/LAP**2,
                initial_edge_MPa=p*LOAD/(LAP*WIDTH)*1.e-6)


def relief(fraction, mismatch=0., clamp=False):
    """Signed free contrast in um with the second b/K changed by a relative mismatch."""
    if not 0 <= fraction <= 1 or not isfinite(mismatch) or mismatch <= -1:
        raise ValueError("inadmissible force split or relief slope")
    h1 = 4. - 323.*LOAD*fraction/K
    h2 = 4. - 323.*LOAD*(1.-fraction)*(1.+mismatch)/K
    return max(h1, 0.) + max(h2, 0.) if clamp else h1+h2


def retention(hold_s=60., release_s=.05, hold_fraction=.90, residual=.05):
    """If traction scales as charge squared, q decays exponentially. Fractions are mechanical."""
    if not (0 < hold_fraction < 1 and 0 < residual < 1 and 0 < hold_s and 0 < release_s
            and all(isfinite(v) for v in (hold_s, release_s, hold_fraction, residual))):
        raise ValueError("invalid decay target")
    keep = -2*hold_s / log(hold_fraction)
    erase = -2*release_s / log(residual)
    return dict(hold_s=hold_s, release_s=release_s, keep_fraction=hold_fraction,
                residual_fraction_of_held=residual, min_keep_tau_s=keep,
                max_erase_tau_s=erase, required_tau_ratio=keep/erase)


def finite_check(intervals, steps, seconds=60., z=1.6, ratio=.5, tau=10.):
    """Independent conservative spatial discretization and trapezoidal SLS evolution.

    s is relative slip. Memory m obeys tau*m' = s-m and q=k0*[s-(1-r)m].
    The integrated end source is T/2 at each free tail. Interior bar gradients
    use EA/2 because the two strain changes are equal and opposite.
    """
    import numpy as np
    from scipy.linalg import solve_banded

    if not (4 <= intervals <= 4096 and 1 <= steps <= 4096 and seconds > 0 and
            .01 <= z <= 40 and .001 <= ratio <= 1 and tau > 0):
        raise ValueError("invalid independent spatial check")
    dx = LAP/intervals
    k0 = 2*K*z*z/LAP**2
    mass = np.full(intervals+1, dx)
    mass[[0, -1]] *= .5
    source = np.zeros_like(mass)
    source[[0, -1]] = LOAD/2
    band = np.zeros((3, intervals+1))
    band[0, 1:] = band[2, :-1] = -K/(2*dx)
    main = mass*K/(dx*dx)
    band[1] = main+k0*mass
    s = solve_banded((1, 1), band, source)
    m = np.zeros_like(s)
    dt = seconds/steps
    beta = dt/(2*tau+dt)
    alpha = 1-2*beta
    band[1] = main+k0*mass*(1.-(1-ratio)*beta)
    for _ in range(steps):
        memory = alpha*m + beta*s
        rhs = source + k0*(1-ratio)*mass*memory
        s = solve_banded((1, 1), band, rhs, check_finite=False)
        m = memory + beta*s
    shear = k0*(s-(1-ratio)*m)
    if abs(mass@shear-LOAD) > 1.e-5 or not np.isfinite(shear).all():
        raise ValueError("unclosed lap force")
    return dict(intervals=intervals, steps=steps, end_slip_mm=float(s[0])*1000,
                margin_um=(REMAINDER-float(s[0]))*1.e6, edge_MPa=float(shear[0])/WIDTH/1.e6)


def study():
    start, finish = [lap(1.6, .5, t) for t in (0., 60.)]
    return dict(load_N=LOAD, length_mm=LAP*1000, width_mm=WIDTH*1000, strap_N_m=STRAP, EA_N=K,
                allowance_mm=LIMIT*1000, axial_mm=AXIAL*1000, strap_mm=LOAD/STRAP*1000,
                remaining_mm=REMAINDER*1000, free_gap_um=35.*LOAD/K, mean_MPa=LOAD/LAP/WIDTH/1e6,
                snapshots=[lap(z, r, t) for z, r in ((1.6, 1.), (1.6, .5), (1.8, .5), (2.4, .3))
                           for t in (0., 1., 10., 30., 60., 600.)],
                thresholds=[threshold(r, 60.) for r in (1., .8, .5, .3, .2, .1)],
                first_miss_s=brentq(lambda t: lap(1.6, .5, t)["margin_um"], 0., 600.)
                if start["margin_um"] >= 0 > lap(1.6, .5, 600.)["margin_um"] else None,
                contrast_um=[dict(fraction=f, matched=relief(f), mismatch_10pct=relief(f, .1),
                                  clipped=relief(f, clamp=True)) for f in (0., .25, .5, .75, 1.)],
                retain=retention(), independent=[finite_check(n, n) for n in (64, 256, 1024)],
                score=dict(initial_pass=start["margin_um"] > 0, hold_miss=finish["margin_um"] < 0,
                           shear_decreased=finish["edge_MPa"] < start["edge_MPa"]))

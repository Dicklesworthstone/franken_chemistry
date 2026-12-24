"""Q24. Finite-amplitude tilt in a hypothetical polar or nonpolar elastomer."""
from math import pi
import numpy as np
from scipy.integrate import solve_ivp
from scipy.optimize import brentq

EPS = 8.8541878128e-12
K = 2.e6
Y = 15.e6
HZ = 10.
OMEGA = 2.*pi*HZ
B = Y/OMEGA
PRE = 250000.


def motion(polar=.05, fraction=1., *, tilt_deg=45., bias_MVm=0., tau_ms=5., bins=2048,
           direction_deg=90., amp_MVm=10., settle=1.e-9):
    """Common stress. Two population angles and one total shortening plus a constant preload."""
    if not (0 <= polar <= .1 and 0 <= fraction <= 1 and 5 <= tilt_deg <= 85 and 0.5 <= tau_ms <= 100
            and 0 <= direction_deg <= 180 and abs(bias_MVm) <= 10 and 0.5 <= amp_MVm <= 10
            and 512 <= bins <= 8192 and 1.e-13 <= settle <= 1.e-9):
        raise ValueError("director screen out of domain")
    eta = K*tau_ms*.001
    theta0, beta = np.deg2rad([tilt_deg, direction_deg])
    w = np.array([fraction, 1.-fraction])
    signs = np.array([polar, -polar])
    amp, bias = amp_MVm*1.e6, bias_MVm*1.e6

    def strain(theta):
        return .1*(np.sin(theta)**2-.5)

    def rates(t, state):
        theta = state[:2]
        field = bias+amp*np.sin(t)
        total = Y*(w@strain(theta)-state[2])
        angle = theta-beta
        p = signs if theta.ndim == 1 else signs[:, None]
        gradient = .5*K*np.sin(2*(theta-theta0)) + p*field*np.sin(angle)
        gradient += .5*EPS*5.*field**2*np.sin(2*angle)+(PRE+total)*.1*np.sin(2*theta)
        return -gradient/eta, total/B

    def rhs(t, state):
        angular, rate = rates(t, state)
        return np.array([*angular, rate])/OMEGA

    init = brentq(lambda t: .5*K*np.sin(2*(t-theta0))+.1*PRE*np.sin(2*t), 0., pi/2)
    state = np.array([init, init, strain(init)])
    t = np.linspace(0., 2*pi, bins+1)
    for period in range(1, 41):
        sol = solve_ivp(rhs, (0., 2.*pi), state, t_eval=t, method="DOP853", rtol=1.e-10, atol=1.e-12,
                        max_step=2*pi/40.)
        if not sol.success:
            raise ValueError("director integration failed")
        residual = np.max(abs(sol.y[:, -1]-state))
        state = sol.y[:, -1]
        if residual < settle:
            break
    if residual >= settle or np.max(abs(sol.y[:2]-theta0)) >= pi/2:
        raise ValueError("no closed tilted orbit in original branch")
    theta, x = sol.y[:2], sol.y[2]
    angular, velocity = rates(t, sol.y)
    tension = PRE+B*velocity
    projection = np.cos(theta-beta)
    field = bias+amp*np.sin(t)
    # dD/dt contains angular motion and displacement current. Integrate power at the same times.
    dot_cos = -angular*np.sin(theta-beta)
    effective = EPS*(3.+5.*(w@projection**2))
    current = (w*signs)@dot_cos + effective*amp*OMEGA*np.cos(t) + 10*EPS*field*(w@(projection*dot_cos))
    power = field*current

    def integral(values):
        return float(np.mean(values[:-1])/HZ)
    work = integral(tension*velocity)
    heat = integral(eta*(w@(angular**2)))
    net = integral(power)
    gross = integral(np.maximum(power, 0.))
    if (not np.isfinite(net) or abs(work+heat-net) > .01 or work < -1.e-5 or
            abs(work-integral(B*velocity**2)) > .005):
        raise ValueError("dissipative director cycle did not close")
    coeff = 2*np.fft.rfft(x[:-1])[1:3]/bins
    return dict(P_C_m2=polar, fraction=fraction, tilt_deg=tilt_deg, direction_deg=direction_deg,
                bias_MVm=bias_MVm, amplitude_MVm=amp_MVm, tau_ms=tau_ms, cycles=period,
                residual=residual, samples=bins, travel_pp=np.ptp(x), harmonics=abs(coeff).tolist(),
                first_complex=[coeff[0].real, coeff[0].imag], peak_rotation_deg=np.rad2deg(np.max(abs(theta-theta0))),
                min_tension_kPa=tension.min()/1000, delivered_J_m3=work, angular_heat_J_m3=heat,
                net_J_m3=net, balance_J_m3=net-heat-work, gross_J_m3=gross, returned_J_m3=gross-net,
                eta_95=work/(net+.05*(gross-net)))


def study():
    aligned, opposed, ordinary, attenuated = motion(), motion(fraction=.5), motion(0.), motion(.005)
    score = dict(loaded=aligned["delivered_J_m3"] > 1000 and aligned["min_tension_kPa"] > 0,
                 cancels=opposed["harmonics"][0] < .01*aligned["harmonics"][0],
                 expensive=opposed["net_J_m3"] > .5*aligned["net_J_m3"],
                 ordinary=ordinary["harmonics"][0] < .01*ordinary["harmonics"][1],
                 screening=attenuated["delivered_J_m3"] < .05*aligned["delivered_J_m3"])
    tests = [motion(**params) for params in (
        dict(fraction=0.), dict(fraction=.90), dict(tilt_deg=20.), dict(tilt_deg=70.),
        dict(polar=0., bias_MVm=5., amp_MVm=5.), dict(polar=0., direction_deg=0.),
        dict(tau_ms=1.), dict(tau_ms=20.), dict(tau_ms=50.), dict(bins=4096))]
    return dict(score=score, cases=[aligned, opposed, ordinary, attenuated], sensitivity=tests)

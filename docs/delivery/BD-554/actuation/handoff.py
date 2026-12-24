"""Q19. Interfacial relaxation versus an actively shaped redistribution of load.

Angular responses are normalized to equilibrium. A nonnegative mixture has unit
initial weight, including any part arriving as a step at t=0. Its first moment in
z=exp(-rate*T) is the fraction remaining on the restraint at T.
"""
from math import exp, log, pi, sqrt
from pathlib import Path
import runpy
import sys

import numpy as np
from scipy.integrate import solve_ivp
from scipy.optimize import brentq, minimize_scalar

evaluate = runpy.run_path(str(Path(__file__).with_name("evaluate.py")))
T = .05
P = .05
INERTIA = .204
K = 160.
ZETA = .2
TORQUE = .4
EQUILIBRIUM = (TORQUE/K)*180/pi
NATURAL = sqrt(K/INERTIA)
A = ZETA*NATURAL
W = NATURAL*sqrt(1.-ZETA**2)
POLE = -A + 1j*W
PEAK = pi/W
ANGLE_LIMIT = .20


def step(t):
    t = np.maximum(t, 0.)
    return 1.-np.exp(-A*t)*(np.cos(W*t)+A/W*np.sin(W*t))


def impulse(t):
    return NATURAL**2/W * np.exp(-A*np.maximum(t, 0.))*np.sin(W*np.maximum(t, 0.))


def integral(t):
    return np.maximum(t, 0.) - (impulse(t)+2*A*step(t))/NATURAL**2


def ramp(t, duration):
    if not .001 <= duration < 2*PEAK:
        raise ValueError("duration outside transfer comparison")
    return (integral(t)-integral(t-duration))/duration


def decaying(t, rate, lo, hi):
    """Convolution of the impulse response with the decaying fraction over lags [lo,hi]."""
    def anti(v):
        return np.exp(POLE*v-rate*(t-v))
    return NATURAL**2/W * ((anti(hi)-anti(lo))/(rate+POLE)).imag


def single(t, tau):
    if not 0. < tau <= .1:
        raise ValueError("unsupported relaxation")
    return step(t)-decaying(t, 1/tau, 0., t)


def lower(time, cells=16384, deadline=T, residual=P):
    """Conservative cell endpoints then an affine support. No convexity of the transfer is assumed."""
    if not (PEAK < time < 2*PEAK and 1 <= cells <= 262144 and 0 < deadline <= .15 and 0 <= residual < 1.):
        raise ValueError("need two impulse lobes and a passive residual constraint")
    # y = step - I_positive - I_negative. I_positive grows with z, I_negative decreases.
    # z=0 is an immediate step, with zero residual contribution to either integral.
    right = np.arange(1, cells+1)/cells
    left = np.r_[0., right[:-1]]
    rates = -np.log(right)/deadline
    positive = decaying(time, rates, 0., PEAK)
    negative = np.r_[0., decaying(time, rates[:-1], PEAK, time)]
    cell_lo = step(time)-positive-negative
    if np.min(positive) < -1.e-10 or np.max(negative) > 1.e-10:
        raise ValueError("unresolved impulse signs")

    def bound(slope):
        # y(z) >= intercept - slope*z. Any nonnegative slope suffices.
        return float(np.min(cell_lo+slope*left)-slope*residual)
    best = minimize_scalar(lambda b: -bound(b), method="bounded", bounds=(0., 8.),
                           options={"xatol": 1.e-12})
    if not best.success:
        raise ValueError("support search failed")
    slope = max((0., best.x, 8.), key=bound)
    factor = bound(slope)
    return dict(time_ms=time*1000, deadline_ms=deadline*1000, residual=residual, cells=cells,
                slope=slope, intercept=factor+slope*residual, lower_factor=factor,
                lower_deg=factor*EQUILIBRIUM)


def report_peak(curve, *, after, tolerance=1.e-9):
    # Search all lobes to 1 s, then use the waveform-specific tail estimate.
    ticks = np.linspace(0., 1., 10001)
    i = int(np.argmax(curve(ticks)))
    answer = minimize_scalar(lambda t: -curve(t), method="bounded", bounds=(ticks[i-1], ticks[i+1]),
                             options={"xatol": tolerance})
    if not answer.success or -answer.fun <= after:
        raise ValueError("unresolved peak or tail")
    return dict(peak_ms=1000*answer.x, peak_factor=-answer.fun, peak_deg=-answer.fun*EQUILIBRIUM,
                tail_from_1s_deg=after*EQUILIBRIUM, max_deficit_N=10.*ANGLE_LIMIT/(-answer.fun*EQUILIBRIUM))


def shaped(duration=T):
    """Earliest and latest admissible steps realize a common-time lower limit."""
    if not 0 < duration < PEAK:
        raise ValueError("deadline extends beyond first peak")
    t = brentq(lambda x: step(x)-step(x-duration), PEAK, PEAK+duration, xtol=1.e-14)
    first = impulse(t-duration)/(impulse(t-duration)-impulse(t))
    # All translated steps on [t-duration,t] are >= the common endpoint.
    curve = lambda x: first*step(x)+(1.-first)*step(x-duration)
    result = report_peak(curve, after=1.+NATURAL/W*exp(-A*(1.-duration)))
    if not 0. < first < 1. or abs(result["peak_factor"]-step(t)) > 1.e-8:
        raise ValueError("two-step peak does not attain the bound")
    return dict(duration_ms=duration*1000., initial_fraction=first, final_fraction=1.-first,
                remaining_charge_fraction=sqrt(1.-first), lower_deg=step(t)*EQUILIBRIUM, **result)


def independent(tau):
    def slope(t, y):
        x, v = y
        return v, NATURAL**2*(1.-exp(-t/tau)-x)-2*A*v
    times = np.linspace(0., .5, 2001)
    sol = solve_ivp(slope, (0., .5), [0., 0.], t_eval=times, method="DOP853", rtol=1.e-10, atol=1.e-12)
    if not sol.success:
        raise ValueError("unresolved handoff")
    return float(EQUILIBRIUM*np.max(abs(sol.y[0]-single(times, tau))))


def study():
    tau = -T/log(P)
    # For t>=1, bound |sin| and |cos| in the exact step and residual convolution.
    exp_tail = 1.+exp(-A)*(NATURAL/W+NATURAL**2/W/(1./tau-A))
    leak = report_peak(lambda t: single(t, tau), after=exp_tail)
    abrupt = report_peak(step, after=1.+NATURAL/W*exp(-A))
    ramps = [dict(duration_ms=d*1000,
                  **report_peak(lambda t: ramp(t, d), after=1.+NATURAL/W*exp(-A*(1.-d)))) for d in (T, .15)]
    pair = shaped()
    rows = [lower(t*.001) for t in range(115, 161, 5)]
    strongest = max(rows, key=lambda x: x["lower_deg"])
    fine = lower(strongest["time_ms"]*.001, 65536)
    score = dict(exponential=leak["peak_deg"] > ANGLE_LIMIT, mixture=strongest["lower_deg"] > ANGLE_LIMIT,
                 smaller=.9*strongest["lower_deg"] <= ANGLE_LIMIT, shaped=pair["peak_deg"] < ANGLE_LIMIT,
                 linear=ramps[0]["peak_deg"] > ANGLE_LIMIT)
    q19 = dict(score=score, equilibrium_deg=EQUILIBRIUM, force_tau_ms=tau*1000, charge_tau_ms=tau*2000.,
               exponential=leak, independent_error_deg=independent(tau), step=abrupt, ramps=ramps,
               pair=pair, spectra=rows, fine=fine,
               exact_deadline_ms=1.e3*brentq(lambda d: shaped(d)["peak_deg"]-ANGLE_LIMIT, .005, .10))
    return evaluate["report"]("handoff", ["HANDOFF_FORECAST.md"], Q19=q19)


if __name__ == "__main__":
    sys.exit(evaluate["cli"](__doc__, study, "handoff.json"))

"""Q20. Charge taper control. Preactivation, release and interfacial shear are separate laws."""
from math import exp, pi, sqrt
from pathlib import Path
import runpy
import sys

import numpy as np
from scipy.integrate import solve_ivp

evaluate = runpy.run_path(str(Path(__file__).with_name("evaluate.py")))
arm = evaluate["model"]("handoff")
K, I, M, A, N, W, SCALE = (arm[k] for k in ("K", "INERTIA", "TORQUE", "A", "NATURAL", "W", "EQUILIBRIUM"))
NODES, WEIGHTS = np.polynomial.legendre.leggauss(10)
NODES = .5*(NODES+1.)
WEIGHTS *= .5


def schedule(middle=47., last=98., tail=.048, first=.48, duration=2.):
    """Return the beginning, end and charge levels of each linear segment in seconds."""
    if not (0 < duration < middle and middle+duration <= last and last+duration < 180.
            and 0 <= tail <= first < 1.):
        raise ValueError("unordered discharge or invalid remaining fractions")
    result = [(0., duration*.001, 1., sqrt(first)),
              (middle*.001, (middle+duration)*.001, sqrt(first), sqrt(tail))]
    if tail > 0:
        result.append((last*.001, (last+duration)*.001, sqrt(tail), 0.))
    return result


def released(t, segments, torque_linear=False):
    r = np.ones_like(t, dtype=float)
    for a, b, q0, q1 in segments:
        p = np.clip((t-a)/(b-a), 0., 1.)
        r -= p*(q0*q0-q1*q1) if torque_linear else p*(q0-q1)
    return 1.-r if torque_linear else 1.-r*r


def response(t, segments, torque_linear=False):
    """Superpose steps. Integrate the time-dependent torque slope on each ramp separately."""
    out = np.zeros_like(t, dtype=float)
    for a, b, q0, q1 in segments:
        end = np.clip((t-a)/(b-a), 0., 1.)[..., None]
        pos = NODES*end
        slope = q0*q0-q1*q1 if torque_linear else 2.*(q0-q1)*(q0+(q1-q0)*pos)
        out += np.sum(WEIGHTS*end*slope*arm["step"](np.asarray(t)[..., None]-a-(b-a)*pos), axis=-1)
    return float(out) if np.ndim(t) == 0 else out


def independent(segments):
    """A second route through the dynamics, with mechanical work and heat integrals."""
    B = 2*A*I
    def rhs(t, y):
        x, v = y[:2]
        moment = M*released(t, segments)
        return v, (moment-B*v-K*x)/I, moment*v, B*v**2
    steps = np.unique([0., *(x for seg in segments for x in seg[:2]), .5])
    y = np.zeros(4)
    error = 0.
    for a, b in zip(steps, steps[1:]):
        sol = solve_ivp(rhs, (a, b), y, method="DOP853", t_eval=np.linspace(a, b, 101),
                        atol=1.e-13, rtol=1.e-10)
        if not sol.success:
            raise ValueError("unresolved release dynamics")
        y = sol.y[:, -1]
        error = max(error, float(np.max(abs(sol.y[0]*180/pi-SCALE*response(sol.t, segments)))))
    energy = .5*(I*y[1]**2+K*y[0]**2)
    balance = float(y[2]-y[3]-energy)
    if abs(balance) > 1.e-10 or error > 1.e-7:
        raise ValueError("handoff solution disagreement")
    return dict(max_error_deg=error, supplied_mJ=y[2]*1.e3, dissipated_mJ=y[3]*1.e3,
                final_mJ=energy*1.e3, balance_J=balance)


def case(*, linear=False, audit=False, **options):
    s = schedule(**options)
    after = 1.+N/W*exp(-A*(1.-s[-1][1]))
    r = arm["report_peak"](lambda t: response(t, s, linear), after=after)
    rate = None if linear else max((qa-qb)/(b-a) for a, b, qa, qb in s)
    return dict(**r, segments_s=s, torque_linear=linear, finish_ms=s[-1][1]*1.e3,
                remaining_at_50ms=1.-float(released(.05, s, linear)), max_I_per_Q0_s_inv=rate,
                independent=independent(s) if audit else None)


def study():
    main, complete = case(audit=True), case(tail=0., middle=48., audit=True)
    hold = evaluate["model"]("hold")
    first, final = [hold["lap"](1.6, .5, t)["end_slip_mm"] for t in (0., 60.)]
    error = 100.*abs(final-first)
    margin = main["max_deficit_N"]-10.
    score = dict(taper=main["peak_deg"] < .2, full=complete["peak_deg"] > .2,
                 short_margin=0. < margin < .25, creep=error > 6.)
    examples = [case(**kw) for kw in (dict(linear=True), dict(middle=48.), dict(middle=49.),
                                      dict(last=60.), dict(tail=.024), dict(first=.40), dict(first=.6))]
    result = dict(score=score, staged=main, complete=complete, sensitivity=examples, margin_N=margin,
                  slip_difference_um=(final-first)*1000, uncorrected_N=error, position_margin_um=margin*10.)
    return evaluate["report"]("taper", ["TAPER_FORECAST.md", "handoff.json"], Q20=result)


if __name__ == "__main__":
    sys.exit(evaluate["cli"](__doc__, study, "taper.json"))

"""Q22. Continue the two-body contact with zero charge and account for the complete opening tail."""
from math import isfinite
from pathlib import Path
import runpy
import sys

import numpy as np
from scipy.integrate import solve_ivp

evaluate = runpy.run_path(str(Path(__file__).with_name("evaluate.py")))
trap = evaluate["model"]("trap")
c = trap["contact"]
MP, ML, KP, KL, BL, GAP = [c[k] for k in ("MP", "ML", "KP", "KL", "BL", "GAP")]


def tail(row, fine=False):
    b = row["damping_Ns_m"]
    a, loss, width = [row[k]*1.e-6 for k in ("adhesion_uJ", "loss_uJ", "width_um")]
    def rhs(_, state):
        x, u, y, v = state[:4]
        r, _, heat = c["surface"](x-y-GAP, u-v, a, loss, width)
        return u, (-KP*x-b*u-r)/MP, v, (r-KL*y-BL*v)/ML, b*u*u+BL*v*v+heat

    def edge(_, state):
        return state[0]-state[2]-GAP+width

    def jacobian(_, state):
        # Use exact derivatives. The integrated heat does not feed back into
        # the equations. Numerical perturbations of that column are unobservable.
        x, u, y, v = state[:4]
        delta, speed = x-y-GAP, u-v
        s = 1.+delta/width
        p = 6.*s*(1.-s)/width if 0. < s < 1. else 0.
        dp = 6.*(1.-2.*s)/width**2 if 0. < s < 1. else 0.
        opening = max(0., -speed)
        factor = opening/(opening+.001)
        rv = loss*p*.001/(opening+.001)**2 if speed < 0. else 0.
        rx = 7.5/.00025*np.sqrt(max(delta, 0.)/.00025) - (a+loss*factor)*dp
        hx = -loss*factor*dp*speed
        hv = -loss*factor*p+rv*speed
        return np.array([[0., 1., 0., 0., 0.],
                         [(-KP-rx)/MP, (-b-rv)/MP, rx/MP, rv/MP, 0.],
                         [0., 0., 0., 1., 0.],
                         [rx/ML, rv/ML, (-KL-rx)/ML, (-BL-rv)/ML, 0.],
                         [hx, 2.*b*u+hv, -hx, 2.*BL*v-hv, 0.]])

    def stored(state):
        x, u, y, v = state[:4]
        return .5*(MP*u*u+ML*v*v+KP*x*x+KL*y*y)+c["surface"](x-y-GAP, u-v, a, loss, width)[1]

    start = np.array(row["terminal"]+[0.])
    steps = solve_ivp(rhs, (.1, .5), start, method="DOP853" if fine else "Radau", events=edge,
                      rtol=1.e-10 if fine else 1.e-9, atol=1.e-14 if fine else 1.e-13,
                      max_step=.0003 if fine else .0008, **({} if fine else {"jac": jacobian}))
    if not steps.success:
        raise ValueError("incomplete zero-charge trajectory")
    final = steps.y[:, -1]
    energy = stored(final)
    residual = stored(start)-energy-final[4]
    if (not isfinite(residual) or abs(residual) > 1.e-11 or min(np.diff(steps.y[4])) < -1.e-13
            or abs(stored(start)*1.e9-row["remaining_nJ"]) > 1.e-4):
        raise ValueError("unclosed passive segment")
    speed = [p[1]-p[3] for p in steps.y_events[0]]
    exits = [float(t*1000) for t, s in zip(steps.t_events[0], speed, strict=True) if s < 0.]
    if any(abs(s) < 1.e-9 for s in speed):
        raise ValueError("tangent at edge")
    inside = edge(0., final) > 0.
    # Outside, reaching the edge again costs at least this spring energy.
    threshold = .5*trap["K"]*(GAP-width)**2
    return dict(adhesion_uJ=a*1.e6, loss_uJ=loss*1.e6, width_um=width*1.e6, fine=fine,
                passive_start=trap["classify"](row)["outcome"], starts_inside=edge(0., start) > 0.,
                crossings_ms=(1000*steps.t_events[0]).tolist(), exits_ms=exits,
                last_exit_ms=exits[-1] if exits and not inside else None, final_inside=inside,
                final_nJ=energy*1.e9, heat_nJ=final[4]*1.e9, residual_J=residual,
                exclusion_threshold_nJ=threshold*1.e9, cannot_return=not inside and energy < threshold-1.e-11)


def study():
    rows = [c["pulses"](2., w, l, width, fine=True)
            for w, l, width in ((.5, .5, 20.), (.25, 1., 20.), (.25, .75, 20.), (.25, 1., 30.))]
    main = [tail(row) for row in rows]
    fine = [tail(row, True) for row in rows[:2]]
    for x, y in zip(main[:2], fine, strict=True):
        if (x["final_inside"] != y["final_inside"] or len(x["crossings_ms"]) != len(y["crossings_ms"])
                or not np.allclose(x["crossings_ms"], y["crossings_ms"], atol=.01, rtol=0.)):
            raise ValueError("integration uncertainty affects escape")
    a, b = fine
    last = b["last_exit_ms"]
    score = dict(by_300=last is not None and last <= 300. and b["cannot_return"],
                 through_120=b["starts_inside"] and (not b["exits_ms"] or b["exits_ms"][0] >= 120.),
                 trapped=a["starts_inside"] and a["final_inside"] and not a["crossings_ms"])
    return evaluate["report"]("dwell", ["DWELL_FORECAST.md", "tack.json"],
                              Q22=dict(score=score, cases=main, refinement=fine))


if __name__ == "__main__":
    sys.exit(evaluate["cli"](__doc__, study, "dwell.json"))

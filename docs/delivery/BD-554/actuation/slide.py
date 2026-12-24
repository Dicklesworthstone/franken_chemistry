"""Q79–80. Slide the two sublattices relative to one another before testing the other coordinates."""
from math import pi
from pathlib import Path
import runpy
import sys

import numpy as np
from scipy.optimize import brentq

ev = runpy.run_path(str(Path(__file__).resolve().with_name("evaluate.py")))
tilt = ev["model"]("tilt")
P, D, MAT, MPA, st, nb, check = (tilt[k] for k in ("P", "D", "MAT", "MPA", "st", "nb", "check"))


def optimize(k, modes, count=1024):
    """Find all sign changes of the derivative. A global curvature bound audits the search."""
    check(count in (1024, 2048) and modes.shape == k.shape and np.isfinite(modes).all(), "invalid series")
    period = 2*pi/k[0]
    s = np.linspace(0., period, count+1)
    mat = np.exp(-1j*np.outer(s, k))
    table = (mat@modes).real
    derivative = (mat@(-1j*k*modes)).real

    def evaluate(x, order):
        return float(np.real(np.exp(-1j*x*k)@((-1j*k)**order*modes)))
    starts = [0., period/2.]
    for j in np.flatnonzero(derivative[:-1]*derivative[1:] < 0.):
        if abs(derivative[j]) < 1.e-11 or abs(derivative[j+1]) < 1.e-11:
            continue
        starts.append(brentq(evaluate, s[j], s[j+1], args=(1,), xtol=1.e-13))
    starts.extend(s[np.abs(derivative) < 1.e-11])
    optimum = min(starts, key=lambda v: evaluate(v, 0))
    if max(abs(modes.imag)) < 1.e-14:
        optimum = min(optimum, period-optimum)
    value = evaluate(optimum, 0)
    error = .125*(period/count)**2*(abs(modes)@(k*k))
    check(-1.e-10 <= min(table)-value <= error+1.e-10 and abs(evaluate(optimum, 1)) < 1.e-8,
          "axial minimum unresolved")
    return dict(s_A=optimum, s_over_P=optimum/period, relative=value, curvature_A2=evaluate(optimum, 2),
                grid_bound=error, endpoint=min(table[0], table[count//2]), gain=min(table[0], table[count//2])-value)


def evaluate(profile, size=64, count=1024):
    z, q = profile
    w, k, r, K, K1, _ = tilt["derivatives"](P, D, size, size)
    i, j = np.indices(w.shape)
    odd = (i+j) % 2 == 1
    amplitude = np.exp(1j*np.outer(k, z))@q
    weight = .5*(w[odd]@K[odd])
    parallel = weight*abs(amplitude)**2
    anti = weight*amplitude**2
    u = optimize(k, parallel, count)
    a = optimize(k, anti, count)
    s = u["s_A"]
    phase = np.exp(-1j*k*s)
    fixed = np.real(np.array([anti, anti.conj()])@phase)-u["relative"]
    field = .5*(fixed[1]-fixed[0])
    multiplier = np.where(odd[..., None], phase.real, 1.)
    kernel = K*multiplier
    spin = kernel@(amplitude.imag**2)
    check(abs(np.mean(fixed)+np.sum((spin*w)[odd])) < 1.e-9, "one-site terms not resolved")
    flip = -2.*np.sum(spin*w)-2.*abs(field)
    stripes = [-st["col"]["walls"](np.arange(size+1), t)@(w*spin).sum(axis=1) for t in range(1, 65)]
    # For unit cell A+ B- the energy change is -sum_odd U - h, with h_A=h and h_B=-h.
    result = dict(uniform=u, opposite=a, free_advantage=a["relative"]-u["relative"],
                  fixed_advantage=fixed.tolist(), field_A=field, flip=flip, stripe=min(stripes),
                  width=int(np.argmin(stripes))+1, nearest=-spin[1, 0])

    # The offset mode is even under rotation by pi around the column axis.
    # Both shear and tilt are odd. Check the sum of their mixed derivatives explicitly.
    b, db, ddb = tilt["form"](profile, k)
    h = K1*multiplier
    cs = [-.5*r*r*(kernel@(k*k*b)), .5*r*(h@(k*k*db)), -(kernel@(.5*k*k*ddb+k*db))]
    electrostatic = .5*np.array([(w*t).sum() for t in cs])
    electrostatic[2] += .5*tilt["internal"](profile)
    side = np.arange(-size, size+1)
    n, m = np.meshgrid(side, side)
    x, y = abs(n), abs(m)
    mixed = []
    # Differentiate the mixed monomer potential from one parity toward the other.
    # The sign convention here chooses +s for the neighbor translation.
    gg = -(K@(phase.real*(k*k)*b))*odd
    gt = (K1@(phase.real*k*k*db))*odd
    for f in (gg, gt/r):
        mixed.append(.5*D*np.sum(m*f[x, y]))
    check(max(map(abs, mixed)) < 1.e-9, "residual mixed mode")
    base = 1.e-6*np.array([MAT[k] for k in "ABC"])
    moment = nb["moment"](profile)
    polar = moment*tilt["dom"]["DEBYE"]*MAT["sites"]*tilt["dom"]["NA"]
    shiftable = u["curvature_A2"] > 1.e-8
    stiffness = MPA*electrostatic
    response = (tilt["response"](base+stiffness, polar) if shiftable else
                dict(stable=False, reason="No stable shift response."))
    return result, dict(electrostatic_MPa=stiffness.tolist(), mixed=mixed, shift_stable=shiftable,
                        response=response, original=tilt["response"](base, polar))


def run():
    rows, mechanics = [], []
    for meta, profile in st["roster"]():
        if meta["name"] != "RFM-5":
            continue
        first, base = evaluate(profile)
        r, a = evaluate(profile, 88, 2048)
        def nums(row, mech):
            return np.array([row["uniform"]["s_A"], row["free_advantage"], row["flip"], row["stripe"],
                             *mech["electrostatic_MPa"]])
        change = max(abs(nums(first, base)-nums(r, a)))
        check(change < 1.e-7, "unresolved column displacement")
        rows.append(dict(**meta, **r, refinement=change))
        mechanics.append(dict(**meta, **a))
    p = next(x for x in rows if x["primary"])
    m = next(x for x in mechanics if x["primary"])
    u = p["uniform"]
    alt = next(x["uniform"] for x in rows if x["charge"] == 1 and x["seed"] == p["seed"])
    score = dict(interior=1.e-8 < u["s_over_P"] < .5-1.e-8, similar=abs(u["s_over_P"]-alt["s_over_P"]) < .1,
                 gain=u["gain"] > .1, opposite=p["free_advantage"] < 0.,
                 fixed=any(min(x["fixed_advantage"]) > 0. for x in rows),
                 cheaper=all(min(x["flip"], x["stripe"]) < 0. for x in rows))
    stable = [x["response"] for x in mechanics if x["response"]["stable"]]
    curvature = dict(positive=m["electrostatic_MPa"][0] > 0., primary=m["response"]["stable"],
                     opposite=any(x["rail_e_mC_m2"] < 0. for x in stable),
                     unstable=len(stable) < 4, limited=not any(abs(x["rail_e_mC_m2"]) >= 16.61 for x in stable),
                     settled=all(x["shift_stable"] for x in mechanics))
    return dict(score=score, period_A=P, cases=rows), dict(score=curvature, cases=mechanics)


def study():
    a, b = run()
    return ev["report"]("slide", ["WIDTH_FORECAST.md", "tilt.json", "mesogens.json", "inventory.json",
                                  "junctions.json", "coupled.json", "reciprocal.json"], Q79=a, Q80=b)


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "slide.json"))

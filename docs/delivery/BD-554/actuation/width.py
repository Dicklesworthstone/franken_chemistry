"""Q81. Full-atom exclusion in the two-column model. Continuous rotation and optional free register."""
from functools import lru_cache
import heapq
from itertools import product
from math import cos, pi, sin, sqrt
from pathlib import Path
import runpy
import sys

import numpy as np
from scipy.spatial.distance import cdist

ev = runpy.run_path(str(Path(__file__).resolve().with_name("evaluate.py")))
t = ev["model"]("tilt")
P, D, check = (t[k] for k in ("P", "D", "check"))
RADII = dict(H=1.20, C=1.70, N=1.55, O=1.52, F=1.47)


def geometry(item, xyz):
    i, j = item["ends"]
    x = xyz[j]-xyz[i]
    x /= np.linalg.norm(x)
    y = np.cross(x, np.eye(3)[np.argmin(abs(x))])
    y /= np.linalg.norm(y)
    frame = np.column_stack([x, y, np.cross(x, y)])
    check(abs(np.linalg.det(frame)-1.) < 1.e-10 and len(xyz) == 65, "improper orientation")
    centers = (xyz-.5*(xyz[i]+xyz[j]))@frame
    radii = np.array([RADII[k] for k in item["atoms"]])
    check(np.ptp(centers[:, 0]) < P and np.isfinite(centers).all(), "unresolved coordinates")
    return centers[:, 0], centers[:, 1]+1j*centers[:, 2], radii


def phase(angle):
    return complex(cos(angle), sin(angle))


def transverse(delta, d, odd):
    """Nearest displacement of required parity. For even pairs exclude the origin in this calculation."""
    a = (delta.real+delta.imag)/(2*d)-.5*odd
    b = (delta.real-delta.imag)/(2*d)-.5*odd
    i, j = np.rint(a), np.rint(b)
    r2 = (a-i)**2+(b-j)**2
    if not odd:
        zero = (i == 0.) & (j == 0.)
        r2 += np.where(zero, 1.-2.*np.maximum(abs(a), abs(b)), 0.)
    return np.sqrt(2.*d*d*np.maximum(0., r2))


def bounds(geom, d, period=P):
    """Enclose the bottleneck by following the nearest image at the box center."""
    x, y, radius = geom
    check(4. <= d <= 10. and period > np.ptp(x), "spacing outside packing test")
    i, j = np.triu_indices(len(x))
    dx, dy, total = abs(x[i]-x[j]), y[i]-y[j], radius[i]+radius[j]
    axial = np.min(np.hypot(period-dx, abs(dy))/total)
    # For a fixed positive witness, upper bounds need just one contact. For the lower
    # bound, dropping a pair is legal only when another pair supplies a smaller cap.
    dx = np.minimum(dx, period-dx)
    cap = min(axial, sqrt(2.)*d/(2*radius.max()))
    possible = np.hypot(dx, np.maximum(0., sqrt(2.)*d-abs(dy))) <= cap*total+1.e-9
    dx, dy, total = dx[possible], dy[possible], total[possible]
    norms = abs(dy)

    @lru_cache(maxsize=4096)
    def own(angle, half):
        rho = transverse(dy*phase(angle), d, False)
        low = np.min((dx*dx+rho*rho)/(total*total))
        high = np.min((dx*dx+(rho+norms*(2.*sin(.5*half)))**2)/(total*total))
        return min(cap, sqrt(low)), min(cap, sqrt(high))

    i, j = np.indices((len(x), len(x))).reshape((2, -1))
    dv, a, b, den = x[i]-x[j], y[i], y[j], radius[i]+radius[j]
    a0, b0 = abs(a), abs(b)

    def box(center, half, incumbent=-1.):
        alpha, beta, s = center
        da, db, ds = half
        u = own(alpha, da)
        v = own(beta, db)
        high = min(u[1], v[1])
        if high <= incumbent:
            return -1., high
        r = abs(dv-s)
        r = abs(r-period*np.rint(r/period))
        # Larger axial differences cannot set the center minimum. At the upper end
        # of the box this subset still bounds the minimum from above.
        indices = np.flatnonzero(r <= den*min(u[0], v[0], cap)+1.e-9)
        if not len(indices):
            return min(u[0], v[0]), high
        rho = transverse(a[indices]*phase(alpha)-b[indices]*phase(beta), d, True)
        rr = r[indices]
        scale = den[indices]**2
        same = min(u[0], v[0])
        low = min(same, sqrt(np.min((rr*rr+rho*rho)/scale)))
        change = (2*sin(.5*da))*a0[indices]+(2*sin(.5*db))*b0[indices]
        qi = np.minimum(.5*period, rr+ds)
        high = min(high, sqrt(np.min((qi*qi+(rho+change)**2)/scale)))
        check(low <= high+1.e-10, "reversed clearance interval")
        return low, high
    return box


def explicit(geom, d, center, atoms, period=P):
    x, y, radius = geom
    a, b, shift = center
    def locate(angle):
        points = y*phase(angle)
        return np.column_stack((x, points.real, points.imag))
    u, v = locate(a), locate(b)
    size = radius[:, None]+radius
    bound = 99.
    # A carbon's translated copy by (d,d) alone supplies an upper bound on the ratio.
    side = int(np.ceil((2.*max(abs(y))+sqrt(2.)*d)/d))
    layers = int(np.ceil((np.ptp(x)+abs(shift)+sqrt(2.)*d)/period))
    hit = {}
    for i, j, k in product(range(-side, side+1), range(-side, side+1), range(-layers, layers+1)):
        if i == j == k == 0:
            continue
        odd = (i+j) % 2
        if np.hypot(i*d, j*d) > 2.*max(abs(y))+sqrt(2.)*d:
            continue
        r = np.array([k*period+shift*odd, i*d, j*d])
        for one, two, name in ((u, v, "AB"),) if odd else ((u, u, "AA"), (v, v, "BB")):
            dist = cdist(one, two+r)
            ratios = dist/size
            if ratios.min() < bound:
                p, q = np.unravel_index(np.argmin(ratios), ratios.shape)
                bound = ratios[p, q]
                hit = dict(pair=name, image=[i, j, k], atoms=[int(p), int(q)], elements=[atoms[p], atoms[q]],
                           distance_A=dist[p, q], sum_A=size[p, q])
    return bound, hit


def solve(geom, d, shift, atoms, tol=.012, limit=150000):
    check((shift is None or 0. <= shift <= .5*P) and .0001 <= tol <= .015,
          "unsupported shift or tolerance")
    box = bounds(geom, d)
    length = max(abs(geom[1]))
    # A common quarter-turn is a symmetry. Swapping the sublattices reverses s.
    start = (pi/4., pi, P/4. if shift is None else shift)
    half = (pi/4., pi, P/4. if shift is None else 0.)
    low, high = box(start, half)
    queue = [(-high, start, half)]
    witness = start
    rounds = 0
    while queue and -queue[0][0] > low+tol:
        check(rounds < limit, "packing comparison exhausted its subdivision budget")
        _, center, widths = heapq.heappop(queue)
        k = int(np.argmax((length*widths[0], length*widths[1], widths[2])))
        h = list(widths)
        h[k] *= .5
        for sign in (-1, 1):
            p = list(center)
            p[k] += sign*h[k]
            val, upper = box(p, h, low)
            if val > low:
                low, witness = val, tuple(p)
            if upper > low:
                heapq.heappush(queue, (-upper, tuple(p), tuple(h)))
        rounds += 1
    high = max(low, -queue[0][0]) if queue else low
    independent, hit = explicit(geom, d, witness, atoms)
    check(abs(independent-low) < 1.e-9 and high-low <= tol+1.e-10, "periodic contact or bound failure")
    return dict(d_A=d, fixed_A=shift, low=low, high=high, alpha_rad=witness[0], beta_rad=witness[1],
                shift_A=witness[2], subdivisions=rounds, contact=hit)


def study():
    a = t["nb"]["inv"]["read"]()["RFM-5"]
    prior = ev["replay"]["envelope"]("slide.json")["Q79"]
    check(abs(prior["period_A"]-P) < 1.e-8, "changed site density")
    results = []
    for batch in a["batches"]:
        geom = geometry(a, np.array(batch["xyz_A"]))
        seed = batch["seed"]
        rows = [x for x in prior["cases"] if x["seed"] == seed]
        check([x["charge"] for x in rows] == [0, 1], "incomplete shift data")
        shifts = dict(zero=0., half=P/2., primary=rows[0]["uniform"]["s_A"],
                      alternate=rows[1]["uniform"]["s_A"], free=None, dilute=None)
        cases = {name: solve(geom, 8. if name == "dilute" else D, s, a["atoms"]) for name, s in shifts.items()}
        results.append(dict(seed=seed, **cases))
    first, second = results
    gap = [first["free"][a]-second["free"][b] for a, b in (("low", "high"), ("high", "low"))]
    checks = dict(zero=(.80-max(r["zero"]["high"] for r in results), .80-max(r["zero"]["low"] for r in results)),
                  better=(first["half"]["low"]-first["zero"]["high"]-.10,
                          first["half"]["high"]-first["zero"]["low"]-.10),
                  aligned=tuple(1.-max(r[x][k] for r in results for x in ("primary","alternate"))
                                for k in ("high", "low")),
                  free=tuple(.80-max(r["free"][k] for r in results) for k in ("high", "low")),
                  dilute=tuple(first["dilute"][k]-.80 for k in ("low", "high")),
                  different=(max(gap[0], -gap[1], 0.)-.05, max(map(abs, gap))-.05))
    score = {k: l > 0. for k, (l, h) in checks.items()}
    unresolved = [k for k, (l, h) in checks.items() if l <= 0. <= h]
    return ev["report"]("width", ["WIDTH_FORECAST.md", "slide.json", "mesogens.json", "mesogen_identities.json",
                                   "coupled.json", "inventory.json"],
                        Q81=dict(score=score, cases=results, period_A=P, unresolved=unresolved, contrasts=checks))


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "width.json"))

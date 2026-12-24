"""Q82–83. Maximize bottleneck contact across two molecular azimuths, slide and optionally period."""
from functools import lru_cache
import heapq
from itertools import product
from math import ceil, pi, sin, sqrt
from pathlib import Path
import runpy
import sys

import numpy as np
from scipy.spatial.distance import cdist

ev = runpy.run_path(str(Path(__file__).resolve().with_name("evaluate.py")))
wd = ev["model"]("width")
P, check, phase = (wd[k] for k in ("P", "check", "phase"))
VOLUME = 36.*P


def coordinates(geom, center, opposite):
    alpha, beta, fraction, period = center
    x, yz, _ = geom
    def make(x, y):
        return np.column_stack((x, y.real, y.imag))
    # The reversal is diag(-1,+1,-1), with determinant one. Both azimuths are right-handed.
    return make(x, yz*phase(alpha)), make(-x if opposite else x, (yz.conj() if opposite else yz)*phase(beta))


def explicit(geom, center, opposite, d, atoms):
    """Compare the periodic metric to a box guaranteed to contain the carbon-copy upper bound."""
    a, b = coordinates(geom, center, opposite)
    _, _, fraction, period = center
    shift = fraction*period
    bound = 99.
    size = geom[2][:, None]+geom[2]
    lateral = 2.*max(abs(geom[1]))+sqrt(2.)*d
    axial = 2.*max(abs(geom[0]))+sqrt(2.)*d
    side = ceil(lateral/d)
    layers = ceil((axial+abs(shift))/period)
    hit = {}
    for i, j, k in product(range(-side, side+1), range(-side, side+1), range(-layers, layers+1)):
        if (i == j == k == 0) or (i*i+j*j)*d*d > lateral**2:
            continue
        odd = (i+j) % 2
        offset = k*period+shift*odd
        if abs(offset) > axial:
            continue
        vec = np.array([offset, i*d, j*d])
        for u, v, label in ((a, b, "AB"),) if odd else ((a, a, "AA"), (b, b, "BB")):
            dist = cdist(u, v+vec)
            scale = dist/size
            if scale.min() < bound:
                p, q = np.unravel_index(np.argmin(scale), scale.shape)
                bound = scale[p, q]
                hit = dict(pair=label, image=[i, j, k], atoms=[int(p), int(q)], elements=[atoms[p], atoms[q]],
                           distance_A=dist[p, q], sum_A=size[p, q])
    return bound, hit


def spacing(period, fixed):
    return sqrt(VOLUME/period) if fixed is None else fixed


def angular_boxes(geom, opposite, fixed):
    x, y, radii = geom
    check(type(opposite) is bool and (fixed is None or 5. <= fixed <= 9.) and np.ptp(x) < 22.,
          "unsupported spacing or orientation")
    i, j = np.triu_indices(len(x))
    dx, dy = abs(x[i]-x[j]), y[i]-y[j]
    norm, den = abs(dy), radii[i]+radii[j]
    i, j = np.indices((len(x), len(x))).reshape(2, -1)
    pairs = x[i]+x[j] if opposite else x[i]-x[j]
    a, b = y[i], y[j].conj() if opposite else y[j]
    ar, br = abs(a), abs(b)
    scales = radii[i]+radii[j]

    @lru_cache(maxsize=128)
    def setup(period, dp):
        d = spacing(period, fixed)
        # delta_d bounds the fractional change in spacing in either direction.
        delta_d = spacing(period-dp, fixed)/d-1.
        ix = np.rint(dx/period)
        rx = abs(dx-ix*period)
        cap = sqrt(2.)*d/(2*max(radii))
        v = np.min(np.hypot(period-dx, norm)/den)
        vtop = np.min(np.hypot(period+dp-dx, norm)/den)
        ok = np.flatnonzero((rx <= cap*den) & (norm+cap*den >= sqrt(2.)*d-1.e-10))
        return d, delta_d, ix[ok], rx[ok], min(v, cap), min(vtop, cap*(1.+delta_d)), ok

    @lru_cache(maxsize=4096)
    def own(period, dp, angle, da):
        d, rel, ix, rx, lower, upper, use = setup(period, dp)
        if not use.size:
            return lower, upper
        rho = wd["transverse"](dy[use]*phase(angle), d, False)
        mass = den[use]**2
        lo = sqrt(np.min((rx*rx+rho*rho)/mass))
        u = rho*(1.+rel)+norm[use]*(rel+2.*sin(.5*da))
        hi = sqrt(np.min(((rx+dp*ix)**2+u*u)/mass))
        return min(lower, lo), min(upper, hi)

    def box(center, half, incumbent=-1.):
        alpha, beta, fraction, period = center
        da, db, dt, dp = half
        d, rel = setup(period, dp)[:2]
        first = own(period, dp, alpha, da)
        if first[1] <= incumbent:
            return -1., first[1]
        second = own(period, dp, -beta if opposite else beta, db)
        top = min(first[1], second[1])
        if top <= incumbent:
            return -1., top
        low = min(first[0], second[0])
        multiplier = np.rint(pairs/period-fraction)+fraction
        rx = abs(pairs-period*multiplier)
        use = np.flatnonzero(rx <= low*scales+1.e-10)
        if not use.size:
            return low, top
        rho = wd["transverse"](a[use]*phase(alpha)-b[use]*phase(beta), d, True)
        dx, denom = rx[use], scales[use]**2
        low = min(low, sqrt(np.min((rho*rho+dx*dx)/denom)))
        # Follow the same image from the center. Its transverse displacement can only
        # increase by relative dilation times the lattice vector plus the two arc bounds.
        u = (rho*(1.+rel)+ar[use]*(rel+2.*sin(.5*da))+br[use]*(rel+2.*sin(.5*db)))
        v = dx+dp*abs(multiplier[use])+dt*(period+dp)
        high = min(top, sqrt(np.min((u*u+v*v)/denom)))
        check(low <= high+1.e-10, "invalid box")
        return low, high
    return box


def seek(geom, atoms, opposite, fixed, tol=.014, limit=400000):
    check(0. < tol <= .018, "unresolved accuracy")
    box = angular_boxes(geom, opposite, fixed)
    length = max(abs(geom[1]))
    # The second sublattice cannot be exchanged for the first when its molecular axis is reversed.
    start = (pi/4., pi, .5 if opposite else .25, P if fixed is not None else 35.)
    half = (pi/4., pi, .5 if opposite else .25, 0. if fixed is not None else 13.)
    witness = start
    low, high = box(start, half)
    queue = [(-high, start, half)]
    rounds = 0
    while queue and -queue[0][0] > low+tol:
        check(rounds < limit, "contact subdivision unresolved")
        _, center, widths = heapq.heappop(queue)
        k = int(np.argmax([length*widths[0], length*widths[1], center[3]*widths[2], .9*widths[3]]))
        h = list(widths)
        h[k] *= .5
        for sign in (-1., 1.):
            p = list(center)
            p[k] += sign*h[k]
            val, upper = box(p, h, low)
            if val > low:
                low, witness = val, tuple(p)
            if upper > low:
                heapq.heappush(queue, (-upper, tuple(p), tuple(h)))
        rounds += 1
    high = max(low, -queue[0][0]) if queue else low
    d = spacing(witness[3], fixed)
    direct, hit = explicit(geom, witness, opposite, d, atoms)
    check(abs(direct-low) < 1.e-9 and high-low <= tol+1.e-10, "image sum differs")
    return dict(low=low, high=high, d_A=d, period_A=witness[3], alpha_rad=witness[0], beta_rad=witness[1],
                shift_A=witness[2]*witness[3], subdivisions=rounds, contact=hit)


def source():
    prior = ev["replay"]["envelope"]("width.json")["Q81"]
    item = wd["t"]["nb"]["inv"]["read"]()["RFM-5"]
    for batch, row in zip(item["batches"], prior["cases"], strict=True):
        check(batch["seed"] == row["seed"], "wrong molecule")
        yield wd["geometry"](item, np.array(batch["xyz_A"])), item["atoms"], row


def center(row):
    return (row["alpha_rad"], row["beta_rad"], row["shift_A"]/row["period_A"], row["period_A"])


def delta(a, b, dose=0.):
    return (a["low"]-b["high"]-dose, a["high"]-b["low"]-dose)


def combine(rows, op=min):
    return tuple(map(op, zip(*rows, strict=True)))


def summarize(data, checks):
    return dict(score={k: l > 0. for k, (l, h) in checks.items()}, cases=data, contrasts=checks,
                unresolved=[k for k, (l, h) in checks.items() if l <= 0. <= h])


def run():
    shape, flip = [], []
    old = []
    for g, atoms, prev in source():
        seed = prev["seed"]
        cell = seek(g, atoms, False, None, tol=.0015)
        shape.append(dict(seed=seed, **cell))
        row = dict(**prev["dilute"], period_A=P)
        frozen = explicit(g, center(row), True, 8., atoms)
        opposite = seek(g, atoms, True, 8.)
        flip.append(dict(seed=seed, parallel=row, fixed=dict(low=frozen[0], high=frozen[0], contact=frozen[1]),
                         opposite=opposite))
        old.append(prev["free"])
    unit, small = dict(low=1., high=1.), dict(low=.8, high=.8)
    a, b = shape
    shape_checks = dict(first=delta(a, small), second=delta(b, small),
                        both=combine([delta(unit, x) for x in shape]),
                        gain=combine([delta(x, y, .10) for x, y in zip(shape, old, strict=True)]),
                        dilution=combine([delta(y["parallel"], x, .15) for x, y in zip(shape, flip, strict=True)]),
                        gap=delta(b, a, .05))
    flip_checks = dict(loss=combine([delta(x["parallel"], x["fixed"], .2) for x in flip], max),
                       clash=combine([delta(small, x["fixed"]) for x in flip], max),
                       free=combine([delta(x["opposite"], small) for x in flip]),
                       intact=combine([delta(x["opposite"], unit) for x in flip], max),
                       better=combine([delta(x["opposite"], x["parallel"], .05) for x in flip], max),
                       improve=combine([delta(x["opposite"], x["fixed"], .25) for x in flip], max))
    return summarize(shape, shape_checks), summarize(flip, flip_checks)


def study():
    a, b = run()
    return ev["report"]("cell", ["CELL_FORECAST.md", "width.json", "mesogens.json", "mesogen_identities.json",
                                 "inventory.json", "coupled.json"], Q82=a, Q83=b)


if __name__ == "__main__":
    sys.exit(ev["cli"](__doc__, study, "cell.json"))

"""Bounds on oscillatory moduli for arbitrary nonnegative Maxwell spectra.

Only called after a feasible example has been established. Frequencies, rows and
vertical scale belong to the same reduced master. See DMA.md for the identities.
"""
from fractions import Fraction as F
from itertools import combinations
from math import lcm
from pathlib import Path
import runpy

SPRING = runpy.run_path(str(Path(__file__).with_name("spring_bounds.py")))


def from_one(row, w):
    """Monotonicity of S, S/w², wL and L/w, and the largest change per unit loss."""
    f, a, b, c, d = row
    t = w/f
    delta = (t - 1/t)*d/2
    lo, hi = min(t, 1/t), max(t, 1/t)
    return max(a*min(1, t*t), a+min(0, delta)), min(b*max(1, t*t), b+max(0, delta)), lo*c, hi*d


def paired_planes(first, second, w):
    """Enclose S(w) and L(w) from two distinct readings. See DMA.md.

    Use common denominators for frequencies, Pa and the four supporting
    planes. Reducing a Fraction at every intermediate step dominates the
    cost when a shift law supplies long rational frequency endpoints.
    """
    f, g = first[0], second[0]
    base = lcm(f.denominator, g.denominator, w.denominator)
    x, y, z = (v.numerator*(base//v.denominator) for v in (f, g, w))
    values = (*first[1:], *second[1:])
    pa = lcm(*(v.denominator for v in values))
    s0, s1, l0, l1, u0, u1, v0, v1 = (v.numerator*(pa//v.denominator) for v in values)

    # Dimensionless frequencies are x/z and y/z. A,B,C are linear in
    # the four readings, with a common denominator x*y*z in Pa units.
    xx, yy, zz = x*x, y*y, z*z
    unit = x*y*z
    a = ((l0+l1)*y - (v0+v1)*x)*zz
    b = (u0+u1-s0-s1)*unit
    c = ((v0+v1)*y - (l0+l1)*x)*x*y
    # The midpoints only choose tangents p/t and q/t. The inequalities
    # hold for any choice, even for a box with an infeasible midpoint.
    t = 2*(a+c)
    if t > 0:
        p, q = min(max(2*a, 0), t), min(max(2*b, 0), t//2)
    else:
        p, q, t = 0, 0, 1
    # alpha and beta here both omit the denominator (yy-xx)*zz.
    alpha, beta = (zz-xx)*zz, (zz-xx)*(yy-zz)
    den = 2*t*t*(yy-xx)*zz

    def corner(storage, A, B, C, lower):
        # Collect coefficients of Sf, Lf, Sg, Lg before using the box.
        # Repeated appearances of the same observation must cancel.
        i = ((den if storage else 0)-B)*unit
        j = ((A if storage else den+A)*zz - xx*C)*y
        k = B*unit
        h = (yy*C-zz*A)*x
        num = (i*(s0 if (i >= 0) == lower else s1)
               + j*(l0 if (j >= 0) == lower else l1)
               + k*(u0 if (k >= 0) == lower else u1)
               + h*(v0 if (h >= 0) == lower else v1))
        return num

    def storage(sign):
        # Bound Y with the two squares (1 ± r)².
        r = p-sign*q
        return corner(True, sign*beta*(t-r)**2, 2*t*(alpha*t+beta*r),
                      sign*beta*r*r, sign*beta <= 0)

    # For loss, use the upper and lower bounds on X respectively.
    # Negative beta reverses the roles outside the two frequencies.
    high_x = corner(False, -2*(alpha*t*t+beta*(t*t+q*q)), 4*beta*q*t, -2*beta*q*q, beta >= 0)
    low_x = corner(False, -2*(alpha*t*t+beta*p*(2*t-p)), 0, 2*beta*p*p, beta < 0)
    if beta < 0:
        return (storage(1), storage(-1), low_x, high_x), den*unit*pa
    return (storage(-1), storage(1), high_x, low_x), den*unit*pa


def point(rows, w, trial=None):
    """Intersect only bounds on the same quantity. Preserve the attaining sources."""
    best = [None]*4
    sources = [None]*4

    def update(values, pair, den=1):
        for i, v in enumerate(values):
            if best[i] is not None:
                # Reduce to lowest terms only on improvement. The same
                # side wins ties regardless of a reading's precision.
                diff = best[i].denominator*v - best[i].numerator*den
                if (diff >= 0 if i % 2 else diff <= 0):
                    continue
            best[i], sources[i] = F(v, den), pair

    for row in rows:
        update(from_one(row, w), [row[0]])
    for first, second in combinations(rows, 2):
        if first[0] != w and second[0] != w:
            nums, den = paired_planes(first, second, w)
            update(nums, [first[0], second[0]], den)
    if trial is not None:
        joint = SPRING["joint_reading"](trial, w)
        if joint is not None:
            update(joint, [r[0] for r in trial[0]])
    if best[0] > best[1] or best[2] > best[3]:
        raise ValueError("inconsistent modulus bounds on feasible data")
    return best, sources


def band_limits(a, b, low, high):
    """Bound all frequencies in [a,b], including a loss peak strictly inside."""
    # Passivity makes S monotone. Loss lies between the weighted harmonic
    # and arithmetic endpoint limits in DMA.md. 4ab/(a+b)² <= 2√ab/(a+b).
    factor = 4*a*b/(a+b)**2
    return low[0], high[1], min(low[2], high[2])*factor, max(low[3], high[3])/factor


def ranges(rows, bands, scale=F(1)):
    """Rows have distinct, ordered frequencies. Return all moduli in original Pa."""
    endpoints = sorted({x for band in bands for x in band})
    witness = SPRING["pure_spring_witness"](rows)
    if witness:
        # The same spring and zero loss hold across every band. Include the row
        # that tightens each storage limit as well as the rows forcing constancy.
        low = max(rows, key=lambda r: r[1])
        high = min(rows, key=lambda r: r[2])
        if low[1] > high[2] or any(c for _, _, _, c, _ in rows):
            raise ValueError("no constant modulus fits the measured sweep")
        sources = [sorted(set(witness + [r[0]])) for r in (low, high)] + [witness, witness]
        points = {w: ((low[1], high[2], F(0), F(0)), sources) for w in endpoints}
        trial = None
    else:
        trial = SPRING["trial_polynomial"](rows)
        points = {w: point(rows, w, trial) for w in endpoints}
    limits = [band_limits(a, b, points[a][0], points[b][0]) for a, b in bands]

    rounded = False

    def endpoint(value, lower):
        nonlocal rounded
        value *= scale
        if max(value.numerator.bit_length(), value.denominator.bit_length()) > 12000:
            # Eight high-precision frequencies can yield fractions exceeding
            # the interpreter's decimal safety limit. Round only outwards,
            # after scaling. Target decisions consume these same bounds.
            rounded = True
            sign = 1 if lower else -1
            value = F(sign*((sign*value*10**30)//1), 10**30)
        return str(value)

    def scaled(lo, hi):
        return [endpoint(lo, True), endpoint(hi, False)]

    result = dict(
        storage_Pa=scaled(min(v[0] for v in limits), max(v[1] for v in limits)),
        loss_Pa=scaled(min(v[2] for v in limits), max(v[3] for v in limits)),
        endpoints=[dict(omega_rad_s=str(w), storage_Pa=scaled(*values[:2]), loss_Pa=scaled(*values[2:]),
                        storage_sources_rad_s=[list(map(str, s)) for s in src[:2]],
                        loss_sources_rad_s=[list(map(str, s)) for s in src[2:]])
                   for w, (values, src) in points.items()])
    if rounded:
        result["outward_decimal_places_Pa"] = 30
    if trial and any(len(s) > 2 for _, src in points.values() for s in src):
        result["joint"] = dict(anchors_rad_s=[str(r[0]) for r in trial[0]],
                               rate_polynomial=list(map(str, trial[2])))
    return result


def decision(bounds, target):
    """An overlap of outer boxes is never evidence of attainability."""
    if target.get("satisfying_spectra") == "some":
        return "opposite_witnesses"
    ceiling, floor = F(target["storage_max_Pa"]), F(target["loss_min_Pa"])
    s0, s1 = map(F, bounds["storage_Pa"])
    l0, l1 = map(F, bounds["loss_Pa"])
    if s1 <= ceiling and l0 >= floor:
        return "all"
    if s0 > ceiling or l1 < floor:
        return "none"
    return "unresolved"


def trial_times(rows, w):
    """Necessary time range for one mode, then at most nine rational trials.

    In dimensional units A = tau*B, B = tau*C. The intervals need not
    determine the actual time. Only a reproduced witness is evidence.
    """
    least, most = F(0), None
    for row, other in combinations(rows, 2):
        f, s0, s1, l0, l1 = row
        g, u0, u1, v0, v1 = other
        a = l0/f-v1/g, l1/f-v0/g
        b = u0-s1, u1-s0
        c = g*v0-f*l1, g*v1-f*l0
        for (low, high), (small, large) in ((a, b), (b, c)):
            if high < 0 or large < 0 or (large == 0 and low > 0):
                return
            if large > 0:
                least = max(least, low/large)
            if small > 0:
                bound = high/small
                most = bound if most is None else min(most, bound)
    if most is not None and most < least:
        return
    # Equal spacing in w*tau/(1+w*tau) covers short and long times
    # without putting an arbitrary cap on tau. Skip zero and infinity.
    start = w*least/(1+w*least)
    end = F(1) if most is None else w*most/(1+w*most)
    for i in (4, 2, 6, 1, 3, 5, 7, 0, 8):
        t = start+(end-start)*i/8
        if 0 < t < 1:
            yield t/((1-t)*w)
        if start == end:
            return


def one_mode(rows, w, tau, ceiling, floor, passing):
    """Eliminate the spring E from the inequalities on a single weight W."""
    def coefficients(omega):
        v = omega*tau
        return v*v/(1+v*v), v/(1+v*v)

    lines = []
    low, high = F(0), None
    for freq, a, b, c, d in rows:
        k, loss = coefficients(freq)
        low = max(low, c/loss)
        cap = min(d/loss, b/k)
        high = cap if high is None else min(high, cap)
        # k increases with frequency. Every lower bound on E must
        # fit below every upper bound, including those on earlier rows.
        for prev, s0, s1 in lines:
            low = max(low, (a-s1)/(k-prev))
            high = min(high, (b-s0)/(k-prev))
        if low > high:
            return None
        lines.append((k, a, b))

    storage, loss = coefficients(w)
    if not passing and loss*low < floor:
        # A loss failure alone suffices.
        return max(F(0), max(a-k*low for k, a, _ in lines)), low
    if passing:
        low, high = max(low, floor/loss), min(high, ceiling/storage)
    for k, a, b in lines:
        # For a pass the lowest available E suffices. A storage
        # failure requires every upper bound on E to clear the ceiling.
        coeff, limit = (storage-k, ceiling-a) if passing else (k-storage, b-ceiling)
        if coeff > 0:
            high = min(high, limit/coeff)
        elif coeff < 0:
            low = max(low, limit/coeff)
        elif limit < 0 or (not passing and limit == 0):
            return None
    if low > high:
        return None
    weight = (low+high)/2
    if passing:
        return max(F(0), max(a-k*weight for k, a, _ in lines)), weight
    spring = min(b-k*weight for k, _, b in lines)
    if spring+storage*weight > ceiling:
        return spring, weight
    return None


def challenge(rows, w, scale, target):
    """A successful search changes the decision. A failed one cannot."""
    ceiling = F(target["storage_max_Pa"])/scale
    floor = F(target["loss_min_Pa"])/scale
    passing = target["satisfying_spectra"] == "none"
    tested = 0
    for tau in trial_times(rows, w):
        tested += 1
        found = one_mode(rows, w, tau, ceiling, floor, passing)
        if found is not None:
            return tested, (tau, *found)
    return tested, None

"""Temperature-law diagnostics for discrete DMA shifts on the recorded window.

All inputs are Fractions. Bound base-ten logarithms outwards and solve the
resulting linear inequalities exactly. Neither law can remove a master fit.
"""
from decimal import Context, Decimal, localcontext
from fractions import Fraction as F
from itertools import combinations, product

POLE = "FCHEM-PROT-WLF-POLE"
TTS = "FCHEM-PROT-TTS-INVALID"
OUTSIDE = "FCHEM-PROT-OUT-OF-BOX"


def log_bounds(factor):
    """Separate the exact powers of ten, including one, from rounded logarithms."""
    def ends(n):
        k = len(str(n)) - 1
        if n == 10**k:
            return F(k), F(k)
        # Decimal.log10 is correctly rounded. Take both adjacent decimals.
        y = Decimal(n).log10()
        return F(y.next_minus()), F(y.next_plus())

    with localcontext(Context(prec=48)):
        a, b = ends(factor.numerator)
        c, d = ends(factor.denominator)
    return a-d, b-c


def rebase(card, new_reference, window, clearance):
    """A change of reference preserves both the pole and C1*C2."""
    c1, c2, reference = card
    cold, hot = window
    if not cold <= new_reference <= hot or not cold <= reference <= hot:
        raise ValueError(OUTSIDE)
    if clearance <= 0 or cold - (reference - c2) < clearance:
        raise ValueError(POLE)
    shifted = c2 + new_reference - reference
    return c1*c2/shifted, shifted, new_reference


def wlf_log(card, t, window, clearance):
    c1, c2, reference = card
    _, denom, _ = rebase(card, t, window, clearance)
    return -c1*(t-reference)/denom


def residual(points):
    """Minimax log10 residual for one Arrhenius slope of either sign.

    At error r the slope lies in [(y-r)/x,(y+r)/x] after orienting
    x = 1/T - 1/Tr positively. Every pair must intersect. Compare all
    lower ends to all upper ends, once optimistically, once pessimistically.
    """
    low, high, pair = F(0), F(0), None
    for (i, x, a, b), (j, u, c, d) in product(points, repeat=2):
        if i == j:
            continue
        lower = (u*a-x*d)/(x+u)
        if lower > low:
            low, pair = lower, [str(i), str(j)]
        high = max(high, (u*b-x*c)/(x+u))
    return low, high, pair


def strips(points, tolerance, *, inner):
    """Each row constrains C1/(C2+d) for WLF or k for Arrhenius."""
    return [(d, ((b if inner else a)-tolerance)/x, ((a if inner else b)+tolerance)/x)
            for d, x, a, b in points]


def positive_range(lines, c2=None):
    lower, upper = F(0), None
    for d, a, b in lines:
        scale = F(1) if c2 is None else c2+d
        lower = max(lower, scale*a)
        upper = scale*b if upper is None else min(upper, scale*b)
    if upper is None or upper <= 0 or upper < lower:
        return None
    return lower, upper


def wlf_range(lines, edge, gap):
    """Project onto C2 without sampling or assuming an upper bound.

    The pole must be strictly colder than the data. At any such z=C2,
    max_i a_i*(z+d_i) <= C1 <= min_j b_j*(z+d_j), with C1 positive.
    Compare every pair to obtain simultaneous scalar bounds on z.
    """
    lo, hi = edge+gap, None
    if any(a > b or b <= 0 for _, a, b in lines):
        return None
    for (d, a, _), (e, _, b) in product(lines, repeat=2):
        coefficient = a-b
        rhs = b*e-a*d
        if coefficient > 0:
            hi = rhs/coefficient if hi is None else min(hi, rhs/coefficient)
        elif coefficient < 0:
            lo = max(lo, rhs/coefficient)
        elif rhs < 0:
            return None
    if hi is not None and (hi < lo or hi <= edge):
        return None
    return lo, hi


def interval(bounds):
    if bounds is not None:
        return [None if v is None else str(v) for v in bounds]
    return None


def verdict(inside, outside):
    if inside is not None:
        return dict(status="compatible")
    if outside is not None:
        return dict(status="unresolved", code=TTS, reason="Logarithm precision cannot settle this tolerance.",
                    next_action="Retain the discrete factors. Check the log comparison at higher precision.")
    return dict(status="incompatible", code=TTS,
                reason="No positive coefficient covers these shifts within the declared tolerance.",
                next_action="Retain the discrete factors. Recheck the temperature law against further sweeps.")


def arrhenius(points, tolerance):
    lo, hi, pair = residual(points)
    if lo > tolerance:
        curvature = "detected"
    elif hi <= tolerance:
        curvature = "within_tolerance"
    else:
        curvature = "unresolved"
    outer = positive_range(strips(points, tolerance, inner=False))
    inner = positive_range(strips(points, tolerance, inner=True))
    answer = verdict(inner, outer)
    answer.update(curvature=curvature, minimum_log10_error=interval((lo, hi)), limiting_pair_K=pair,
                  k_outer_K=interval(outer), k_inner_K=interval(inner))
    if inner is not None:
        answer["example_k_K"] = str(sum(inner)/2)
    return answer


def williams_landel_ferry(points, reference, window, tolerance, gap):
    edge = reference-window[0]
    loose = strips(points, tolerance, inner=False)
    strict = strips(points, tolerance, inner=True)
    outer = wlf_range(loose, edge, gap)
    inner = wlf_range(strict, edge, gap)
    answer = verdict(inner, outer)
    answer.update(c2_outer_K=interval(outer), c2_inner_K=interval(inner))
    if outer is None and wlf_range(strict, edge, F(0)) is not None:
        answer.update(code=POLE, reason="The requested clearance excludes every fitting WLF pole.",
                      next_action="Keep the isothermal results. Check the usable temperature window independently.")
    if inner is not None:
        lo, hi = inner
        # A witness only. A null upper end really does mean no finite cap.
        z = lo if hi is None else (lo+hi)/2
        c1_range = positive_range(strict, z)
        if c1_range is None:
            raise ValueError("inconsistent WLF projection")
        c1 = sum(c1_range)/2
        card = c1, z, reference
        shifted = [rebase(card, t, window, gap) for t in window]
        answer["example"] = dict(c1=str(c1), c2_K=str(z), pole_K=str(reference-z),
                                 c1_inner_at_this_c2=interval(c1_range), vft_B_log10_K=str(c1*z),
                                 rebased=[dict(c1=str(a), c2_K=str(b), reference_K=str(t))
                                          for a, b, t in shifted])
    return answer


def coordinates(temperatures, factors, reference):
    shifts = [(t, *log_bounds(f)) for t, f in zip(temperatures, factors, strict=True)]
    reciprocal, offsets = [], []
    for t, low, high in shifts:
        if t == reference:
            continue
        d = t-reference
        a, b = (low, high) if d < 0 else (-high, -low)
        reciprocal.append((t, abs(d)/(t*reference), a, b))
        offsets.append((d, abs(d), a, b))
    return shifts, reciprocal, offsets


def wlf_envelope(points, domain, tolerance, delta):
    """Range of -C1*delta/(C2+delta) including the limit at infinite C2.

    At each C2, the smallest and largest C1 follow two piecewise-linear
    envelopes. A line divided by the positive C2+delta is monotone or
    constant between consecutive corners. No sampled coefficient grid.
    """
    lo, hi = domain
    if lo+delta <= 0:
        raise ValueError(POLE)
    lines = strips(points, tolerance, inner=False)
    corners = {lo} if hi is None else {lo, hi}
    for side in (1, 2):
        for row, other in combinations(lines, 2):
            a, b = row[side], other[side]
            if a != b:
                z = (b*other[0]-a*row[0])/(a-b)
                if lo <= z and (hi is None or z <= hi):
                    corners.add(z)
    values = []
    for z in corners:
        section = positive_range(lines, z)
        if section is None:
            raise ValueError("empty section inside projected WLF domain")
        values.extend(-c1*delta/(z+delta) for c1 in section)
    if hi is None:
        limits = positive_range(lines)
        if limits is None:
            raise ValueError("inconsistent unbounded WLF domain")
        values.extend(-slope*delta for slope in limits)
    return min(values), max(values)


def diagnose(temperatures, factors, reference, tolerance, gap):
    """Only called on a complete fit. Signed log shifts are anchored at Tr."""
    if (len(temperatures) < 3 or len(set(temperatures)) != len(temperatures)
            or reference not in temperatures or min(temperatures) <= 0 or tolerance < 0 or gap <= 0
            or len(temperatures) != len(factors) or min(factors) <= 0
            or factors[temperatures.index(reference)] != 1):
        raise ValueError(TTS)
    window = min(temperatures), max(temperatures)
    shifts, reciprocal, offsets = coordinates(temperatures, factors, reference)
    arr = arrhenius(reciprocal, tolerance)
    wlf = williams_landel_ferry(offsets, reference, window, tolerance, gap)
    constant_low = max(max(F(0), lo, -hi) for _, lo, hi in shifts)
    constant_high = max(max(abs(lo), abs(hi)) for _, lo, hi in shifts)
    constant = "compatible" if constant_high <= tolerance else (
        "incompatible" if constant_low > tolerance else "unresolved")

    # Replay each witness independently in the original, signed coordinates.
    def replay(predicted):
        errors = [max(abs(y-lo), abs(y-hi)) for y, (_, lo, hi) in zip(predicted, shifts, strict=True)]
        if max(errors) > tolerance:
            raise ValueError("unreproducible log shift")
        return dict(log10_factors=list(map(str, predicted)), error_upper_log10=str(max(errors)))

    if "example_k_K" in arr:
        k = F(arr["example_k_K"])
        arr.update(replay([k*(reference-t)/(t*reference) for t in temperatures]))
    if "example" in wlf:
        example = wlf["example"]
        card = F(example["c1"]), F(example["c2_K"]), reference
        example.update(replay([wlf_log(card, t, window, gap) for t in temperatures]))
    return dict(constant=constant, arrhenius=arr, wlf=wlf)

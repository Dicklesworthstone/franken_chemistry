"""Isothermal two-cell mixing, nucleation and readout. All endpoints are conditional estimates."""
from decimal import Decimal, ROUND_CEILING, ROUND_FLOOR, localcontext
from fractions import Fraction
from heapq import heapify, heapreplace
from itertools import product
from math import exp, expm1, fsum, inf, isfinite, log, log1p, nextafter, pi, ulp
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from thermal_estimates import binary, bounded, check, invariant, mw, report


def diffusion(temperature_K, viscosity_Pa_s, radius_m, density_kg_m3, area_m2, length_m):
    """Dilute no-slip sphere + 1-D quiescent channel. Neither is a measured mutual diffusivity."""
    check(bounded(temperature_K, 150, 500) and bounded(viscosity_Pa_s, 1e-6, 1e3)
          and bounded(radius_m, 1e-11, 1e-4) and bounded(density_kg_m3, 1, 2e4)
          and bounded(area_m2, 1e-14, 10) and bounded(length_m, 1e-9, 10),
          "invalid transport geometry or liquid properties")
    d = 1.380649e-23 * temperature_K / (6 * pi * viscosity_Pa_s * radius_m)
    return report(diffusivity_m2_s=d, exchange_g_s=1000 * density_kg_m3 * d * area_m2 / length_m,
                  basis="Stokes-Einstein scale and steady diffusion through a channel")


def _window(grams, acid_window):
    check(isinstance(acid_window, (list, tuple)) and len(acid_window) == 2
          and all(bounded(x, 0, 1) for x in acid_window),
          "use a liquid region in acid mass fractions")
    avg = fsum(row[0] for row in grams) / fsum(map(sum, grams))
    margin = min(avg - acid_window[0], acid_window[1] - avg)
    check(margin > 1e-10, "no resolved mixing margin",
          "Check pooled composition, units, and the liquidus margin at the read temperature.")
    return [a/(a+b) for a, b in grams], avg, margin


def _contact(grams, hold_s, acid_window, progress):
    """Intersect the two open composition constraints with a shared progress interval."""
    starts, pool, _ = _window(grams, acid_window)
    lo, hi = acid_window
    # Each trajectory is linear in progress and ends strictly inside. Hence
    # the later entry is the only crossing needed, even for unequal masses.
    crossings = [(lo-w)/(pool-w) if w <= lo else (w-hi)/(w-pool) if w >= hi else 0.
                 for w in starts]
    # log(1 + excess / pooled margin) avoids subtracting a crossing very close to one.
    excess = max(0., (lo-min(starts))/(pool-lo), (max(starts)-hi)/(hi-pool))
    required = log1p(excess) / fsum(1/sum(row) for row in grams)
    already = all(lo < w < hi for w in starts)
    rate = required/hold_s if hold_s else (0. if already else None)
    check(rate is None or isfinite(rate), "unresolvable exchange threshold")
    # The extrema of signed clearance occur at interval ends for each
    # individual inequality. Near a boundary avoid a definite classification.
    def clearance(p):
        values = [w + p*(pool-w) for w in starts]
        return min(min(values)-lo, hi-max(values))

    pad = 8 * ulp(1.)
    state = ("inside" if clearance(progress[0]) > pad else
             "outside" if clearance(progress[1]) < -pad else "unresolved")
    return dict(acid_window=list(acid_window), pooled_acid_fraction=pool,
                entry_progress_by_cell=crossings, entry_g_s=rate, already_inside=already,
                status=state, basis="strict interior for both well-mixed cells at the stated hold")


def exchange(grams, exchange_g_s, hold_s, acid_window=None):
    """Solve d(wA-wB)/dt = -k (1/mA + 1/mB) (wA-wB) for acid mass fractions."""
    check(len(grams) == 2 and all(len(row) == 2 and all(bounded(g, 1e-6, 1e6) for g in row)
                                  for row in grams), "need two binary premixes in grams")
    check(bounded(exchange_g_s, 0, 1e6) and bounded(hold_s, 0, 1e8), "invalid exchange or hold")
    masses = [sum(row) for row in grams]
    # Computing one column as 1 - mean_w can destroy a trace component.
    means = [fsum(column) / sum(masses) for column in zip(*grams)]
    rate = exchange_g_s * fsum(1/m for m in masses)
    half = log(2) / rate if rate else None
    check(exchange_g_s == 0 or (half is not None and isfinite(half)), "unresolvable exchange rate",
          "Check the rate and mass units. Use zero only for an intact barrier.")
    progress = -expm1(-rate * hold_s)
    mixed = []
    for row, mass in zip(grams, masses):
        # Convex combinations avoid catastrophic cancellation near either pure endpoint.
        mixed.append([(1-progress)*g + progress*w*mass for g, w in zip(row, means)])
    for old, new in zip(zip(*grams), zip(*mixed)):
        check(abs(sum(old) - sum(new)) <= 1e-9 * sum(old), "ill-conditioned component balance",
              "Use a resolvable composition and a balance with adequate dynamic range.")
    result = report(progress=progress, mixed_g=mixed, half_s=half)
    if acid_window is not None:
        result["contact"] = _contact(grams, hold_s, acid_window, (progress, progress))
    return result


def _upper_rate(excess, reduced_mass, hold_s):
    """Round up the positive ratio, logarithm and final conversion separately."""
    if not excess:
        return 0.
    ratio = 1 + excess
    with localcontext() as ctx:
        ctx.prec, ctx.rounding = 40, ROUND_CEILING
        x = Decimal(ratio.numerator) / Decimal(ratio.denominator)
        # Decimal.ln rounds to nearest regardless of context rounding.
        required_g = Fraction(x.ln().next_plus()) * reduced_mass
    rate = nextafter(float(required_g / Fraction(hold_s)), inf)
    check(isfinite(rate), "unresolvable exchange threshold")
    return rate


def _balance_args(names, scale, offset, values):
    args = ["--balance-point", str(scale), str(offset), "modeled-window-extreme"]
    for name, value in zip(names, values, strict=True):
        args.extend(["--feed-reading", name, str(value)])
    return args


def _inventory_rate(total_max, component_max, share_factor, pool_max, start_max, limit, hold_s):
    """Upper bound for one side of the window, treating the offending component as first."""
    if start_max <= limit:
        return 0.
    # M p is the component inventory C. For an upper limit U and worst start w,
    # L(p) = log((w-p)/(U-p)) is increasing and convex on p < U < w.
    # Bound M L(p) by min(Mmax, Cmax/p) L(p). Up to Cmax/Mmax this increases.
    # Beyond it the maximum of L(p)/p occurs at an endpoint: a line through
    # the origin above both endpoint values of L dominates the convex curve.
    switch = component_max / total_max
    return max(_upper_rate((start_max-limit)/(limit-p), share_factor*component_max/p, hold_s)
               for p in (switch, pool_max))


def _box_rates(names, box, exchange_g_s, hold_s, acid_window):
    pools, starts, reduced, shares = [], [], [], []
    worst = None
    # Each composition is a ratio of positive-denominator affine functions of any
    # one input with the others fixed. Thus its own extrema occur at corners.
    # The reduced mass increases in each stock mass. The rate need not be monotone.
    for scale, offset, *values in product(*(dict.fromkeys(interval) for interval in box)):
        a, b, c, d = [scale*v + offset for v in values]
        m, n = a+b, c+d
        pools.append((a+c)/(m+n))
        starts.extend((a/m, c/n))
        reduced.append(m*n/(m+n))
        shares.append(m/(m+n))
        grams = [[float(a), float(b)], [float(c), float(d)]]
        contact = exchange(grams, exchange_g_s, hold_s, acid_window)["contact"]
        if worst is None or contact["entry_g_s"] > worst["contact"]["entry_g_s"]:
            worst = dict(grams=grams, contact=contact, recipe_args=_balance_args(names, scale, offset, values))

    # Bound each factor independently. No one calibration need realize the upper bound.
    # Shrink the open window slightly to keep numerical ties unresolved.
    guard = Fraction(32*ulp(1.))
    lo, hi = Fraction(acid_window[0])+guard, Fraction(acid_window[1])-guard
    check(lo < min(pools) <= max(pools) < hi, "no resolved pooled margin over the weighing support",
          "Narrow the balance support or measure a wider liquid region.")
    excess = max(0, (lo-min(starts))/(min(pools)-lo), (max(starts)-hi)/(hi-max(pools)))
    independent = _upper_rate(excess, max(reduced), hold_s)
    # H = M x(1-x), x = mass share of the first stock. Both component maxima
    # occur together at the all-high balance, so each switch is feasible.
    x = min(max(shares), max(min(shares), Fraction(1, 2)))
    largest = [box[0][1]*high+box[1][1] for _, high in box[2:]]
    total = sum(largest)
    acid = _inventory_rate(total, largest[0]+largest[2], x*(1-x), max(pools), max(starts), hi, hold_s)
    other = _inventory_rate(total, largest[1]+largest[3], x*(1-x), 1-min(pools), 1-min(starts), 1-lo, hold_s)
    inside = min(starts) > lo and max(starts) < hi
    return dict(worst_corner=worst, separate_extrema_g_s=independent, inventory_bound_g_s=max(acid, other),
                all_already_inside=inside, pooled_acid_fraction=[float(min(pools)), float(max(pools))])


def exchange_support(layout, readings, scales, offsets, exchange_g_s, hold_s, acid_window):
    """Bound the entry rate and replay an adverse weighing, including interior points."""
    check(bounded(hold_s, 0, 1e8) and hold_s > 0 and isinstance(acid_window, (list, tuple))
          and len(acid_window) == 2 and all(bounded(v, 0, 1) for v in acid_window)
          and acid_window[0] < acid_window[1], "specify a positive hold and an ordered mass window")
    names = [name for row in layout for name in row]
    box = tuple(tuple(map(Fraction, r)) for r in (scales, offsets, *(readings[k] for k in names)))

    def bounds(box):
        screen = _box_rates(names, box, exchange_g_s, hold_s, acid_window)
        return min(screen["separate_extrema_g_s"], screen["inventory_bound_g_s"]), screen

    upper, screen = bounds(box)
    adverse = screen["worst_corner"]
    regions = [(upper, box)]
    # Only subdivide if needed. Retain a cover of the entire support, including
    # regions already settled. The budget limits precision, never the coverage.
    while (len(regions) < 65 and not screen["all_already_inside"] and exchange_g_s <= upper
           and adverse["contact"]["status"] != "outside"):
        bound, box = max(regions)
        # Bisect the input with the largest possible effect on total corrected grams.
        weights = [sum(hi for _, hi in box[2:]), 4, *([box[0][1]]*4)]
        span, i = max(((hi-lo)*w, i) for i, ((lo, hi), w) in enumerate(zip(box, weights, strict=True)))
        if not span:
            break
        regions.remove((bound, box))
        a, b = box[i]
        mid = (a+b)/2
        for half in ((a,mid), (mid,b)):
            child = box[:i]+(half,)+box[i+1:]
            limit, detail = bounds(child)
            regions.append((min(bound, limit), child))
            candidate = detail["worst_corner"]
            if candidate["contact"]["entry_g_s"] > adverse["contact"]["entry_g_s"]:
                adverse = candidate
        upper = max(regions)[0]
    status = ("counterexample" if adverse["contact"]["status"] == "outside" else
              "sufficient" if screen["all_already_inside"] or exchange_g_s > upper else "unresolved")
    return report(**screen, status=status, adverse=adverse, sufficient_above_g_s=upper, regions=len(regions),
                  hold_s=hold_s, exchange_g_s=exchange_g_s, acid_window=acid_window,
                  basis="Fixed liquid window, two well-mixed cells and continuous contact. "
                        "The replay is a feasible weighing. The sufficient rate may be conservative. "
                        "Neither supplies a frequency or establishes optical clearing.")


def rebalance(grams, acid_window, hold_s):
    """Keep both feed compositions and total mass. Change the relative loading of the cells."""
    exchange(grams, 0, hold_s)
    check(hold_s > 0 and isinstance(acid_window, (list, tuple)) and len(acid_window) == 2
          and all(bounded(w, 0, 1) for w in acid_window), "expected a positive hold and two mass limits")
    lo, hi = acid_window
    total = fsum(map(sum, grams))
    starts = [a/(a+b) for a, b in grams]
    a, b = sorted(starts)
    check(a < lo < hi < b and hi-lo > 1e-9, "feed compositions must straddle an open window",
          "Measure an interior liquid interval and use separate low and high premixes.")

    def load(pool):
        rows = []
        for w, other in zip(starts, reversed(starts)):
            mass = total * ((other-pool)/(other-w))
            rows.append([mass*w, mass*(1-w)])
        result = exchange(rows, 0, hold_s, acid_window)["contact"]
        return dict(grams=rows, margin=min(pool-lo, hi-pool), contact=result)

    # A moves up by p*(pool-a) while B moves down by p*(b-pool).
    # Equalize the required p's. For constant exchange this also minimizes
    # the required contact time at fixed rate (see thermal_witness.phase_design).
    share = (lo-a) / ((lo-a) + (b-hi))
    return report(simultaneous=load(a + (b-a)*share), centered=load((lo+hi)/2),
                  basis="new inventories at fixed total mass and feed fractions, recheck after weighing")


def _check_assays(masses, acid_window, assays, inventory_error_g, source):
    check(isinstance(acid_window, (list, tuple)) and len(acid_window) == 2
          and all(bounded(w, 0, 1) for w in acid_window) and acid_window[0] < acid_window[1],
          "expected an ordered open interval of acid mass fractions")
    check(isinstance(assays, list) and len(assays) == 2 and any(v is not None for v in assays)
          and bounded(inventory_error_g, 0, sum(masses)) and isinstance(source, str) and source.strip(),
          "supply two assay slots, a total acid error in grams and a source",
          "Measure one or both recovered mixtures and bound total free acid at isolation.")
    for mass, assay in zip(masses, assays):
        if assay is None:
            continue
        check(isinstance(assay, dict) and assay.keys() == {"fraction", "error", "unrecovered_g"}
              and all(bounded(assay[k], 0, 1) for k in ("fraction", "error"))
              and bounded(assay["unrecovered_g"], 0, mass) and assay["unrecovered_g"] < mass,
              "invalid recovered acid assay",
              "Supply a representative recovered fraction, absolute error and missing mass bound per cell.")


def assay_window(grams, acid_window, assays, inventory_error_g, source):
    """Bound both bulk means by recovery and conservation, without a rate or a mixing path."""
    exchange(grams, 0, 0)
    return isolated_assay([sum(row) for row in grams], fsum(row[0] for row in grams),
                          acid_window, assays, inventory_error_g, source)


def _assay_band(mass, assay):
    """Exact acid mass limits allowing any composition of the unrecovered material."""
    if assay is None:
        return Fraction(0), mass
    y, e, d = (Fraction(str(assay[key])) for key in ("fraction", "error", "unrecovered_g"))
    return (mass-d)*max(0, y-e), (mass-d)*min(1, y+e)+d


def _isolated_projection(masses, acid, assays, inventory_error_g):
    """Retain both individual projections and their coupled total for a coded comparison."""
    m, n = (Fraction(str(v)) for v in masses)
    acid, error = Fraction(str(acid)), Fraction(str(inventory_error_g))
    a, b = _assay_band(m, assays[0])
    c, d = _assay_band(n, assays[1])
    low, high = max(a+c, acid-error), min(b+d, acid+error)
    if low > high:
        # The padded floating-point screen can tolerate a rounding-distance
        # mismatch. It supplies no exact realization for a spread decision.
        return {"exact_fractions": None, "exact_mean_fraction": None}
    cells = [(max(a, low-d)/m, min(b, high-c)/m), (max(c, low-b)/n, min(d, high-a)/n)]
    return {"exact_fractions": [list(map(str, row)) for row in cells],
            "exact_mean_fraction": [str(low/(m+n)), str(high/(m+n))]}


def isolated_assay(masses, acid, acid_window, assays, inventory_error_g, source, *, include_mean=False):
    """Use the isolated masses directly, including for a pool dispensed into two readout cells."""
    check(len(masses) == 2 and all(bounded(v, 1e-6, 2e6) for v in masses)
          and bounded(acid, 0, sum(masses)), "invalid isolated cell masses or acid inventory",
          "Weigh both cells at isolation and bound the total acid mass in grams.")
    _check_assays(masses, acid_window, assays, inventory_error_g, source)
    total = sum(masses)
    # Widen before subtracting nearly equal inventories. No decisive call at roundoff distance.
    pad = 16 * ulp(total)
    low, high = max(0., acid-inventory_error_g-pad), min(total, acid+inventory_error_g+pad)
    bounds = []
    for mass, assay in zip(masses, assays):
        if assay is None:
            bounds.append((0., mass))
            continue
        y, e, d = assay["fraction"], assay["error"], assay["unrecovered_g"]
        bounds.append((max(0., (mass-d)*max(0., y-e)-pad),
                       min(mass, (mass-d)*min(1., y+e)+d+pad)))
    # Project the box intersected with low <= qA + qB <= high onto each coordinate.
    fractions = []
    for mass, (a, b), (c, d) in zip(masses, bounds, reversed(bounds)):
        left, right = max(a, low-d), min(b, high-c)
        check(left <= right, "acid assays conflict with total inventory",
              "Recheck the assay, acid balance, recovery and isolated cell masses.")
        fractions.append([left/mass, right/mass])
    lo, hi = acid_window
    inside = all(lo < a and b < hi for a, b in fractions)
    # The projections alone do not decide feasibility of the simultaneous constraints.
    clipped = [(max(a, lo*m), min(b, hi*m)) for m, (a, b) in zip(masses, bounds)]
    outside = (any(a > b for a, b in clipped) or sum(a for a, _ in clipped) > high
               or sum(b for _, b in clipped) < low)
    projection = _isolated_projection(masses, acid, assays, inventory_error_g) if include_mean else {}
    return report(status="inside" if inside else "outside" if outside else "unresolved", **projection,
                  acid_fractions=fractions, acid_window=list(acid_window), source=source,
                  numerical_pad_g=pad,
                  basis="fixed isolated cell masses, bounded free acid, bulk means only")


def assay_support(layout, readings, scales, offsets, acid_window, assays, inventory_error_g, source, *, include_mean=False):
    """Project joint acid recovery over every possible weighing, with one scale and offset."""
    check(type(include_mean) is bool, "include_mean must be a boolean")
    result, _ = _assay_projection(layout, readings, scales, offsets, acid_window, assays, inventory_error_g, source,
                                  include_mean=include_mean)
    return result


def _assay_projection(layout, readings, scales, offsets, acid_window, assays, inventory_error_g, source, *,
                      include_mean=False):
    """Keep exact weighing coordinates for the inverse alongside the public assay report."""
    names = [name for row in layout for name in row]
    minimum = {k: scales[0]*lo + offsets[0] for k, (lo, _) in readings.items()}
    check(all(minimum[k] >= Fraction(1, 10**6) and scales[1]*hi + offsets[1] <= 10**6
              for k, (_, hi) in readings.items()), "unsupported gram range for the premixes")
    mass_min = [sum(minimum[k] for k in row) for row in layout]
    total_max = sum(scales[1]*hi + offsets[1] for _, hi in readings.values())
    _check_assays(list(map(float, mass_min)), acid_window, assays, inventory_error_g, source)

    # Homogeneous coordinates. In real units t=1. For each fractional objective
    # divide every coordinate by that cell's mass instead, making its mass one.
    # All variables are nonnegative, including the offset above its lower limit.
    mul, sub, add = mw["scaled"], mw["difference"], mw["combine"]
    unit = [tuple(Fraction(i == j) for i in range(10)) for j in range(10)]
    feed = unit[:4]
    scale, shift, qa, qb, gap, t = unit[4:]
    mass = [add(feed[:2]), add(feed[2:])]
    offset = add([shift, mul(offsets[0], t)])
    rows = []

    def at_most(left, right):
        rows.append(sub(left, right))

    at_most(mul(scales[0], t), scale)
    at_most(scale, mul(scales[1], t))
    at_most(shift, mul(offsets[1]-offsets[0], t))
    for name, slot in zip(names, feed, strict=True):
        lower, upper = readings[name]
        at_most(mul(lower, scale), sub(slot, offset))
        at_most(sub(slot, offset), mul(upper, scale))

    def exact(value):
        return Fraction(str(value))

    delta = sub(add([qa, qb]), add([feed[0], feed[2]]))
    error = mul(exact(inventory_error_g), t)
    at_most(delta, error)
    at_most(mul(-1, delta), error)
    for q, m, assay in zip((qa, qb), mass, assays, strict=True):
        at_most(q, m)
        if assay is None:
            continue
        y, e, d = (exact(assay[k]) for k in ("fraction", "error", "unrecovered_g"))
        missing = mul(d, t)
        recovered = sub(m, missing)
        at_most(mul(max(0, y-e), recovered), q)
        at_most(q, add([mul(min(1, y+e), recovered), missing]))

    budget = iter(range(5000))

    def extrema(normalizer, cost):
        return mw["region_extrema"](rows + [normalizer, mul(-1, normalizer)],
                                    [0]*len(rows) + [1, -1], cost, budget)

    balances = []

    def witness(point):
        check(point[-1] > 0, "invalid assay normalization")
        a, b, c, d, s, v, x, y, _, _ = (z/point[-1] for z in point)
        off = offsets[0]+v
        indicated = [(g-off)/s for g in (a,b,c,d)]
        check(scales[0] <= s <= scales[1] and offsets[0] <= off <= offsets[1]
              and all(readings[k][0] <= value <= readings[k][1] for k, value in zip(names, indicated)),
              "unresolved assay balance replay")
        balances.append((s, off, *indicated))
        return dict(grams=[[float(a),float(b)], [float(c),float(d)]], acid_g=[str(x),str(y)],
                    acid_fractions=[float(x/(a+b)), float(y/(c+d))],
                    recipe_args=_balance_args(names, s, off, indicated))

    # The two extrema usually need different balances. Neither proves that both
    # cells can satisfy the window on a single preparation.
    limits, examples = [], []
    for i, q in enumerate((qa, qb)):
        points = extrema(mass[i], q)
        check(points is not None, "acid assays conflict with every supported weighing",
              "Recheck the common calibration, free acid inventory, recovery and assay errors.")
        limits.append([mw["dot"](q, p) for p in points])
        examples.append([witness(p) for p in points])

    projection = {}
    if include_mean:
        # Normalize by the sum of the two *actual* cell masses. Combining
        # extrema of the separate cell fractions can mix different weighings.
        amount = add([qa, qb])
        points = extrema(add(mass), amount)
        check(points is not None, "could not resolve combined acid inventory")
        projection["exact_mean_fraction"] = [str(mw["dot"](amount, p)) for p in points]

    # Maximize a signed clearance, including when even the closed window is
    # impossible. Shifting by the largest total keeps the LP variable nonnegative.
    lo, hi = map(exact, acid_window)
    clearance = sub(gap, mul(total_max, t))
    for q, m in zip((qa, qb), mass):
        at_most(clearance, sub(q, mul(lo, m)))
        at_most(clearance, sub(mul(hi, m), q))
    joint = extrema(t, gap)
    check(joint is not None, "could not resolve joint recovery clearance")
    margin = mw["dot"](clearance, joint[1])
    # Keep the exact witnesses. Guard the decision against both 16-ulp fixed
    # inventory/recovery pads and binary64 conversions at the largest load.
    pad = 64 * ulp(float(total_max))
    inside = all(min(low-lo, hi-high)*m > pad for (low, high), m in zip(limits, mass_min, strict=True))
    best = None if margin < 0 else dict(witness(joint[1]), margin_g=str(margin))
    return report(status="inside" if inside else "outside" if margin < -pad else "unresolved",
                  acid_fractions=[list(map(float, row)) for row in limits],
                  exact_fractions=[list(map(str, row)) for row in limits], extrema=examples,
                  joint=best, **projection,
                  max_joint_margin_g=str(margin), numerical_pad_g=pad,
                  acid_window=list(acid_window), source=source,
                  basis="Joint dispensed feed and recovered acid, fixed isolated cell masses per weighing. "
                        "Decimal assay inputs, bulk means only. No assumption about exchange or visibility."), balances


def infer_exchange(grams, hold_s, acid_fractions, absolute_errors, source, acid_window=None):
    """Intersect both concentration constraints on ONE shared progress variable before inversion."""
    exchange(grams, 0, hold_s)
    check(hold_s > 0 and len(acid_fractions) == len(absolute_errors) == 2 and
          all(bounded(v, 0, 1) for v in (*acid_fractions, *absolute_errors))
          and isinstance(source, str) and source.strip(), "expected two bounded acid assays and a positive hold")
    return _inverse(grams, hold_s, list(zip(acid_fractions, absolute_errors)), source, acid_window)


def _inverse(grams, hold_s, observations, source, acid_window):
    masses = list(map(sum, grams))
    initial = [row[0] / mass for row, mass in zip(grams, masses)]
    contrast = initial[1] - initial[0]
    check(abs(contrast) > 1e-10, "no resolvable initial contrast",
          "Use distinct premixes and resolve both pre-contact mass fractions.")
    low, high = 0., 1.
    # Expand in concentration space BEFORE dividing by the contrast. Even exact
    # simulated assays round independently after a series of sums and divisions.
    pad = 8 * ulp(1.)
    for i, (value, err) in enumerate(observations):
        change = (contrast if i == 0 else -contrast) * masses[1-i] / sum(masses)
        ends = [((value - initial[i]) + delta) / change for delta in (-err-pad, err+pad)]
        low, high = max(low, min(ends)), min(high, max(ends))
    check(low <= high and low < 1, "no common finite exchange consistent with both cells",
          "Check assay errors, elapsed time, mass loss, retained solids and cell weights.")
    factor = hold_s * fsum(1/m for m in masses)
    check(factor > 0, "unresolvable exposure time")
    lower = -log1p(-low)/factor
    upper = -log1p(-high)/factor if high < 1 else None
    check(isfinite(lower) and (upper is None or isfinite(upper)), "unresolvable exchange interval")
    result = report(progress=[low, high], lower_g_s=lower, upper_g_s=upper, source=source,
                    numerical_pad_mass_fraction=pad,
                    basis="conditional on fixed cell masses, bounded assays and constant liquid exchange")
    if acid_window is not None:
        result["contact"] = _contact(grams, hold_s, acid_window, (low, high))
    return result


def _series_records(trials):
    from joint import identifier

    check(isinstance(trials, dict) and 1 <= len(trials) <= 256 and all(map(identifier, trials)),
          "supply 1 to 256 assay records keyed by distinct source labels")
    for source, row in sorted(trials.items()):
        check(isinstance(row, dict) and row.keys() == {"liquid_s", "assays"},
              f"{source}: supply a liquid duration interval and both assay slots")
        times = row["liquid_s"]
        check(isinstance(times, list) and len(times) == 2 and all(bounded(v, 0, 1e8) for v in times)
              and 0 < times[0] <= times[1], f"{source}: need a positive liquid duration interval",
              "Bound liquid contact after opening and before isolation, excluding any delay.")
        yield source, times, row["assays"]


def _rate_intersection(results):
    first = max(results, key=lambda k: results[k]["lower_g_s"])
    last = min((k for k in results if results[k]["upper_g_s"] is not None),
               key=lambda k: results[k]["upper_g_s"], default=None)
    return first, last, results[first]["lower_g_s"], None if last is None else results[last]["upper_g_s"]


def exchange_series(grams, trials, acid_window=None):
    """Challenge a single exchange rate on separately recovered copies of one fixed split."""
    from thermal_estimates import DomainError

    results = {}
    for source, times, assays in _series_records(trials):
        try:
            # The trajectory already conserves acid exactly, so the marginal
            # projections lose no joint constraint along it. No free inventory slack.
            recovery = assay_window(grams, [0, 1] if acid_window is None else acid_window,
                                    assays, 0, source)
            observations = [((lo+hi)/2, (hi-lo)/2) for lo, hi in recovery["acid_fractions"]]
            # With a unit time the inverse gives k*t in grams. Dividing by
            # opposite ends of the actual duration gives the widest rate bounds.
            exposure = _inverse(grams, 1., observations, source, None)
        except DomainError as exc:
            raise DomainError(f"{source}: {exc}", exc.detail["fix"]) from exc
        low, high = exposure["lower_g_s"], exposure["upper_g_s"]
        lower, upper = low/times[1], None if high is None else high/times[0]
        check(isfinite(lower) and (upper is None or isfinite(upper)), f"{source}: unresolvable exchange rate")
        point = dict(liquid_s=times, progress=exposure["progress"], integrated_exchange_g=[low, high],
                     lower_g_s=lower, upper_g_s=upper, acid_fractions=recovery["acid_fractions"],
                     numerical_pad_g=recovery["numerical_pad_g"],
                     numerical_pad_mass_fraction=exposure["numerical_pad_mass_fraction"])
        if acid_window is not None:
            point["bulk_status"] = recovery["status"]
        results[source] = point

    first, last, low, high = _rate_intersection(results)
    status = "compatible"
    if high is not None:
        pad = 16 * ulp(max(low, high))
        status = "incompatible" if low-high > pad else "unresolved" if high-low <= pad else "compatible"
    return report(status=status, trials=results, common_g_s=None if status != "compatible" else [low, high],
                  lower_source=first, upper_source=last, acid_window=acid_window,
                  basis="Identical starting masses, closed acid inventory and a common constant liquid exchange "
                        "rate. Per-trial bounded errors and durations may vary independently.")


def _split_state(point):
    scale, offset, *values = point
    a, b, c, d = [scale*v + offset for v in values]
    m, n = a+b, c+d
    return a/m, c/n, (a+c)/(m+n), m*n/(m+n)


def _dose(residual, reduced, *, up):
    """One directed bound on -H log(r). Zero residual is the infinite-time limit."""
    if not residual:
        return None
    if residual == 1:
        return Fraction(0)
    with localcontext() as ctx:
        ctx.prec, ctx.rounding = 48, ROUND_CEILING if up else ROUND_FLOOR
        value = (Decimal(residual.denominator) / Decimal(residual.numerator)).ln()
        # Decimal.ln rounds to nearest even when division is directed.
        if not up and not value:
            return Fraction(0)
        return Fraction(value.next_plus() if up else value.next_minus()) * reduced


def _dose_interval(states, recovered, *, inner=False):
    """Intersect necessary constraints on one residual r = exp(-kt/H) for both cells.

    With one fixed weighing and the raw recovery bands these constraints are also
    sufficient. Round inward only when constructing a witness at such a point.
    """
    a, b, pool, mass = zip(*states, strict=True)
    starts = [(min(a), max(a)), (min(b), max(b))]
    low, high = Fraction(0), Fraction(1)
    pad = Fraction(0) if inner else Fraction(16*ulp(1.))
    (x, y), (u, v) = recovered
    # Cell difference removes the pooled fraction. Keep this constraint even
    # when the separate cell bounds allow a wide range of pool compositions.
    contrast = min(a)-max(b), max(a)-min(b)
    pooled = min(pool), max(pool)
    for (s, t), (p, q), (lo, hi) in ((starts[0], pooled, (x, y)), (starts[1], pooled, (u, v)),
                                      (contrast, (0, 0), (x-v, y-u))):
        # p + (s-p)r <= hi, q + (t-q)r >= lo. Avoid dividing by
        # a contrast interval that may straddle zero.
        for slope, rhs in ((s-p, hi-p+pad), (q-t, q-lo+pad)):
            if slope > 0:
                high = min(high, rhs/slope)
            elif slope < 0:
                low = max(low, rhs/slope)
            elif rhs < 0:
                return None
    if high <= 0 or low > high:
        return None
    return _dose(high, min(mass), up=inner), _dose(low, max(mass), up=not inner)


def _rate_option(point, kind, row):
    """Sufficient rate interval at one weighing, using both unprojected assay bands."""
    scale, offset, *values = point
    products = [scale*v for v in values]
    grams = [v+offset for v in products]
    masses = [sum(grams[:2]), sum(grams[2:])]
    total = sum(masses)
    # An exact LP optimum can require more digits than the Rust recipe engine
    # represents. Such a point cannot serve as a replayable selection.
    fractions = [v/total for v in (*grams, *masses)]
    limit = 1 << 127
    if any(not -limit <= x.numerator < limit or x.denominator >= limit
           for x in (*point, *products, *grams, *masses, total, *fractions)):
        return None
    bands = [tuple(q/mass for q in _assay_band(mass, assay))
             for mass, assay in zip(masses, row["assays"], strict=True)]
    dose = _dose_interval([_split_state(point)], bands, inner=True)
    if dose is None:
        return None
    lo, hi = dose
    early, late = (Fraction(str(t)) for t in row["liquid_s"])
    lower, upper = lo/late, Fraction(10**6)  # forward model's rate range
    if hi is not None:
        upper = min(upper, hi/early)
    if lower > upper:
        return None
    return lower, upper, (lo, hi, early, late), kind, point


def _joint_selections(options):
    """Intersect unions of closed ranges without filling gaps or taking a Cartesian product."""
    if not options or not all(options.values()):
        return
    streams = {k: iter(sorted(rows, key=lambda v: v[0])) for k, rows in options.items()}
    current = {k: next(stream) for k, stream in streams.items()}
    lower = max(v[0] for v in current.values())
    ends = [(v[1], k) for k, v in current.items()]
    heapify(ends)
    while True:
        upper, label = ends[0]
        if lower <= upper:
            yield lower, upper, current.copy()
        # No later choice for another trial can start earlier. Once this
        # interval ends, only its own trial can extend the common range.
        option = next(streams[label], None)
        if option is None:
            return
        current[label] = option
        lower = max(lower, option[0])
        heapreplace(ends, (option[1], label))


def _replay_selection(names, lower, upper, selected):
    # Recheck the decimal numbers that will actually be returned. Avoid a huge
    # arbitrary rate for an unbounded interval and prefer no exchange if it fits.
    rate = Fraction(str(float(min(2*lower, (lower+upper)/2))))
    if not lower <= rate <= upper:
        return None
    replays = {}
    for label, (_, _, (lo, hi, early, late), kind, point) in selected.items():
        start = max(early, lo/rate) if rate else early
        end = min(late, hi/rate) if rate and hi is not None else late
        t = Fraction(str(float((start+end)/2)))
        if not early <= t <= late or t*rate < lo or (hi is not None and t*rate > hi):
            return None
        scale, offset, *values = point
        grams = [scale*v + offset for v in values]
        replays[label] = {"recipe_args": _balance_args(names, scale, offset, values),
                          "grams": [list(map(float, grams[:2])), list(map(float, grams[2:]))],
                          "liquid_s": float(t), "selection": kind}
    return {"exchange_g_s": float(rate), "trials": replays}


def _series_witness(names, candidates, trials, shared_calibration):
    """Prefer the nominal replay. A failed finite search never establishes exclusion."""
    groups = {}
    for midpoint_only in (True, False):
        for label, points in candidates.items():
            for point, kind in points.items():
                if (kind == "midpoint") != midpoint_only:
                    continue
                option = _rate_option(point, kind, trials[label])
                if option is not None:
                    # One calibration means exact equality of both the scale
                    # and the offset, even when the reports have overlapping limits.
                    calibration = point[:2] if shared_calibration else None
                    groups.setdefault(calibration, {}).setdefault(label, []).append(option)
        for options in groups.values():
            if len(options) != len(trials):
                continue
            for lower, upper, selected in _joint_selections(options):
                witness = _replay_selection(names, lower, upper, selected)
                if witness is not None:
                    return witness
    return None


def _outer_float(value, up):
    if value is None or value == 0:
        return None if value is None else 0.
    limit = nextafter(float(value), inf if up else 0.)
    check(isfinite(limit), "unresolvable exchange rate")
    return limit


def exchange_series_support(layout, supports, trials, acid_window=None, *, shared_calibration=False):
    """Can the supported preparations rule out one constant rate?"""
    from thermal_estimates import DomainError

    check(type(shared_calibration) is bool, "shared_calibration must be a boolean")
    check(isinstance(trials, dict) and trials and isinstance(supports, dict) and trials.keys() == supports.keys(),
          "match the weighing supports to the trial codes")
    if shared_calibration:
        # Restrict the outer calculation to the common box. Each projection
        # may still optimize at a different point in it, so overlap proves nothing.
        def intersection(index):
            lo = max(v[index][0] for v in supports.values())
            hi = min(v[index][1] for v in supports.values())
            check(lo <= hi, "no common calibration within the reported limits",
                  "Check whether the balance was recalibrated between preparations.")
            return lo, hi

        scales, offsets = intersection(1), intersection(2)
        supports = {k: (v[0], scales, offsets) for k, v in supports.items()}

    names = [k for row in layout for k in row]
    results, candidates = {}, {}
    for source, times, assays in _series_records(trials):
        readings, scales, offsets = supports[source]
        try:
            recovery, balances = _assay_projection(layout, readings, scales, offsets,
                                                    [0, 1] if acid_window is None else acid_window, assays, 0, source)
            box = [tuple(map(Fraction, bounds)) for bounds in (scales, offsets, *(readings[k] for k in names))]
            # Start and pool ratios are linear fractional in each coordinate separately.
            # H increases in both masses. Only these factors are bounded at corners.
            corners = dict.fromkeys(product(*(dict.fromkeys(b) for b in box)), "corner")
            states = [_split_state(point) for point in corners]
            midpoint = tuple((a+b)/2 for a, b in box)
            # LP coordinates are candidate feeds only. Their acid amounts need
            # not be reachable by exchange, so recompute the entire trajectory.
            candidates[source] = dict.fromkeys(balances, "recovery") | corners | {midpoint: "midpoint"}
            bands = [tuple(map(Fraction, row)) for row in recovery["exact_fractions"]]
            dose = _dose_interval(states, bands)
            check(dose is not None, "no finite exchange can match the recovered cells",
                  "Recheck liquid contact, the balance support, recovery losses and the initial compositions.")
        except DomainError as exc:
            raise DomainError(f"{source}: {exc}", exc.detail["fix"]) from exc
        lo, hi = dose
        row = {"liquid_s": times, "acid_fractions": recovery["acid_fractions"],
               "integrated_exchange_g": [_outer_float(lo, False), _outer_float(hi, True)],
               "lower_g_s": _outer_float(lo/Fraction(str(times[1])), False),
               "upper_g_s": _outer_float(None if hi is None else hi/Fraction(str(times[0])), True)}
        if acid_window is not None:
            row["bulk_status"] = recovery["status"]
        results[source] = row

    first, last, low, high = _rate_intersection(results)
    excluded = high is not None and low > high
    # Ask how long this specimen could have stayed liquid given only the
    # *other* specimens' lower rate limits. Its own timing may be in doubt.
    by_rate = sorted(results, key=lambda k: results[k]["lower_g_s"], reverse=True)
    for label, row in results.items():
        maximum = row["integrated_exchange_g"][1]
        other = next((k for k in by_rate if k != label), None)
        minimum = results[other]["lower_g_s"] if other else 0
        row["necessary_max_liquid_s"] = (_outer_float(Fraction(maximum)/Fraction(minimum), True)
                                         if minimum and maximum is not None else None)
        row["timing_reference"] = other if row["necessary_max_liquid_s"] is not None else None
    witness = None if excluded else _series_witness(names, candidates, trials, shared_calibration)
    calibration = ("One scale and offset across trials." if shared_calibration else
                   "Calibration may vary across trials.")
    return report(status="incompatible" if excluded else "witnessed" if witness else "unresolved",
                  shared_calibration=shared_calibration,
                  trials=results, lower_source=first, upper_source=last, acid_window=acid_window,
                  outer_common_g_s=None if excluded else [low, high], witness=witness,
                  basis=f"Constant rate and closed acid inventory. {calibration} "
                        "The replay search uses midpoints, recovery extrema and corners. "
                        "Overlap alone is inconclusive and the search is not exhaustive.")


def lamella(grams, diffusivity_m2_s, thickness_m, hold_s, acid_window):
    """Sufficient uniformity in a sealed planar bilayer at constant density, with no advection.

    The nth cosine mode is bounded by 2|wA-wB|/(pi*n) times exp(-n²*pi²*D*t/L²).
    Replacing n² by n and 1/n by 1 gives a geometric majorant, valid at every position.
    """
    exchange(grams, 0, 0)
    check(bounded(diffusivity_m2_s, 1e-18, 1e-5) and bounded(thickness_m, 1e-9, 1.)
          and bounded(hold_s, 0, 1e8), "invalid thickness, diffusivity or dwell")
    (w1, w2), avg, margin = _window(grams, acid_window)
    initial = max(abs(w1-avg), abs(w2-avg))
    if acid_window[0] < min(w1, w2) and max(w1, w2) < acid_window[1]:
        # The maximum principle preserves the initial range, even for an
        # asymmetric window where a symmetric deviation bound is too loose.
        return report(acid_mass_fraction=avg, margin=margin, deviation_bound=initial,
                      sufficient_s=0., sufficient_thickness_m=None, inside_window=True,
                      basis="both layers already inside, no diffusion thickness constraint")
    scale = 2 * abs(w1-w2) / pi
    decay = pi*pi*diffusivity_m2_s
    needed = log1p(scale / margin)
    exponent = decay*hold_s / (thickness_m**2)
    bound = min(initial, scale / expm1(min(700., exponent))) if exponent else initial
    return report(acid_mass_fraction=avg, margin=margin, deviation_bound=bound,
                  sufficient_s=needed*thickness_m**2/decay, sufficient_thickness_m=(decay*hold_s/needed)**.5,
                  inside_window=exponent > 0 and bound < margin,
                  basis="conditional Fourier majorant, nominal inputs")


def induction(trials):
    """Constant hazard MLE with independent right censoring at one temperature and cell geometry."""
    check(1 <= len(trials) <= 10000, "need induction observations",
          "Report first-crystal times and event-free holds under identical conditions.")
    seen, times, events = set(), [], 0
    for r in trials:
        check(set(r) == {"specimen", "seconds", "event"} and type(r["event"]) is bool and
              bounded(r["seconds"], 1e-9, 1e8) and isinstance(r["specimen"], str) and
              r["specimen"].strip() and r["specimen"] == r["specimen"].strip()
              and r["specimen"] not in seen, "invalid, repeated or missing trial")
        seen.add(r["specimen"])
        times.append(r["seconds"])
        events += r["event"]
    total = fsum(times)
    # Zero events can constrain a high rate. They do not establish an infinite induction time.
    return report(events=events, exposure_s=total, hazard_per_s=events/total if events else None,
                  zero_event_upper95_per_s=-log(.05)/total if not events else None)


def transmission(dark, clear, sample, error_counts):
    """Worst-case normalization over independent bounded detector errors, with shared dark level."""
    readings = dark, clear, sample, error_counts
    check(all(bounded(v, 0, 1e12) for v in readings), "invalid detector reading or error")
    # Subtract and normalize the represented counts exactly. Even with integer
    # counts a small error can disappear on addition before the threshold test.
    dark, clear, sample, error_counts = map(Fraction, readings)
    check(clear - dark > 2 * error_counts, "reference and dark intervals overlap",
          "Measure a dark and a resolved blank in the same unsaturated linear exposure.")
    # For physical T, sample = (1-T)*dark + T*clear. Independent bounded
    # errors contribute e + (1-T)*e + T*e = 2e counts to that residual.
    # Difference first: perturbing a large common offset can round two
    # distinct endpoints into a zero denominator.
    span, signal = clear - dark, sample - dark
    low, high = (signal - 2*error_counts)/span, (signal + 2*error_counts)/span
    check(low <= 1 and high >= 0, "signal incompatible with blank",
          "Check detector saturation, dark drift and the reference path.")
    low, high = max(0, low), min(1, high)
    a, b = float(low), float(high)
    return report(lower=nextafter(a, -inf) if a > low else a,
                  upper=nextafter(b, inf) if b < high else b)


def read_photos(cold, warm, threshold, source):
    """A clear warm reading counts only after two resolved cold witnesses. Order A, B."""
    check(len(cold) == len(warm) == 2 and bounded(threshold, 0, 1)
          and isinstance(source, str) and source.strip(), "need two paired cold and warm readings")
    def classify(interval):
        return ("visible" if interval["upper"] <= threshold else
                "clear" if interval["lower"] > threshold else "ambiguous")
    intervals = {name: [transmission(**row) for row in rows]
                 for name, rows in (("cold", cold), ("warm", warm))}
    before, after = [list(map(classify, intervals[key])) for key in ("cold", "warm")]
    outcome = "unresolved"
    if before == ["visible"] * 2:
        if after == ["clear"] * 2:
            outcome = "both cleared"
        elif after == ["visible"] * 2:
            outcome = "both retained"
    return report(cold=before, warm=after, pattern=outcome, source=source, transmission=intervals,
                  interpretation="optical pattern only, trigger and composition unverified")


def check_optics(threshold, error, full_solid_T):
    check(bounded(threshold, 0, 1) and bounded(error, 0, 1), "invalid optical cut or uncertainty")
    check(bounded(full_solid_T, 1e-9, 1-1e-9) and full_solid_T + error < threshold < 1 - error,
          "optics need a resolved contrast",
          "Measure transmission for a liquid blank and known solid fractions at the same path length.")


def _visibility(eq, cold_s, hazard, growth_s, read_s, melt_s, full_solid_T, threshold, error):
    """Invert a monotone growth/remelt map, retaining the probability of no nucleus."""
    check_optics(threshold, error, full_solid_T)
    survival = exp(-read_s / melt_s)

    def prob(cut):
        if cut >= 1:
            return 1.
        if cut <= full_solid_T:
            return 0.
        required = log(cut) / log(full_solid_T)
        if required > eq:
            if not survival or required - eq >= (1 - eq) * survival:
                return 0.
            required = eq + (required - eq) / survival
        if required >= 1:
            return 0.
        latest = cold_s + growth_s * log1p(-required)
        return -expm1(-hazard * max(0., latest))

    return [prob(threshold-error), prob(threshold+error)]


def joint_both(intervals):
    """Fréchet bounds with no independence assumption between the two cells."""
    (l1, h1), (l2, h2) = intervals
    return [max(0., fsum((l1, l2, -1.))), min(h1, h2)]


def history(cards, grams, *, hot_K, hot_s, exchange_g_s, cold_K, cold_s, read_K, read_s,
            hazards_per_s, growth_s, melt_s, source, optics=None, acid_window=None, delay_s=0):
    """Hot, homogeneous cells exchange during a hold and are isolated again before the cold hold."""
    check(isinstance(source, str) and source.strip(), "rate source missing",
          "Identify the scenario or matched induction, mixing and growth measurements.")
    check(all(bounded(t, 150, 500) for t in (hot_K, cold_K, read_K)) and
          all(bounded(t, 0, 1e8) for t in (cold_s, read_s)), "invalid temperature or duration")
    check(isinstance(hazards_per_s, (list, tuple)) and len(hazards_per_s) == 2
          and all(bounded(h, 0, 1e6) for h in hazards_per_s) and
          all(bounded(t, 1e-9, 1e8) for t in (growth_s, melt_s)), "missing or invalid rate information",
          "Measure first-crystal times in each cooled cell and growth and melting time constants.")
    te, _ = invariant(cards)
    check(cold_K < te < read_K < hot_K, "require a sub-eutectic hold and a warmer readout",
          "Obtain the equilibrium diagram and specify separated cold, read and hot temperatures.")
    check(bounded(hot_s, 0, 1e8) and bounded(delay_s, 0, hot_s), "invalid exposure or delay",
          "Measure elapsed time until both cells are liquid and connected within the hot exposure.")
    mix = exchange(grams, exchange_g_s, hot_s-delay_s, acid_window)
    if delay_s:
        mix.update(delay_s=delay_s, contact_s=hot_s-delay_s)

    def last(feed):
        n, m = [g / p.g_mol for g, p in zip(feed, cards)]
        return binary(cards, n/(n+m))

    check(all(hot_K > last(row) for row in grams), "premix could retain crystals during exchange",
          "Measure last-crystal disappearance and equilibration before applying a liquid exchange model.")
    cells = []
    for feed, hazard in zip(mix["mixed_g"], hazards_per_s):
        _, liquid = mw["equilibrium"](cards, feed, read_K)
        eq = max(0., 1-liquid/sum(feed))
        # Median over the exponential first-arrival distribution, including an atom at zero growth.
        available = max(0., cold_s - log(2)/hazard) if hazard else 0.
        before = -expm1(-available/growth_s)
        after = min(before, eq + (before-eq)*exp(-read_s/melt_s)) if before > eq else before
        item = dict(equilibrium_solid=eq, last_K=last(feed), no_nucleus=exp(-hazard*cold_s),
                    median_cold_solid=before, median_read_solid=after, median_read_g=after*sum(feed))
        if optics is not None:
            item["visible"] = _visibility(eq, cold_s, hazard, growth_s, read_s, melt_s, **optics)
            item["cold_visible"] = _visibility(eq, cold_s, hazard, growth_s, 0., melt_s, **optics)
            # Both events correspond to nested intervals of the same first-arrival time.
            lo, hi = item["cold_visible"]
            left, right = item["visible"]
            item["visible_then_clear"] = [max(0., lo-right), max(0., hi-left)]
        cells.append(item)
    if optics is None:
        readout = report(refusal="FCHEM-RUNG-OUT-OF-DOMAIN", cause="no optical contrast model",
                         fix="Measure same-path blank and crystal transmission, detector error and decision threshold.")
    else:
        visible = [c["visible"] for c in cells]
        readout = report(both_visible=joint_both(visible),
                         both_clear=joint_both([(1-hi, 1-lo) for lo, hi in visible]),
                         both_visible_then_clear=joint_both([c["visible_then_clear"] for c in cells]),
                         basis="conditional exponential attenuation, arbitrary joint dependence")
    return report(source=source, cells=cells, exchange=mix, readout=readout)

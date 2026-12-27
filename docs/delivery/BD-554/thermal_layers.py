"""Necessary conditions for two uncertain ternary liquid compositions to coexist."""
from fractions import Fraction
from itertools import combinations, product
from math import fsum, hypot, isfinite, log

from liquidus import dot
from thermal_activity import _lower_chain, _out, _solute_models
from thermal_crystal import _interpolate_excess, _ternary_excess_terms
from thermal_equilibrium import identifier
from thermal_estimates import DomainError, R, bounded, check, report

FIX = ("Supply two separated layers with positive mole fraction ranges for the same two species, "
       "name the third by balance and measure all compositions at the same bath.")
MARGIN = 1e-9  # ln activity, numerical comparison only


BALANCE_FIX = ("Supply one independent three-species mole feed, or grams and molar masses for each species. "
               "Give the first liquid mole share as a value or an interval if measured.")
TOLERANCE = Fraction(1e-12)


def _band(value, lo, hi):
    values = value if isinstance(value, list) else [value, value]
    check(len(values) == 2 and all(bounded(v, lo, hi) for v in values) and values[0] <= values[1],
          "invalid ternary feed bounds", BALANCE_FIX)
    return tuple(map(Fraction, values))


def _feed_vertices(names, fractions, grams, masses):
    """Project a closed ternary feed into the first two mole coordinates."""
    def bands(values, lo, hi):
        check(isinstance(values, dict) and values.keys() == set(names), "incomplete ternary feed", BALANCE_FIX)
        return [_band(values[k], lo, hi) for k in names]

    check((grams is None) == (masses is None) and (fractions is None) != (grams is None),
          "choose one ternary feed basis", BALANCE_FIX)
    if grams is not None:
        amounts, weights = bands(grams, 0, 1e12), bands(masses, 1e-6, 1e9)
        moles = [(a/d, b/c) for (a, b), (c, d) in zip(amounts, weights, strict=True)]
        check(any(a > 0 for a, _ in moles), "feed permits zero total mass", BALANCE_FIX)
        # Normalize each corner separately. The image of the box is
        # their convex hull: reweight any convex combination by the
        # total moles of each corner, or by their reciprocals to invert.
        return {(p[0]/sum(p), p[1]/sum(p)) for p in product(*moles)}

    ranges = bands(fractions, 0, 1)
    if all(a == b for a, b in ranges):
        (x, y, z), _ = zip(*ranges, strict=True)
        check(abs(x+y+z-1) <= TOLERANCE, "mole fractions must sum to one", BALANCE_FIX)
        return {(x/(x+y+z), y/(x+y+z))}
    # Every vertex of a box intersected with sum(x) = 1 has at
    # least two coordinates at their bounds.
    points = set()
    for i in range(3):
        j, k = (i+1)%3, (i+2)%3
        for a, b in product(ranges[j], ranges[k]):
            p = [0]*3
            p[i], p[j], p[k] = 1-a-b, a, b
            if ranges[i][0] <= p[i] <= ranges[i][1]:
                points.add((p[0], p[1]))
    check(points, "mole ranges do not admit a common unit sum", BALANCE_FIX)
    return points


def _axes(points):
    # At fixed first-layer mole share s, the combined layer ranges
    # form a rectangle. Test both its axes and all feed edge normals.
    # A common error e on each fraction adds the hexagon
    # |dx|, |dy|, |dx+dy| <= e, so include the third normal too.
    axes = {(Fraction(1), 0), (0, Fraction(1)), (Fraction(1), Fraction(1))}
    ordered = sorted(points)
    for seq in (ordered, reversed(ordered)):
        chain = _lower_chain(seq)
        for (x, y), (a, b) in zip(chain, chain[1:]):
            u, v = b-y, x-a
            # The support of the unit error hexagon along this normal.
            scale = max(abs(u), abs(v), abs(u-v))
            if u < 0 or (not u and v < 0):
                scale = -scale
            axes.add((u/scale, v/scale))
    for u, v in sorted(axes):
        ends = [u*x+v*y for x, y in points]
        yield u, v, min(ends), max(ends)


def _balance_lines(axes, left, right):
    """For each direction require intercept + slope*s <= allowed mole error."""
    def project(box):
        (a, b), (c, d) = box
        return min(a*u, b*u)+min(c*v, d*v), max(a*u, b*u)+max(c*v, d*v)

    p, q = [tuple(tuple(map(Fraction, interval)) for interval in box) for box in (left, right)]
    for u, v, lo, hi in axes:
        a, b = project(p)
        c, d = project(q)
        yield c-hi, a-c
        yield lo-d, d-b


def _share(lines, limits):
    a, b = limits
    for intercept, slope in lines:
        if slope > 0:
            b = min(b, (TOLERANCE-intercept)/slope)
        elif slope < 0:
            a = max(a, (TOLERANCE-intercept)/slope)
        elif intercept > TOLERANCE:
            return None
        if a > b:
            return None
    return a, b


def _distance(lines, limits):
    # The minimum of the upper envelope is at an endpoint or a
    # crossing. This is the feed discrepancy before numerical slack.
    a, b = limits
    shares = {a, b}
    for (u, v), (p, q) in combinations(lines, 2):
        if q != v:
            s = (u-p)/(q-v)
            if a <= s <= b:
                shares.add(s)
    return max(Fraction(0), min(max(u+v*s for u, v in lines) for s in shares))


def _balance(names, boxes, fractions, grams, masses, share):
    points = _feed_vertices(names, fractions, grams, masses)
    axes = list(_axes(points))
    limits = _band([0, 1] if share is None else share, 0, 1)
    lines = list(_balance_lines(axes, *boxes))
    band = _share(lines, limits)
    distance = _distance(lines, limits)
    values = [(x, y, 1-x-y) for x, y in points]
    bounds = {k: _out((min(v), max(v))) for k, v in zip(names, zip(*values, strict=True), strict=True)}
    details = dict(feed_mole_fraction_intervals=bounds, mole_fraction_tolerance=float(TOLERANCE),
                   first_layer_mole_share_interval=_out(band) if band else None,
                   minimum_feed_shift_interval=_out((distance, distance)))
    if grams is not None:
        details.update(grams=grams, molar_mass_g_mol=masses)
    else:
        details.update(mole_fractions=fractions)
    if share is not None:
        details["first_layer_mole_share"] = share

    def compatible(left, right):
        return _share(_balance_lines(axes, left, right), limits) is not None

    return details, compatible


def _composition(a, b):
    return [a, b, 1-a-b]


def _ranges(groups, t, probes=()):
    """Enclose log activities over a rectangle in the composition simplex."""
    terms = _ternary_excess_terms(groups, t)
    weights = [(1., 0., 0.), (0., 1., 0.), (0., 0., 1.), *probes]

    def mu(x):
        potentials = [log(z)+g for z, g in zip(x, groups.log_gamma(x, t), strict=True)]
        return [*potentials, *(dot(w, potentials) for w in probes)]

    def enclose(box):
        (a, b), (c, d) = box
        vertices = [_composition(u, v) for u in (a, b) for v in (c, d)]
        mid = _composition((a+b)/2, (c+d)/2)
        half = [(b-a)/2, (d-c)/2]
        values = [mu(x) for x in vertices]
        center = mu(mid)
        # Interpolate the full dimensionless mixing Hessian. For an
        # ideal 1/x term, max(f'') times range² / 8 bounds the Jensen
        # gap. The balance component multiplies a matrix of norm two.
        h = [[0., 0., 0.] for _ in vertices]
        remainder = _interpolate_excess(terms, vertices, h)
        excess_norm = max(max(abs(p), abs(q))+abs(r) for p, q, r in h)+remainder
        for row, (u, v, z) in zip(h, vertices, strict=True):
            row[0] += 1/u+1/z
            row[1] += 1/v+1/z
            row[2] += 1/z
        for axis, norm in zip(zip(*vertices, strict=True), (1, 1, 2), strict=True):
            remainder += norm*(max(axis)-min(axis))**2/(4*min(axis)**3)
        # Gibbs-Duhem gives w·d ln(activity) = (w - x)^T H dx.
        # Interpolating this product adds a covariance of coordinates
        # and Hessian entries. Bound each by the product of ranges / 4.
        columns = list(zip(*h, strict=True))
        result = []
        for i, w in enumerate(weights):
            distance = max(hypot(w[0]-x[0], w[1]-x[1]) for x in vertices)
            radius = 0.
            monotone = True
            for j, (u, v) in enumerate(((columns[0], columns[2]), (columns[2], columns[1]))):
                slopes = [(w[0]-x[0])*p+(w[1]-x[1])*q for x, p, q in zip(vertices, u, v, strict=True)]
                error = distance*remainder+(half[0]*(max(u)-min(u))+half[1]*(max(v)-min(v)))/2
                lo, hi = min(slopes)-error, max(slopes)+error
                if half[j] and lo < 0 < hi:
                    monotone = False
                radius += half[j]*max(abs(lo), abs(hi))
            check(isfinite(radius) and isfinite(center[i]) and all(isfinite(y[i]) for y in values),
                  "unresolved layer potential", FIX)
            endpoints = [y[i] for y in values]
            lo, hi = min(endpoints), max(endpoints)
            if not monotone:
                lo, hi = min(lo, center[i]-radius), max(hi, center[i]+radius)
                if i < 3:
                    # Bound just ln(gamma_i) with the excess Hessian.
                    # Keep ln(x_i) exact even near a trace component.
                    width = distance*excess_norm*hypot(*half)
                    ideal = [center[i]+log(x[i]/mid[i]) for x in vertices]
                    lo, hi = max(lo, min(ideal)-width), min(hi, max(ideal)+width)
                    check(lo <= min(endpoints)+MARGIN and hi >= max(endpoints)-MARGIN,
                          "inconsistent potential bounds", FIX)
                    lo, hi = min(lo, min(endpoints)), max(hi, max(endpoints))
            result.append((lo, hi))
        return result

    return enclose


def _split(box):
    axis = max(range(2), key=lambda i: box[i][1]-box[i][0])
    low, high = box[axis]
    mid = (low+high)/2
    if not low < mid < high:
        return [box]
    return [box[:axis]+(part,)+box[axis+1:] for part in ((low, mid), (mid, high))]


def _separation(a, b):
    return max(0., a[0]-b[1]-MARGIN, b[0]-a[1]-MARGIN)


def _margins(enclose, left, right, compatible=None):
    # First bound each component on its own. Even disjoint ranges
    # for a single species rule out equilibrium across the entire pair.
    def cells(layer):
        boxes = [layer]
        for _ in range(4):
            boxes = [child for box in boxes for child in _split(box)]
        return [(box, enclose(box)) for box in boxes]

    x, y = cells(left), cells(right)

    def envelope(cells):
        return [(min(a for a, _ in ends), max(b for _, b in ends))
                for ends in zip(*(s for _, s in cells), strict=True)]

    gaps = [_separation(a, b) for a, b in zip(envelope(x)[:3], envelope(y)[:3], strict=True)]
    if any(gaps):
        return gaps, True

    # Marginal overlap need not be simultaneous. A surviving box,
    # exhausted subdivision budget or unresolved scale is inconclusive.
    stack = [(a, b, False) for a in x for b in y]
    for _ in range(4096):
        if not stack:
            return gaps, True
        (p, u), (q, v), swapped = stack.pop()
        if any(_separation(a, b) for a, b in zip(u, v, strict=True)):
            continue
        # Subdivision may exchange the two boxes. The measured share
        # always belongs to the first layer in the original request.
        if compatible is not None and not (compatible(q, p) if swapped else compatible(p, q)):
            continue
        if max(b-a for a, b in p) < max(b-a for a, b in q):
            p, q, v, swapped = q, p, u, not swapped
        if max(b-a for a, b in p) < 1e-10:
            break
        stack.extend(((s, enclose(s)), (q, v), swapped) for s in _split(p))
    return gaps, False


def liquid_layer_test(layers, balance_species, pressure_Pa, T_K, counts, parameters, *,
                      mole_fractions=None, grams=None, molar_mass_g_mol=None, first_layer_mole_share=None):
    """Screen two independently ranged layers at the same nominal T and P."""
    check(isinstance(layers, list) and len(layers) == 2
          and all(isinstance(layer, dict) and len(layer) == 2 and all(identifier(k) for k in layer)
                  for layer in layers)
          and layers[0].keys() == layers[1].keys() and identifier(balance_species)
          and balance_species not in layers[0] and bounded(pressure_Pa, 1e-9, 1e12)
          and bounded(T_K, 1, 1e4), "invalid layer identity or bath", FIX)
    names = sorted(layers[0])+[balance_species]
    boxes = []
    for layer in layers:
        box = tuple(layer[k] for k in names[:2])
        check(all(isinstance(z, list) and len(z) == 2 and all(bounded(n, 1e-8, 1.) for n in z)
                  and z[0] <= z[1] for z in box) and fsum(z[1] for z in box) <= 1-1e-8,
              "invalid or trace layer range", FIX)
        boxes.append(box)
    check(any(b < c or d < a for (a, b), (c, d) in zip(*boxes, strict=True)),
          "the layer ranges admit identical compositions", FIX)
    try:
        at, bulk = _solute_models(names, counts, parameters)
        # Equal component potentials imply equal tangent-plane heights
        # at every common probe. At w near x the projected gradient is
        # small even when individual potentials vary rapidly.
        probes = [_composition(*((a+b)/2 for a, b in box)) for box in boxes]
        enclose = _ranges(at(T_K), T_K, probes)
        gaps, excluded = _margins(enclose, *boxes)
        extra = {}
        if any(v is not None for v in (mole_fractions, grams, molar_mass_g_mol, first_layer_mole_share)):
            details, compatible = _balance(names, boxes, mole_fractions, grams, molar_mass_g_mol,
                                           first_layer_mole_share)
            reason = "chemical_potentials" if excluded else None
            if details["first_layer_mole_share_interval"] is None:
                reason = "both" if excluded else "material_balance"
            elif not excluded and _margins(enclose, *boxes, compatible)[1]:
                reason = "joint"
            excluded = reason is not None
            extra = dict(material_balance=details, exclusion=reason,
                         balance_basis="One first-layer mole share for all components. Minimum feed shift is "
                                       "the smallest maximum absolute change of the three mole fractions for "
                                       "mass balance alone, before numerical tolerance. Shares include limiting "
                                       "amounts. Surviving ranges need not satisfy equilibrium.")
    except DomainError:
        raise
    except (ValueError, ArithmeticError) as exc:
        raise DomainError("unresolved liquid-layer test", FIX) from exc
    return report(model="Dortmund_UNIFAC" if bulk.modified else "original_UNIFAC",
                  T_K=T_K, pressure_Pa=pressure_Pa, layers=layers, balance_species=balance_species,
                  status="excluded" if excluded else "unresolved", **extra,
                  gap_floor_J_mol={k: R*T_K*g for k, g in zip(names, gaps, strict=True)},
                  basis="Estimated lower bounds on absolute phase chemical potential differences at fixed T,P. "
                        "Independent composition ranges with a third species by balance. No pressure correction. "
                        "Zero floors or remaining boxes do not establish coexistence or stability.")

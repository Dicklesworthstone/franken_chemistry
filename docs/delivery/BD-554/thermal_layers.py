"""Necessary conditions for two uncertain ternary liquid compositions to coexist."""
from math import fsum, hypot, isfinite, log

from liquidus import dot
from thermal_activity import _solute_models
from thermal_crystal import _interpolate_excess, _ternary_excess_terms
from thermal_equilibrium import identifier
from thermal_estimates import DomainError, R, bounded, check, report

FIX = ("Supply two separated layers with positive mole fraction ranges for the same two species, "
       "name the third by balance and measure all compositions at the same bath.")
MARGIN = 1e-9  # ln activity, numerical comparison only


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


def _margins(enclose, left, right):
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
    stack = [(a, b) for a in x for b in y]
    for _ in range(4096):
        if not stack:
            return gaps, True
        (p, u), (q, v) = stack.pop()
        if any(_separation(a, b) for a, b in zip(u, v, strict=True)):
            continue
        if max(b-a for a, b in p) < max(b-a for a, b in q):
            p, q, v = q, p, u
        if max(b-a for a, b in p) < 1e-10:
            break
        stack.extend(((s, enclose(s)), (q, v)) for s in _split(p))
    return gaps, False


def liquid_layer_test(layers, balance_species, pressure_Pa, T_K, counts, parameters):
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
        gaps, excluded = _margins(_ranges(at(T_K), T_K, probes), *boxes)
    except DomainError:
        raise
    except (ValueError, ArithmeticError) as exc:
        raise DomainError("unresolved liquid-layer test", FIX) from exc
    return report(model="Dortmund_UNIFAC" if bulk.modified else "original_UNIFAC",
                  T_K=T_K, pressure_Pa=pressure_Pa, layers=layers, balance_species=balance_species,
                  status="excluded" if excluded else "unresolved",
                  gap_floor_J_mol={k: R*T_K*g for k, g in zip(names, gaps, strict=True)},
                  basis="Estimated lower bounds on absolute phase chemical potential differences at fixed T,P. "
                        "Independent composition ranges with a third species by balance. No pressure correction. "
                        "Zero floors or remaining boxes do not establish coexistence or stability.")

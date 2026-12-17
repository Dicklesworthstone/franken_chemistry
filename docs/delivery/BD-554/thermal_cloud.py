"""Liquid demixing temperature from the global tangent at a fixed binary feed."""
from math import exp, fsum, isfinite, log, log1p

from liquidus import dot
from thermal_activity import _solute_models, pair_check
from thermal_crystal import check_binary_tangent
from thermal_estimates import DomainError, R, bounded, check, report

FIX = ("Supply the measured binary mole fraction, a temperature window isolating the cooling onset "
       "and liquid interactions. Check the cloud point and competing phases at this pressure.")


def _remainder(s):
    """(log(1+s)-s)/s², including the removable singularity at zero."""
    if abs(s) < .001:
        return -.5+s*(1/3+s*(-.25+s*(.2+s*(-1/6+s/7))))
    return (log1p(s)-s)/(s*s)


def _gap(feed, groups, t):
    """Return (g(y)-g(x)-g'(x)(y-x))/(y-x)² for g = G_mix/RT, x = feed."""
    # Up to affine terms g is a sum of A(y) ln D(y) with affine A,D.
    # Write k = D'/D(x), s = k(y-x). The normalized remainder for
    # each term is A(y) k² (ln(1+s)-s)/s² + A' k. This stays finite
    # even for the infinitesimal split at a critical composition.
    volume = getattr(groups, "volume", groups.r)
    terms = []

    def add(a, d, sign):
        k = (d[0]-d[1])/(feed*d[0]+(1-feed)*d[1])
        terms.append((sign*a[0], sign*a[1], k, sign*(a[0]-a[1])*k, d))

    add((1., 0.), (1., 0.), 1.)
    add((0., 1.), (0., 1.), 1.)
    add((1., 1.), volume, -1.)
    add(groups.q, groups.r, 5.)
    add(groups.q, groups.q, -4.)
    for area, energies in zip(zip(*groups.areas), zip(*groups.a), strict=True):
        psi = [exp(-e/t) for e in energies]
        add(area, [dot(row, psi) for row in groups.areas], -1.)

    def part(term, y):
        a, b, k, constant, den = term
        weight = y*a+(1-y)*b
        if not weight:
            return constant
        s = k*(y-feed)
        if s < -.9:
            ratio = (y*den[0]+(1-y)*den[1])/(feed*den[0]+(1-feed)*den[1])
            return constant+weight*(log(ratio)-s)/(y-feed)**2
        return constant+weight*k*k*_remainder(s)

    def value(y):
        return fsum(part(term, y) for term in terms)

    def supports():
        # F(y) = integral from 0 to 1 of (1-u)g''(x+u(y-x)) du.
        # Thus |F''| <= max |g''''| / 12. Bound the interpolation
        # error from the two endpoints of each interval. For the
        # ideal terms at a pure edge use monotonicity of 1/x_i.
        stack = [(0., 1.)]
        for _ in range(4096):
            if not stack:
                return True
            a, b = stack.pop()
            edge = a == 0 or b == 1
            selected = terms[2:] if edge else terms
            lower = min(fsum(part(term, y) for term in selected) for y in (a, b))
            if edge:
                lower += part(terms[0], b)+part(terms[1], a)
            curvature = 0.
            for p, q, _, _, den in selected:
                lo = min(y*den[0]+(1-y)*den[1] for y in (a, b, feed))
                ratio = abs(den[0]-den[1])/lo
                curvature += .5*max(abs(p), abs(q))*ratio**4+(2/3)*abs(p-q)*ratio**3
            if lower-curvature*(b-a)**2/8 > 1e-10:
                continue
            mid = (a+b)/2
            check(a < mid < b and value(mid) > 1e-10, "marginal warm liquid tangent", FIX)
            stack.extend(((a, mid), (mid, b)))
        return False

    return value, supports


def _minimum(f, feed):
    # Sample the full range and refine local minima, including both edges.
    nodes = sorted({i/32 for i in range(33)} | {feed})
    values = [f(x) for x in nodes]
    check(all(map(isfinite, values)), "nonfinite tangent distance", FIX)
    best = min(zip(values, nodes, strict=True))
    for i, v in enumerate(values):
        if (i and values[i-1] < v) or (i+1 < len(nodes) and values[i+1] < v):
            continue
        a, b = nodes[max(0, i-1)], nodes[min(len(nodes)-1, i+1)]
        for _ in range(36):
            p, q = a+(b-a)/3, b-(b-a)/3
            if f(p) < f(q):
                b = q
            else:
                a = p
        mid = (a+b)/2
        best = min(best, (f(mid), mid))
    return best


def _onset(x, low, high, at, bulk):
    def minimum(t):
        return _minimum(_gap(x, at(t), t)[0], x)

    # A negative tangent distance at any composition disproves stability.
    # The onset assumes one crossing. Reject a reversed or repeated
    # crossing on the temperature grid and check both final sides.
    grid = [low+(high-low)*i/8 for i in range(9)]
    split = [minimum(t)[0] < 0 for t in grid]
    check(split[0] and not split[-1] and split == sorted(split, reverse=True),
          "expected one cooling transition within the bracket", FIX)
    i = split.index(False)
    a, b = grid[i-1], grid[i]
    for _ in range(32):
        mid = (a+b)/2
        if minimum(mid)[0] < 0:
            a = mid
        else:
            b = mid
    t = (a+b)/2
    cold, warm = max(low, t-.005), min(high, t+.005)
    gap, y = minimum(cold)
    check(gap < -1e-10, "unresolved cold liquid instability", FIX)
    groups = at(warm)
    if not _gap(x, groups, warm)[1]():
        # At asymmetric feeds the fourth derivative bound can exhaust
        # subdivision. Require the independent bulk tangent test then.
        check_binary_tangent(x, groups, warm, bulk.at(warm))

    # Compare against the separate bulk free energy and activities.
    # For an infinitesimal instability, probe another nearby composition.
    if abs(x-y) < 1e-4:
        y = x+.0001 if x < .5 else x-.0001
        gap = _gap(x, at(cold), cold)[0](y)
    z = [x, 1-x]
    mu = [log(v)+g for v, g in zip(z, at(cold).log_gamma(z, cold), strict=True)]
    other = [y, 1-y]
    actual = bulk.at(cold)(other)[0]/(R*cold)+fsum(v*(log(v)-m) for v, m in zip(other, mu, strict=True) if v)
    check(actual < 0 and abs(actual-gap*(y-x)**2) < 1e-9,
          "unresolved lower-temperature instability", FIX)
    return t, [cold, warm]


def liquid_cloud(pair, pressure_Pa, x_first, bracket_K, counts, parameters):
    pair_check(pair)
    check(bounded(pressure_Pa, 1e-9, 1e12) and bounded(x_first, 1e-6, 1-1e-6)
          and isinstance(bracket_K, list) and len(bracket_K) == 2
          and all(bounded(v, 1, 1e4) for v in bracket_K) and bracket_K[0] < bracket_K[1],
          "invalid binary cloud request", FIX)
    try:
        at, bulk = _solute_models(pair, counts, parameters)
        t, bracket = _onset(x_first, *bracket_K, at, bulk)
    except DomainError:
        raise
    except (ArithmeticError, ValueError) as exc:
        raise DomainError("unresolved binary cloud temperature", FIX) from exc
    return report(pair=pair, pressure_Pa=pressure_Pa, x_first=x_first,
                  model="Dortmund_UNIFAC" if bulk.modified else "original_UNIFAC",
                  cloud_K=t, numerical_bracket_K=bracket,
                  basis="Equilibrium liquid separation on cooling at fixed composition. Assumes a single "
                        "transition in the search window. Numerical bracket only. No optical threshold, "
                        "kinetics, solids, vapor or pressure correction.")

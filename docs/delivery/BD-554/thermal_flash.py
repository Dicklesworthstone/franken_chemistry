"""Fixed-composition, fixed-T,P liquid flash with at most two liquid phases."""
from math import fsum, isfinite, log, sqrt

from liquidus import dot
from thermal_activity import _binary_vapor_liquid, _liquid_hessian, _solute_models
from thermal_crystal import _ternary_excess_intervals, _ternary_excess_terms, check_ternary_tangent
from thermal_equilibrium import identifier
from thermal_estimates import DomainError, R, bounded, check, report

FIX = ("Measure phase compositions, amounts and the total feed at one temperature and pressure. "
       "Resolve trace components, competing solids, vapor or additional liquid phases.")


def potential_bands(groups, t):
    """Ranges of log activities as x0 varies at fixed x1. Numerical bounds only."""
    terms = _ternary_excess_terms(groups, t)

    def bounds(low, high, fixed):
        check(0 <= low <= high < 1-fixed and 0 < fixed < 1, "invalid liquid composition band", FIX)
        ends = [[s, fixed, 1-fixed-s] for s in (low, high)]
        mid = (low+high)/2
        gamma = groups.log_gamma([mid, fixed, 1-fixed-mid], t)
        # Gibbs-Duhem gives d ln(gamma_i)/dx0 = (e_i-x)·H_ex[:,0]
        # in the first two coordinates. Each projected factor, numerator
        # and positive denominator is affine along this segment. Bound
        # the derivative, leaving the singular ideal logarithm separate.
        slope = [[0., 0.] for _ in range(3)]
        for (a, _, b), lo, hi in _ternary_excess_intervals(terms, ends):
            for i in range(3):
                z = (int(i == 0)-low)*a+(int(i == 1)-fixed)*b
                w = z-(high-low)*a
                products = (z*lo, z*hi, w*lo, w*hi)
                slope[i][0] += min(products)
                slope[i][1] += max(products)
        result = []
        for axis, g, (a, b) in zip(zip(*ends, strict=True), gamma, slope, strict=True):
            radius = max(abs(a), abs(b))*(high-low)/2
            check(isfinite(g) and isfinite(radius), "unresolved potential band", FIX)
            left = log(min(axis))+g-radius if min(axis) else float("-inf")
            result.append((left, log(max(axis))+g+radius if max(axis) else float("-inf")))
        return result

    return bounds


def excludes_equilibrium(bounds, left, right):
    """Exclude only if every box separates at least one component potential."""
    stack = [(left, right)]
    for _ in range(4096):
        if not stack:
            return True
        x, y = stack.pop()
        if any(a > d+1e-9 or c > b+1e-9 for (a, b), (c, d) in zip(bounds(*x), bounds(*y), strict=True)):
            continue
        if y[1]-y[0] > x[1]-x[0]:
            x, y = y, x
        lo, hi, fixed = x
        if hi-lo <= 1e-10:
            return False
        mid = (lo+hi)/2
        stack.extend([((lo, mid, fixed), y), ((mid, hi, fixed), y)])
    return False


def _amount_hessian(x, share, groups, t):
    # Adding species i changes x0 and x1 in the direction e_i - x.
    # This projects the composition Hessian to the extensive mole basis.
    a, b, c = _liquid_hessian(x, groups, t)
    d = [(int(i == 0)-x[0], int(i == 1)-x[1]) for i in range(3)]
    return [[(a*u*p+b*(u*q+v*p)+c*v*q)/share for p, q in d] for u, v in d]


def _direction(left, right, gradient):
    """Newton descent in moles of each species in the first phase, if locally convex."""
    lower, forward = [], []
    for i in range(3):
        row = []
        for j, prev in enumerate(lower):
            row.append((left[i][j]+right[i][j]-dot(row, prev[:-1]))/prev[j])
        pivot = left[i][i]+right[i][i]-dot(row, row)
        if pivot <= 1e-12:
            return None
        diag = sqrt(pivot)
        forward.append((-gradient[i]-dot(row, forward))/diag)
        lower.append([*row, diag])
    step = [0.]*3
    for i in (2, 1, 0):
        step[i] = (forward[i]-fsum(lower[j][i]*step[j] for j in range(i+1, 3)))/lower[i][i]
    return step


def _flash_three(feed, groups, t, profile, mixing):
    try:
        check_ternary_tangent(feed, groups, t, profile)
    except DomainError:
        pass
    else:
        return [(feed, 1.)]

    def phase(n):
        share = fsum(n)
        return [v/share for v in n], share

    def state(n):
        x, w = phase(n)
        y, v = phase([z-u for z, u in zip(feed, n, strict=True)])
        return x, w, y, v, w*mixing(x)+v*mixing(y)

    def mu(x):
        return [log(z)+g for z, g in zip(x, groups.log_gamma(x, t), strict=True)]

    def search(n):
        x, w, y, v, g = state(n)
        for _ in range(80):
            # Total moles of each component are fixed. The gradient is
            # the chemical potential difference and the Hessians add.
            gradient = [a-b for a, b in zip(mu(x), mu(y), strict=True)]
            if max(map(abs, gradient)) <= 1e-11:
                check(max(abs(a-b) for a, b in zip(x, y, strict=True)) > 1e-7 and min(x+y) >= 1e-8,
                      "indistinct or trace liquid contacts", FIX)
                check_ternary_tangent(x, groups, t, profile, second=y)
                return [(x, w), (y, v)]
            step = _direction(_amount_hessian(x, w, groups, t), _amount_hessian(y, v, groups, t), gradient)
            if step is None:
                # Positive diagonal inverse of the ideal mole curvature.
                step = [-m*u*(z-u)/z for m, u, z in zip(gradient, n, feed, strict=True)]
            rate = dot(gradient, step)
            scale = min([1.] + [.9*((z-u) if d > 0 else -u)/d
                               for u, z, d in zip(n, feed, step, strict=True) if d])
            for _ in range(32):
                candidate = [u+scale*d for u, d in zip(n, step, strict=True)]
                if all(0 < u < z for u, z in zip(candidate, feed, strict=True)):
                    updated = state(candidate)
                    if updated[-1] <= g+.0001*scale*rate+1e-14:
                        x, w, y, v, g = updated
                        n = candidate
                        break
                scale /= 2
            else:
                break
        raise DomainError("unresolved inventory descent", FIX)

    for enrichment in (.97, .75, .997):
        for axis in range(3):
            try:
                return search([z*(enrichment if i == axis else 1-enrichment) for i, z in enumerate(feed)])
            except DomainError:
                continue
    raise DomainError("no supported liquid inventory resolved", FIX)


def liquid_flash(mole_fractions, pressure_Pa, T_K, *, counts=None, parameters=None):
    """Return a supported homogeneous state or a material-balanced pair of liquids."""
    check(isinstance(mole_fractions, dict) and len(mole_fractions) in (2, 3)
          and all(identifier(k) and bounded(x, 1e-8, 1-1e-8) for k, x in mole_fractions.items())
          and abs(fsum(mole_fractions.values())-1) <= 1e-12
          and bounded(pressure_Pa, 1e-9, 1e12) and bounded(T_K, 1, 1e4)
          and (counts is None) == (parameters is None), "invalid liquid feed or bath", FIX)
    keys = sorted(mole_fractions)
    feed = [mole_fractions[k] for k in keys]
    model, drop = "ideal", 0.
    phases = [(feed, 1.)]
    if counts is not None:
        try:
            at, bulk = _solute_models(keys, counts, parameters)
            groups, profile = at(T_K), bulk.at(T_K)
            model = "Dortmund_UNIFAC" if bulk.modified else "original_UNIFAC"

            def mixing(x):
                return profile(x)[0]/(R*T_K)+fsum(z*log(z) for z in x)

            if len(feed) == 2:
                _, contacts = _binary_vapor_liquid(feed[0], groups, profile, T_K)
                phases = [([z, 1-z], w) for z, w in contacts]
            else:
                phases = _flash_three(feed, groups, T_K, profile, mixing)
            check(all(0 < w <= 1 and min(x) >= 1e-8 for x, w in phases)
                  and abs(fsum(w for _, w in phases)-1) < 1e-10
                  and all(abs(fsum(w*x[i] for x, w in phases)-z) <= 1e-10 for i, z in enumerate(feed)),
                  "unresolved trace or liquid inventory", FIX)
            if len(phases) == 2:
                drop = R*T_K*(mixing(feed)-fsum(w*mixing(x) for x, w in phases))
                check(isfinite(drop) and drop > 0, "unresolved Gibbs energy advantage", FIX)
        except DomainError:
            raise
        except (ValueError, ArithmeticError) as error:
            raise DomainError("unresolved liquid flash", FIX) from error
    return report(T_K=T_K, pressure_Pa=pressure_Pa, model=model, mole_fractions=mole_fractions,
                  liquids=[dict(mole_share=w, mole_fractions=dict(zip(keys, x, strict=True)))
                           for x, w in sorted(phases)], mixing_G_drop_J_mol=drop,
                  basis="Liquid equilibrium per mole of total feed. Gibbs decrease from homogeneous liquid. "
                        "At most two liquids, numerical support check. No vapor, solids or pressure corrections. "
                        "Phase order does not indicate density.")

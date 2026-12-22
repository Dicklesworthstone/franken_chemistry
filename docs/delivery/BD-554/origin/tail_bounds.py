"""Exact interval geometry for the two H₂ scaled interpolants between 5.10 and 6.70 Å."""

import sys
from fractions import Fraction as Q
from itertools import combinations
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from study import check

A, B = Q("5.10"), Q("6.70")
C = A**6 + B**6
FACTOR = A * B / (B**2 - A**2)
MICRO = Q(1, 10**6)
E = 20 * MICRO
PAD = Q(1, 10**12)


def gap(r):
    return (r - A) * (B - r)


def kernel(r):
    """S minus P equals (a^6 D(a) - b^6 D(b)) times this nonnegative function."""
    return FACTOR * gap(r) / r**8


def columns(r):
    """Signed sensitivities to errors at the left and right endpoints for S, then for P."""
    check(isinstance(r, Q) and A <= r <= B, "expected a rational distance in the tail interval")
    k = kernel(r)
    left = A**8 * (B**2 - r**2) / ((B**2 - A**2) * r**8)
    right = B**7 * (r - A) / ((B - A) * r**7)
    return left + A**6 * k, right, -left, -right - B**6 * k


# F(r) = r^8 (1 + P_left + S_right). The part in addition to r^8 is quadratic.
U = B**7 / (B - A) - A**8 / (B**2 - A**2)
V = -A * B**7 / (B - A)
W = B**2 * A**8 / (B**2 - A**2)


def denominator(r):
    return r**8 + (U * r + V) * r + W


def slope(r):
    """Sign of the derivative of gap/F. Its numerator decreases strictly throughout."""
    return (A + B - 2 * r) * denominator(r) - gap(r) * (8 * r**7 + 2 * U * r + V)


def common(x):
    """Translate a fixed-endpoint precision factor to one shared error limit."""
    return x / (1 + C * x)


def maximum():
    """Bracket the unique maximum by monotonicity. No grid point or root solver is trusted."""
    lo, hi = A, (A + B) / 2
    check(
        U > 0 and 2 * U * A + V > 0 and denominator(A) > 0 and slope(lo) > 0 > slope(hi),
        "failed monotonicity check",
    )
    for _ in range(64):
        mid = (lo + hi) / 2
        if slope(mid) > 0:
            lo = mid
        else:
            hi = mid
    # Both gap and F are increasing in this bracket. The lower value is attained at lo.
    x0 = FACTOR * gap(lo) / (2 * denominator(lo))
    x1 = FACTOR * gap(hi) / (2 * denominator(lo))
    check(
        slope(lo) > 0 >= slope(hi)
        and 0 < x0 <= x1
        and hi - lo < Q(1, 10**18)
        and x1 - x0 < Q(1, 10**23)
        and 56 * B**6 * x1 <= FACTOR,
        "unresolved maximum or insufficient curvature control",
    )
    return (lo, hi), (x0, x1)


def shifts(contrast, e, x):
    """One choice for the entire continuum, not separately chosen perturbations at each r.

    For positive K first take S_left=-e, P_right=e. Limit the two discrepancies
    at the endpoints to 2h. The remaining difference is (K-Ce)k - 2h(P_left+S_right).
    With K <= Ce, choose the same endpoints for both to make the coefficient constant.
    """
    check(e >= 0 and x > 0, "invalid tail precision")
    sign = 1 if contrast >= 0 else -1
    t = min(e, abs(contrast) / C)
    h = (abs(contrast) - C * t) * x
    check(0 <= h <= t, "the witness requires a tighter new error than its endpoints")
    return tuple(sign * z for z in (-t, t - 2 * h, -t + 2 * h, t))


def dot(a, b):
    return sum((x * y for x, y in zip(a, b, strict=True)), Q(0))


def cross(a, b):
    return tuple(a[i] * b[j] - a[j] * b[i] for i, j in ((1, 2), (2, 0), (0, 1)))


def check_witness(contrast, e, h, errors, xbound):
    """Prove both signs of the residual bound on the closed interval using rational arithmetic."""
    check(
        e >= h >= 0 and xbound > 0 and len(errors) == 4 and max(map(abs, errors)) <= e,
        "inconsistent coherent witness",
    )
    # Reduce to the gap polynomial plus two endpoint coefficients.
    sign = 1 if contrast >= 0 else -1
    sa, sb, pa, pb = [v * sign for v in errors]
    k = abs(contrast) + A**6 * sa - B**6 * pb
    check(k >= 0 and sa - pa == sb - pb == -2 * h, "inconsistent endpoint discrepancies")
    # R <= 2h follows from k*x <= h. For R >= -2h the only possible loss
    # is P_left + S_right - 1. Its numerator vanishes at both ends. The
    # second derivative of r^8 - (U r^2 + V r + W) is <= 56 b^6.
    check(
        k * xbound <= h and h * 56 * B**6 <= k * FACTOR and all(denominator(r) == 2 * r**8 for r in (A, B)),
        "unresolved interval overlap",
    )


def triplet(radii, contrast, e):
    """Match a separating linear functional to two possible curves at exact contact.

    The seven columns generate a sum of line segments in three dimensions.
    A supporting face is perpendicular to a pair of independent columns.
    Verify the dual lower bound with feasible endpoints at the same value.
    """
    check(
        len(radii) == 3
        and all(isinstance(x, Q) for x in (*radii, contrast, e))
        and A < radii[0] < radii[1] < radii[2] < B
        and e >= 0,
        "invalid three-distance design",
    )
    matrix = [columns(r) for r in radii]
    baseline = tuple(contrast * kernel(r) for r in radii)
    unit = [tuple(Q(i == j) for i in range(3)) for j in range(3)]
    axes = list(zip(*matrix, strict=True))
    candidates = []
    for a, b in combinations(axes + unit, 2):
        c = cross(a, b)
        norm = sum(map(abs, c))
        if not norm:
            continue
        sign = 1 if dot(c, baseline) >= 0 else -1
        c = tuple(sign * v / norm for v in c)
        lower = (dot(c, baseline) - e * sum(abs(dot(c, x)) for x in axes)) / 2
        candidates.append((lower, c))
    h, c = max(candidates)
    # At contact all terms with a nonzero dual coefficient must saturate.
    # Recover the other unknowns from the three simultaneous equalities.
    if h <= 0:
        check(abs(contrast) <= C * e, "no positive separation and no common-coefficient witness")
        return Q(0), c, shifts(contrast, e, Q(1))
    generators = axes + unit
    known = {}
    free = []
    for i, col in enumerate(generators):
        d = dot(col, c)
        if d:
            bound = e if i < 4 else 2 * h
            known[i] = -bound if d > 0 else bound
        else:
            free.append(i)
    check(len(free) == 2, "degenerate supporting face")
    rhs = tuple(-v - sum(z * generators[i][j] for i, z in known.items()) for j, v in enumerate(baseline))
    left, right = (generators[i] for i in free)
    normal = cross(left, right)
    norm2 = dot(normal, normal)
    check(norm2 > 0, "dependent triplet constraints")
    known[free[0]] = dot(cross(rhs, right), normal) / norm2
    known[free[1]] = dot(cross(left, rhs), normal) / norm2
    errors = tuple(known[i] for i in range(4))
    distances = [v + dot(row, errors) for v, row in zip(baseline, matrix, strict=True)]
    check(
        max(map(abs, errors)) <= e and max(map(abs, distances)) == 2 * h,
        "unmatched primal and dual triplet results",
    )
    return h, c, errors

"""Bound S/P contact for every pair a < r < s < b by rational polynomial inequalities."""

import sys
from fractions import Fraction as Q
from itertools import combinations
from math import comb
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import tail_bounds as bound
from study import check

A, B = bound.A, bound.B
TRIANGLE = ((A, A), (A, B), (B, B))


def quadratics(r):
    """Clear r^8 from the kernel and all four positive endpoint coefficients."""
    return tuple(r**8 * abs(v) for v in (bound.kernel(r), *bound.columns(r)))


def single(contrast, e):
    """Minimum slack for overlap with one exact new measurement, including both boundaries."""
    check(isinstance(contrast, Q) and isinstance(e, Q) and e >= 0, "invalid single-distance inputs")

    def slack(r):
        k, *w = quadratics(r)
        return e * sum(w) - abs(contrast) * k

    left, middle, right = (slack(r) for r in (A, (A + B) / 2, B))
    # Write the slack as a quadratic in (r-A)/(B-A).
    linear, square = 4 * middle - 3 * left - right, 2 * (left - 2 * middle + right)
    points = [A, B]
    if square > 0 and -2 * square < linear < 0:
        points.append(A - (B - A) * linear / (2 * square))
    r = min(points, key=slack)
    return r, slack(r)


# Homogeneous polynomials in the three nonnegative barycentric coordinates of a triangle.
# Keys are exponent triples. A nonnegative coefficient at every key implies a nonnegative
# value throughout the triangle. This sufficient test can be repeated on four smaller ones.
def power(values, degree):
    a, b, c = values
    return {
        (i, j, degree - i - j): comb(degree, i) * comb(degree - i, j) * a**i * b**j * c ** (degree - i - j)
        for i in range(degree + 1)
        for j in range(degree - i + 1)
    }


def multiply(left, right):
    result = {}
    for (i, j, k), x in left.items():
        for (u, v, w), y in right.items():
            key = i + u, j + v, k + w
            result[key] = result.get(key, 0) + x * y
    return result


def coordinates(values):
    """Lift each quadratic on the three vertices using its values at the three edge midpoints."""
    corners = [quadratics(r) for r in values]
    output = [{} for _ in corners[0]]
    for i in range(3):
        for j in range(i, 3):
            key = tuple(int(k == i) + int(k == j) for k in range(3))
            mid = quadratics((values[i] + values[j]) / 2)
            for p, row in enumerate(output):
                row[key] = mid[p] if i == j else 4 * mid[p] - corners[i][p] - corners[j][p]
    return output


ONE6 = power((1, 1, 1), 6)


def facet(vertices, index):
    """Return cleared norm and five projected differences for one normal.

    For the positive coefficient f at index j, the normal is (f(s), -f(r)).
    Multiply through by r^8 s^8. The 1-norm has degree ten. Each determinant
    has degree four, so multiply it by the sixth power of the coordinate sum.
    """
    r, s = zip(*vertices, strict=True)
    x, y = coordinates(r), coordinates(s)
    left, right = multiply(power(r, 8), y[index]), multiply(power(s, 8), x[index])
    norm = {key: left[key] + right[key] for key in left}
    signals = []
    for u, v in zip(x, y, strict=True):
        a, b = multiply(u, y[index]), multiply(x[index], v)
        signals.append(multiply({k: a[k] - b[k] for k in a}, ONE6))
    return norm, signals


def upper(vertices, index, contrast, e):
    norm, (signal, *cost) = facet(vertices, index)
    # Project the four absolute penalties onto fixed signs chosen at the centroid.
    # A lower bound on the penalty gives an upper bound on contact, even if a sign changes.
    signs = [1 if sum(row.values()) >= 0 else -1 for row in cost]
    result = Q(0)
    for key, n in norm.items():
        penalty = sum(sign * row[key] for sign, row in zip(signs, cost, strict=True))
        gap = abs(contrast * signal[key]) - e * penalty
        check(n > 0 or (n == 0 and gap <= 0), "unresolved zero-normal boundary")
        if n > 0:
            result = max(result, gap / (2 * n))
    return result


def split(vertices):
    def midpoint(a, b):
        return tuple((x + y) / 2 for x, y in zip(a, b, strict=True))

    a, b, c = vertices
    ab, ac, bc = (midpoint(x, y) for x, y in combinations(vertices, 2))
    return ((a, ab, ac), (ab, b, bc), (ac, bc, c), (ab, ac, bc))


def cover(contrast, e, h, guard):
    """Bound all four non-axial directions on the entire triangle. Keep unresolved leaves."""
    check(
        all(isinstance(v, Q) for v in (contrast, e, h)) and e >= 0 and h >= 0,
        "invalid continuous comparison",
    )
    pending = [(TRIANGLE, "")]
    leaves = []
    while pending:
        guard()
        vertices, path = pending.pop()
        bounds = [upper(vertices, i, contrast, e) for i in range(1, 5)]
        if max(bounds) <= h or len(path) == 5:
            leaves.append({"path": path, "upper_K": [str(v) for v in bounds]})
        else:
            pending.extend((child, path + str(i)) for i, child in enumerate(split(vertices)))
    check(sum(Q(1, 4 ** len(row["path"])) for row in leaves) == 1, "incomplete triangle")
    return sorted(leaves, key=lambda row: row["path"])

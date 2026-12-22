"""Exact S/P contact for two distances with fixed hidden endpoints in both models."""

import sys
from fractions import Fraction as Q
from itertools import combinations, product
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import tail_bounds as bound
from study import check

GRID = tuple(Q(i, 100) for i in range(511, 670))
PLANNED = Q("5.74"), Q("6.69")


def directions(first, second):
    """The feasible differences form a centrally symmetric polygon.

    Each edge is parallel to an endpoint column or to a coordinate axis.
    Return the signal and the endpoint allowance per unit error, evaluated
    on the six normals with unit 1-norm. Repeated directions do no harm.
    """
    (f, u), (g, v) = first, second
    axes = tuple(zip(u, v, strict=True))
    for a, b in (*axes, (Q(1), Q(0)), (Q(0), Q(1))):
        norm = abs(a) + abs(b)
        check(norm > 0, "degenerate two-distance edge")
        yield (
            abs(b * f - a * g) / norm,
            sum(abs(b * x - a * y) for x, y in axes) / norm,
            (b / norm, -a / norm),
        )


def data(r):
    return bound.kernel(r), bound.columns(r)


def threshold(facets, contrast, e):
    check(isinstance(contrast, Q) and isinstance(e, Q) and e >= 0, "invalid pair contrast or allowance")
    # The two new reports can each move by h on either side. Contacts remain compatible.
    return max(Q(0), max(abs(contrast) * signal - e * penalty for signal, penalty, _ in facets) / 2)


def search(contrasts, e, target, guard):
    """Accumulate all 12,561 pairs in lexicographic order and break ties at the first pair."""
    points = {r: data(r) for r in GRID}
    results = {}
    for key in contrasts:
        results[key] = {"best": None, "ties": 0, "above": 0}
    for n, (r, s) in enumerate(combinations(GRID, 2), 1):
        if n % 128 == 1:
            guard()
        facets = tuple(directions(points[r], points[s]))
        for key, contrast in contrasts.items():
            h = threshold(facets, contrast, e)
            row = results[key]
            row["above"] += int(2 * (h - target) > bound.PAD)
            if row["best"] is None or h > row["best"]:
                row.update(best=h, pair=(r, s), ties=1)
            elif h == row["best"]:
                row["ties"] += 1
    check(n == 12561 and len(points) == 159, "incomplete pair grid")
    guard()
    return results


def witness(rows, z, e, h):
    """Construct compatible hidden endpoint shifts at contact independently of the direction search.

    A vertex of this box intersected with two strips has at most two free box coordinates.
    Fix the other coordinates at their limits and solve the active strip boundaries.
    """
    for count in range(3):
        for free in combinations(range(4), count):
            fixed = [i for i in range(4) if i not in free]
            for signs in product((-1, 1), repeat=len(fixed)):
                shift = [Q(0)] * 4
                for i, sign in zip(fixed, signs, strict=True):
                    shift[i] = sign * e
                base = [b + bound.dot(row, shift) for b, row in zip(z, rows, strict=True)]
                for active in combinations((0, 1), count):
                    for side in product((-1, 1), repeat=count):
                        rhs = [s * 2 * h - base[i] for i, s in zip(active, side, strict=True)]
                        if count == 1:
                            shift[free[0]] = rhs[0] / rows[active[0]][free[0]]
                        elif count == 2:
                            i, j = free
                            a, b = rows[0][i], rows[0][j]
                            c, d = rows[1][i], rows[1][j]
                            determinant = a * d - b * c
                            if not determinant:
                                continue
                            shift[i] = (rhs[0] * d - rhs[1] * b) / determinant
                            shift[j] = (rhs[1] * a - rhs[0] * c) / determinant
                        if max(map(abs, shift)) <= e and all(
                            abs(offset + bound.dot(row, shift)) <= 2 * h
                            for row, offset in zip(rows, z, strict=True)
                        ):
                            return tuple(shift)
    check(False, "no common pair found at the computed contact")


def certify(radii, contrast, e):
    check(
        len(radii) == 2
        and all(isinstance(r, Q) for r in radii)
        and bound.A < radii[0] < radii[1] < bound.B,
        "expected two ordered interior distances",
    )
    points = [data(r) for r in radii]
    facets = tuple(directions(*points))
    h = threshold(facets, contrast, e)
    rows = [m for _, m in points]
    z = [contrast * k for k, _ in points]
    errors = witness(rows, z, e, h)
    if h == 0:
        dual = (Q(0), Q(0))
    else:
        _, _, dual = max(facets, key=lambda row: abs(contrast) * row[0] - e * row[1])
        if bound.dot(dual, z) < 0:
            dual = tuple(-t for t in dual)
    support = sum(abs(bound.dot(dual, col)) for col in zip(*rows, strict=True))
    check(
        bound.dot(dual, z) - e * support == 2 * h and sum(map(abs, dual)) <= 1,
        "inconsistent pair certificate",
    )
    return h, dual, errors

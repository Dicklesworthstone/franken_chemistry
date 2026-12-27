"""Exact worst-bath terminal heat, with a separate finite dispensing grid."""

import sys
from fractions import Fraction as F
from itertools import combinations
from math import ceil, floor, lcm
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import melt_window as mw
import route_allocation as heat
import route_inventory as inventory
import route_support as support
from thermal_estimates import DomainError, check, report

FIX = "Supply finite eligible terminal panels on one common charge and overlapping supported triangles."
GRID = "Choose a finer dispensing grid or obtain a wider supported triangle."


def cross(u, v):
    return (u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0])


def solve(rows, rhs):
    """Cramer solution of three independent linear equations."""
    x, y, z = rows
    columns = cross(y, z), cross(z, x), cross(x, y)
    d = mw.dot(x, columns[0])
    if d:
        return tuple(mw.dot(rhs, c) / d for c in zip(*columns, strict=True))
    return None


def constraints(models):
    # lambda(a,b)>=0 for every triangle, t<=q_s(a,b) for every lower plane.
    rows = {}
    for index, m in enumerate(models):
        for j, (u, v, w) in enumerate(m.weights):
            rows.setdefault((-u, -v, 0, w), []).append([index, "hull", j])
        for gain, (u, v, w), _ in m.scenarios:
            rows.setdefault((-u, -v, 1, w), []).append([index, "heat", gain])
    return rows


def optimum(rows):
    """Return every optimal vertex and one convex upper witness on heat rows plus domain normals."""
    A = [r[:3] for r in rows]
    b = [r[3] for r in rows]
    best, points, witness = None, set(), None
    for indices in combinations(range(len(A)), 3):
        block = [A[i] for i in indices]
        p = solve(block, [b[i] for i in indices])
        if p is None or (best is not None and p[2] < best):
            continue
        if any(mw.dot(r, p) > v for r, v in zip(A, b, strict=True)):
            continue
        if best != p[2]:
            best, points, witness = p[2], set(), None
        points.add(p[:2])
        if witness is None:
            dual = solve(list(zip(*block, strict=True)), (0, 0, 1))
            if dual and min(dual) >= 0:
                witness = {i: w for i, w in zip(indices, dual, strict=True) if w}
    check(points, "empty common allocation domain", FIX)
    check(witness, "uncertified upper bound", FIX)
    weights = [witness.get(i, 0) for i in range(len(A))]
    check(
        tuple(mw.dot(weights, col) for col in zip(*A, strict=True)) == (0, 0, 1) and mw.dot(weights, b) == best,
        "primal and dual disagree",
        FIX,
    )
    return sorted(points), best, witness


def _slices(rows, n, point):
    """Keep every M dose that can tie or improve a feasible grid command."""
    if point is None:
        return range(n + 1)
    # Use the continuous optimum only to propose nearby integer commands.
    # A narrow supported triangle can exclude every neighbor. In that case
    # retain the original complete scan, including its empty-grid refusal.
    seed = None
    x, y = (n * v for v in point)
    for i in {floor(x), ceil(x)}:
        for j in {floor(y), ceil(y)}:
            if min(i, j, n - i - j) < 0:
                continue
            if any(a*i + b*j > c*n for a, b, t, c in rows if not t):
                continue
            value = min(c*n - a*i - b*j for a, b, t, c in rows if t)
            if seed is None or value > seed:
                seed = value
    if seed is None:
        return range(n + 1)

    # Require a*i + b*j <= c on the support and on each lower heat plane
    # at the seed value. Pairing each lower bound on j with each upper bound
    # eliminates j over the reals. Only the final search requires integer j.
    lower, upper, bounds = [(0, -1, 0)], [(1, 1, n)], []
    for a, b, t, c in rows:
        limit = c*n - seed if t else c*n
        if b == 0:
            bounds.append((a, limit))
        elif b < 0:
            lower.append((a, b, limit))
        else:
            upper.append((a, b, limit))
    for a, b, c in lower:
        for d, e, f in upper:
            bounds.append((a*e - b*d, c*e - b*f))
    lo, hi = 0, n
    for a, limit in bounds:
        if a > 0:
            hi = min(hi, limit // a)
        elif a < 0:
            lo = max(lo, -((-limit) // a))
    return range(lo, hi + 1)


def grid_optimum(rows, n, *, near=None):
    """At fixed integer M dose the minimum of affine functions of the T dose is concave."""
    check(type(n) is int and 1 <= n <= 20000, "invalid number of carrier units", GRID)
    domain = [(a, b, c * n) for a, b, t, c in rows if not t]
    lines = [(-a, -b, c * n) for a, b, t, c in rows if t]
    # One common positive scale preserves the lower envelope and every lattice tie.
    # Keep exact fractions when unrelated large denominators would inflate the integers.
    scale = 1
    for line in lines:
        scale = lcm(scale, *(v.denominator for v in line))
        if scale.bit_length() > 512:
            scale = 1
            break
    else:
        lines = [tuple(int(v * scale) for v in line) for line in lines]
    best = first = last = None
    ties = 0
    for i in _slices(rows, n, near):
        lo, hi = 0, n - i
        for a, b, c in domain:
            bound = c - a * i
            if b > 0:
                hi = min(hi, bound // b)
            elif b < 0:
                lo = max(lo, -((-bound) // b))
            elif bound < 0:
                hi = -1
                break
        if hi < lo:
            continue
        # Find the leftmost maximizing j by a monotone forward-difference search.
        slopes = [(b, c + a * i) for a, b, c in lines]

        def value(j, slopes=slopes):
            return min(b * j + c for b, c in slopes)

        end = hi
        while lo < hi:
            j = (lo + hi) // 2
            if value(j) < value(j + 1):
                lo = j + 1
            else:
                hi = j
        q = value(lo)
        if best is not None and q < best:
            continue
        if best != q:
            best, first, ties = q, (i, lo, n - i - lo), 0
        left, right = lo, end
        while left < right:
            j = (left + right + 1) // 2
            if value(j) == q:
                left = j
            else:
                right = j - 1
        last = (i, left, n - i - left)
        ties += left - lo + 1
    if best is None:
        return DomainError("no supported dispensing point", GRID).detail
    return {
        "units": n,
        "first": list(first),
        "last": list(last),
        "maximizers": ties,
        "q_J_g": str(F(best, n * scale)),
    }


def compare(models, p):
    inventory.allocation(1, *p)
    rows = []
    for i, m in enumerate(models):
        try:
            interval = m.interval(p)
        except DomainError as exc:
            rows.append({"panel": i, "unavailable": exc.detail})
        else:
            rows.append({"panel": i, "q_J_g": heat.strings(interval)})
    return {"fraction_C": heat.strings((*p, 1 - sum(p))), "panels": rows}


def optimize(models, *, units=12946, uncertainty="finite_panels"):
    check(
        uncertainty == "finite_panels"
        and 1 <= len(models) <= 10
        and all(isinstance(m, heat.HeatPlane) for m in models)
        and len({m.certificate for m in models}) == 1
        and len({m.basis for m in models}) == 1,
        "unsupported continuous uncertainty, mixed cohorts or oversized panel",
        FIX,
    )
    rows = constraints(models)
    points, best, dual = optimum(rows)
    p = points[0]
    check(min(m.interval(p)[0] for m in models) == best, "unsupported optimum", FIX)
    grid = grid_optimum(rows, units, near=p)
    if "first" in grid:
        g = tuple(F(i, units) for i in grid["first"][:2])
        check(min(m.interval(g)[0] for m in models) == F(grid["q_J_g"]) <= best, "grid disagreement", GRID)
        grid.update(gap_J_g=str(best - F(grid["q_J_g"])), comparison=compare(models, g))
    comparisons = {
        k: compare(models, v) for k, v in zip(("all_M", "all_T", "isolated"), heat.VERTICES, strict=True)
    }
    split = inventory.COMMAND_MG
    issued = F(split["A_carrier"], split["A_carrier"] + split["B_carrier"])
    comparisons.update(issued=compare(models, (issued, 1 - issued)), robust=compare(models, p))
    return report(
        scope="conditional lower envelope of equilibrium heat in J/g active fill",
        basis=models[0].basis,
        support_sha256=models[0].certificate,
        scenarios=[{"bath_K": m.bath, "dx": m.dx} for m in models],
        inequalities=[
            {"left_and_bound": heat.strings(row), "sources": labels, "dual": str(dual.get(i, 0))}
            for i, (row, labels) in enumerate(rows.items())
        ],
        optimal_vertices=[heat.strings((*x, 1 - sum(x))) for x in points],
        unique=len(points) == 1,
        q_lower_J_g=str(best),
        q_upper_J_g=str(best),
        comparisons=comparisons,
        grid=grid,
        worst_panels=[i for i, m in enumerate(models) if m.interval(p)[0] == best],
        physical_use=DomainError("missing independent terminal measurements", heat.STATE).detail,
    )


def main():
    if sys.argv[1:] == ["--ideal"]:
        models, replay = heat.ideal_case()
        digest = support.digest(replay)
    else:
        check(len(sys.argv) == 1, "expected stdin or --ideal", FIX)
        data = heat.read_panel()
        check(
            set(data) == {"panels"} and isinstance(data["panels"], list) and 1 <= len(data["panels"]) <= 10,
            "invalid finite panel",
            FIX,
        )
        packet = support.replay()
        models = [heat.compile_plane(packet, p) for p in data["panels"]]
        digest = support.digest(data)
    return dict(optimize(models), carrier_unit="mg", inputs_sha256=digest)


if __name__ == "__main__":
    heat.trial.run(main)

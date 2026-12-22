"""Find compact periodic C6 starting cells. No force field or melting data are used."""

import itertools
import json
import math
import sys
from collections import deque
from dataclasses import dataclass
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from acid_crystal import FIX, ORIGIN, contacts, cross, decode, orbit, pinned
from thermal_estimates import DomainError, check, report

CAP = 60  # Primitive cells. Each contains four molecules.
SCALES = (100, 95, 90)  # Percent of the nominal linear dimensions.
Q = 10**12  # Work in an explicit, rounded Gram metric, in 10^-12 square Angstrom.
LIMIT = 2800**2 * Q  # h^2 * scale_percent^2 must exceed 2800^2.
AXES = (1, 0, 0), (0, 1, 0), (0, 0, 1)


def dot(a, b):
    return a[0] * b[0] + a[1] * b[1] + a[2] * b[2]


def dual(rows):
    a, b, c = rows
    return cross(b, c), cross(c, a), cross(a, b)


@dataclass(frozen=True)
class Metric:
    """Monoclinic Gram entries. Squared lengths, areas and volumes scale as Q, Q² and Q³."""

    aa: int
    bb: int
    cc: int
    ac: int

    @classmethod
    def from_cell(cls, cell):
        a, b, c = cell.a, cell.b, cell.c
        check(0 < cell.beta < 180 and min(a, b, c) > 0, "bad cell", FIX)
        gram = a * a, b * b, c * c, a * c * math.cos(math.radians(cell.beta))
        check(all(math.isfinite(Q * g) for g in gram), "nonfinite metric", FIX)
        metric = cls(*(round(Q * g) for g in gram))
        check(metric.volume2 > 0, "singular rounded cell", FIX)
        return metric

    @property
    def volume2(self):
        return self.bb * (self.aa * self.cc - self.ac**2)

    def length2(self, u):
        x, y, z = u
        return self.aa * x * x + self.bb * y * y + self.cc * z * z + 2 * self.ac * x * z

    def area2(self, normal):
        # For normal = cross(u,v), apply the cofactor matrix of the direct metric.
        x, y, z = normal
        return (
            self.bb * (self.cc * x * x + self.aa * z * z - 2 * self.ac * x * z)
            + (self.aa * self.cc - self.ac**2) * y * y
        )

    def edges(self, scale, cap):
        """An eligible edge is longer than H and shorter than V/H², with H = 2800/scale."""
        # In the plane normal to u, the parallelogram of the other projections has
        # area V/|u| and both heights > H. Bound each integer coefficient with the
        # corresponding primitive face spacing. Include equality in this outer box.
        hi = cap**2 * scale**4
        limits = [math.isqrt(hi * self.area2(e) // LIMIT**2) for e in AXES]
        for u in itertools.product(*(range(-n, n + 1) for n in limits)):
            if u <= ORIGIN:  # Represent each pair of signs once.
                continue
            length = self.length2(u)
            if length * scale**2 > LIMIT and length * LIMIT**2 < hi * self.volume2:
                yield u, length


def accepts(areas, volume2, scale):
    return max(areas) * LIMIT < volume2 * scale**2 and 16 * max(areas) <= 25 * min(areas)


def candidates(metric, scale, low, high):
    """Complete band of bases, modulo axis signs and permutations, not modulo lattice equivalence."""
    edges = list(metric.edges(scale, high))
    # The altitude in a two-edge face cannot be smaller than the corresponding
    # altitude in the box. Also its area must be less than the box volume / H.
    faces = [{} for _ in edges]
    for j, (v, v2) in enumerate(edges):
        for i in range(j):
            u, u2 = edges[i]
            uv = cross(u, v)
            area = metric.area2(uv)
            if max(u2, v2) * LIMIT < area * scale**2 and area * LIMIT < high**2 * metric.volume2 * scale**2:
                faces[i][j] = area, uv
    for i, later in enumerate(faces):
        for j, (area, uv) in later.items():
            for k in later.keys() & faces[j].keys():
                w = edges[k][0]
                determinant = dot(uv, w)
                size = abs(determinant)
                if not low <= size <= high:
                    continue
                areas = faces[j][k][0], later[k][0], area
                if accepts(areas, size**2 * metric.volume2, scale):
                    rows = edges[i][0], edges[j][0], w
                    # Maximize shortest spacing, then minimize aspect at this size.
                    yield size, max(areas), -min(areas), rows


def check_limits(scale, cap):
    check(
        type(scale) is int and scale in SCALES and type(cap) is int and 1 <= cap <= CAP,
        "unsupported box search",
        "Use the registered scales and at most 60 primitive cells.",
    )


def compact(metric, scale, cap=CAP):
    check_limits(scale, cap)
    # V > H³. Search in small bands to tighten the upper bound on every edge.
    low = 1 + math.isqrt(LIMIT**3 // (metric.volume2 * scale**6))
    while low <= cap:
        high = min(low + 3, cap)
        best = min(candidates(metric, scale, low, high), default=None)
        if best is not None:
            size, _, _, rows = best
            a, b, c = rows
            if dot(cross(a, b), c) < 0:
                rows = a, b, tuple(-x for x in c)
            return size, rows
        low = high + 1
    return None


def diagonal_size(metric, scale, cap=CAP):
    check_limits(scale, cap)
    for d in range(1, cap + 1):
        for i in range(1, d + 1):
            if d % i:
                continue
            for j in range(1, d // i + 1):
                if d % (i * j):
                    continue
                k = d // (i * j)
                areas = (n**2 * metric.area2(e) for n, e in zip((j * k, k * i, i * j), AXES, strict=True))
                if accepts(tuple(areas), d**2 * metric.volume2, scale):
                    return d
    return None


def origins(rows):
    """Primitive origins in a right-handed integer box, including the lower faces only."""
    check(
        isinstance(rows, (tuple, list))
        and len(rows) == 3
        and all(
            isinstance(row, (tuple, list)) and len(row) == 3 and all(type(x) is int for x in row)
            for row in rows
        ),
        "expected three integer box vectors",
        FIX,
    )
    normals = dual(rows)
    d = dot(rows[0], normals[0])
    check(0 < d <= 8 * CAP, "unsupported image count or basis", FIX)
    # A primitive shift t has box coordinates t @ adj(rows) / d. Breadth-first
    # traversal of the three generators covers the quotient, including noncyclic boxes.
    generators = [tuple(dot(e, normal) for normal in normals) for e in AXES]
    pending = deque([ORIGIN])
    seen = {ORIGIN}
    while pending:
        point = pending.popleft()
        coordinates = tuple(dot(point, col) for col in zip(*rows, strict=True))
        check(all(x % d == 0 for x in coordinates), "fractional primitive origin", FIX)
        yield tuple(x // d for x in coordinates)
        for step in generators:
            other = tuple((x + dx) % d for x, dx in zip(point, step, strict=True))
            if other not in seen:
                seen.add(other)
                pending.append(other)
    check(len(seen) == d, "incomplete periodic tiling", FIX)


def dimers(cell, sites, pairs, rows):
    """Yield whole acid pairs in Cartesian Å. Wrap each pair together, never individual atoms."""
    positions = {s: orbit(*point) for s, point in sites.items()}

    def molecule(start, slot, offset):
        return {
            label: cell.cart(tuple(x + a + b for x, a, b in zip(points[slot], start, offset, strict=True)))
            for label, points in positions.items()
        }

    check(set(pairs) == set(range(4)), "incomplete dimer assignment", FIX)
    for i in (0, 1):
        j, shift, _, _ = pairs[i]
        check(j == i + 2 and pairs[j][:2] == (i, tuple(-x for x in shift)), "nonreciprocal partner", FIX)
    for start in origins(rows):
        for i in (0, 1):
            j, shift, _, _ = pairs[i]
            yield molecule(start, i, ORIGIN), molecule(start, j, shift)


def study():
    cell, sites, bonds, meta = decode(pinned(6), 6)
    pairs, _ = contacts(cell, sites, bonds)
    metric = Metric.from_cell(cell)
    results = []
    for scale in SCALES:
        diagonal = diagonal_size(metric, scale)
        result = {
            "scale_percent": scale,
            "diagonal_molecules": 4 * diagonal if diagonal else None,
            "box": None,
        }
        winner = compact(metric, scale)
        if winner is not None:
            d, rows = winner
            heights = [math.sqrt(d**2 * metric.volume2 / (Q * metric.area2(n))) for n in dual(rows)]
            counts = []
            for multiplier in (1, 2):
                repeated = tuple(tuple(multiplier * v for v in row) for row in rows)
                total = sum(1 for _ in dimers(cell, sites, pairs, repeated))
                check(total == 2 * d * multiplier**3, "incorrect dimer count", FIX)
                counts.append(total)
            result["box"] = {
                "rows": rows,
                "molecules": 4 * d,
                "dimers": counts[0],
                "dimers_at_doubled_lengths": counts[1],
                "nominal_heights_A": heights,
                "minimum_scaled_height_A": min(heights) * scale / 100,
                "aspect": max(heights) / min(heights),
            }
        results.append(result)
    return report(
        scope="C6 geometry only. Uniform contractions test face clearance, not pressure or phase stability.",
        phase_data=None,
        COD=meta["COD"],
        T_K=meta["T_K"],
        max_molecules=4 * CAP,
        gram_unit_A2=1 / Q,
        cells=results,
    )


if __name__ == "__main__":
    try:
        check(len(sys.argv) == 1, "unexpected option", "Run with no options in the private archive.")
        print(json.dumps(study(), indent=2, allow_nan=False))
    except DomainError as exc:
        print(json.dumps(exc.detail), file=sys.stderr)
        sys.exit(2)
    except (OSError, LookupError, ValueError, ArithmeticError):
        print(json.dumps(DomainError("missing or malformed crystal", FIX).detail), file=sys.stderr)
        sys.exit(2)

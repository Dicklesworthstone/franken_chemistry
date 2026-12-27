"""Joint remelt floors with a single additive DSC correction.

fchem supplies both band ranges. To intersect them, reconstruct the two
signal polynomials from the very same knots and compare their extrema
to fchem. All powers, areas, corrections and thresholds are rational.
A correction at which a threshold is just met can be irrational.
"""
from bisect import bisect_right
from fractions import Fraction as F
from itertools import pairwise
from math import isqrt
from typing import NamedTuple


class Offset(NamedTuple):
    """base + sign * sqrt(square), in kelvin."""
    base: F
    sign: int = 0
    square: F = F(0)

    def meets(self, poly):
        a, b, c = poly
        # Reduce a*z² + b*z + c to u + v*sqrt(square). Only square
        # terms of opposite sign, including exact cancellation as a tie.
        u = (a * self.base + b) * self.base + c + a * self.square
        v = self.sign * (2 * a * self.base + b)
        if u >= 0:
            return v >= 0 or u*u >= v*v * self.square
        return v > 0 and v*v * self.square >= u*u

    def exact(self):
        if not self.sign:
            return self.base
        return dict(base_K=self.base, sign=self.sign, radicand_K2=self.square)


def roots(poly):
    a, b, c = poly
    if not a:
        if b:
            yield Offset(-c / b)
        return
    base = -b / (2*a)
    square = base * base - c / a
    if square < 0:
        return
    r = F(isqrt(square.numerator), isqrt(square.denominator))
    for sign in (-1, 1):
        yield Offset(base + sign * r) if r*r == square else Offset(base, sign, square)


def feasible(left, right, first, second):
    """If the left endpoint fails, first entry into the closed feasible
    set must be a zero of a nonconstant constraint. A double root counts.
    """
    start = Offset(left)
    if start.meets(first) and start.meets(second):
        return start
    for active, other in ((first, second), (second, first)):
        for z in roots(active):
            if z.meets((0, 1, -left)) and z.meets((0, -1, right)) and z.meets(other):
                return z
    return None


class Trace:
    """Piecewise linear excess in mJ per indicated kelvin."""
    def __init__(self, scan, start, rate):
        sign = {"endotherm-positive": 1, "exotherm-positive": -1}[scan["sign_convention"]]
        self.knots, self.density, self.area = [], [], []
        total = F(0)
        for row in scan["samples"]:
            seconds, power, baseline = map(F, row)
            t = start + seconds * rate / 60
            h = sign * (power - baseline) * 60 / rate
            if h < 0 or (self.knots and t <= self.knots[-1]):
                raise ValueError("Expected nonnegative excess on a strictly increasing heating scan")
            if self.knots:
                total += (t - self.knots[-1]) * (h + self.density[-1]) / 2
            self.knots.append(t)
            self.density.append(h)
            self.area.append(total)

    def prefix(self, edge, z):
        """Coefficients of the integral through edge - offset, on the piece containing z."""
        t = edge - z
        if not self.knots[0] <= t <= self.knots[-1]:
            raise ValueError("Corrected interval extends beyond the measured scan")
        i = min(bisect_right(self.knots, t) - 1, len(self.knots) - 2)
        y = self.density[i]
        a = (self.density[i+1] - y) / (2 * (self.knots[i+1] - self.knots[i]))
        d = edge - self.knots[i]
        return a, -y - 2*a*d, self.area[i] + d * (y + a*d)

    def band(self, start, end, z):
        return tuple(h - l for h, l in zip(self.prefix(end, z), self.prefix(start, z), strict=True))

    def heat(self, start, end, z):
        a, b, c = self.band(start, end, z)
        return (a*z + b)*z + c


def sweep(traces, start, end, offsets, onset=None, minima=None):
    """Return both marginal ranges and a common correction if one exists.

    Only a crossing of a knot by either edge can change a polynomial.
    Test each piece analytically, including the single-offset case.
    """
    lo, hi = offsets
    cuts = {lo, hi}
    for trace in traces:
        cuts.update(edge - knot for knot in trace.knots for edge in (start, end) if lo < edge - knot < hi)
    spans = pairwise(sorted(cuts)) if lo < hi else [(lo, hi)]
    ranges = [None, None]
    witness = None
    for left, right in spans:
        polys = [trace.band(start, end, (left + right) / 2) for trace in traces]
        for i, (a, b, c) in enumerate(polys):
            points = [left, right]
            if a and left < (vertex := -b / (2*a)) < right:
                points.append(vertex)
            values = [(a*z + b)*z + c for z in points]
            if ranges[i] is not None:
                values.extend(ranges[i])
            ranges[i] = min(values), max(values)
        if minima is not None and witness is None and onset <= right:
            margins = [(a, b, c - m) for (a, b, c), m in zip(polys, minima, strict=True)]
            witness = feasible(max(left, onset), right, *margins)
    return ranges, witness

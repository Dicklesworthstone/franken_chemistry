"""Exact half-step temperatures for an isolated second-heating step.

The first two and last two observations define the extrapolated lines. The
trace between the two inner anchors is linear between samples. Each indicated
power varies in a closed interval. A baseline anchor and a sample at the same
index are the same variable, including part way along an edge segment.
"""

from fractions import Fraction as F


class Ambiguous(ValueError):
    """At least one realization lacks a unique rising crossing."""


def residual(temperatures, i):
    """Coefficients of twice the sample minus both extrapolated baselines."""
    n = len(temperatures)
    t = temperatures[i]
    result = {i: F(2)}
    for j in (0, n - 2):
        w = (t - temperatures[j]) / (temperatures[j + 1] - temperatures[j])
        result[j] = result.get(j, 0) - (1 - w)
        result[j + 1] = result.get(j + 1, 0) - w
    return result


def endpoint(values, weight, upper):
    return values[1 if (weight > 0) == upper else 0]


def extreme(row, powers, upper):
    return sum(a * endpoint(powers[j], a, upper) for j, a in row.items())


def can_descend(left, right, powers):
    """Can one power vector have left >= 0 and right <= 0?

    Start at the smallest right residual. To raise the left to zero, spend
    the least increase on the right per unit gained on the left first.
    One continuous variable can finish the move. This is a two-row linear
    feasibility check over a box, with at most six distinct observations.
    """
    a = b = F(0)
    moves = []
    for j in left.keys() | right.keys():
        x, y = left.get(j, 0), right.get(j, 0)
        lo, hi = powers[j]
        if y < 0:
            lo, hi = hi, lo
        a += lo * x
        b += lo * y
        gain = (hi - lo) * x
        if gain > 0:
            moves.append((y * (hi - lo) / gain, gain))
    for price, gain in sorted(moves):
        if a >= 0 or b > 0:
            break
        take = min(-a, gain)
        a += take
        b += price * take
    return a >= 0 and b <= 0


def crossing(temperatures, powers, rows, ranges, upper):
    """The upper residual envelope reaches zero at the earliest temperature."""
    index = next(i for i, (low, high) in enumerate(ranges) if (high if upper else low) >= 0)
    left, right = rows[index - 1:index + 1]
    # Adding the anchor's two coefficients before taking bounds is crucial.
    # They can cancel at a point strictly between two sample temperatures.
    weights = {j: (left.get(j, 0), right.get(j, 0)) for j in left.keys() | right.keys()}
    splits = sorted({F(0), F(1)} | {a / (a - b) for a, b in weights.values() if a * b < 0})

    def at(u):
        return {j: a + u * (b - a) for j, (a, b) in weights.items()}

    before = extreme(left, powers, upper)
    for start, stop in zip(splits, splits[1:]):
        after = extreme(at(stop), powers, upper)
        if after >= 0:
            u = start - before * (stop - start) / (after - before)
            t = temperatures[index] + u * (temperatures[index + 1] - temperatures[index])
            coef = at(u)
            witness = [endpoint(pair, coef.get(j, 0), upper) for j, pair in enumerate(powers)]
            if sum(a * witness[j] for j, a in coef.items()) != 0:
                raise ArithmeticError("half-step witness does not meet both baselines")
            return t, witness
        before = after
    raise ArithmeticError("lost a bracketed half-step")


def half_step(temperatures, powers):
    """Return earliest and latest indicated temperatures with the realizing traces.

    The caller supplies increasing rational temperatures and signed power
    intervals, already oriented for an upward heat-capacity step.
    """
    if len(temperatures) != len(powers) or len(powers) < 4:
        raise ValueError("need two points for each baseline")
    if any(a >= b for a, b in zip(temperatures, temperatures[1:])) or any(a > b for a, b in powers):
        raise ValueError("unordered temperatures or reversed power bounds")
    rows = [residual(temperatures, i) for i in range(1, len(powers) - 1)]
    ranges = [(extreme(row, powers, False), extreme(row, powers, True)) for row in rows]
    # The lines must be strictly separated at both ends and hence throughout.
    if ranges[0][1] >= 0 or ranges[-1][0] <= 0:
        raise Ambiguous("the two extrapolated baselines can meet or reverse in the step window")
    for i in range(len(rows) - 1):
        if ranges[i][1] >= 0 >= ranges[i + 1][0] and can_descend(rows[i], rows[i + 1], powers):
            raise Ambiguous(f"the half-step can repeat or be flat between samples {i + 2} and {i + 3}")
    # Every trace now crosses once. Continuity on the connected input box
    # gives every intermediate root as well as the two extremizers.
    return tuple(crossing(temperatures, powers, rows, ranges, side) for side in (True, False))

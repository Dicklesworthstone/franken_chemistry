"""First reach of a measured height fraction under a stated speed limit.

No monotonicity or interpolation rule. The minimum and maximum extensions
at time t are the upper envelope of lower cones and lower envelope of upper
cones. A first hit also needs every *earlier* lower bound strictly below it.
"""
from fractions import Fraction as F
from itertools import pairwise


def tighten(readings, speed):
    """Propagate cones in both directions. The resulting knot bounds are sharp."""
    knots = list(readings)
    if knots[0][0] > 0:
        t, (_, hi) = knots[0]
        knots.insert(0, (F(0), (F(0), hi + t*speed)))
    for _ in range(2):
        knots.reverse()
        for i in range(1, len(knots)):
            a, (lo, hi) = knots[i-1]
            b, (left, right) = knots[i]
            step = abs(b-a)*speed
            lower, upper = max(left, lo-step), min(right, hi+step)
            if lower > upper:
                raise ValueError(f"Height intervals cannot connect at this speed between {min(a,b)} and {max(a,b)} s")
            knots[i] = b, (lower, upper)
    return knots


def spans(knots, target, speed):
    """All possible first hits through the last observation, including isolated instants."""
    low, high = target
    result = []
    if knots[0][1][1] >= low:
        # Already at or above the target at release is a first hit at zero.
        result.append((F(0), F(0), True, True))
    prior = F(0)
    for (a, (la, ua)), (b, (lb, ub)) in pairwise(knots):
        prior = max(prior, la)
        if prior >= high:
            break
        # t in (a,b]. Its possible heights [L(t), U(t)] must intersect
        # [low, high] above all prior lower bounds. The last inequality
        # is strict. Within each span L is convex, so knot checks suffice.
        # L = max(la - v(t-a), lb - v(b-t)), U = min(ua + v(t-a), ub + v(b-t)).
        left_closed = max(a+(low-ua)/speed, a+(la-high)/speed)
        left_open = max(a, a+(prior-ua)/speed)
        right_closed = min(b, b-(low-ub)/speed, b-(lb-high)/speed)
        right_open = b-(prior-ub)/speed
        x, y = max(left_closed, left_open), min(right_closed, right_open)
        include_x, include_y = x > left_open, y < right_open
        if x > y or (x == y and not (include_x and include_y)):
            continue
        if result and result[-1][1] == x and (result[-1][3] or include_x):
            x, _, include_x, _ = result.pop()
        result.append((x, y, include_x, include_y))
    return result


def assess(initial, readings, fraction, window, speed):
    knots = tighten(readings, speed)
    low, high = (fraction*h for h in initial)
    hits = spans(knots, (low, high), speed)
    can_miss = max(lo for _, (lo, _) in knots) < high
    start, end = window
    # Strict clearance. Even approaching a window boundary arbitrarily
    # closely does not certify a margin.
    if all(y < start or x > end for x, y, _, _ in hits):
        decision = "outside"
    elif not can_miss and hits[0][0] > start and hits[-1][1] < end:
        decision = "inside"
    else:
        decision = "unresolved"
    return dict(property="recovery_time_to_fraction", height_fraction=str(fraction),
                target_mm=[str(low), str(high)], through_s=str(knots[-1][0]),
                window_s=[str(start), str(end)], max_speed_mm_s=str(speed),
                possible_first_s=[dict(low=str(x), high=str(y), low_included=ix, high_included=iy)
                                  for x, y, ix, iy in hits],
                can_miss_during_record=can_miss, decision=decision,
                scope=("Conditional on continuous heights and the declared absolute speed bound since release. "
                       "Allows rebound. No extrapolation past the last reading or assumption of linear recovery."),
                next_action=("Measure more frequently around the time limits and check the speed bound independently."
                             if decision != "inside" else "Confirm the speed limit and repeat the unloading protocol."))


def text(s):
    """Keep exact short decimals readable and preserve other endpoints as fractions."""
    x = F(s)
    whole, rest = divmod(x.numerator, x.denominator)
    if not rest:
        return str(whole)
    part, tail = divmod(rest*10**12, x.denominator)
    return s if tail else f"{whole}.{part:012d}".rstrip("0")


def display(answer):
    def render(band):
        left, right = ("[" if band["low_included"] else "("), ("]" if band["high_included"] else ")")
        return f"{left}{text(band['low'])}, {text(band['high'])}{right}"
    possibilities = [render(row)+" s" for row in answer["possible_first_s"]]
    if answer["can_miss_during_record"]:
        possibilities.append("no hit during the record")
    a, b = map(text, answer["window_s"])
    print(f"First reach of {text(answer['height_fraction'])} of initial height at ≤ {text(answer['max_speed_mm_s'])} mm/s"
          f" · {' or '.join(possibilities)}")
    print(f"Recovery window {a} to {b} s · {answer['decision']}")
    print(answer["scope"], answer["next_action"], sep="\n")

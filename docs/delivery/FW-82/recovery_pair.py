"""Conditional differences between observed recovery series at one common imposed strain."""

from fractions import Fraction as F
from itertools import product


def envelope(lines):
    """Return the active (slope, intercept, start) pieces in increasing slope order."""
    hull = []
    # A steeper line replaces the last line permanently if it also dominates
    # where the last one first appeared. For identical slopes keep the highest.
    for slope, intercept in sorted(lines):
        if hull and slope == hull[-1][0]:
            hull.pop()
        while hull:
            m, b, start = hull[-1]
            cross = (b - intercept) / (slope - m)
            if start is None or cross > start:
                break
            hull.pop()
        hull.append((slope, intercept, cross if hull else None))
    return hull


def crossings(lines):
    """Yield (abscissa, value) at every bend of the upper envelope of affine functions."""
    for slope, intercept, x in envelope(lines)[1:]:
        yield x, slope*x + intercept


def paired(dry, humid, deflection):
    """A shared strain means that wet/dry initial and wet/dry stop ratios coincide."""
    def reference(series, name):
        return tuple(F(series["protocol"][f"{name}_{side}_mm"]) for side in ("min", "max"))

    hd, hw = reference(dry, "initial"), reference(humid, "initial")
    sd, sw = reference(dry, "stop"), reference(humid, "stop")
    lo, hi = max(hw[0]/hd[1], sw[0]/sd[1]), min(hw[1]/hd[0], sw[1]/sd[0])
    if lo > hi:
        return None

    def heights(r):
        # Express all limits in humid-coupon mm. These intervals are independent at fixed r.
        return (max(hw[0], r*hd[0]), min(hw[1], r*hd[1]),
                max(sw[0], r*sd[0]), min(sw[1], r*sd[1]))

    def denominators(r):
        h0, h1, s0, s1 = heights(r)
        return (h0-s1, h1-s0) if deflection else (h0, h1)

    # Humid minus dry set is (r * dry reading - humid reading) / denominator.
    # For each endpoint the quotient is linear-fractional between these knots.
    knots = {lo, hi}
    for left, right in ((hd, hw), (sd, sw)):
        knots.update(y/x for x, y in zip(left, right, strict=True) if lo <= y/x <= hi)
    corners = [(r, d) for r in sorted(knots) for d in denominators(r)]
    observations, lines = [], [(F(0), F(0))]
    for a, b in zip(dry["observations"], humid["observations"], strict=True):
        dry_mm = tuple(map(F, a["height_mm"]))
        wet_mm = tuple(map(F, b["height_mm"]))
        values = [100*(r*u-v)/d for (r, d), u, v in product(corners, dry_mm, wet_mm)]
        observations.append((a["recovery_s"], dry_mm, wet_mm, (min(values), max(values))))
        lines.extend(((dry_mm[0], -wet_mm[1]), (-dry_mm[1], wet_mm[0])))

    # At fixed r, choose closest readings independently at every time. Their
    # largest absolute separation is the upper envelope including zero. All of
    # them share one denominator, so choose its largest attainable value.
    def candidates():
        for r in knots:
            yield max(m*r+b for m, b in lines) / denominators(r)[1], r
        for r, difference in crossings(lines):
            if lo < r < hi:
                yield difference / denominators(r)[1], r

    gap, ratio = min(candidates())
    _, initial, stop, _ = heights(ratio)
    denominator = initial-stop if deflection else initial
    sample_rows = []
    for when, dry_mm, wet_mm, limits in observations:
        wet_reading = min(wet_mm[1], max(wet_mm[0], ratio*dry_mm[0]))
        dry_reading = min(dry_mm[1], max(dry_mm[0], wet_reading/ratio))
        difference = (ratio*dry_reading - wet_reading)/denominator
        sample_rows.append(dict(recovery_s=when, humid_minus_dry_pp=list(map(str, limits)),
                                example=dict(dry_mm=str(dry_reading), humid_mm=str(wet_reading),
                                             humid_minus_dry_pp=str(100*difference),
                                             at_maximum=abs(difference) == gap)))
    return dict(ratio_humid_over_dry=[str(lo), str(hi)], observations=sample_rows,
                minimum_max_abs_difference_pp=str(100*gap), can_agree_at_all_samples=gap == 0,
                example=dict(humid_initial_mm=str(initial), dry_initial_mm=str(initial/ratio),
                             humid_stop_mm=str(stop), dry_stop_mm=str(stop/ratio),
                             strain_fraction=str(1-stop/initial), ratio_humid_over_dry=str(ratio)))

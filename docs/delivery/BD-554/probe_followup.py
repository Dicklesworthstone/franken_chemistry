"""Which extra paired readings can settle the sign under continuous contact resistance?"""
from fractions import Fraction
from itertools import combinations, product
from pathlib import Path
import runpy

offsets = runpy.run_path(str(Path(__file__).with_name("probe_offsets.py")))
key_json = offsets["_key"]
SIDES = ("candidate", "uniform")


def value(line, t):
    return line[0] + t * (line[1] - line[0])


def difference(first, second):
    return first[0] - second[0], first[1] - second[1]


def cut(points, a, b, c):
    """Intersect a convex polygon, segment or singleton with a*x + b*y <= c."""
    if not points:
        return []
    out = []
    p, q = points[-1]
    old = a*p + b*q - c
    for x, y in points:
        new = a*x + b*y - c
        if old < 0 < new or new < 0 < old:
            t = Fraction(old, old-new)
            out.append((p + t*(x-p), q + t*(y-q)))
        if new <= 0:
            out.append((x, y))
        p, q, old = x, y, new
    return list(dict.fromkeys(out))


def band(points, left, right, radius):
    """Keep |left(x) - right(y)| <= radius on the two resistance segments."""
    a, b = left[1] - left[0], right[0] - right[1]
    d = left[0] - right[0]
    if not a and not b:
        return points if abs(d) <= radius else []
    return cut(cut(points, a, b, radius-d), -a, -b, radius+d)


class History:
    """Affine predictions and offset limits for one already fitted resistance segment."""

    def __init__(self, model, span, keys, observed, units, bound, noise):
        self.fit, i, j, self.lo, self.hi = span
        self.cases = i, j
        self.heat = [(g[i], g[j]) for g in model.gains]
        gains = [value(h, t) for h in self.heat for t in (self.lo, self.hi)]
        self.low, self.high = min(gains), max(gains)
        self.signs = {g > 0 for g in gains}
        columns = model.grids[self.fit][1]
        self.temperature, self.offset = {}, {}
        for key in [*observed, *keys]:
            for side in (0, 1):
                a, b = units[columns[key][i][side]], units[columns[key][j][side]]
                self.temperature[key, side] = a, b
                limits = self.offset.setdefault((key[1], side), [((0, 0), bound)])
                if key in observed:
                    r = units[observed[key][side]]
                    limits.append(((r-a, r-b), noise))

        # At a fixed fraction every future measurement lies in all of its
        # bands. Ranges over the endpoints give a cheap disjointness test.
        self.bands, self.ranges = {}, {}
        for key, side in product(keys, (0, 1)):
            a, b = self.temperature[key, side]
            bands = [((a+p, b+q), r+noise) for (p, q), r in self.offset[key[1], side]]
            self.bands[key, side] = bands
            ends = [(value(line, self.lo), value(line, self.hi), r) for line, r in bands]
            self.ranges[key, side] = (max(min(x, y)-r for x, y, r in ends),
                                      min(max(x, y)+r for x, y, r in ends))

    def fixed(self, keys, t):
        """One point in the format of the existing discrete separation test."""
        trace = {k: tuple(value(self.temperature[k, s], t) for s in (0, 1)) for k in keys}
        bounds = {}
        for sensor, constraints in self.offset.items():
            centres = [(value(line, t), r) for line, r in constraints]
            bounds[sensor] = max(x-r for x, r in centres), min(x+r for x, r in centres)
        return self.fit, trace, bounds


def overlap(left, right, keys, noise):
    """Project shared observations onto the two interpolation fractions.

    For a single instrument, offsets a and b lie in intervals fixed by the
    earlier readings. Each new shared reading needs b-a in X-Y ± 2*noise.
    These intervals and the original difference interval have a common
    point iff they intersect pairwise. The first loop compares each new
    demand with the earlier data, the second compares new demands to one
    another. Each article and channel has its own pair of offsets.
    """
    for k in keys:
        for side in (0, 1):
            a, b = left.ranges[k, side]
            c, d = right.ranges[k, side]
            if a > d or c > b:
                return []
    points = [(left.lo, right.lo), (left.hi, right.lo), (left.hi, right.hi), (left.lo, right.hi)]
    for k, side in product(keys, (0, 1)):
        for (x, r), (y, s) in product(left.bands[k, side], right.bands[k, side]):
            points = band(points, x, y, r+s)
            if not points:
                return []
    for k, j in combinations(keys, 2):
        if k[1] == j[1]:
            for side in (0, 1):
                x = difference(left.temperature[k, side], left.temperature[j, side])
                y = difference(right.temperature[k, side], right.temperature[j, side])
                points = band(points, x, y, 4*noise)
                if not points:
                    return []
    return points


def opposite(left, right, points):
    """Keep heat <= 0 on one history. The other heat peaks at a remaining vertex."""
    for loss, win, axis in ((left, right, 0), (right, left, 1)):
        if False not in loss.signs or True not in win.signs:
            continue
        for a, b in loss.heat:
            slopes = (b-a, 0) if axis == 0 else (0, b-a)
            for point in cut(points, *slopes, -a):
                if any(value(h, point[1-axis]) > 0 for h in win.heat):
                    return point
    return None


def search(groups, keys, noise):
    """An ambiguous accepted record always has a cross-grid opposing pair.

    Even if both signs occur on just one fitting grid, an accepted record
    also fits the other grid. Its heat opposes one of those two signs.
    Keep a compatible pair as well, to avoid certifying an impossible test.
    """
    example = None
    for left, right in product(*groups):
        same = len(left.signs) == 1 and left.signs == right.signs
        if same and example is not None:
            continue
        points = overlap(left, right, keys, noise)
        if not points:
            continue
        if not same:
            point = opposite(left, right, points)
            if point is not None:
                return (left, right, *point), None
        if example is None:
            example = left, right, *points[0]
    return None, example


def witness(model, match, keys, scale, noise):
    """Choose a single offset for each sensor and shared readings for both fits."""
    left, right, x, y = match
    _, a, u = left.fixed(keys, x)
    _, b, v = right.fixed(keys, y)
    shifts = [{}, {}]
    for sensor, (l0, h0) in u.items():
        channel, side = sensor
        l1, h1 = v[sensor]
        lo, hi = l1-h0, h1-l0
        for k in keys:
            if k[1] == channel:
                d = a[k][side] - b[k][side]
                lo, hi = max(lo, d-2*noise), min(hi, d+2*noise)
        if lo > hi:
            raise ValueError("inconsistent difference of sensor offsets")
        diff = Fraction(lo+hi, 2)
        first = Fraction(max(l0, l1-diff) + min(h0, h1-diff), 2)
        shifts[0][sensor], shifts[1][sensor] = first, first+diff
    common = []
    for k in keys:
        row = key_json(k)
        for side, label in enumerate(SIDES):
            i = k[1], side
            row[label+"_K"] = str((a[k][side]+shifts[0][i]+b[k][side]+shifts[1][i])/(2*scale))
        common.append(row)
    fits = []
    for h, t, bias in ((left, x, shifts[0]), (right, y, shifts[1])):
        mixing, freeze, interface = model.identities[h.cases[0]]
        fits.append({"fit_grid": h.fit, "cases": list(h.cases), "fraction": str(t),
                     "mixing": mixing, "freeze_s": freeze, "interface_m2K_W": interface,
                     "face_resistance_m2K_W": str(model.resistance(*h.cases, t)),
                     "offset_K": {f"{c}.{SIDES[s]}": str(bias[c, s]/scale) for c, s in sorted(bias)},
                     "gain_J_m2_by_grid": [str(value(line, t)) for line in h.heat]})
    return {"additional_pairs": common, "histories": fits}


def wider(histories, keys, noise, limit, *, cross=False, first=False):
    """Maximize a directed gain gap, looking at both orders of every pair.

    A difference of two affine predictions is affine. The maximum of all
    such differences occurs at a vertex of the common-observation polygon.
    Ignore a pair if even its independently attainable ends cannot improve
    the current record.
    """
    high = sorted(histories, key=lambda h: h.high, reverse=True)
    low = sorted(histories, key=lambda h: h.low)
    best = None
    for a in high:
        if a.high-low[0].low <= limit:
            break
        for b in low:
            if a.high-b.low <= limit:
                break
            if cross and a.fit == b.fit:
                continue
            for x, y in overlap(a, b, keys, noise):
                gap = max(value(h, x) for h in a.heat) - min(value(h, y) for h in b.heat)
                if gap > limit:
                    limit = gap
                    best = (a, b, x, y) if a.fit <= b.fit else (b, a, y, x)
                    if first:
                        return limit, best
    return limit, best


def separators(match, keys, noise):
    a, b, x, y = match
    return offsets["_constraints"](a.fixed(keys, x), b.fixed(keys, y), keys, 2*noise)[0]


def remaining(masks, ways):
    """Every useful schedule must separate this particular pair of histories."""
    if any((masks[0] & way) == way for way in ways):
        raise ValueError("inconsistent pair separation")
    return [m for m in masks if any((m & way) == way for way in ways)]


def spread(model, groups, keys, scale, noise, match):
    """How far apart could answers still be after all eligible readings?

    Any two histories inside an accepted fit share the same record. Two
    histories fitting different grids already suffice to accept a record.
    Two from one grid need a third fit, so including them can overestimate
    the maximum. Report a real two-grid example separately.
    """
    all_fits = groups[0] + groups[1]
    current = max(h.high for h in all_fits) - min(h.low for h in all_fits)
    _, widest = wider(all_fits, keys, noise, 0, cross=True)
    proof = widest or match
    a, b, x, y = proof
    gains = [value(line, t) for h, t in ((a, x), (b, y)) for line in h.heat]
    attained = max(gains)-min(gains)
    ceiling, _ = wider(all_fits, keys, noise, attained)

    # A full-schedule ambiguity proves that every subset admits at least
    # one record. A subset matches the ceiling iff no pair exceeds it.
    pending = sorted(range(1 << len(keys)), key=int.bit_count)
    while pending:
        chosen = [k for i, k in enumerate(keys) if pending[0] & (1 << i)]
        _, larger = wider(all_fits, chosen, noise, ceiling, first=True)
        if larger is None:
            return {"samples": list(map(key_json, chosen)),
                    "current_J_m2": float(current), "ceiling_J_m2": float(ceiling),
                    "attained_J_m2": float(attained),
                    "exact_J_m2": {"current": str(current), "ceiling": str(ceiling), "attained": str(attained)},
                    "example": witness(model, proof, keys, scale, noise),
                    "scope": "Fewest extra pairs preserving the full schedule ceiling on remaining heat span. "
                             "It includes pairs on one fitting grid. The example fits both grids at all eligible times "
                             "and leaves at least the stated attained span."}
        pending = remaining(pending, separators(larger, keys, noise))
    raise ValueError("the full schedule must attain its own bound")


def plan(model, samples, offset, mode, *, face=None):
    """Find the shortest conditional schedule. Count paired readings, then prefer earlier completion."""
    check = offsets["_require"]
    check(mode in ("future", "archive"), "choose future or archive pairs")
    spans = model.fit(samples, offset)
    if face is not None:
        spans = model.constrain(spans, face)
    common, seen, scale, units = offsets["_prepare"](model.grids, model.error, offset, samples)
    # The published protocol has eight pairs, in use, contact/rest, then time order.
    check(len(common) <= 8 and all(k[0] in (1, 2) and k[1] in ("probe_center", "rest_face") for k in common),
          "plan only the first two uses of the eight-pair protocol")
    keys = [k for k in common if k not in seen and (mode == "archive" or k > max(seen))]
    result = {"mode": mode, "eligible": list(map(key_json, keys)),
              "scope": "Estimated linear interpolation. A sign requires a fit on both grids. "
                       "It can be positive or nonpositive. Check both third-contact heats independently."}
    low, high = model.limits(spans)
    if low[0] > 0 or high[0] <= 0:
        return dict(result, status="resolved", samples=[], last_use="positive" if low[0] > 0 else "nonpositive")
    bound, noise = units[offset], units[model.error]-units[offset]
    groups = [[], []]
    for span in spans:
        groups[span[0]].append(History(model, span, keys, seen, units, bound, noise))

    # A concrete indistinguishable pair excludes every schedule that fails
    # to separate that pair. Reuse the point planner only for these exact
    # witnesses. Every surviving candidate still faces the continuous test.
    pending = sorted(range(1 << len(keys)), key=int.bit_count)
    while pending:
        mask = pending[0]
        chosen = [k for i, k in enumerate(keys) if mask & (1 << i)]
        match, example = search(groups, chosen, noise)
        if match is None:
            if example is not None:
                return dict(result, status="separating", samples=list(map(key_json, chosen)),
                            example=witness(model, example, chosen, scale, noise))
            # No shared readings fit both grids. Adding pairs cannot fix that.
            pending = [m for m in pending if (m & mask) != mask]
            continue
        ways = separators(match, keys, noise)
        if not ways:
            return dict(result, status="ambiguous", witness=witness(model, match, keys, scale, noise),
                        heat_span=spread(model, groups, keys, scale, noise, match),
                        next="The two histories can give the same readings at every eligible time. "
                             "Measure both third-contact heats or constrain the interface independently.")
        pending = remaining(pending, ways)
    return dict(result, refusal="FCHEM-RUNG-OUT-OF-DOMAIN",
                reason="No schedule both admits a common record on both grids and separates signs.",
                repair="Check the temperature predictions on both grids and measure both third-contact heats.")

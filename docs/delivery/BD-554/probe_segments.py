"""Project paired temperatures onto a continuous, piecewise-linear contact resistance model."""
from copy import deepcopy
from fractions import Fraction
from itertools import pairwise
from math import isfinite
from pathlib import Path
import runpy

offsets = runpy.run_path(str(Path(__file__).with_name("probe_offsets.py")))
check, NoFit = offsets["_require"], offsets["NoFit"]
UNIT_INTERVAL = Fraction(0), Fraction(1)


def identity(run, case):
    """All nuisance choices must stay fixed as the contact resistance varies."""
    i = case["uniform_index"]
    check(type(i) is int and 0 <= i < len(run["uniform"]), "invalid uniform control")
    control = run["uniform"][i]
    return control["mixing"], control["freeze_s"], case["interface_m2K_W"]


def clip(interval, a, b, bound):
    """Intersect with |(1-t)*a + t*b| <= bound. Inputs are integer temperature differences."""
    # Negation preserves the absolute value and makes the slope nonnegative.
    # On [0, 1] only an endpoint outside the band can impose a new cut.
    if a > b:
        a, b = -a, -b
    if a > bound or b < -bound:
        return None
    if a >= -bound and b <= bound:
        return interval
    lo, hi = interval
    if a < -bound:
        lo = max(lo, Fraction(-bound - a, b - a))
    if b > bound:
        hi = min(hi, Fraction(bound - a, b - a))
    return (lo, hi) if lo <= hi else None


def feasible(columns, i, j, readings, units, error, noise):
    # A sensor needs one offset in [-B, B] and in every [reading-model ± noise].
    # Intervals on the line have a common point iff they intersect pairwise.
    # The first comparison uses B+noise, the others use twice the noise.
    interval = UNIT_INTERVAL
    previous = {}
    for k, pair in readings.items():
        for side, reading in enumerate(pair):
            a = units[reading] - units[columns[k][i][side]]
            b = units[reading] - units[columns[k][j][side]]
            interval = clip(interval, a, b, error)
            if interval is None:
                return None
            # With zero offset, the individual bands already imply every
            # pairwise bound by the triangle inequality.
            if noise == error:
                continue
            earlier = previous.setdefault((k[1], side), [])
            for x, y in earlier:
                interval = clip(interval, a-x, b-y, 2*noise)
                if interval is None:
                    return None
            earlier.append((a, b))
    return interval


def lerp(a, b, t):
    if not t:
        return a
    if t == 1:
        return b
    return a + t*(b-a)


def outcome(low, high):
    return {"gain_range_J_m2": [float(low), float(high)],
            "last_use": "positive" if low > 0 else "nonpositive" if high <= 0 else "ambiguous"}


def missing(reason):
    return {"refusal": "FCHEM-RUNG-OUT-OF-DOMAIN", "reason": reason,
            "repair": "Check the contact resistance under load and measure both third-contact heats."}


class Segments:
    """Adjacent cases for one article and protocol, already aligned on both grids."""
    NoFit = NoFit

    def __init__(self, run, grids):
        self.error = run["study"]["error_K"]
        self.grids = grids
        cases = run["cases"]
        check(len(grids) == 2 and all(len(g) == len(cases) for g, _ in grids), "align both contact grids")
        knots = run["study"]["face_grid_m2K_W"]
        check(len(knots) >= 2 and len(set(knots)) == len(knots)
              and all(type(r) in (float, int) and isfinite(r) and r >= 0 for r in knots),
              "need distinct nonnegative contact resistances")
        groups = {}
        self.faces, self.identities = [], []
        for i, case in enumerate(cases):
            key = identity(run, case)
            r = case["face_resistance_m2K_W"]
            group = groups.setdefault(key, {})
            check(r in knots and r not in group, "duplicate or unexpected contact resistance in a series")
            group[r] = i
            self.faces.append(Fraction(str(r)))
            self.identities.append(key)
        self.pairs = []
        for group in groups.values():
            check(group.keys() == set(knots), "missing contact resistance in a series")
            ids = [group[r] for r in sorted(knots)]
            self.pairs.extend(pairwise(ids))
        self.gains = [[Fraction(str(x)) for x in g] for g, _ in grids]

    def fit(self, samples, offset):
        check(samples is not None, "supply paired observations to constrain resistance")
        _, readings, _, units = offsets["_prepare"](self.grids, self.error, offset, samples)
        return self._spans(readings, units, offset)

    def _spans(self, readings, units, offset, candidates=None):
        error, noise = units[self.error], units[self.error] - units[offset]
        spans = []
        for grid, (_, columns) in enumerate(self.grids):
            before = len(spans)
            pairs = self.pairs if candidates is None else candidates[grid]
            for i, j in pairs:
                interval = feasible(columns, i, j, readings, units, error, noise)
                if interval is not None:
                    spans.append((grid, i, j, *interval))
            if len(spans) == before:
                raise NoFit(f"no single interpolated history fits the paired readings on grid {grid}")
        return spans

    def _candidates(self, columns, keys, units):
        """Screen all fine observations against the endpoint ranges on one fitting grid."""
        # A linear temperature stays between its endpoints. Sweep the closed
        # bands in integer temperature units, with one bit per segment. This
        # only rejects impossible fits. feasible() still has to find a single
        # fraction and compatible offsets for all the readings together.
        error = units[self.error]
        masks = [(1 << len(self.pairs)) - 1] * len(self.faces)
        fine = self.grids[1][1]
        for key in keys:
            for side in (0, 1):
                predicted = [units[p[side]] for p in columns[key]]
                readings = [units[p[side]] for p in fine[key]]
                changes = dict.fromkeys(readings, 0)
                for n, (i, j) in enumerate(self.pairs):
                    a, b = predicted[i], predicted[j]
                    lo, after = min(a, b) - error, max(a, b) + error + 1
                    changes[lo] = changes.get(lo, 0) | (1 << n)
                    changes[after] = changes.get(after, 0) | (1 << n)
                active = 0
                for t in sorted(changes):
                    active ^= changes[t]
                    changes[t] = active
                for i, reading in enumerate(readings):
                    masks[i] &= changes[reading]
        return [[pair for n, pair in enumerate(self.pairs) if mask & (1 << n)] for mask in masks]

    def centres(self, keys, offset):
        """Replay one schedule on every fine-grid case. Scale the common inputs just once."""
        common, _, _, units = offsets["_prepare"](self.grids, self.error, offset, None)
        check(keys and len(set(keys)) == len(keys) and set(keys) <= set(common),
              "use distinct readings available on both grids")
        fine = self.grids[1][1]
        candidates = [self._candidates(columns, keys, units) for _, columns in self.grids]
        rows = []
        # Different physical cases can give identical paired readings. The fit
        # depends only on those readings for this one schedule and offset.
        seen = {}
        for index in range(len(self.faces)):
            signature = tuple(tuple(fine[k][index]) for k in keys)
            if signature in seen:
                row = deepcopy(rows[seen[signature]])
                row["index"] = index
                rows.append(row)
                continue
            seen[signature] = index
            try:
                spans = self._spans(dict(zip(keys, signature, strict=True)), units, offset,
                                    [grid[index] for grid in candidates])
            except NoFit as exc:
                # A sampled fit is also a segment fit at an endpoint.
                rows.append({"index": index, "points": missing(str(exc)), "between": missing(str(exc))})
                continue
            # A shared end can appear in two segments on both grids. Evaluate
            # each knot once, and both heat predictions at every interior cut.
            # Only the individual fit needs the witness coordinates in limits().
            knots = [set(), set()]
            cuts = []
            for grid, i, j, lo, hi in spans:
                if lo == 0:
                    knots[grid].add(i)
                elif lo != 1:
                    cuts.append((i, j, lo))
                if hi == 1:
                    knots[grid].add(j)
                elif hi != lo:
                    cuts.append((i, j, hi))
            gains = [g[i] for i in knots[0] | knots[1] for g in self.gains]
            if all(knots):
                gains = [min(gains), max(gains)]
                points = outcome(*gains)
            else:
                points = missing(f"no sampled fit on grid {knots.index(set())}")
            gains.extend(lerp(g[i], g[j], t) for i, j, t in cuts for g in self.gains)
            rows.append({"index": index, "points": points, "between": outcome(min(gains), max(gains))})
        return rows

    def limits(self, spans):
        # Each heat is affine. Its extrema are attained at feasible endpoints.
        # If either temperature grid fits, retain both heat predictions at that same t.
        outcomes = [(lerp(g[i], g[j], t), fit, grid, i, j, t)
                    for fit, i, j, lo, hi in spans for grid, g in enumerate(self.gains) for t in (lo, hi)]
        return min(outcomes), max(outcomes)

    def resistance(self, i, j, t):
        return lerp(self.faces[i], self.faces[j], t)

    def constrain(self, spans, face):
        """Intersect complete histories with one closed interval for the layered face."""
        left, right = face
        check(isinstance(left, Fraction) and isinstance(right, Fraction)
              and min(self.faces) <= left <= right <= max(self.faces),
              "keep the ordered layered face range inside the simulated resistances")
        keep = []
        for fit, i, j, lo, hi in spans:
            # The same t selects resistance, all temperatures and both heat predictions.
            start, width = self.faces[i], self.faces[j] - self.faces[i]
            lo = max(lo, (left - start) / width)
            hi = min(hi, (right - start) / width)
            if lo <= hi:
                keep.append((fit, i, j, lo, hi))
        for grid in range(len(self.grids)):
            if not any(row[0] == grid for row in keep):
                raise NoFit(f"no history on grid {grid} fits both the readings and layered face range")
        return keep

    def opposing_point(self, spans, decision):
        """Pick an interior solve in the widest contrary interval, preferring a single grid."""
        check(decision in ("positive", "nonpositive"), "need a definite sampled sign")
        choices = []
        for fit, i, j, left, right in spans:
            for grid, g in enumerate(self.gains):
                a, b = left, right
                if g[i] != g[j]:
                    zero = -g[i]/(g[j]-g[i])
                    if (g[j] > g[i]) == (decision == "nonpositive"):
                        a = max(a, zero)
                    else:
                        b = min(b, zero)
                if a > b:
                    continue
                t = (a+b)/2
                prediction = lerp(g[i], g[j], t)
                if (prediction > 0) == (decision == "positive"):
                    continue
                lo, hi = self.resistance(i, j, a), self.resistance(i, j, b)
                r = float(self.resistance(i, j, t))
                # Rounding a very narrow interval to a float can land outside
                # it, on a knot or on the nonpositive side of an open zero.
                actual = Fraction(str(r))
                at = (actual-self.faces[i])/(self.faces[j]-self.faces[i])
                if not (0 < at < 1 and a <= at <= b):
                    continue
                gain = lerp(g[i], g[j], at)
                if (gain > 0) != (decision == "positive"):
                    choices.append((fit != grid, lo-hi, i, j, fit, grid, r, gain))
        if not choices:
            return None
        _, _, i, j, fit, grid, r, gain = min(choices)
        mixing, freeze, join = self.identities[i]
        return {"cases": [i, j], "fit_grid": fit, "gain_grid": grid, "face_resistance_m2K_W": r,
                "gain_J_m2": float(gain), "mixing": mixing, "freeze_s": freeze, "interface_m2K_W": join}

    def witness(self, outcome, samples, offset):
        gain, fit, grid, i, j, t = outcome
        _, readings, scale, units = offsets["_prepare"](self.grids, self.error, offset, samples)
        bound, noise = units[offset], units[self.error]-units[offset]
        columns = self.grids[fit][1]
        ranges = {}
        for k, pair in readings.items():
            for side, label in enumerate(("candidate", "uniform")):
                sensor = f"{k[1]}.{label}"
                lo, hi = ranges.get(sensor, (-bound, bound))
                a, b = (units[columns[k][index][side]] for index in (i, j))
                delta = units[pair[side]] - lerp(a, b, t)
                ranges[sensor] = max(lo, delta-noise), min(hi, delta+noise)
        check(all(lo <= hi for lo, hi in ranges.values()), "inconsistent calibration witness")
        return {"gain_J_m2": float(gain), "gain_grid": grid, "fit_grid": fit,
                "cases": [i, j], "fraction": str(t), "face_resistance_m2K_W": float(self.resistance(i, j, t)),
                "offset_K": {name: [float(x/scale) for x in span] for name, span in ranges.items()}}

    def by_interface(self, spans):
        """Which answers would remain if the buried join were known? Never blend join options."""
        results = []
        for join in sorted({item[2] for item in self.identities}):
            group = [s for s in spans if self.identities[s[1]][2] == join]
            matches = [sum(s[0] == grid for s in group) for grid in range(len(self.grids))]
            if all(matches):
                low, high = self.limits(group)
                choice = outcome(low[0], high[0])
                choice["exact_J_m2"] = [str(low[0]), str(high[0])]
            else:
                choice = missing("this buried interface lacks a complete fit on both grids")
            results.append({"interface_m2K_W": join, "matches": matches, **choice})
        return results

    def describe(self, samples, offset, *, face=None):
        spans = self.fit(samples, offset)
        if face is not None:
            spans = self.constrain(spans, face)
        low, high = self.limits(spans)
        intervals = []
        for fit, i, j, lo, hi in spans:
            mixing, freeze, join = self.identities[i]
            intervals.append({"fit_grid": fit, "cases": [i, j], "fraction": [str(lo), str(hi)],
                              "mixing": mixing, "freeze_s": freeze, "interface_m2K_W": join,
                              "face_resistance_m2K_W": [float(self.resistance(i, j, t)) for t in (lo, hi)],
                              "gain_at_ends_J_m2_by_grid": [
                                  [float(lerp(g[i], g[j], t)) for t in (lo, hi)] for g in self.gains]})
        result = {"scope": "Estimated linear interpolation of simulated temperatures and heat between adjacent "
                           "contact resistances. No allowance for interpolation error or physical validation.",
                  "fixed_offset_K": offset, "intervals": intervals,
                  "last_use": "positive" if low[0] > 0 else "nonpositive" if high[0] <= 0 else "ambiguous",
                  "minimum": self.witness(low, samples, offset), "maximum": self.witness(high, samples, offset)}
        if face is not None:
            # Grouping is explanatory only. A join fitting just one grid can
            # still contribute to the unconditional limits across all joins.
            result["by_interface"] = self.by_interface(spans)
            result["exact_J_m2"] = [str(low[0]), str(high[0])]
        return result

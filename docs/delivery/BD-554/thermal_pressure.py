"""Test transfer assumptions on observed pressure series without fitting a forecast."""
from collections import defaultdict, deque
from decimal import localcontext
from fractions import Fraction
from itertools import combinations, product
from typing import NamedTuple

import thermal_equilibrium as eq
from thermal_estimates import bounded, check, report


FIX = ("Supply one reading per measured condition with an ordered temperature interval in K, "
       "pressure in Pa and a binary liquid mole fraction. Include matching pure melting intervals "
       "at every pressure for the component test.")


class Reading(NamedTuple):
    pair: tuple
    x: Fraction
    pressure: float
    low: Fraction
    high: Fraction


def conditions(row, fields):
    check(isinstance(row, dict) and row.keys() == fields and bounded(row["pressure_Pa"], 1e-9, 1e12),
          "invalid pressure observation", FIX)
    ts = row["temperature_K"]
    check(isinstance(ts, list) and len(ts) == 2 and all(bounded(t, 1e-6, 1e6) for t in ts)
          and ts[0] <= ts[1], "invalid temperature interval", FIX)
    return row["pressure_Pa"], Fraction(ts[0]), Fraction(ts[1])


def composition(row):
    pair, x = row["pair"], row["x_first"]
    check(isinstance(pair, list) and len(pair) == 2 and all(eq.identifier(k) for k in pair)
          and pair[0] != pair[1] and bounded(x, 0, 1) and 0 < x < 1,
          "expected two different species and an interior composition", FIX)
    # Interpret the shortest round-trip decimal as the nominal composition.
    # This makes (A,B,0.2) the same trace as (B,A,0.8) without binning neighbours.
    return tuple(pair), Fraction(str(x))


def trace_key(pair, x):
    a, b = pair
    return (a, b, x) if a < b else (b, a, 1-x)


def series(observations):
    check(isinstance(observations, list) and 1 <= len(observations) <= 512, "invalid pressure series", FIX)
    rows = []
    for row in observations:
        p, low, high = conditions(row, {"pressure_Pa", "temperature_K", "pair", "x_first"})
        rows.append(Reading(*composition(row), p, low, high))
    pressures = sorted({r.pressure for r in rows})
    check(len(pressures) <= 32, "too many pressure levels", "Check up to 32 distinct pressures per series.")
    return rows, pressures


def linear_shift(caps):
    """Intersect inequalities on a common slope, retaining the binding rows."""
    lower = upper = None
    for (p, q), (limit, i, j) in caps.items():
        if p == q:
            if limit < 0:
                return dict(excluded=True, slope_K_MPa=None, binding_rows=[i, j])
            continue
        bound = limit*1_000_000/(Fraction(q)-Fraction(p)), i, j
        if p < q:
            upper = min(upper, bound) if upper else bound
        else:
            lower = max(lower, bound) if lower else bound
    if lower is None:  # no repeated composition at two pressures
        return dict(excluded=False, slope_K_MPa=None, binding_rows=[])
    excluded = lower[0] > upper[0]
    slopes = None if excluded else [eq.outward(lower[0], True), eq.outward(upper[0], False)]
    return dict(excluded=excluded, slope_K_MPa=slopes, binding_rows=sorted(set(lower[1:]+upper[1:])))


def network(rows):
    traces = defaultdict(list)
    for i, row in enumerate(rows):
        traces[trace_key(row.pair, row.x)].append(i)
    # Eliminate each intercept. A directed edge p -> q means
    # shift(q)-shift(p) <= high(q)-low(p), with the same trace on both ends.
    caps = {}
    for ids in traces.values():
        for i in ids:
            for j in ids:
                edge = rows[i].pressure, rows[j].pressure
                limit = rows[j].high-rows[i].low
                if edge not in caps or limit < caps[edge][0]:
                    caps[edge] = limit, i, j
    return traces, caps


def walks(pressures, caps):
    """Cheapest walk of each length from each start, including the source rows."""
    for start in pressures:
        paths = {start: (Fraction(0), ())}
        for length in range(1, len(pressures)+1):
            nxt = {}
            for (p, q), (w, i, j) in caps.items():
                if p in paths:
                    cost, path = paths[p]
                    if q not in nxt or cost+w < nxt[q][0]:
                        nxt[q] = cost+w, (*path, i, j)
            paths = nxt
            yield start, length, paths


def common_shift(rows, pressures):
    """Minimum uniform interval expansion for T(trace,p) = intercept(trace) + shift(p)."""
    traces, caps = network(rows)
    # A feasible set of potentials exists iff all cycles are nonnegative.
    # Widening each reading by e adds 2e per edge. A minimum-mean cycle
    # can be simple, so at most the number of pressures steps suffice.
    extra, witness = Fraction(0), ()
    for start, length, paths in walks(pressures, caps):
        if start in paths and -paths[start][0] > 2*length*extra:
            extra, witness = -paths[start][0]/(2*length), paths[start][1]
    return dict(excluded=extra > 0, minimum_extra_K=[eq.outward(extra, True), eq.outward(extra, False)],
                linear=linear_shift(caps),
                conflicting_rows=sorted(set(witness)), traces=len(traces),
                repeated_traces=sum(len({rows[i].pressure for i in indices}) > 1 for indices in traces.values()))


def query(target):
    check(isinstance(target, dict) and target.keys() == {"pair", "x_first", "pressure_Pa"}
          and bounded(target["pressure_Pa"], 1e-9, 1e12), "invalid pressure target",
          "Give only pair, x_first and pressure_Pa for the missing measurement.")
    return trace_key(*composition(target)), target["pressure_Pa"]


def pressure_interval(observations, target):
    """Project the common-shift inequalities onto one absent composition/pressure cell."""
    key, q = query(target)
    rows, pressures = series(observations)
    traces, caps = network(rows)
    check(key in traces, "unmeasured composition", "Measure this composition at a shared reference pressure.")
    check(q in pressures, "unmeasured pressure", "Measure a reference composition at the target pressure.")
    check(all(rows[i].pressure != q for i in traces[key]), "target already observed",
          "Choose an unmeasured condition or use pressure_consistency to check the measurements.")

    # d(p,q) is the tight upper bound on shift(q)-shift(p). With no
    # negative cycles, shortest paths are simple. The potentials d(q,p)
    # and -d(p,q) on the connected component attain the lower and upper
    # limits respectively, with shift(q)=0. Keep the original bands fixed.
    forward, reverse = {}, {}
    for start, _, paths in walks(pressures, caps):
        check(start not in paths or paths[start][0] >= 0, "inconsistent common pressure shift",
              "Use pressure_consistency to locate the conflict and remeasure the implicated conditions.")
        if start == q:
            for end, candidate in paths.items():
                if end not in forward or candidate[0] < forward[end][0]:
                    forward[end] = candidate
        if q in paths and (start not in reverse or paths[q][0] < reverse[start][0]):
            reverse[start] = paths[q]

    lower, upper = [], []
    for i in traces[key]:
        p = rows[i].pressure
        if p in forward:
            lower.append((rows[i].low-forward[p][0], (i, *forward[p][1])))
            upper.append((rows[i].high+reverse[p][0], (i, *reverse[p][1])))
    check(lower, "disconnected pressures", "Measure a reference composition at both pressures.")
    lo, hi = max(lower), min(upper)
    check(lo[0] > 0, "nonpositive temperature bound", "Measure the missing temperature directly.")
    return report(temperature_K=[eq.outward(lo[0], True), eq.outward(hi[0], False)],
                  binding_rows=[sorted(set(end[1])) for end in (lo, hi)],
                  basis="Common additive pressure shift, exact nominal conditions and simultaneous observed "
                        "temperature bands. Zero-based support rows for each endpoint. No extrapolation, "
                        "confidence level or independent validation.")


def pure_series(pure):
    check(isinstance(pure, list) and 1 <= len(pure) <= 1024, "invalid pure melting series", FIX)
    melting = defaultdict(dict)
    for item in pure:
        p, lo, hi = conditions(item, {"species", "pressure_Pa", "temperature_K"})
        name = item["species"]
        check(eq.identifier(name) and p not in melting[name], "invalid or repeated pure condition", FIX)
        melting[name][p] = lo, hi
    return melting


SCALE_FIX = ("Supply one fixed liquid composition and matching pure melting bands. Check the last "
             "solid, pressure dependence of activity and fusion properties independently.")


def _measured_branches(bands, melting, q):
    # For each species i choose a single scale r_i. Pure points may move
    # independently in their bands. Every upper mixture limit caps r_i.
    caps = {i: min(Fraction(1), *(hi/m[p][0] for p, (_, hi) in bands.items()))
            for i, m in melting.items()}
    # To satisfy each lower limit at least one branch must reach it.
    # At a proposed target ceiling z, also impose r_i <= z / pure_low(i,q).
    # All these simultaneous constraints favour the largest allowed r_i.
    floor = Fraction(0)
    for p, (lo, _) in bands.items():
        choices = [lo*m[q][0]/m[p][1] for i, m in melting.items() if lo <= caps[i]*m[p][1]]
        check(choices, "no common branch factors", SCALE_FIX)
        floor = max(floor, min(choices))
    # Increasing one factor to its cap can always be accommodated by
    # lowering the corresponding pure temperatures in the calibration bands.
    for i, m in melting.items():
        high = caps[i]*m[q][1]
        if high >= floor:
            yield i, floor, high


def _linear_projection(pure, limits, s):
    """One branch at (1-s)*P0 + s*P1, s > 1. Keep the same pure points throughout."""
    # At each anchor the branch value b lies in [r*pure_lo, r*pure_hi]
    # intersected with [L,U]. An unassigned branch has L=0.
    low, high = Fraction(0), Fraction(1)
    bends = set()
    for (a, b), (lo, hi) in zip(pure, limits, strict=True):
        low, high = max(low, lo/b), min(high, hi/a)
        bends.update((lo/a, hi/b))
    if low > high:
        return None
    # For fixed r the extrema use opposite anchor endpoints. Each
    # objective is piecewise linear in r, so check endpoints and bends.
    lower, upper = [], []
    for r in {low, high, *bends}:
        if low <= r <= high:
            (a, b), (c, d) = [(max(r*x, lo), min(r*y, hi))
                              for (x, y), (lo, hi) in zip(pure, limits, strict=True)]
            lower.append((1-s)*b+s*c)
            upper.append((1-s)*a+s*d)
    return min(lower), max(upper)


def _linear_branches(bands, melting, q, pressures):
    p0, p1 = map(Fraction, pressures)
    s = (Fraction(q)-p0)/(p1-p0)
    for m in melting.values():
        check((1-s)*m[p0][1]+s*m[p1][0] > 0, "nonpositive pure extrapolation",
              "Supply measured pure temperatures at the target pressure and use measured mode.")
    # At most four choices, allowing different crystals at the two anchors.
    for labels in product(melting, repeat=len(bands)):
        last = dict(zip(bands, labels, strict=True))
        spans = {}
        for i, m in melting.items():
            limits = [(bands[p][0] if last.get(p) == i else Fraction(0),
                       bands[p][1] if p in bands else m[p][1]) for p in pressures]
            span = _linear_projection([m[p] for p in pressures], limits, s)
            if span is None:
                break
            spans[i] = span
        else:
            floor = max(lo for lo, _ in spans.values())
            for i, (_, high) in spans.items():
                if high >= floor:
                    yield i, floor, high


def _trace(rows, pure, key, q=None):
    bands = {}
    for r in rows:
        check(trace_key(r.pair, r.x) == key, "different calibration composition", SCALE_FIX)
        check(r.pressure != q, "target already observed", "Choose a missing mixture temperature.")
        lo, hi = bands.get(r.pressure, (r.low, r.high))
        bands[r.pressure] = max(r.low, lo), min(r.high, hi)
        check(bands[r.pressure][0] <= bands[r.pressure][1], "inconsistent repeated intervals", SCALE_FIX)
    melting = pure_series(pure)
    check(set(melting) == set(key[:2]), "pure species do not match mixture", SCALE_FIX)
    return bands, melting


def pressure_branches(observations, pure, target, mode):
    """Conditional liquidus ranges for a single composition with unknown phase choices."""
    key, q = query(target)
    rows, _ = series(observations)
    check(mode in ("linear", "measured"), "invalid pure pressure mode",
          "Use linear for two lower pure anchors or measured for pure bands including the target.")
    bands, melting = _trace(rows, pure, key, q)
    if mode == "linear":
        pressures = sorted(melting[key[0]])
        check(len(pressures) == 2 and pressures[-1] < q and set(pressures) == set(melting[key[1]])
              and bands.keys() <= set(pressures), "expected two lower pure anchors",
              "Measure both pure species at the same two lower pressures and the blend at one or both.")
        spans = _linear_branches(bands, melting, q, pressures)
    else:
        check(all(set(m) == set(bands) | {q} for m in melting.values()), "missing or extra pure condition",
              "Supply exactly the two pure temperatures at each reference and target pressure.")
        spans = _measured_branches(bands, melting, q)

    # Merge before rounding. A reported hull must not hide excluded gaps.
    intervals = defaultdict(list)
    for name, lo, hi in sorted(spans):
        ranges = intervals[name]
        if ranges and ranges[-1][1] >= lo:
            ranges[-1][1] = max(ranges[-1][1], hi)
        else:
            ranges.append([lo, hi])
    check(intervals, "no common branch factors", SCALE_FIX)
    possible = {k: [[eq.outward(lo, True), eq.outward(hi, False)] for lo, hi in ranges]
                for k, ranges in intervals.items()}
    return report(mode=mode, target=target, by_last_solid_K=possible,
                  temperature_K=[min(v[0][0] for v in possible.values()), max(v[-1][1] for v in possible.values())],
                  basis="One composition, separate pure solids. Each branch is a fixed positive fraction "
                        "of its pure melting temperature, at most one. Linear mode extrapolates two pure "
                        "anchors. Measured mode requires pure measurements at the target. Independent "
                        "interval choices, simultaneous bounds. temperature_K is the outer hull. Ties allowed.")


def pressure_drift(observations, pure):
    """Smallest Lipschitz constant for log(branch T / pure T), over both crystals."""
    rows, pressures = series(observations)
    key = trace_key(rows[0].pair, rows[0].x)
    bands, melting = _trace(rows, pure, key)
    check(len(pressures) >= 2 and all(set(m) == set(bands) for m in melting.values()),
          "expected matching pure and mixture pressure series",
          "Measure both pure temperatures and the same blend at each of at least two pressures.")
    # Row j caps each scale by c_ij. At pressure p the largest scale
    # respecting every cap and log-rate k is min_j c_ij exp(k |p-p_j|).
    # Its logarithm is itself k-Lipschitz, so these maxima can all be
    # used simultaneously. Some crystal must reach L(p)/pure_high(i,p).
    lower = upper = Fraction(0)
    witness = None
    with localcontext() as ctx:
        ctx.prec = 64
        for p in pressures:
            choices, blockers = [], {}
            for name, m in sorted(melting.items()):
                required = bands[p][0]/m[p][1]
                if required > 1:
                    blockers[name] = None  # mixture hotter than this pure melting band
                    continue
                lo = hi = Fraction(0)
                for q in pressures:
                    if q == p:
                        continue
                    cap = min(Fraction(1), bands[q][1]/m[q][0])
                    if required > cap:
                        distance = abs(Fraction(q)-Fraction(p))/1_000_000
                        bound = eq.log_bound(required/cap, True)/distance
                        hi = max(hi, eq.log_bound(required/cap, False)/distance)
                        if bound > lo:
                            lo = bound
                            blockers[name] = q
                choices.append((lo, hi))
            check(choices, "mixture exceeds both pure melting bands", SCALE_FIX)
            needed = min(a for a, _ in choices)
            upper = max(upper, min(b for _, b in choices))
            if needed > lower:
                lower = needed
                witness = dict(pressure_Pa=p, limiting_pressure_Pa=blockers)
    return report(minimum_log_rate_per_MPa=[eq.outward(lower, True), eq.outward(upper, False)],
                  constant_excluded=lower > 0, witness=witness,
                  basis="Fixed composition, separate pure solids and simultaneous temperature bands. "
                        "Each branch is a positive fraction of its pure melting temperature, at most one. "
                        "Largest absolute change in log fraction per MPa, minimized over all branch choices. "
                        "Null limiting pressure rules out that crystal at the witness pressure. "
                        "A zero rate does not establish a physical model.")


class Branch(NamedTuple):
    literal: int
    low: Fraction
    high: Fraction
    log_low: Fraction
    log_high: Fraction


def branch(literal, row, x):
    # T_i = Tm_i(P) / (1 + q_i c_i), c_i = -ln(x_i), q_i = R / ΔS_i.
    # Enlarge each allowed set using directed bounds on c_i. A conflict
    # in this relaxation rules out any positive entropy, even as q -> 0.
    with localcontext() as ctx:
        ctx.prec = 360 if 1-x < Fraction(1, 10**40) else 60
        return Branch(literal, row.low, row.high, -eq.log_bound(x, False), -eq.log_bound(x, True))


def entropy_ranges(group, pure):
    """Intervals of q allowing each row to be last, with all other rows as upper limits."""
    # At one pressure every branch must clear by its observed upper T.
    # A proposed last crystal must also persist to the lower T. A shared
    # pure temperature exists iff every lower bound meets every upper one.
    floor, source = Fraction(0), None
    for p, branches in group.items():
        for b in branches:
            bound = (pure[p][0]-b.high)/(b.high*b.log_high)
            if bound > floor:
                floor, source = bound, b.literal//2
    for p, branches in group.items():
        for b in branches:
            lower, left = floor, source
            upper, right = (pure[p][1]-b.low)/(b.low*b.log_low), None
            for other in branches:
                # low_b (1 + q c_b) <= high_other (1 + q c_other).
                slope = b.low*b.log_low-other.high*other.log_high
                rhs = other.high-b.low
                if slope > 0 and rhs < slope*upper:
                    upper, right = rhs/slope, other.literal//2
                elif slope < 0 and rhs < slope*lower:
                    lower, left = rhs/slope, other.literal//2
                elif slope == 0 and rhs < 0:
                    lower, upper, left, right = 1, 0, other.literal//2, None
                    break
            yield b.literal, lower, upper, left, right


def contradiction(edges):
    """Find one row whose two last-solid choices each imply their own negation."""
    # Literal 2i chooses the first species on row i, 2i+1 the second.
    reach = [sum(1 << v for v in adj) for adj in edges]
    for j, mask in enumerate(reach):
        for i in range(len(edges)):
            if reach[i] & (1 << j):
                reach[i] |= mask

    def path(start):
        queue = deque([start])
        previous = {start: None}
        while queue:
            i = queue.popleft()
            for j in edges[i]:
                if j not in previous:
                    previous[j] = i
                    queue.append(j)
        rows = {start//2}
        end = start ^ 1
        while end != start:
            i = previous[end]
            rows.add(i//2)
            rows.update(r for r in edges[i][end] if r is not None)
            end = i
        return rows

    for i in range(0, len(edges), 2):
        if reach[i] & (1 << (i+1)) and reach[i+1] & (1 << i):
            return sorted(path(i) | path(i+1))
    return []


def component_test(rows, pure):
    melting = pure_series(pure)
    groups = defaultdict(lambda: defaultdict(list))
    for i, r in enumerate(rows):
        for side, name in enumerate(r.pair):
            check(r.pressure in melting[name], "missing pure pressure match", FIX)
            groups[name][r.pressure].append(branch(2*i+side, r, 1-r.x if side else r.x))

    # A finite set of closed intervals on a line has a common point iff
    # every pair intersects. Thus incompatible choices give binary clauses.
    edges = [{} for _ in range(2*len(rows))]
    for name, group in groups.items():
        live = []
        for i, lo, hi, left, right in entropy_ranges(group, melting[name]):
            if lo > hi:
                edges[i][i ^ 1] = left, right
            else:
                live.append((i, lo, hi, left, right))
        for a, b in combinations(live, 2):
            if a[1] > b[2] or b[1] > a[2]:
                reason = (a[3], b[4]) if a[1] > b[2] else (b[3], a[4])
                edges[a[0]][b[0] ^ 1] = reason
                edges[b[0]][a[0] ^ 1] = reason
    conflict = contradiction(edges)
    return dict(excluded=bool(conflict), conflicting_rows=conflict,
                basis="Ideal liquid, separate pure crystals, constant positive fusion entropy per species. "
                      "Pure melting temperatures may vary freely inside each pressure interval. "
                      "Log bounds and zero inverse entropy relax the test. Survival is inconclusive.")


def pressure_consistency(observations, pure=None):
    """Test pressure laws on measured intervals without reading any forecast or fitting parameters."""
    rows, pressures = series(observations)
    return report(readings=len(rows), pressures_Pa=pressures, common_shift=common_shift(rows, pressures),
                  component=None if pure is None else component_test(rows, pure),
                  basis="Exact nominal pressures and decimal liquid fractions. Temperature bands assumed "
                        "simultaneously. Common shift allows one arbitrary offset per composition and one "
                        "per pressure. Row indices start at zero. No forecast or confidence level inferred.")

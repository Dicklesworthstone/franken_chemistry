"""Temperature histories with a fixed offset for each article and channel."""
from decimal import Decimal
from itertools import combinations, product
from math import isfinite, lcm


class NoFit(ValueError):
    """No complete simulated history matched the supplied readings on a required grid."""


def _require(ok, reason):
    if not ok:
        raise ValueError(reason)


def _number(x):
    return type(x) in (int, float) and isfinite(x)


def _key(key):
    use, channel, time = key
    return {"use": use, "channel": channel, "time_s": time}


def _constraints(left, right, keys, radius):
    """Return all one- and two-reading ways to rule out this fixed pair of histories."""
    _, x, a = left
    _, y, b = right
    separators = set()
    # The common observation is possible iff one offset difference b-a fits
    # all differences x-y on this sensor. Each reading adds an interval of
    # radius equal to the sum of the two residual allowances. Intervals
    # on the line intersect iff every pair intersects. Track twice the
    # critical radius to avoid rounding at closed ends.
    critical = 0
    by_sensor = {}
    for k, key in enumerate(keys):
        for side in (0, 1):
            sensor = key[1], side
            lo, hi = b[sensor][0] - a[sensor][1], b[sensor][1] - a[sensor][0]
            delta = x[key][side] - y[key][side]
            gap = max(lo - delta, delta - hi)
            critical = max(critical, 2 * gap)
            if gap > radius:
                separators.add(1 << k)
            by_sensor.setdefault(sensor, []).append((k, delta))
    for readings in by_sensor.values():
        for (i, first), (j, second) in combinations(readings, 2):
            span = abs(first - second)
            critical = max(critical, span)
            if span > 2 * radius:
                separators.add((1 << i) | (1 << j))
    return frozenset(separators), critical


def _smallest(n, constraints):
    """Each bit of possible represents a schedule, including the empty schedule."""
    if not constraints:
        return 0
    count = 1 << n
    possible = (1 << count) - 1
    # A reading is present in alternating blocks of schedules. The i-th
    # pattern has 2**i zeroes followed by 2**i ones, starting at the low bit.
    covers = {}
    for i in range(n):
        run = 1 << i
        covers[run] = (possible // ((1 << run) + 1)) << run
    for i, j in combinations(range(n), 2):
        covers[(1 << i) | (1 << j)] = covers[1 << i] & covers[1 << j]
    for options in constraints:
        good = 0
        for mask in options:
            good |= covers[mask]
        possible &= good
    # Smallest mask at equal cardinality finishes earliest.
    return min((mask for mask in range(count) if (possible >> mask) & 1), key=int.bit_count)


def _plan(histories, wins, losses, keys, noise, scale):
    constraints = set()
    ambiguous = zero = 0
    closest = witness = None
    for i, j in product(wins, losses):
        required = []
        best = None
        for left, right in product(histories[i], histories[j]):
            ways, threshold = _constraints(left, right, keys, 2 * noise)
            required.append(ways)
            candidate = threshold, left[0], right[0]
            if best is None or candidate < best:
                best = candidate
        if all(required):
            constraints.update(required)
        else:
            # If even one combination overlaps on the full schedule, this
            # opposing case pair imposes no constraint on the reduced one.
            ambiguous += 1
        if best[0] == 0:
            zero += 1
        elif closest is None or best[0] < closest:
            closest = best[0]
            witness = {"positive": i, "nonpositive": j, "grids": list(best[1:])}
    mask = _smallest(len(keys), constraints)
    summary = {"eligible": len(keys), "samples": [_key(k) for i, k in enumerate(keys) if mask & (1 << i)],
               "opposite_pairs": len(wins) * len(losses), "indistinguishable_pairs": ambiguous,
               "overlap_at_zero_residual": zero,
               "smallest_positive_residual_limit_K": None if closest is None else closest / (4 * scale),
               "limiting_pair": witness}
    return summary, constraints


def _replay_constraints(histories, wins, losses, keys, noise):
    """Keep every decisive full-trace answer at the unperturbed finer-grid readings."""
    wins, losses = set(wins), set(losses)
    required = set()
    for i, options in enumerate(histories):
        # Treat the finer simulation as a specified thermometer reading.
        # Only the hypothesis being tested can move within its error bounds.
        grid, trace, bounds = options[-1]
        target = grid, trace, dict.fromkeys(bounds, (0, 0))
        opposing = losses if i in wins else wins
        fits = set()
        separators = set()
        ambiguous = False
        # Try the same case first. Once a grid has a fit, its same-sign
        # histories add nothing. An opposing fit makes every subset
        # ambiguous, but we must still find a fit on the other grid.
        for j in (i, *range(i), *range(i + 1, len(histories))):
            for other in histories[j]:
                if other[0] in fits and (ambiguous or j not in opposing):
                    continue
                ways, _ = _constraints(target, other, keys, noise)
                if not ways:
                    fits.add(other[0])
                    if j in opposing:
                        ambiguous = True
                elif j in opposing:
                    separators.add(ways)
            if ambiguous and len(fits) == len(options):
                break
        _require(len(fits) == len(options), "full simulation replay needs a fit on each grid")
        if not ambiguous:
            required.update(separators)
    return required


def _observed(keys, samples):
    observed = {}
    if samples is not None:
        _require(isinstance(samples, list) and samples, "supply pre-final readings")
        for s in samples:
            _require(isinstance(s, dict) and s.keys() == {"use", "channel", "time_s", "candidate_K", "uniform_K"}
                     and type(s["use"]) is int and s["channel"] in ("probe_center", "rest_face")
                     and all(_number(s[k]) and s[k] > 0 for k in ("time_s", "candidate_K", "uniform_K")),
                     "supply paired kelvin readings")
            key = s["use"], s["channel"], s["time_s"]
            _require(key in keys and key not in observed, "use distinct pre-final readings resolved on every grid")
            observed[key] = s["candidate_K"], s["uniform_K"]
    return observed


def _prepare_many(grids, error, offset, sample_sets):
    """Validate distinct histories against the same grid inputs, sharing only the exact units."""
    _require(_number(error) and _number(offset) and 0 <= offset <= error and isfinite(2 * error),
             "the fixed offset must be between zero and the total sensor error")
    _require(1 <= len(grids) <= 2, "supply one or two grids")
    n = len(grids[0][0])
    keys = sorted(set.intersection(*(set(columns) for _, columns in grids)))
    _require(0 < n <= 512 and 1 <= len(keys) <= 16, "need 1 to 16 common times and 1 to 512 cases")
    _require(1 <= len(sample_sets) <= 512, "need 1 to 512 observation sets")
    rows = [_observed(keys, samples) for samples in sample_sets]

    # Compare closed intervals in integer units of the decimal inputs. Even
    # subtracting two temperatures near 300 K can otherwise turn a tie into a miss.
    numbers = {0, error, offset}
    for observed in rows:
        for pair in observed.values():
            numbers.update(pair)
    for gains, columns in grids:
        _require(len(gains) == n and all(map(_number, gains)) and all(len(columns[k]) == n for k in keys),
                 "align sensor histories and gains")
        for k in keys:
            for pair in columns[k]:
                _require(len(pair) == 2 and all(_number(x) and x > 0 for x in pair), "need two kelvin temperatures")
                numbers.update(pair)
    # Decimal parses the written value exactly. Its reduced denominator
    # divides the common scale, so the conversion needs only integers.
    ratios = {x: Decimal(str(x)).as_integer_ratio() for x in numbers}
    scale = lcm(*(den for _, den in ratios.values()))
    units = {x: num * (scale // den) for x, (num, den) in ratios.items()}
    return [(keys, observed, scale, units) for observed in rows]


def _prepare(grids, error, offset, samples):
    return _prepare_many(grids, error, offset, [samples])[0]


def _fit_offsets(columns, i, observed, units, noise, bounds):
    """Intersect one case's readings before constructing its remaining history."""
    for key, pair in observed.items():
        for side, reading in enumerate(pair):
            sensor = key[1], side
            d = units[reading] - units[columns[key][i][side]]
            lo, hi = bounds[sensor]
            if lo > d + noise or hi < d - noise:
                return False
            bounds[sensor] = max(lo, d - noise), min(hi, d + noise)
    return True


def _evaluate(grids, error, offset, plan, centres, keys, observed, scale, units):
    n = len(grids[0][0])
    bound, noise = units[offset], units[error] - units[offset]
    initial = {(k[1], side): (-bound, bound) for k in keys for side in (0, 1)}
    histories = [[] for _ in range(n)]
    fits = []
    for grid, (_, columns) in enumerate(grids):
        matches = []
        for i in range(n):
            bounds = initial.copy()
            if not _fit_offsets(columns, i, observed, units, noise, bounds):
                continue
            trace = {k: tuple(units[t] for t in columns[k][i]) for k in keys}
            histories[i].append((grid, trace, bounds))
            row = {"case": i}
            if observed:
                row["offset_K"] = {f"{channel}.{('candidate', 'uniform')[side]}": [lo / scale, hi / scale]
                                   for (channel, side), (lo, hi) in bounds.items()}
            matches.append(row)
        if not matches:
            raise NoFit(f"no single history with fixed offsets fits the paired readings on grid {grid}")
        fits.append(matches)
    keep = [i for i in range(n) if histories[i]]
    wins = [i for i in keep if any(g[i] > 0 for g, _ in grids)]
    losses = [i for i in keep if any(g[i] <= 0 for g, _ in grids)]
    gains = [g[i] for i in keep for g, _ in grids]
    result = {"fixed_offset_K": offset, "residual_K": noise / scale,
              "matches_by_grid": fits, "case_indices": keep, "sign_changes": sorted(set(wins) & set(losses)),
              "minimum_gain_J_m2": min(gains), "maximum_gain_J_m2": max(gains),
              "last_use": "ambiguous" if wins and losses else "positive" if wins else "nonpositive"}
    remaining = [k for k in keys if not observed or k > max(observed)]
    constraints = set()
    if plan:
        result["plan"], constraints = _plan(histories, wins, losses, remaining, noise, scale)
    if centres:
        constraints.update(_replay_constraints(histories, wins, losses, remaining, noise))
    return result, constraints, remaining


def _opponent(grids, baseline, sign, observed, scale, units):
    """Show the closest contrary case compatible with the full per-reading allowance."""
    candidates = []
    for fit_grid, matches in enumerate(baseline["matches_by_grid"]):
        columns = grids[fit_grid][1]
        for row in matches:
            i = row["case"]
            errors = {k: [units[t] - units[pred] for t, pred in zip(pair, columns[k][i], strict=True)]
                      for k, pair in observed.items()}
            peak = max(abs(v) for pair in errors.values() for v in pair)
            for gain_grid, (gains, _) in enumerate(grids):
                if (gains[i] > 0) != (sign == "positive"):
                    # Prefer a single grid for the fit and heat. On a sign
                    # change the counterexample may need the other grid's heat.
                    candidates.append((fit_grid != gain_grid, peak, i, fit_grid, gain_grid, errors))
    _, peak, i, a, b, errors = min(candidates, key=lambda item: item[:5])
    return {"case": i, "fit_grid": a, "gain_grid": b, "gain_J_m2": grids[b][0][i],
            "maximum_error_K": peak / scale,
            "observed_minus_predicted": [{**_key(k), "candidate_K": d[0] / scale, "uniform_K": d[1] / scale}
                                         for k, d in sorted(errors.items())]}


def compare(grids, error, offset, samples=None, *, plan=False, both=False, centres=False):
    """Match both articles on one grid throughout. Keep both gains for each surviving case."""
    _require(not centres or (samples is None and len(grids) == 2),
             "centre replay requires two grids before any readings")
    prepared = _prepare(grids, error, offset, samples)
    result, constraints, keys = _evaluate(grids, error, offset, plan or both or centres, centres, *prepared)
    if both or (samples and offset):
        baseline, free, _ = _evaluate(grids, error, 0, both, centres and both, *prepared)
        result["free_error"] = {k: baseline[k] for k in ("case_indices", "last_use",
                                "minimum_gain_J_m2", "maximum_gain_J_m2")}
        result["depends_on_fixed_offset"] = result["last_use"] != baseline["last_use"]
        if result["depends_on_fixed_offset"]:
            result["opposing_history"] = _opponent(grids, baseline, result["last_use"], *prepared[1:])
    if both:
        # Observations narrow a different set of histories under each model.
        # Combine the constraints, not the two independently optimal schedules.
        constraints.update(free)
        result["free_error_plan"] = baseline["plan"]
    if both or centres:
        mask = _smallest(len(keys), constraints)
        result["schedule"] = {"both_models": both, "preserve_fine_centres": centres,
                              "samples": [_key(k) for i, k in enumerate(keys) if mask & (1 << i)]}
    return result

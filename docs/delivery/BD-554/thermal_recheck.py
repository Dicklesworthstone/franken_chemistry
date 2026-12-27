"""Which original density readings could rule out a jointly affine pressure response?"""
from fractions import Fraction
from itertools import combinations, pairwise, product

from thermal_equilibrium import outward
from thermal_estimates import bounded, check, mw, report
from thermal_pressure import _molar_mass, _volume

FIX = ("Supply one rectangular grid in a smooth liquid phase, with 3 to 12 interior mole fractions, "
       "3 to 6 increasing temperatures in K and 1 to 8 increasing shared pressures in Pa. "
       "Use at most 120 density bands and bound any additional common offset separately.")


def _stock_mass(pair, masses, x):
    a, b = (Fraction(str(masses[k])) for k in pair)
    return 1000*(x*a+(1-x)*b)


def _grid(pair, masses, temps, profiles, shift):
    check(isinstance(temps, list) and 3 <= len(temps) <= 6 and all(bounded(t, 1, 10000) for t in temps)
          and isinstance(profiles, list) and 3 <= len(profiles) <= 12, "invalid recheck grid", FIX)
    ts = [Fraction(str(t)) for t in temps]
    check(all(b-a >= Fraction(1, 10000) for a, b in pairwise(ts)), "unresolved temperature step", FIX)
    mass, bands, levels = {}, {}, []
    for profile in profiles:
        check(isinstance(profile, dict) and profile.keys() == {"x_first", "isobars"}, "invalid profile", FIX)
        x, rows = profile["x_first"], profile["isobars"]
        _molar_mass(pair, masses, x, FIX)
        x = Fraction(str(x))
        check(0 < x < 1 and x not in mass and isinstance(rows, list) and 1 <= len(rows) <= 8
              and len(rows)*len(ts)*len(profiles) <= 120, "invalid composition or panel size", FIX)
        mass[x] = _stock_mass(pair, masses, x)
        pressures = []
        for row in rows:
            check(isinstance(row, dict) and row.keys() == {"pressure_Pa", "density_kg_m3"}
                  and bounded(row["pressure_Pa"], 1, 1e10) and isinstance(row["density_kg_m3"], list)
                  and len(row["density_kg_m3"]) == len(ts), "incomplete isobar", FIX)
            p = row["pressure_Pa"]
            check(not pressures or pressures[-1] < p, "pressures must increase", FIX)
            pressures.append(p)
            for t, band in zip(ts, row["density_kg_m3"], strict=True):
                _volume(1, band, FIX)
                lo, hi = (Fraction(str(v)) for v in band)
                check(lo > shift, "density could reach zero", FIX)
                bands[x, t, p] = lo, hi
        check(not levels or levels == pressures, "unaligned pressure grids", FIX)
        levels = pressures
    return sorted(mass), ts, levels, mass, bands


def _window(cold, t, hot):
    # Integrating -t V'' against the triangular kernel of area one gives
    # these coefficients, including when the two half-widths differ.
    a, b = t-cold, hot-t
    return {cold: -2*t/(a*(a+b)), t: 2*t/(a*b), hot: -2*t/(b*(a+b))}


def _corner(terms, shift, sign):
    # At any fixed calibration, the minimizing (+1) or maximizing (-1)
    # density corner is determined by the coefficient signs alone.
    edge = [(c, hi if c*sign > 0 else lo) for c, (lo, hi) in terms]
    value = sum(c/d for c, d in edge)
    if not shift:
        return value
    drift = (shift*abs(sum(c/d**2 for c, d in edge))
             + shift**2*abs(sum(c/d**3 for c, d in edge))
             + shift**3*sum(abs(c)/(d**3*(d-shift)) for c, d in edge))
    box = sum(c/(d+shift if sign*c > 0 else d-shift) for c, d in edge)
    return sign*max(sign*box, sign*value-drift)


def _absolute(xs, ts, ps, mass, bands, shift):
    """Local slopes need no pressure quadrature and no reference compositions."""
    count = 0
    resolved = []
    best = None
    for x, p, triple in product(xs, ps, combinations(ts, 3)):
        terms = [(weight*mass[x], bands[x, t, p]) for t, weight in _window(*triple).items()]
        low, high = (_corner(terms, shift, sign) for sign in (1, -1))
        count += 1
        gap = max(low, -high)
        if gap > 0:
            row = {"x_first": float(x), "pressure_Pa": p, "T_K": list(map(float, triple)),
                   "interval_J_mol_K_MPa": [outward(low, True), outward(high, False)]}
            resolved.append(row)
            if best is None or gap > best[0]:
                best = gap, row
    return {"windows": count, "excludes_zero": len(resolved), "strongest": best and best[1],
            "resolved": resolved}


def _project(xs, ts, ps, mass, bands, shift, tolerance, *, release=None):
    keys = list(product(xs, ts, ps))
    index = {key: i for i, key in enumerate(keys)}
    n = len(keys)
    # Coordinates are unshifted volume increments, then u+s for |u| <= s.
    # Keep one unknown for each reading across every window and segment.
    lower, upper, slope, quadratic, remainder = [], [], [], [], []
    for x, t, p in keys:
        lo, hi = bands[x, t, p]
        lower.append(mass[x]/hi)
        upper.append(mass[x]/lo)
        d = (lo+hi)/2
        slope.append(mass[x]/d**2)
        quadratic.append(mass[x]/d**3)
        # Expand V(d+u)-V(d) through u², with exact cubic remainder.
        # Replacing d by d+e in that difference costs at most
        # sup |V''| |u e|. Keep both shared coefficients signed until
        # the full pressure, composition and temperature sum is formed.
        remainder.append(mass[x]*(shift**3/(d**3*(d-shift))+shift*(hi-lo)/(lo-shift)**3))
    size = n+bool(shift)
    unit = [[int(i == j) for j in range(size)] for i in range(size)]
    rows = unit.copy()
    rhs = [b-a for a, b in zip(lower, upper, strict=True)]
    targets = range(n)
    if release is not None:
        # Leave exactly one volume free on a single isobar. Each reading
        # occurs in a nontrivial chord with eight other bounded volumes.
        # The LP still imposes V >= 0. Check strict positivity below.
        check(len(ps) == 1 and not shift and not tolerance, "invalid single-reading diagnostic", FIX)
        i = index[release]
        targets = [i]
        lower[i] = 0
        rows.pop(i)
        rhs.pop(i)
    if shift:
        rhs.append(2*shift)

    for p, q in pairwise(ps):
        # Mechanical stability requires nonincreasing volume. The common
        # offset cancels from the ordering of the corresponding densities.
        for x, t in product(xs, ts):
            i, j = index[x, t, p], index[x, t, q]
            if upper[j] > lower[i]:
                rows.append(mw["difference"](unit[j], unit[i]))
                rhs.append(lower[i]-lower[j])

    # One pressure tests the local derivative directly. With several, a
    # vanishing integral does not require vanishing endpoint derivatives.
    segments = [((p, q), (Fraction(str(q))-Fraction(str(p)))/2_000_000) for p, q in pairwise(ps)]
    for levels, factor in segments or [(ps, 1)]:
        for x, triple in product(xs[1:-1], zip(ts, ts[1:], ts[2:])):
            w = (x-xs[0])/(xs[-1]-xs[0])
            coeff = [0]*n
            for (z, c), (t, k), level in product(((xs[0], w-1), (x, 1), (xs[-1], -w)),
                                                  _window(*triple).items(), levels):
                coeff[index[z, t, level]] = factor*c*k
            common = mw["dot"](coeff, slope)
            center = mw["dot"](coeff, lower)+shift*common
            slack = tolerance+mw["dot"](map(abs, coeff), remainder)+shift**2*abs(mw["dot"](coeff, quadratic))
            if shift:
                coeff.append(-common)
            rows.extend((coeff, [-v for v in coeff]))
            rhs.extend((slack-center, slack+center))

    try:
        points = mw["region_projections"](rows, rhs, [unit[i] for i in targets], iter(range(20000)))
    except (ArithmeticError, ValueError) as err:
        check(False, f"unresolved joint projections ({err})",
              "Use a smaller panel or tighter measured density bands. No partial ranges returned.")
    if points is None:
        return None
    projections = []
    for i, (left, right) in zip(targets, points, strict=True):
        x, t, p = keys[i]
        lo, hi = bands[x, t, p]
        d = (lo+hi)/2
        check(lower[i]+left[i] > 0, "unbounded density for omitted reading", FIX)
        # These are reading errors relative to the same calibration, not
        # errors relative to a newly calibrated instrument.
        a = mass[x]/(lower[i]+right[i])-d
        b = mass[x]/(lower[i]+left[i])-d
        gap = max(a, -b, Fraction(0))
        projections.append((gap, {"x_first": float(x), "T_K": float(t), "pressure_Pa": p,
                                  "offset_kg_m3": [outward(a, True), outward(b, False)],
                                  "center_excluded": gap > 0, "strict_below_kg_m3": outward(gap, True)}))
    return [row for _, row in sorted(projections, key=lambda entry: -entry[0])]


def single_exceptions(pair, molar_mass_g_mol, T_K, profiles):
    """After local exclusion, which one missing reading could restore compatibility?"""
    grid = _grid(pair, molar_mass_g_mol, T_K, profiles, 0)
    xs, ts, ps, _, _ = grid
    check(len(ps) == 1, "release one reading on one isobar only", FIX)
    candidates = []
    for key in product(xs, ts, ps):
        interval = _project(*grid, 0, 0, release=key)
        if interval:
            candidates.extend(interval)
    return {"tried": len(xs)*len(ts), "compatible_if_omitted": candidates}


def _compression_bands(xs, ts, ps, bands):
    """Project each density interval onto nondecreasing density along its isotherm."""
    result = {}
    for x, t in product(xs, ts):
        floor = 0
        for p in ps:
            lo, hi = bands[x, t, p]
            floor = max(floor, lo)
            check(floor <= hi, "density must not decrease under compression",
                  "Check the isotherm, pressure order, phase and density intervals before testing Cp.")
            result[x, t, p] = floor, hi
        ceiling = result[x, t, ps[-1]][1]
        for p in reversed(ps):
            lo, hi = result[x, t, p]
            ceiling = min(ceiling, hi)
            result[x, t, p] = lo, ceiling
    return result


# Positions in the (stock, temperature, pressure) key identifying one calibration.
OFFSET_SCOPES = {
    "global": ((), "one common density offset"),
    "feed": ((0,), "one density offset per stock"),
    "state": ((1, 2), "one density offset per temperature and pressure shared by all stocks"),
    "feed_temperature": ((0, 1), "one density offset per stock and temperature"),
    "reading": ((0, 1, 2), "a separate density offset per reading"),
}


def _state_offsets(xs, ts, ps, readings, shift):
    """Exact limits on the shifts compatible with compression of every stock."""
    spans = {}
    for t in ts:
        # For fixed shifts, choose each stock's running maximum of shifted
        # lower endpoints. It fits iff every earlier low is <= every later
        # high. Thus u[q] >= u[p] + gap[p,q], including nonadjacent pairs.
        gap = {(p, q): max(readings[x, t, p][0]-readings[x, t, q][1] for x in xs)
               for p, q in combinations(ps, 2)}
        low, high = {}, {}
        for q in ps:
            low[q] = max([-shift] + [u+gap[p, q] for p, u in low.items()])
            check(low[q] <= shift, "no common state offsets permit compression of all stocks",
                  "Check the phase, pressure order, density limits and shared calibration at each state.")
        for p in reversed(ps):
            high[p] = min([shift] + [u-gap[p, q] for q, u in high.items()])
            spans[t, p] = low[p], high[p]
    return spans


def _calibrated_bound(xs, ts, ps, readings, shift, scope):
    axes, _ = OFFSET_SCOPES[scope]
    groups = {key: tuple(key[i] for i in axes) for key in readings}
    projected = None
    if scope == "state" and shift:
        spans = _state_offsets(xs, ts, ps, readings, shift)
        radii = {g: (hi-lo)/2 for g, (lo, hi) in spans.items()}
        bands, absolute = {}, {}
        for key, (lo, hi) in readings.items():
            a, b = spans[groups[key]]
            center = (a+b)/2
            bands[key] = lo+center, hi+center
            absolute[key] = lo+a, hi+b
        projected = _compression_bands(xs, ts, ps, absolute)
    else:
        # Independent errors widen the original bands before enforcing order.
        # A shift constant along each isotherm cancels out of those comparisons.
        if scope == "reading":
            readings = {key: (lo-shift, hi+shift) for key, (lo, hi) in readings.items()}
            shift = 0
        bands = _compression_bands(xs, ts, ps, readings)
        radii = dict.fromkeys(groups.values(), shift)

    def bound(weights, sign):
        blocks = {}
        for key, c in weights.items():
            if c:
                blocks.setdefault(groups[key], []).append((c, bands[key]))
        value = sum(_corner(terms, radii[g], sign) for g, terms in blocks.items())
        if projected is None:
            return value
        # The block bound relaxes the ordering between shifts. Intersect it
        # with a second bound retaining compression but dropping shared errors.
        independent = _corner([(c, projected[k]) for k, c in weights.items() if c], 0, sign)
        return sign*max(sign*value, sign*independent)

    return bound


def _pressure_bounds(feeds, triple, ps, bound):
    # The integrand is one signed sum of nine volumes. It need not be
    # monotone even when every individual volume decreases with pressure.
    linear, lower, upper, error = {}, {}, {}, {}

    def add(terms, key, weight):
        # Adjacent segments use the same density at their common endpoint.
        terms[key] = terms.get(key, 0)+weight

    for p, q in pairwise(ps):
        width = (Fraction(str(q))-Fraction(str(p)))/1_000_000
        for (z, c), (t, k) in product(feeds, _window(*triple).items()):
            factor = width*c*k
            left, right = (z, t, p), (z, t, q)
            for key in (left, right):
                add(linear, key, factor/2)
            # ΔP V(q) <= integral V dP <= ΔP V(p). A negative coefficient
            # reverses the endpoints. The distance from the trapezoid is at
            # most half the rectangle difference, regardless of curvature.
            add(lower, right if factor > 0 else left, factor)
            add(upper, left if factor > 0 else right, factor)
            add(error, left, abs(factor)/2)
            add(error, right, -abs(factor)/2)

    return bound(lower, 1), bound(upper, -1), bound(linear, 1), bound(linear, -1), bound(error, -1)


ASSAY = ("Give one mole fraction or [low, high] strictly inside (0, 1) for each stock. "
         "Measure sufficiently precise fractions to keep the stock intervals disjoint.")


def _stocks(profiles):
    """Key a measured profile by its left endpoint. Keep its whole assay for the contrast."""
    check(isinstance(profiles, list) and 3 <= len(profiles) <= 12, "invalid recheck grid", FIX)
    clean, limits = [], {}
    for profile in profiles:
        check(isinstance(profile, dict) and "x_first" in profile, "invalid profile", FIX)
        value = profile["x_first"]
        bounds = value if isinstance(value, list) else [value, value]
        check(len(bounds) == 2 and all(bounded(q, 0, 1) for q in bounds) and 0 < bounds[0] <= bounds[1] < 1,
              "invalid stock mole fraction", ASSAY)
        a, b = (Fraction(str(q)) for q in bounds)
        check(a not in limits, "stock fractions can coincide", ASSAY)
        limits[a] = (a,) if a == b else (a, b)
        clean.append(dict(profile, x_first=bounds[0]))
    check(all(limits[a][-1] < b for a, b in pairwise(sorted(limits))),
          "stock fractions can overlap", ASSAY)
    return clean, limits


def _label(points):
    return float(points[0]) if len(points) == 1 else list(map(float, points))


def _pressure_window(keys, triple, ps, mass, bound, limits):
    # Hold every density and the common offset fixed. Multiplication by b-a
    # makes each signed sum affine in each stock fraction separately: the middle
    # coefficient is (b-a) M(x), the outer ones (x-b) M(a) and (a-x) M(b).
    # Signs cannot change on disjoint intervals. Dividing by positive b-a
    # gives a monotone or constant function on each axis. Only 8 corners
    # are needed, even on a larger panel: one window uses just three stocks.
    corners = []
    for a, x, b in product(*(limits[key] for key in keys)):
        w = (x-a)/(b-a)
        weights = ((w-1)*mass[a], mass[x], -w*mass[b])
        feeds = tuple(zip(keys, weights, strict=True))
        corners.append(_pressure_bounds(feeds, triple, ps, bound))
    lows, highs, trap_lows, trap_highs, errors = zip(*corners, strict=True)
    lo, hi = min(lows), max(highs)
    return dict(x_first=_label(limits[keys[1]]), T_K=list(map(float, triple)),
                monotone_J_mol_K=[outward(lo, True), outward(hi, False)],
                trapezoid_J_mol_K=[outward(min(trap_lows), True), outward(max(trap_highs), False)],
                absolute_quadrature_bound_J_mol_K=outward(max(errors), False),
                excludes_zero=lo > 0 or hi < 0)


def calorimetry_envelope(pair, molar_mass_g_mol, T_K, profiles, shared_offset_kg_m3=0, offset_scope="global"):
    """Bound the full pressure change without assuming linear pressure interpolation."""
    check(isinstance(offset_scope, str) and offset_scope in OFFSET_SCOPES, "invalid density offset scope",
          "Specify how the instrument offset is shared. Choose global, feed, state, feed_temperature or reading.")
    check(bounded(shared_offset_kg_m3, 0, 1e6), "invalid shared offset", FIX)
    shift = Fraction(str(shared_offset_kg_m3))
    clean, limits = _stocks(profiles)
    xs, ts, ps, mass, readings = _grid(pair, molar_mass_g_mol, T_K, clean, shift)
    for points in limits.values():
        if len(points) == 2:
            mass[points[1]] = _stock_mass(pair, molar_mass_g_mol, points[1])
    check(len(ps) >= 2, "pressure integration needs at least two isobars", FIX)
    bound = _calibrated_bound(xs, ts, ps, readings, shift, offset_scope)
    triples = zip(ts, ts[1:], ts[2:])
    rows = [_pressure_window((xs[0], x, xs[-1]), triple, ps, mass, bound, limits)
            for x, triple in product(xs[1:-1], triples)]
    coordinates = ("One composition per stock across the grid, fixed temperatures and pressures"
                   if any(len(points) > 1 for points in limits.values()) else "Fixed coordinates")
    calibration = {} if offset_scope == "global" else {"offset_scope": offset_scope}
    return report(pair=pair, pressures_Pa=ps, anchors=[_label(limits[xs[0]]), _label(limits[xs[-1]])],
                  shared_offset_kg_m3=shared_offset_kg_m3, windows=rows,
                  basis="First to last pressure change of the triangular average of (T_mid/T) Cp, "
                        "minus the chord through the outer feeds. Consecutive temperature triples. "
                        f"{coordinates}, one smooth liquid, nonincreasing molar volume on each "
                        f"isotherm. Bounds allow {OFFSET_SCOPES[offset_scope][1]}. Trapezoids assume linear "
                        "interpolation. The monotone bounds already include pressure interpolation "
                        "uncertainty. No point Cp, phase identification or physical admission.", **calibration)


def calorimetry_recheck(pair, molar_mass_g_mol, T_K, profiles, shared_offset_kg_m3=0,
                        quadrature_error_J_mol_K=0):
    """Project the simultaneous zero-contrast hypothesis onto each original reading."""
    check(bounded(shared_offset_kg_m3, 0, 1e6) and bounded(quadrature_error_J_mol_K, 0, 1e6),
          "invalid error limit", "Supply nonnegative absolute calibration and pressure integration bounds.")
    shift, tolerance = (Fraction(str(v)) for v in (shared_offset_kg_m3, quadrature_error_J_mol_K))
    grid = _grid(pair, molar_mass_g_mol, T_K, profiles, shift)
    xs, ts, ps, _, bands = grid
    check(len(ps) > 1 or not tolerance, "no pressure quadrature for a single isobar",
          "Omit quadrature_error_J_mol_K or supply multiple pressures.")
    _compression_bands(xs, ts, ps, bands)
    ranges = _project(*grid, shift, tolerance)
    status = "excluded" if ranges is None else "unresolved" if shift else "compatible"
    return report(pair=pair, T_K=T_K, pressures_Pa=ps, cells=len(bands), joint_zero=status,
                  observable="local_slope" if len(ps) == 1 else "pressure_change",
                  projections=ranges, centers_excluded=None if ranges is None else
                  sum(row["center_excluded"] for row in ranges),
                  absolute_isobars=_absolute(*grid, shift), shared_offset_kg_m3=shared_offset_kg_m3,
                  quadrature_error_J_mol_K=quadrature_error_J_mol_K,
                  basis="Triangular average of T_mid/T times the pressure slope of Cp. Absolute slopes "
                        "use individual isobars. Joint zero tests affine-in-feed slopes on one isobar or "
                        "changes on consecutive pressure trapezoids for adjacent temperature triples, with "
                        "one error allowance per chord and segment. Closed density bands, nonincreasing volume in pressure, "
                        "fixed coordinates and one smooth liquid. Projections are separate offsets from "
                        "band centers before a common calibration shift. With shift they are outer bounds. "
                        "No point Cp, simultaneous coverage or phase inference.")

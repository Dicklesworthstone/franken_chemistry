"""Test transfer assumptions on observed pressure series without fitting a forecast."""
from collections import defaultdict, deque
from decimal import localcontext
from fractions import Fraction
from itertools import combinations, product
from math import fsum, ulp
from typing import NamedTuple

import thermal_equilibrium as eq
from thermal_activity import pair_check
from thermal_entropy import _band, _line_radius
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


def _molar_mass(pair, masses, x, fix):
    pair_check(pair)
    check(isinstance(masses, dict) and masses.keys() == set(pair)
          and all(bounded(v, 1e-4, 1e6) for v in masses.values()) and bounded(x, 0, 1),
          "invalid mixture masses or mole fraction", fix)
    return x*masses[pair[0]]+(1-x)*masses[pair[1]]


def _volume(mass, density, fix):
    check(isinstance(density, list) and len(density) == 2
          and all(bounded(v, 1e-3, 1e6) for v in density) and density[0] <= density[1],
          "expected positive ordered density limits in kg/m3", fix)
    lo, hi = density
    # Columns are the estimate at midpoint density, lower and upper.
    return (2000*mass/(lo+hi), 1000*mass/hi, 1000*mass/lo)


def pressure_calorimetry(pair, x_first, molar_mass_g_mol, T_K, isobars):
    """Integrate derivatives of G(T,P,x) from liquid density on a common grid."""
    fix = ("Supply three equally spaced temperatures in K and increasing absolute pressures in Pa, "
           "with density bands at fixed composition in a single smooth liquid regime.")
    mass = _molar_mass(pair, molar_mass_g_mol, x_first, fix)
    check(isinstance(T_K, list) and len(T_K) == 3 and all(bounded(t, 1, 1e4) for t in T_K)
          and isinstance(isobars, list) and 2 <= len(isobars) <= 256, "invalid density grid", fix)
    cold, t, hot = [Fraction(str(v)) for v in T_K]
    check(hot-t == t-cold and t-cold >= Fraction(1, 10000), "unequal or unresolved temperature steps", fix)
    h, t = float(t-cold), float(t)
    # With g_P=V, H_P=V-T*V_T and Cp_P=-T*V_TT. In cm³/mol
    # the coefficients below give derivatives per MPa directly.
    coeff = dict(delta_G_J_mol=(0, 1, 0),
                 delta_H_J_mol=(t/(2*h), 1, -t/(2*h)),
                 delta_Cp_J_mol_K=(-t/h**2, 2*t/h**2, -t/h**2))
    result, previous, old_p = [], {}, 0
    totals = {name: [0., 0., 0.] for name in coeff}
    for row in isobars:
        check(isinstance(row, dict) and row.keys() == {"pressure_Pa", "density_kg_m3"}
              and bounded(row["pressure_Pa"], 1, 1e10) and row["pressure_Pa"] > old_p
              and isinstance(row["density_kg_m3"], list) and len(row["density_kg_m3"]) == 3,
              "unordered pressure or incomplete temperature triplet", fix)
        p = row["pressure_Pa"]
        volumes = [_volume(mass, d, fix) for d in row["density_kg_m3"]]
        output = dict(pressure_Pa=p, volume_cm3_mol=volumes[1][0])
        for name, weights in coeff.items():
            derivative = [fsum(w*v[3-i if i and w < 0 else i]
                               for w, v in zip(weights, volumes, strict=True)) for i in range(3)]
            if name == "delta_Cp_J_mol_K":
                output["dCp_dP_J_mol_K_MPa"] = dict(estimate=derivative[0], interval=derivative[1:])
            if name in previous:
                for i, value in enumerate(derivative):
                    totals[name][i] += (p-old_p)*.5e-6*(previous[name][i]+value)
            previous[name] = derivative
            point, low, high = totals[name]
            output[name] = dict(estimate=point, interval=[low, high])
        result.append(output)
        old_p = p
    return report(pair=pair, x_first=x_first, T_K=T_K, path=result,
                  basis="Changes at the middle temperature relative to the first pressure. Quadratic molar "
                        "volume in T and piecewise linear in P at fixed composition. Midpoint densities. "
                        "Intervals vary density independently and omit interpolation and phase errors.")


def calorimetry_average(pair, x_first, molar_mass_g_mol, T_K, isobars, initial_Cp_J_mol_K, final_Cp_J_mol_K):
    """Compare the pressure integral with three Cp differences without assuming quadratic V(T)."""
    fix = ("Supply Cp bands for the three density temperatures at the first and last pressures. "
           "Measure intermediate temperatures or check the pressure quadrature and phase identity.")
    path = pressure_calorimetry(pair, x_first, molar_mass_g_mol, T_K, isobars)["path"]
    avg = path[-1]["delta_Cp_J_mol_K"]
    first, last = initial_Cp_J_mol_K, final_Cp_J_mol_K
    check(all(isinstance(row, list) and len(row) == 3 for row in (first, last)), "expected two Cp triplets", fix)
    center = T_K[1]
    h = (T_K[2]-T_K[0])/2
    bands = []
    for t, start, end in zip(T_K, first, last, strict=True):
        a, b = _band(start, 1e-9, 1e7, fix)
        c, d = _band(end, 1e-9, 1e7, fix)
        bands.append([(c-b)*center/t, (d-a)*center/t])

    def limits(samples, area):
        def gap(interval):
            return max(0., interval[0]-area[1], area[0]-interval[1])

        # The centered second difference averages F = T0 * delta_Cp / T
        # against (h-|T-T0|)/h². A linear interpolant on each half
        # averages with weights (1,4,1)/6. Both its integration error
        # and the error of the midpoint are <= sup |F''| * h²/12.
        left, middle, right = samples
        linear = [fsum((a, 4*b, c))/6 for a, b, c in zip(*samples, strict=True)]
        span = [min(r[0] for r in samples), max(r[1] for r in samples)]
        curvature = max(0., left[0]+right[0]-2*middle[1], 2*middle[0]-left[1]-right[1])
        return dict(piecewise_linear_average=linear, minimum_overshoot=gap(span),
                    peak_abs_second_derivative_lower_bound=max(curvature, 12*gap(linear), 12*gap(middle))/h**2)

    return report(pair=pair, x_first=x_first, T_K=T_K, pressure_Pa=[path[0]["pressure_Pa"], path[-1]["pressure_Pa"]],
                  weighted_average=avg, scaled_Cp_changes=bands,
                  nominal=limits([[fsum(row)/2]*2 for row in bands], [avg["estimate"]]*2),
                  independent=limits(bands, avg["interval"]),
                  basis="Averages of T_mid times delta Cp divided by T in J/mol/K with triangular temperature "
                        "weights. Overshoot beyond the three samples. Peak curvature bound in J/mol/K^3 if "
                        "twice differentiable. Assumes a smooth liquid and exact pressure trapezoids at "
                        "the three temperatures. Independent input bands omit pressure interpolation errors.")


def _density_paths(pair, molar_mass_g_mol, T_K, profiles, fix):
    paths, levels = {}, []
    for profile in profiles:
        check(isinstance(profile, dict) and profile.keys() == {"x_first", "isobars"}
              and bounded(profile["x_first"], 0, 1) and profile["x_first"] not in paths,
              "invalid or repeated mixture profile", fix)
        z = profile["x_first"]
        rows = pressure_calorimetry(pair, z, molar_mass_g_mol, T_K, profile["isobars"])["path"]
        pressures = [r["pressure_Pa"] for r in rows]
        check(not levels or levels == pressures, "unaligned pressure grids", fix)
        paths[z], levels = rows, pressures
    return paths, levels


def pressure_contrasts(pair, molar_mass_g_mol, T_K, profiles, feeds):
    """Predict the departure of ΔCp from the chord through two fixed interior feeds."""
    fix = ("Supply 3 to 64 strictly increasing interior mole fractions within the density grid, "
           "with 2 to 64 profiles at shared pressures and three equally spaced temperatures.")
    check(isinstance(profiles, list) and 2 <= len(profiles) <= 64
          and isinstance(feeds, list) and 3 <= len(feeds) <= 64
          and all(bounded(x, 0, 1) and 0 < x < 1 for x in feeds)
          and all(a < b for a, b in zip(feeds, feeds[1:])), "invalid composition grid", fix)
    paths, levels = _density_paths(pair, molar_mass_g_mol, T_K, profiles, fix)
    check(min(paths) <= feeds[0] and feeds[-1] <= max(paths), "cannot extrapolate density", fix)
    knots = {Fraction(str(z)): path for z, path in paths.items()}
    xs = [Fraction(str(x)) for x in feeds]

    def weights(x):
        if x in knots:
            return {x: Fraction(1)}
        a = max(z for z in knots if z < x)
        b = min(z for z in knots if z > x)
        return {a: (b-x)/(b-a), b: (x-a)/(b-a)}

    # Combine repeated knots *before* varying their bands. In particular a
    # single linear segment has identically zero contrast at every pressure.
    a, b = xs[0], xs[-1]
    result = []
    for x in xs[1:-1]:
        net = defaultdict(Fraction)
        for point, factor in ((x, 1), (a, (x-b)/(b-a)), (b, (a-x)/(b-a))):
            for z, w in weights(point).items():
                net[z] += factor*w
        coeff = {z: float(w) for z, w in net.items() if w}
        for i, p in enumerate(levels[1:], 1):
            changes = {z: knots[z][i]["delta_Cp_J_mol_K"] for z in coeff}
            estimate = fsum(w*changes[z]["estimate"] for z, w in coeff.items())
            interval = [fsum(w*changes[z]["interval"][1-j if w < 0 else j] for z, w in coeff.items())
                        for j in (0, 1)]
            result.append(dict(x_first=float(x), pressure_Pa=p, estimate=estimate, interval=interval))
    return report(pair=pair, T_K=T_K[1], reference_Pa=levels[0], anchors=[feeds[0], feeds[-1]], path=result,
                  basis="Change in molar Cp minus the chord through both anchors, J/mol/K. Any affine "
                        "response in composition cancels. Molar volume linear in composition and pressure, "
                        "quadratic in T. Intervals vary only density bands and omit model errors.")


def mixture_calorimetry(pair, x_first, molar_mass_g_mol, T_K, profiles, initial_Cp_J_mol_K,
                        *, pure_Cp_J_mol_K=None):
    """Transfer mixture Cp from the first pressure. Optional pure Cp isolates the excess response."""
    fix = ("Supply positive initial molar Cp, both pure density profiles and interior liquid profiles "
           "on identical pressure grids. If using pure Cp, give both species at the initial and target pressures.")
    pair_check(pair)
    check(bounded(x_first, 0, 1) and isinstance(profiles, list) and 3 <= len(profiles) <= 64
          and bounded(initial_Cp_J_mol_K, 1e-9, 1e7), "invalid mixture Cp request", fix)
    paths, levels = _density_paths(pair, molar_mass_g_mol, T_K, profiles, fix)
    check(0 in paths and 1 in paths, "missing pure densities", fix)
    pure = {}
    if pure_Cp_J_mol_K is not None:
        check(isinstance(pure_Cp_J_mol_K, list) and 2 <= len(pure_Cp_J_mol_K) <= len(levels),
              "incomplete pure Cp path", fix)
        for r in pure_Cp_J_mol_K:
            check(isinstance(r, dict) and r.keys() == {"pressure_Pa", "values"}
                  and bounded(r["pressure_Pa"], 1, 1e10) and r["pressure_Pa"] in levels
                  and r["pressure_Pa"] not in pure and isinstance(r["values"], dict)
                  and r["values"].keys() == set(pair) and all(bounded(c, 1e-9, 1e7) for c in r["values"].values()),
                  "wrong pure species, pressure or heat capacity", fix)
            pure[r["pressure_Pa"]] = r["values"]
        check(levels[0] in pure, "missing pure reference pressure", fix)

    # Linear interpolation of molar volume commutes with the temperature
    # stencil and the pressure integral. Combine shared endpoint weights
    # before varying densities so a pure reference can cancel exactly.
    x = x_first
    a, b = max(z for z in paths if z <= x), min(z for z in paths if z >= x)
    mix = {x: 1.} if a == b else {a: 1-(x-a)/(b-a), b: (x-a)/(b-a)}
    additive = {0: 1-x, 1: x}
    excess = {z: mix.get(z, 0)-additive.get(z, 0) for z in mix.keys() | additive.keys()}
    result = []
    for i, p in enumerate(levels):
        if not i or (pure and p not in pure):
            continue
        changes = {z: path[i]["delta_Cp_J_mol_K"] for z, path in paths.items()}
        full = fsum(w*changes[z]["estimate"] for z, w in mix.items())
        ideal = fsum(w*changes[z]["estimate"] for z, w in additive.items())
        start = initial_Cp_J_mol_K
        row = dict(pressure_Pa=p, density=start+full, additive=start+ideal)
        if pure:
            u, v = (pure[p][k]-pure[levels[0]][k] for k in pair)
            start = start+x*u+(1-x)*v
            row.update(pure=start, excess=start+fsum(w*changes[z]["estimate"] for z, w in excess.items()))
        weights = excess if pure else mix
        row["density_only_interval"] = [
            start+fsum(w*changes[z]["interval"][1-j if w < 0 else j] for z, w in weights.items())
            for j in (0, 1)]
        check(all(value > 0 for name, value in row.items() if name != "density_only_interval"),
              "nonpositive predicted Cp", fix)
        result.append(row)
    return report(pair=pair, x_first=x, T_K=T_K[1], matched=x in paths, reference_Pa=levels[0],
                  primary="excess" if pure else "density", path=result,
                  basis="Molar Cp in J/mol/K. Linear molar volume between composition nodes, quadratic in "
                        "T and linear in pressure between knots. One smooth liquid regime. Density-only "
                        "intervals apply to the primary estimate and omit Cp uncertainty and model errors.")


def _reachable(path, observations):
    """Propagate feasible Cp slopes. Adjacent pressure intervals share a slope at their join."""
    left, right = path[0]["dCp_dP_J_mol_K_MPa"]["interval"]
    old_p = path[0]["pressure_Pa"]
    initial = observations[old_p]
    lower, upper = [], []
    last_weight = 0.
    for r in path[1:]:
        p = r["pressure_Pa"]
        weight = (p-old_p)*.5e-6
        # An unobserved slope appears in both neighboring trapezoids
        # with the same sign. At an observation solve for the shared
        # slope and intersect it with the density-derived range.
        low, high = r["dCp_dP_J_mol_K_MPa"]["interval"]
        lower.append((last_weight+weight)*left)
        upper.append((last_weight+weight)*right)
        left, right = low, high
        old_p, last_weight = p, weight
        if p in observations:
            cp = observations[p]
            # Compare increments. Subtracting two rounded absolute Cp
            # readings can otherwise exclude the very path that produced
            # them, even with zero density width.
            change = cp-initial
            slack = 2*(ulp(cp)+ulp(initial)+ulp(change))
            left = max(low, (change-fsum(upper)-slack)/weight)
            right = min(high, (change-fsum(lower)+slack)/weight)
            if left > right:
                return False
            initial = cp
            lower.clear()
            upper.clear()
            last_weight = 0.
    return True


def pressure_closure(pair, x_first, molar_mass_g_mol, T_K, isobars, calorimetry):
    """Test a single feed against every measured pressure at once. Treat Cp points as exact."""
    fix = "Pair distinct positive molar Cp readings at the middle temperature with matching pressure nodes."
    base = pressure_calorimetry(pair, x_first, molar_mass_g_mol, T_K, isobars)["path"]
    check(isinstance(calorimetry, list) and 2 <= len(calorimetry) <= len(base), "invalid calorimetry series", fix)
    observed = {}
    for r in calorimetry:
        check(isinstance(r, dict) and r.keys() == {"pressure_Pa", "Cp_J_mol_K"}
              and bounded(r["pressure_Pa"], 1, 1e10) and r["pressure_Pa"] not in observed
              and bounded(r["Cp_J_mol_K"], 1e-9, 1e7), "invalid Cp coordinate", fix)
        observed[r["pressure_Pa"]] = r["Cp_J_mol_K"]
    check(base[0]["pressure_Pa"] in observed and observed.keys() <= {r["pressure_Pa"] for r in base},
          "misaligned Cp pressure series", fix)

    def fits(scale):
        def band(lo, hi):
            mid, radius = (lo+hi)/2, scale*(hi-lo)/2
            return [max(lo, mid-radius), min(hi, mid+radius)]

        narrowed = [dict(row, density_kg_m3=[band(*d) for d in row["density_kg_m3"]]) for row in isobars]
        path = pressure_calorimetry(pair, x_first, molar_mass_g_mol, T_K, narrowed)["path"]
        return _reachable(path, observed)

    fraction = None
    if _reachable(base, observed):
        lo, hi = 0., 1.
        for _ in range(32):
            mid = (lo+hi)/2
            if fits(mid):
                hi = mid
            else:
                lo = mid
        fraction = 0. if fits(0.) else hi

    # For a common additive calibration shift e, the derivative of
    # 1000 M/(rho+e) is -1000 M/(rho+e)^2. Bound it on the common
    # domain, then integrate its signed limits with the same stencil.
    span = min((b-a)/2 for row in isobars for a, b in row["density_kg_m3"])
    factor = 1000*_molar_mass(pair, molar_mass_g_mol, x_first, fix)*T_K[1]/((T_K[2]-T_K[0])/2)**2
    outset = observed[base[0]["pressure_Pa"]]
    integral = [0., 0.]
    previous = None
    bounds = []
    for i, (row, result) in enumerate(zip(isobars, base, strict=True)):
        p = row["pressure_Pa"]
        centers = [(a+b)/2 for a, b in row["density_kg_m3"]]
        slopes = [factor*fsum(w/(d+(side if w > 0 else -side))**2
                              for w, d in zip((1, -2, 1), centers, strict=True)) for side in (span, -span)]
        if previous is not None:
            step = (p-base[i-1]["pressure_Pa"])*.5e-6
            for k in (0, 1):
                integral[k] += step*(previous[k]+slopes[k])
            if p in observed:
                error = result["delta_Cp_J_mol_K"]["estimate"]-(observed[p]-outset)
                bounds.append(dict(pressure_Pa=p, error_J_mol_K=error,
                                   max_shift_J_mol_K=span*max(map(abs, integral))))
        previous = slopes
    return report(pair=pair, x_first=x_first, independent_fraction=fraction, shared_offset_kg_m3=span,
                  pressure_errors=bounds,
                  basis="Point Cp readings treated as exact up to floating-point rounding under the "
                        "quadratic temperature stencil. "
                        "Smallest common fraction of independently variable density bands by bisection. "
                        "Null if insufficient. Shared offset changes are upper bounds from derivatives. "
                        "No probability, attribution of error or phase inference.")


def tie_volume(pair, T_K, pressure_Pa, molar_mass_g_mol, tie_x_first, samples):
    """A two-liquid mixture has affine specific volume in mass fraction."""
    fix = ("Measure bulk density and composition at common T,P across the proposed tie. "
           "Supply mole fractions, g/mol and kg/m3. Resolve any phase-selective sampling.")
    _molar_mass(pair, molar_mass_g_mol, 0, fix)
    m, n = (Fraction(str(molar_mass_g_mol[k])) for k in pair)
    a, b = _band(tie_x_first, 0, 1, fix)
    check(a < b and bounded(T_K, 1, 1e4) and bounded(pressure_Pa, 1, 1e10)
          and isinstance(samples, list) and 1 <= len(samples) <= 256, "invalid density tie test", fix)

    def mass_fraction(x):
        z = Fraction(str(x))
        return m*z/(m*z+n*(1-z))

    boxes, selected = [], []
    for i, row in enumerate(samples):
        check(isinstance(row, dict) and row.keys() == {"x_first", "density_kg_m3"}, "wrong density fields", fix)
        l, h = _band(row["x_first"], 0, 1, fix)
        low, high = _band(row["density_kg_m3"], 1e-3, 1e6, fix)
        if a <= l and h <= b:
            selected.append(i)
            # Transform x only once. Dividing a composition-dependent
            # molar mass by density would couple both coordinates.
            boxes.append((mass_fraction(l), mass_fraction(h), 1000/Fraction(str(high)), 1000/Fraction(str(low))))
    radius = min(_line_radius(boxes, sign) for sign in (1, -1)) if len(boxes) >= 2 else None
    return report(pair=pair, T_K=T_K, pressure_Pa=pressure_Pa, included_indices=selected,
                  status="insufficient" if radius is None else "incompatible" if radius else "unresolved",
                  extra_half_width_cm3_g=None if radius is None else float(radius),
                  basis="One equilibrium tie. Only fully contained bulk samples count. Test affine "
                        "specific volume against mass fraction, with independent input boxes. "
                        "Zero extra width cannot establish phase identity.")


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

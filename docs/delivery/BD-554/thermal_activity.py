"""Binary activities from liquid Gibbs energies, relative to pure liquids at the same T,P."""
from decimal import Decimal, localcontext
from fractions import Fraction
from functools import lru_cache
from math import exp, fsum, isfinite, isqrt, log, log1p, sqrt

from thermal_estimates import R, DomainError, check, bounded, report
from thermal_crystal import (_activity_data, _check_tangent_region, _group_curvature, activity,
                             check_binary_tangent, check_ternary_tangent, solid_shift, solid_steps)
from liquidus import Groups, dot
from mixing import Mixture
import thermal_equilibrium as eq


def pair_check(pair):
    check(isinstance(pair, list) and len(pair) == 2 and all(eq.identifier(k) for k in pair)
          and pair[0] != pair[1], "expected two distinct species")


def eutectic_contrast(pair, pressure_Pa, molar_mass_g_mol, low_x_first, high_x_first,
                      mass_fraction_error=0, target_x_first=None):
    """Maximize the smaller primary solid mass just above each proposed simple eutectic."""
    pair_check(pair)
    check(bounded(pressure_Pa, 1e-9, 1e12) and isinstance(molar_mass_g_mol, dict)
          and molar_mass_g_mol.keys() == set(pair)
          and all(bounded(v, 1e-6, 1e9) for v in molar_mass_g_mol.values()),
          "invalid comparison pressure or molar masses",
          "Supply one pressure and a positive molar mass in g/mol for each named species.")
    fix = ("Resolve separate eutectic liquid mole fraction ranges at the same pressure. "
           "Measure actual feed composition and identify the coexisting solids.")
    check(all(isinstance(row, list) and len(row) == 2 and all(bounded(x, 0, 1) for x in row)
              and 0 < row[0] <= row[1] < 1 for row in (low_x_first, high_x_first))
          and low_x_first[1] < high_x_first[0], "need disjoint ordered eutectic hypotheses", fix)
    check(bounded(mass_fraction_error, 0, 1), "expected absolute mass fraction error", fix)
    a, b = (Fraction(molar_mass_g_mol[k]) for k in pair)
    error = Fraction(mass_fraction_error)

    def mass(x):
        x = Fraction(x)
        return a*x / (a*x + b*(1-x))

    lower, left = map(mass, low_x_first)
    right, upper = map(mass, high_x_first)
    check(right-left > 2*error, "no separating feed at this weighing precision", fix)

    def evaluate(w):
        lo, hi = w-error, w+error
        x = float(b*w / (b*w + a*(1-w)))
        check(left < lo and hi < right and low_x_first[1] < x < high_x_first[0],
              "feed does not resolve both proposed last solids", fix)
        # At E+ the only residual crystal is pure. Apply the lever rule on a
        # mass basis. Both extrema occur at corners by monotonicity.
        first = [eq.outward((lo-left)/(1-left), True), eq.outward((hi-lower)/(1-lower), False)]
        second = [eq.outward((right-hi)/right, True), eq.outward((upper-lo)/upper, False)]
        return dict(x_first=x, mass_fraction_first=float(w),
                    low_switch=dict(last_solid=pair[0], primary_mass_fraction=first),
                    high_switch=dict(last_solid=pair[1], primary_mass_fraction=second),
                    minimum_primary_mass_fraction=min(first[0], second[0]))

    # The first lower bound rises and the second falls. Their unique intersection
    # maximizes the smaller one. Evaluate the actual displayed mass set point.
    center = (right + error*(right+left-1)) / (1-left+right)
    result = report(pair=pair, pressure_Pa=pressure_Pa, molar_mass_g_mol=molar_mass_g_mol,
                    low_x_first=low_x_first, high_x_first=high_x_first,
                    mass_fraction_error=mass_fraction_error, maximin=evaluate(Fraction(float(center))),
                    basis="Conditional equilibrium limit from above each hypothesis's own eutectic. "
                          "One liquid and separate pure crystals, no material loss. "
                          "Primary mass is not an assay, a finite-temperature prediction or a detection limit.")
    if target_x_first is not None:
        check(bounded(target_x_first, 0, 1) and low_x_first[1] < target_x_first < high_x_first[0],
              "invalid comparison feed", fix)
        target = Fraction(float(mass(target_x_first)))
        # A nominal comparison can lose its contrast before the optimal feed
        # does. Keep the usable design and scope this refusal to the comparison.
        if left < target-error and target+error < right:
            result["target"] = evaluate(target)
        else:
            result["target"] = report(refusal="FCHEM-RUNG-OUT-OF-DOMAIN", x_first=target_x_first,
                                      cause="comparison feed spans a proposed eutectic", fix=fix)
    return result


def eutectic_requirements(pair, pressure_Pa, phases, temperature_interval_K, x_first_interval):
    """Necessary activity and regular-solution conditions for two coexisting pure solids."""
    pair_check(pair)
    check(bounded(pressure_Pa, 1e-9, 1e12) and isinstance(phases, dict) and phases.keys() == set(pair)
          and all(eq.valid_phase_data(p) and p["pressure_Pa"] == pressure_Pa for p in phases.values()),
          "incompatible phase identities or pressures", eq.REPAIR)
    xs = x_first_interval
    ts = temperature_interval_K
    check(isinstance(ts, list) and len(ts) == 2 and all(bounded(t, 1e-6, 1e6) for t in ts)
          and ts[0] <= ts[1] and isinstance(xs, list) and len(xs) == 2
          and all(bounded(x, 0, 1) for x in xs) and 0 < xs[0] <= xs[1] < 1,
          "invalid binary eutectic observation",
          "Supply ordered kelvin and first-component liquid mole fraction intervals at coexistence.")
    rows, limits = [], []
    for i, key in enumerate(pair):
        # Positive fusion enthalpies make saturation activity nondecreasing
        # throughout the range, even when the most stable crystal changes.
        cold, hot = eq.phase_activity(key, phases[key], ts)["points"]
        low = Fraction(cold["ln_activity_interval"][0])
        high = Fraction(hot["ln_activity_interval"][1])
        shifts = [eq.mixing_shift(x, i) for x in xs]
        a = low-max(s[1] for s in shifts)/Fraction(R)
        b = high-min(s[0] for s in shifts)/Fraction(R)
        # For g_excess = Omega*x*(1-x), ln gamma_i = Omega*x_other²/(R*T).
        other = [Fraction(x) if i else 1-Fraction(x) for x in xs]
        ratios = [v/z**2 for v in (a, b) for z in other]
        check(max(map(abs, ratios)) < 10**300, "unresolved dilute regular-solution limit",
              "Resolve the dilute limit separately or narrow the composition interval.")
        limits.append((min(ratios), max(ratios)))
        rows.append(dict(species=key, ln_gamma_interval=[eq.outward(a, True), eq.outward(b, False)],
                         omega_over_RT_interval=[eq.outward(min(ratios), True), eq.outward(max(ratios), False)],
                         above_pure_liquid=low > 0))
    left = max(lo for lo, _ in limits)
    right = min(hi for _, hi in limits)
    return report(pair=pair, pressure_Pa=pressure_Pa, temperature_interval_K=ts, x_first_interval=xs,
                  components=rows, pure_reference_conflict=any(r["above_pure_liquid"] for r in rows),
                  ideal_excluded=not left <= 0 <= right, regular_intervals_disjoint=left > right,
                  basis="Two pure solids in equilibrium with one stable liquid. Necessary conditions only. "
                        "Overlapping intervals cannot establish a shared interaction or a stable phase. "
                        "Confirm pressure, last-solid identity, composition and equilibrium independently.")


def _stability_gap(a, b, xs):
    """Lower bounds on min_x sum x_i(d_i+ln x_i) and min_x max_i(d_i+ln x_i)."""
    # a,b are lower bounds on the pure drives d_i = (G_liq - G_solid)/RT.
    # The two minima coincide at the same free optimum, x_i proportional
    # to exp(-d_i). Bound the log sum from above without exponentiating
    # large drives. Capping the difference only increases the sum.
    diff = min(abs(a-b), 160)
    with localcontext() as ctx:
        ctx.prec = 60
        arg = ctx.next_plus(Decimal(-diff.numerator) / Decimal(diff.denominator))
        total = ctx.next_plus(1 + ctx.next_plus(arg.exp()))
        free = min(a, b) - Fraction(ctx.next_plus(total.ln()))
    energy = component = free
    for i, x in enumerate(xs):
        # At the lower (upper) assay limit the first (second) component
        # already has its lowest possible fraction. Zero fractions drop out.
        values = []
        for j, d in enumerate((a, b)):
            shift = eq.mixing_shift(x, j)
            values.append(None if shift is None else tuple(d + v/Fraction(R) for v in shift))
        here, other = values[i], values[1-i]
        if here is None:
            continue
        component = max(component, here[0])
        # Convexity puts the constrained minimum on this endpoint if
        # steepest descent points out of the interval. Test the sign with
        # bounds, retaining the unconstrained floor for unresolved ties.
        if other is None:
            energy = max(energy, here[0])
        elif here[0] >= other[1]:
            first, second = values
            energy = max(energy, Fraction(x)*first[0] + (1-Fraction(x))*second[0])
    return energy, component


def _single_drop(d, other, cold):
    """Minimum reduction in this pure G_liquid - G_solid if it alone changes."""
    # For an ideal liquid of ANY composition, exp(-d_new) >= 1-exp(-other).
    # Bound the right hand side below. When the other saturation reaches
    # unity (or nearly so), we may have no positive lower bound.
    other = min(other, Fraction(160))
    with localcontext() as ctx:
        ctx.prec = 60
        arg = ctx.next_plus(Decimal(-other.numerator) / Decimal(other.denominator))
        remainder = ctx.next_minus(1-ctx.next_plus(arg.exp()))
        if remainder <= 0:
            return 0
        drop = d + Fraction(ctx.next_minus(remainder.ln()))
    return eq.outward(max(0, drop)*Fraction(R)*Fraction(cold), True)


def _card_intervals(card, pressure):
    fix = ("Supply fixed-pressure pure intervals for melting temperature, molar fusion heat and "
           "liquid minus solid heat capacity over the entire temperature range.")
    check(isinstance(card, dict) and card.keys() == {"pressure_Pa", "tm_K", "fusion_J_mol", "delta_cp_J_mol_K"}
          and bounded(card["pressure_Pa"], 1e-9, 1e12) and card["pressure_Pa"] == pressure,
          "incompatible pure card or pressure", fix)

    def band(key, lo, hi):
        v = card[key]
        check(isinstance(v, list) and len(v) == 2 and all(bounded(x, lo, hi) for x in v)
              and v[0] <= v[1], "invalid " + key, fix)
        return tuple(map(Fraction, v))

    return (band("tm_K", 1e-6, 1e6), band("fusion_J_mol", 1e-6, 1e9),
            band("delta_cp_J_mol_K", -1e6, 1e6))


def _ln_bound(x, upper):
    if x == 1:
        return Fraction(0)
    with localcontext() as ctx:
        ctx.prec = 60
        toward = ctx.next_plus if upper else ctx.next_minus
        return Fraction(toward(toward(Decimal(x.numerator)/Decimal(x.denominator)).ln()))


def _capacity_factor(t, m, upper):
    """Directed bound on ln(T/m) + m/T - 1, nonnegative for T,m > 0."""
    return max(Fraction(0), _ln_bound(t/m, upper) + m/t-1)


def _card_drive(card, pressure, ts):
    """Lower bound on (G_liq - G_solid)/RT at the warm end, or zero for pure liquid."""
    (m, high), (h, _), (_, cp) = _card_intervals(card, pressure)
    cold, t = map(Fraction, ts)
    check(h > max(0, cp)*max(0, high-cold), "positive fusion heat is unresolved",
          "Narrow the heat capacity and melting intervals or resolve any intervening phase transitions.")
    if t >= m:
        return Fraction(0)
    # R*d'(m) = h/m² - cp*(1/t - 1/m). For m > t the derivative
    # is positive if cp <= 0, otherwise its only zero is a maximum.
    # Positive H_fus throughout ensures monotonicity in t, not in m.
    lower = min(h*(1/t-1/u) - cp*_capacity_factor(t, u, cp >= 0) for u in {m, high})
    return max(Fraction(0), lower/Fraction(R))


def _positive_heat_drive(card, pressure, ts):
    """Allow ANY constant ΔCp with ordinary fusion down to the specified temperature."""
    fix = ("Provide melting and fusion intervals at this pressure. Confirm positive fusion heat "
           "over the path from melting through the observation and down to positive_fusion_to_K.")
    check(card.keys() == {"pressure_Pa", "tm_K", "fusion_J_mol", "positive_fusion_to_K"}
          and card["pressure_Pa"] == pressure and bounded(card["positive_fusion_to_K"], 1e-6, ts[1]),
          "invalid positive-heat range or pressure", fix)
    m, high = _positive_interval(card["tm_K"], fix)
    h, _ = _positive_interval(card["fusion_J_mol"], fix)
    c, t = Fraction(card["positive_fusion_to_K"]), Fraction(ts[1])
    if t >= m:
        return Fraction(0)
    # ΔCp <= Hm/(m-c). The least drive uses that limit and the
    # warmest observation. After dividing out Hm/R it is
    # integral_t^m (u-c)/u² du / (m-c). Its derivative in m has
    # sign (m-c)f(m) - integral_t^m f(u)du, f(u)=(u-c)/u².
    # This starts nonnegative and only decreases after m=2c.
    # Thus there is no interior minimum, even with uncertain Tm.
    def floor(u):
        return (_ln_bound(u/t, False) - c*(1/t-1/u))/(u-c)

    return max(Fraction(0), min(floor(m), floor(high))*h/Fraction(R))


def _range(values):
    values = tuple(values)
    return min(values), max(values)


def _out(interval):
    return [eq.outward(interval[0], True), eq.outward(interval[1], False)]


def _difference(a, b):
    return a[0]-b[1], a[1]-b[0]


def _fusion_window(card, pressure, ts):
    """Signed G_liquid - G_crystal and H_liquid - H_crystal at the same pressure."""
    ms, heats, caps = _card_intervals(card, pressure)
    temps = tuple(map(Fraction, ts))
    # ΔG = Hm*(1-T/m) - ΔCp*K. K = m - T + T ln(T/m) is convex,
    # maximized at a corner and minimized at T=m or a nearest corner.
    corners = [(t, m) for t in temps for m in ms]
    k_max = max(t*_capacity_factor(t, m, True) for t, m in corners)
    k_min = (Fraction(0) if max(temps[0], ms[0]) <= min(temps[1], ms[1])
             else min(t*_capacity_factor(t, m, False) for t, m in corners))
    base = _range(h*(1-t/m) for t, m in corners for h in heats)
    shift = _range(c*k for c in caps for k in (k_min, k_max))
    enthalpy = _range(h+c*(t-m) for t, m in corners for h in heats for c in caps)
    check(enthalpy[0] > 0, "positive fusion heat is unresolved",
          "Narrow the temperature or heat capacity intervals, or resolve intervening transitions.")
    return _difference(base, shift), enthalpy


def _common_gap(a, b, pressure, ts, ga, gb, heat):
    """Keep a common temperature in the difference of the two fusion energies."""
    lo, hi = _difference(ga, gb)
    if ts[0] == ts[1] or heat[0] < 0 < heat[1]:
        return lo, hi
    # d((G_b-G_a)/T)/dT = -(H_b-H_a)/T². For either fixed sign the
    # extrema of this ratio occur at the two common endpoints. Subtracting
    # independent temperature intervals could otherwise invent a crossing.
    ratios = []
    for t in ts:
        x, _ = _fusion_window(a, pressure, [t,t])
        y, _ = _fusion_window(b, pressure, [t,t])
        ratios.extend(v/Fraction(t) for v in _difference(x, y))
    lower, upper = _range(z*Fraction(t) for z in ratios for t in ts)
    return max(lo,lower), min(hi,upper)


def _form_screen(forms, pressure, ts):
    """Retain every form that may minimize G, including ties and the pure liquid."""
    check(isinstance(forms, dict) and 1 <= len(forms) <= 32
          and all(eq.identifier(k) and k != "liquid" for k in forms),
          "expected named crystal forms", "Identify each accessible crystal and its fusion properties.")
    bounds = {k:_fusion_window(card, pressure, ts) for k, card in forms.items()}
    energies = {k:g for k, (g, _) in bounds.items()}
    # On a common liquid reference, the most stable phase maximizes G_l - G_s.
    best = max(Fraction(0), max(lo for lo, _ in energies.values()))
    possible = {k for k, (_, hi) in energies.items() if hi >= best}
    for i in sorted(possible):
        for j in sorted(possible - {i}):
            gap = _common_gap(forms[i], forms[j], pressure, ts, energies[i], energies[j],
                              _difference(bounds[i][1], bounds[j][1]))
            if gap[1] < 0:
                possible.discard(i)
                break
    return dict(fusion_G_J_mol={k:_out(v) for k, v in energies.items()},
                possible_crystals=sorted(possible),
                pure_liquid_possible=best == 0)


def transition_cycle(smiles, pressure_Pa, forms, transition):
    """Test i → f against i → liquid → f, transporting both fusion heats to the event."""
    fix = ("Specify two identified crystal forms and an endothermic transition between them. "
           "Measure both fusion paths, heat capacities and transition at one pressure.")
    check(eq.identifier(smiles) and bounded(pressure_Pa, 1e-9, 1e12)
          and isinstance(transition, dict) and transition.keys() ==
          {"initial", "final", "pressure_Pa", "temperature_K", "enthalpy_J_mol"}
          and bounded(transition["pressure_Pa"], 1e-9, 1e12) and transition["pressure_Pa"] == pressure_Pa,
          "invalid transition or incompatible pressures", fix)
    i, f = transition["initial"], transition["final"]
    check(all(eq.identifier(k) and k != "liquid" for k in (i,f)) and i != f
          and isinstance(forms, dict) and forms.keys() == {i,f}, "unmatched crystal identities", fix)
    ts = transition["temperature_K"]
    dh = transition["enthalpy_J_mol"]
    for band, limit in ((ts, 1e6), (dh, 1e9)):
        check(isinstance(band, list) and len(band) == 2
              and all(bounded(v, 1e-6, limit) for v in band) and band[0] <= band[1],
              "invalid transition temperature or enthalpy interval", fix)
    gi, hi = _fusion_window(forms[i], pressure_Pa, ts)
    gf, hf = _fusion_window(forms[f], pressure_Pa, ts)
    path_heat = _difference(hi, hf)
    g = _common_gap(forms[i], forms[f], pressure_Pa, ts, gi, gf, path_heat)
    h = _difference(path_heat, tuple(map(Fraction, dh)))
    # Even if the cycle closes, equilibrium of two solids is excluded if a
    # pure liquid lies below either. The ordering test uses only positive
    # fusion enthalpy along each path. Different event temperatures may
    # move independently by this much before coexistence becomes possible.
    cold = Fraction(ts[0])
    upper = {k:Fraction(forms[k]["tm_K"][1]) for k in (i,f)}
    extra = max(Fraction(0), cold-min(upper.values()))/2
    # Without assuming constant Cp, bound how far the two fusion heats
    # could move on transport to the solid transition. No double counting.
    (mi, hi0, _), (mf, hf0, _) = (_card_intervals(forms[k], pressure_Pa) for k in (i,f))
    raw = _difference(_difference(hi0, hf0), tuple(map(Fraction, dh)))
    gap = max(0, raw[0], -raw[1])
    span = max(abs(Fraction(t)-a)+abs(Fraction(t)-b) for t in ts for a in mi for b in mf)
    return report(smiles=smiles, pressure_Pa=pressure_Pa, initial=i, final=f, temperature_K=ts,
                  fusion_G_J_mol={i:_out(gi), f:_out(gf)}, final_minus_initial_G_J_mol=_out(g),
                  enthalpy_residual_J_mol=_out(h), gibbs_equality_excluded=not g[0] <= 0 <= g[1],
                  heat_closure_excluded=not h[0] <= 0 <= h[1],
                  liquid_below=sorted(k for k, m in upper.items() if cold > m),
                  ordering_extra_half_width_K=_out((extra,extra)),
                  required_abs_delta_cp_J_mol_K_lower=eq.outward(gap/span, True) if span else None,
                  zero_span_heat_conflict=not span and gap > 0,
                  basis="Necessary conditions only. Independent fusion paths to the same pure liquid. "
                        "Positive fusion heat throughout. Heat residual is the indirect minus direct "
                        "transition enthalpy. Check pressure, phase identity, metastability and thermal history.")


def _group_stability(pair, counts, parameters, drives, xs, cold):
    """Original UNIFAC, at most two main groups, both directed interaction temperatures nonnegative."""
    groups, _ = group_models(pair, counts, parameters)
    check(len(groups.a) <= 2 and all(a >= 0 for row in groups.a for a in row),
          "no residual sign bound for these interactions",
          "Use measured liquid free energies or test the full group surface over the temperature range.")
    # With two main groups the residual per unit surface is a sum of
    # -y ln(p+(1-p)y) terms, with y a surface fraction and 0 < p <= 1.
    # Each term is concave, so subtracting the area-weighted pure values
    # leaves a nonnegative residual. The shape term is also nonnegative
    # (relative entropy of surface fractions against volume fractions).
    # Only sum x_i ln(r_i/r_bar) can lower the ideal mixing energy.
    r, s = (sum(n*Fraction(parameters["subgroups"][k][1]) for k,n in counts[key].items())
            for key in pair)
    # Find a useful tangent to -ln(r_bar) near the minimum of the
    # remaining convex free energy. Any positive pivot gives a valid
    # bound, so neither a numerical root nor its accuracy is assumed.
    lo, hi = xs
    if r != s:
        delta = float(drives[0]-drives[1]) + log(float(r/s))
        for _ in range(56):
            x = (lo+hi)/2
            if not lo < x < hi:
                break
            slope = delta + log(x)-log1p(-x) - float(r-s)/(x*float(r)+(1-x)*float(s))
            if slope < 0:
                lo = x
            else:
                hi = x
    pivot = s + (r-s)*Fraction((lo+hi)/2)

    def tangent(v):
        ratio = v/pivot
        if ratio == 1:
            return Fraction(0)
        with localcontext() as ctx:
            ctx.prec = 60
            low = ctx.next_minus(Decimal(ratio.numerator)/Decimal(ratio.denominator))
            return 1-ratio + Fraction(ctx.next_minus(low.ln()))

    # The tangent minorizes the weighted sum, not each individual activity.
    gap, _ = _stability_gap(drives[0]+tangent(r), drives[1]+tangent(s), xs)
    return dict(excluded=gap > 0, gap_J_mol_lower=eq.outward(max(0,gap)*Fraction(R)*Fraction(cold), True),
                basis="Original UNIFAC. Lower bound on additional stabilization required against pure "
                      "phases. Zero leaves stability unresolved. Check actual liquid activities and phase identity.")


def _activity_stability(pair, counts, parameters, drives, xs, ts, grid):
    """A necessary condition across a rectangle, with no assumption of a stable single liquid."""
    fix = ("Give a group table and activity_grid with positive integer x_slices and temperature_slices "
           "covering at most 256 rectangles. Narrow the bath or the liquid assay if unresolved.")
    check(isinstance(grid, dict) and grid.keys() == {"x_slices", "temperature_slices"}
          and all(type(n) is int and n > 0 for n in grid.values())
          and grid["x_slices"] * grid["temperature_slices"] <= 256, "invalid activity grid", fix)
    pure, matrix, modified = _binary_activity_data(pair, counts, parameters)
    if not modified:
        check(all(abs(a) <= 700*Fraction(ts[0]) for row in matrix for a in row),
              "interaction outside numerical range", fix)

    def divide(bounds, n):
        a, b = map(Fraction, bounds)
        if a == b:
            return [(a, b)]
        edges = [a+(b-a)*i/n for i in range(n+1)]
        return list(zip(edges, edges[1:]))

    compositions = divide(xs, grid["x_slices"])
    temperatures = divide(ts, grid["temperature_slices"])
    energies, potentials, remaining = [], [], []
    for bath in temperatures:
        for lo, hi in compositions:
            # Bound ln(gamma) alone, leaving the singular ideal log for
            # the analytic entropy minimum. The absent species has zero
            # weight at a pure end and the present one has gamma = 1.
            if lo == 1 or hi == 0:
                g = mu = drives[0 if lo == 1 else 1]
            else:
                a, _ = _coefficient_box(pure, matrix, bath, (lo, hi), modified=modified)
                b, _ = _coefficient_box(pure[::-1], matrix, bath, (1-hi, 1-lo), modified=modified)
                g, mu = _stability_gap(drives[0]+a, drives[1]+b, (lo, hi))
            # The largest present component gap is at least the mean.
            energies.append(g)
            potentials.append(max(g, mu))
            if max(g, mu) <= 0:
                remaining.append(dict(temperature_interval_K=_out(bath), x_first_interval=_out((lo, hi))))
    scale = Fraction(R)*Fraction(ts[0])
    energy, component = min(energies), min(potentials)
    return dict(model="Dortmund_UNIFAC" if modified else "original_UNIFAC",
                x_slices=len(compositions), temperature_slices=len(temperatures),
                boxes=len(energies), unresolved_boxes=len(remaining), unresolved_regions=remaining,
                excluded=component > 0, bulk_excluded=energy > 0,
                gap_J_mol_lower=eq.outward(max(0, energy)*scale, True),
                largest_component_gap_J_mol_lower=eq.outward(max(0, component)*scale, True),
                basis="Lower bounds relative to the pure competitors over the supplied liquid composition "
                      "and temperature ranges. One present component can exclude the liquid even when "
                      "the average gap is inconclusive. Zero does not establish stability or coexistence.")


def liquid_stability(pair, pressure_Pa, temperature_interval_K, x_first_interval=None, *, phases=None, cards=None,
                     counts=None, parameters=None, activity_grid=None):
    """Necessary stabilization against pure phases, even with unknown liquid composition."""
    pair_check(pair)
    pure = cards if phases is None else phases
    check(bounded(pressure_Pa, 1e-9, 1e12) and (cards is None) != (phases is None)
          and isinstance(pure, dict) and pure.keys() == set(pair),
          "supply either phase functions or pure cards for this pair at one pressure", eq.REPAIR)
    ts = temperature_interval_K
    xs = [0, 1] if x_first_interval is None else x_first_interval
    check(isinstance(ts, list) and len(ts) == 2 and all(bounded(t, 1e-6, 1e6) for t in ts)
          and ts[0] <= ts[1] and isinstance(xs, list) and len(xs) == 2
          and all(bounded(x, 0, 1) for x in xs) and xs[0] <= xs[1],
          "invalid liquid stability interval",
          "Supply ordered kelvin bounds and optionally the liquid mole fraction range, never a bulk feed.")
    drives, competition, positive_heat = [], {}, {}
    for key in pair:
        if cards is not None:
            card = cards[key]
            if isinstance(card, dict) and card.keys() == {"forms"}:
                forms = card["forms"]
                competition[key] = _form_screen(forms, pressure_Pa, ts)
                drives.append(max(_card_drive(p, pressure_Pa, ts) for p in forms.values()))
            elif isinstance(card, dict) and "positive_fusion_to_K" in card:
                drives.append(_positive_heat_drive(card, pressure_Pa, ts))
                positive_heat[key] = card["positive_fusion_to_K"]
            else:
                drives.append(_card_drive(card, pressure_Pa, ts))
            continue
        check(eq.valid_phase_data(phases[key]) and phases[key]["pressure_Pa"] == pressure_Pa,
              "incompatible phase identities or pressures", eq.REPAIR)
        # With positive fusion enthalpy the highest saturation activity
        # occurs at the hot end, even across changes of the stable solid.
        # Pure liquid is itself a competitor, so activity cannot exceed 1.
        hot = eq.phase_activity(key, phases[key], ts)["points"][-1]
        drives.append(max(Fraction(0), -Fraction(hot["ln_activity_interval"][1])))
    energy, component = _stability_gap(*drives, xs)
    group = {}
    if activity_grid is None and isinstance(parameters, dict) and parameters.get("model") == "dortmund":
        activity_grid = dict(x_slices=32, temperature_slices=1)
    if activity_grid is not None:
        group["group_stability"] = _activity_stability(pair, counts, parameters, drives, xs, ts, activity_grid)
    elif counts is not None or parameters is not None:
        group["group_stability"] = _group_stability(pair, counts, parameters, drives, xs, ts[0])
    if positive_heat:
        # For each present component, μ_liq <= μ_pure competitor.
        # Retain the least demanding composition and energy endpoints.
        bounds = {}
        for i, key in enumerate(pair):
            shift = eq.mixing_shift(xs[i], i)
            if shift is not None:
                upper_log = -drives[i] - shift[0]/Fraction(R)
                bounds[key] = dict(ln_gamma_upper=eq.outward(upper_log, False),
                                   excess_mu_J_mol_upper=eq.outward(
                                       upper_log*Fraction(R)*Fraction(ts[int(upper_log > 0)]), False))
        group.update(positive_fusion_to_K=positive_heat, component_limits=bounds,
                     heat_assumption="Constant liquid minus solid heat capacity difference of either sign. "
                                     "Positive fusion heat through the observation and down to each stated floor.")
    # Multiply a dimensionless lower bound by the conservative RT endpoint.
    upper = -energy*Fraction(R)*Fraction(ts[0] if energy > 0 else ts[1])
    return report(pair=pair, pressure_Pa=pressure_Pa, temperature_interval_K=ts,
                  inputs="pure property intervals" if cards is not None else "phase functions",
                  **({"form_competition":competition} if competition else {}), **group,
                  x_first_interval=xs, excess_G_J_mol_upper=eq.outward(upper, False),
                  min_ln_gamma_upper=eq.outward(-component, False),
                  single_pure_drop_J_mol_lower={key:_single_drop(drives[i], drives[1-i], ts[0])
                                                for i, key in enumerate(pair)},
                  ideal_excluded=component > 0,
                  pure_endpoint_excluded=(xs[0] == 1 or xs[1] == 0) and component > 0,
                  basis="Necessary for a stable liquid against accessible pure phases. Negative excess G "
                        "requires stabilization relative to ideal mixing. The activity bound applies to at "
                        "least one present component. Single-species drops in pure G_liquid minus G_solid "
                        "are alternatives assuming ideality, ignoring assay constraints. No phase or mechanism inferred. "
                        "Confirm pressure, phase functions, equilibrium and liquid composition independently.")


def invariant_check(pair, pressure_Pa, observations):
    """How far are the closed temperature intervals from one common invariant?"""
    pair_check(pair)
    fix = ("Supply one pressure and ordered kelvin intervals for the same phase event. "
           "Separate different phase assignments or heating and cooling branches.")
    check(bounded(pressure_Pa, 1e-9, 1e12) and isinstance(observations, list)
          and 1 <= len(observations) <= 1024, "invalid invariant observations", fix)
    events = []
    for i, row in enumerate(observations):
        check(isinstance(row, dict) and row.keys() == {"temperature_K", "pressure_Pa"}
              and bounded(row["pressure_Pa"], 1e-9, 1e12) and row["pressure_Pa"] == pressure_Pa,
              "inconsistent invariant pressure", fix)
        band = row["temperature_K"]
        check(isinstance(band, list) and len(band) == 2 and all(bounded(t, 1, 1000) for t in band)
              and band[0] <= band[1], "invalid temperature interval", fix)
        # Starts sort before ends. A closed interval still contains its
        # last temperature when a second interval begins there.
        events.extend(((band[0], 0, i), (band[1], 1, i)))
    active = peak = 0
    for _, end, _ in sorted(events):
        active += -1 if end else 1
        peak = max(active, peak)
    lower, _, i = max(event for event in events if event[1] == 0)
    upper, _, j = min(event for event in events if event[1] == 1)
    # Adding d on both sides closes the worst gap exactly at d = gap/2.
    extra = max(Fraction(0), (Fraction(lower) - Fraction(upper))/2)
    return report(pair=pair, pressure_Pa=pressure_Pa, readings=len(observations),
                  common_temperature_K=[lower, upper] if lower <= upper else None,
                  conflicting_row_indices=[i, j] if extra else [],
                  minimum_additional_half_width_K=[eq.outward(extra, True), eq.outward(extra, False)],
                  minimum_misses=len(observations)-peak,
                  basis="One fixed-pressure invariant. Zero-based witness indices. No rows discarded. "
                        "A shared additive thermometer offset cannot change the gap. "
                        "Confirm phase assignment, temperature calibration and equilibrium independently.")


def liquidus_shape(pair, pressure_Pa, observations):
    """Test the shape shared by two ordinary opposing liquidus branches, without fitting either."""
    fix = ("Supply one last-solid temperature interval per exact liquid mole fraction at the same "
           "pressure. Resolve composition uncertainty, event definition and thermal history separately.")
    check(isinstance(observations, list) and 1 <= len(observations) <= 1024
          and all(isinstance(row, dict) and row.keys() == {"pressure_Pa","temperature_K","x_first"}
                  and bounded(row["x_first"], 0, 1) for row in observations),
          "invalid liquidus readings", fix)
    invariant = invariant_check(pair, pressure_Pa,
        [dict(pressure_Pa=row["pressure_Pa"], temperature_K=row["temperature_K"]) for row in observations])
    # A single-valued curve has to satisfy every interval at a repeated x.
    # Keep original row indices so a conflict names the actual measurements.
    bounds = {}
    for i, row in enumerate(observations):
        x = row["x_first"]
        lo, hi = row["temperature_K"]
        lower, upper = bounds.get(x, ((lo,i),(hi,i)))
        bounds[x] = max(lower,(lo,i)), min(upper,(hi,i))
    xs = sorted(bounds)

    def running_min(order):
        best = {}
        current = bounds[order[0]][1]
        for x in order:
            current = best[x] = min(current, bounds[x][1])
        return best

    # Every valley lies below the left running minimum up to its turn
    # and the right running minimum after it. The larger of the two is
    # itself a valley, hence the greatest feasible curve under the uppers.
    left, right = running_min(xs), running_min(xs[::-1])
    after = before = None
    extra, witness = Fraction(0), []
    for x in xs:
        (lo,i), (hi,j) = bounds[x]
        if lo > right[x][0]:
            after = x
        if lo > left[x][0] and before is None:
            before = x
        ceiling = max(left[x][0], right[x][0])
        needed = (Fraction(lo)-Fraction(ceiling))/2
        if needed > extra:
            extra = needed
            witness = [j,i] if hi == ceiling else [left[x][1],i,right[x][1]]
    return report(pair=pair, pressure_Pa=pressure_Pa, readings=len(observations), distinct_fractions=len(xs),
                  invariant=invariant, curve_excluded=extra > 0, conflicting_row_indices=witness,
                  minimum_additional_half_width_K=_out((extra,extra)),
                  turn_after_x_first=None if extra else after, turn_before_x_first=None if extra else before,
                  basis="Nonincreasing then nondecreasing, allowing ties or a missing branch. Turn bounds "
                        "are strict when present. One exact liquid composition per row. Uniform extra width "
                        "applies independently to each temperature. Zero-based indices. No event identified.")


def _liquidus_reading(row, pressure, fields, fix):
    check(isinstance(row,dict) and row.keys() == fields
          and bounded(row["pressure_Pa"], 1e-9, 1e12) and row["pressure_Pa"] == pressure,
          "inconsistent pressure or reading", fix)
    ts, x = row["temperature_K"], row["x_first"]
    xs = x if isinstance(x,list) else [x,x]
    check(isinstance(ts,list) and len(ts) == len(xs) == 2 and all(bounded(t,1,1000) for t in ts)
          and ts[0] <= ts[1] and all(bounded(v,0,1) for v in xs) and xs[0] <= xs[1],
          "invalid temperature or mole fraction", fix)
    return tuple(map(Fraction,ts)), xs


def _boltzmann_bound(loss, upper):
    """Directed bound on exp(-loss) for nonnegative dimensionless loss."""
    if not loss:
        return Fraction(1)
    with localcontext() as ctx:
        ctx.prec = 60
        toward = ctx.next_plus if upper else ctx.next_minus
        # Negate the integer before conversion. Unary minus on a Decimal
        # would round a long numerator before the division.
        arg = toward(Decimal(-loss.numerator)/Decimal(loss.denominator))
        return min(Fraction(1), Fraction(toward(arg.exp())))


def _residual_bound(y, z, a, t, upper):
    """Tangent excess of -y ln(p+(1-p)y) at bulk y, evaluated at pure z."""
    if y == z or not a:
        return Fraction(0)
    # Curvature magnitude (1-(p/d)^2)/y decreases with p, as
    # does the tangent excess. Round p down for the upper bound.
    p = _boltzmann_bound(Fraction(a)/t, not upper)
    d = p+(1-p)*y
    ratio = (p+(1-p)*z)/d
    return max(0, z*_ln_bound(ratio, upper) + y*(1-p)*(y-z)/d)


def _group_totals(rows, subs):
    # Reconstruct exactly from the same decoded inputs, avoiding rounded
    # group sums in the outward bounds on each partial activity.
    # Match Groups.a, whose interaction axes contain only exposed main
    # groups. A buried carbon still contributes to the molecular volume.
    main = sorted({subs[k][0] for row in rows for k in row if subs[k][2]})
    def totals(row):
        r = sum(n*Fraction(subs[k][1]) for k,n in row.items())
        area = [sum(n*Fraction(subs[k][2]) for k,n in row.items() if subs[k][0] == g) for g in main]
        return r, sum(area), area

    return [totals(row) for row in rows]


def _volume_ratio_bounds(s, r):
    """Enclose (s/r)**(3/4) on a dyadic grid using exact integer roots."""
    fourth = (s/r)**3
    scale = 1 << 96
    scaled = fourth*scale**4
    lo = isqrt(isqrt(scaled.numerator//scaled.denominator))
    return Fraction(lo, scale), Fraction(lo + int(lo**4 != scaled), scale)


def _dortmund_loss(terms, ts):
    """Enclose A/T + B + CT including any extremum strictly inside the interval."""
    a, b, c = terms
    l, h = ts
    # In the quadratic Bernstein basis the numerator A + BT + CT^2
    # and denominator T have three coefficients each. The ratio is
    # a convex combination of their ratios because T is positive.
    controls = (a/l+b+c*l, 2*(a+c*l*h)/(l+h)+b, a/h+b+c*h)
    check(max(map(abs, controls)) <= 700, "interaction outside numerical range",
          "Narrow the temperature interval or check the directed interaction units.")
    return min(controls), max(controls)


def _binary_activity_data(pair, counts, parameters):
    """Bind the same directed matrix and exact group sums for both interval calculations."""
    _, bulk = _solute_models(pair, counts, parameters)
    pure = _group_totals([counts[k] for k in pair], parameters["subgroups"])
    matrix = [[tuple(map(Fraction, terms)) if bulk.modified else Fraction(terms[0]) for terms in row]
              for row in zip(*bulk.interactions, strict=True)]
    return pure, matrix, bulk.modified


def _solute_box(pure, interactions, ts, xs, *, modified=False):
    """UNIFAC ln(a_first) for a fixed binary over a temperature/composition box."""
    lo, hi = _coefficient_box(pure, interactions, ts, xs, modified=modified)
    return _ln_bound(xs[0], False)+lo, _ln_bound(xs[1], True)+hi


def _coefficient_box(pure, interactions, ts, xs, *, modified=False):
    """Bound ln(gamma_first), including pure and infinite-dilution compositions."""
    r, q, area = pure[0]
    s, u, other = pure[1]
    sizes, shapes, bulk = [], [], []
    volumes = _volume_ratio_bounds(s, r) if modified else (s/r,)
    for x in xs:
        v = r/(x*r+(1-x)*s)
        mean = x*q+(1-x)*u
        sizes.extend(1/(x+(1-x)*w) for w in volumes)
        shapes.append(v*mean/q)
        bulk.append([(x*a+(1-x)*b)/mean for a, b in zip(area, other, strict=True)])

    def penalty(ratios, upper):
        # z - 1 - ln z has its minimum at one. Each ratio is
        # linear-fractional in x, so its range is set by the endpoints.
        if not upper and min(ratios) <= 1 <= max(ratios):
            return Fraction(0)
        return (max if upper else min)(_capacity_factor(1, z, upper) for z in ratios)

    def factor(a, shift, upper):
        # The ratio of two Boltzmann factors uses the difference of
        # their polynomials before any bounds or rounding.
        if modified:
            terms = [p-q for p, q in zip(a, shift, strict=True)]
            loss = _dortmund_loss(terms, ts)[int(not upper)]
        else:
            delta = a-shift
            loss = delta/ts[int(upper == (delta >= 0))]
        if loss < 0:
            return 1/_boltzmann_bound(-loss, not upper)
        return _boltzmann_bound(loss, upper)

    columns = list(zip(*interactions))
    factors = {}
    zero = (0, 0, 0) if modified else 0

    def weights(column, shift, upper):
        key = (column, shift, upper)
        if key not in factors:
            factors[key] = [factor(a, shift, upper) for a in column]
        return factors[key]

    def mix(theta, psi):
        return sum(a*b for a, b in zip(theta, psi, strict=True))

    def residual(thetas, upper):
        # ln Gamma_i = 1 - ln D_i - sum_j theta_j psi_ij / D_j.
        # Divide D_j by psi_ij before bounding it. The resulting
        # theta_j / sum_k(theta_k exp(-(a_kj-a_ij)/T)) is again
        # linear-fractional in x after bounding the exponentials.
        total = Fraction(0)
        for i, first in enumerate(area):
            if not first:
                continue
            den = (min if upper else max)(mix(z, weights(columns[i], zero, not upper)) for z in thetas)
            term = 1-_ln_bound(den, not upper)
            for j, col in enumerate(columns):
                psi = weights(col, col[i], upper)
                term -= (min if upper else max)(z[j]/mix(z, psi) for z in thetas)
            total += first*term
        return total

    ref = [[v/q for v in area]]
    def bound(upper):
        comb = -penalty(sizes, not upper)+5*q*penalty(shapes, upper)
        return comb+residual(bulk, upper)-residual(ref, not upper)

    return bound(False), bound(True)


def _conflict_chains(times, activities, *, strict_growth=False):
    """Minimum chain cover via bipartite matching. Every chain allows at most one hit."""
    def reversed_order(a, b):
        return a >= b if strict_growth else a > b

    edges = [[j for j, (start, _) in enumerate(times)
              if end < start and reversed_order(activities[i][0], activities[j][1])]
             for i, (_, end) in enumerate(times)]
    previous = {}

    def extend(i, seen):
        for j in edges[i]:
            if j not in seen:
                seen.add(j)
                if j not in previous or extend(previous[j], seen):
                    previous[j] = i
                    return True
        return False

    for i in range(len(times)):
        extend(i, set())
    following = {i: j for j, i in previous.items()}
    chains = []
    for i in range(len(times)):
        if i not in previous:
            chain = [i]
            while chain[-1] in following:
                chain.append(following[chain[-1]])
            chains.append(chain)
    return chains


def _constant_heat_ceiling(times, activities, *, pure=None):
    """Maximum overlap of relaxed strips in h = H/R >= 0 and s = S/R."""
    left_limit, right_limit = Fraction(0), None
    mandatory = None
    if pure is not None:
        tm_low, tm_high, h_low, h_high = pure
        left_limit, right_limit = h_low/Fraction(R), h_high/Fraction(R)
        mandatory = (0, 1/tm_high, 0, 1/tm_low)
    strips = [(a, 1/hi, b, 1/lo, left_limit, right_limit)
              for (lo, hi), (a, b) in zip(times, activities, strict=True)]
    return _strip_ceiling(strips, mandatory=mandatory)


def _strip_ceiling(strips, *, mandatory=None, positive=False):
    """Maximum overlap of a+b*h <= s <= c+d*h, each with its own nonnegative h range."""
    edges = [(a, b) for a, b, *_ in strips]
    if mandatory is not None:
        # The required band can supply the highest lower edge but never counts as a hit.
        edges.append(mandatory[:2])
    best = 0
    # At fixed h, slide s down until it touches the highest lower edge
    # of the selected strips. On each such line a strip covers an interval
    # in h, so it suffices to count overlaps along every lower edge.
    for p, q in edges:
        constraints = ()
        if mandatory is not None:
            e, f, g, j = mandatory
            constraints = ((f-q, p-e), (q-j, g-p))
        events = []
        for a, b, c, d, left, right in strips:
            # a+b*h <= p+q*h <= c+d*h
            for slope, rhs in ((b-q, p-a), (q-d, c-p), *constraints):
                if slope < 0:
                    left = max(left, rhs/slope)
                elif slope > 0:
                    end = rhs/slope
                    right = end if right is None else min(right, end)
                elif rhs < 0:
                    break
            else:
                if right is None or (left <= right and (not positive or right > 0)):
                    events.append((left, -1))  # closed intervals start before ties end
                    if right is not None:
                        events.append((right, 1))
        active = 0
        for _, delta in sorted(events):
            active -= delta
            best = max(best, active)
    return best


def _heat_limits(times, activities, hits):
    """Necessary conditions on any common positive fusion heat for the requested hit count."""
    result = dict(required_hits=hits, constant_heat_hit_ceiling=_constant_heat_ceiling(times, activities))
    # If H_fus/R > h throughout, ln(a_sat) + h/T must increase.
    # For each disjoint pair of temperature windows find the h where
    # the relaxed activity bounds first force a contradiction.
    critical = sorted({max(Fraction(0), (activities[j][1]-activities[i][0])/(1/end-1/start))
                       for i, (_, end) in enumerate(times)
                       for j, (start, _) in enumerate(times) if end < start})

    def cover(h):
        adjusted = [(a+h/hi, b+h/lo) for (lo, hi), (a, b) in zip(times, activities, strict=True)]
        return _conflict_chains(times, adjusted, strict_growth=True)

    lo, hi = 0, len(critical)
    while lo < hi:
        mid = (lo+hi)//2
        if len(cover(critical[mid])) < hits:
            hi = mid
        else:
            lo = mid+1
    threshold = critical[lo] if lo < len(critical) else None
    if threshold is not None:
        result.update(minimum_fusion_heat_upper_J_mol=eq.outward(threshold*Fraction(R), False),
                      limiting_chains=[c for c in cover(threshold) if len(c) > 1])
    return result


def _anchored_heat_limits(times, activities, reference, hits):
    """Bound the mean fusion heat between each solution temperature and pure melting."""
    fix = ("Supply pure tm_K and fusion_J_mol intervals at the same pressure, with all "
           "solution windows strictly below the pure melting interval.")
    check(isinstance(reference, dict) and reference.keys() == {"tm_K", "fusion_J_mol"}
          and all(isinstance(v, list) and len(v) == 2 and all(bounded(z, 1e-9, 1e12) for z in v)
                  and v[0] <= v[1] for v in reference.values())
          and max(t for _, t in times) < reference["tm_K"][0], "invalid pure fusion reference", fix)
    tm_low, tm_high = map(Fraction, reference["tm_K"])
    h_low, h_high = map(Fraction, reference["fusion_J_mol"])
    # Integrate d ln(a_sat)/d(1/T) = -H_fus/R to ln(a_sat(Tm)) = 0.
    # A hit requires negative ln(a). Use the widest reciprocal gap for
    # the lower bound, the narrowest for the upper bound. Relaxing Tm
    # independently for each row can only make the ceiling more generous.
    means = {}
    for i, ((cold, warm), (a, b)) in enumerate(zip(times, activities, strict=True)):
        if a < 0:
            means[i] = (max(0, -b)*Fraction(R)/(1/cold-1/tm_high),
                        -a*Fraction(R)/(1/warm-1/tm_low))

    def monotone(increasing):
        # Moving the cold endpoint toward Tm removes the coldest part
        # of the path, so a monotone H and its path mean have the same
        # order in T. Include the measured endpoint as a mandatory limit.
        rows = {i: (l, min(u, h_high)) if increasing else (-u, -max(l, h_low))
                for i, (l, u) in means.items()}
        keep = [i for i, (l, u) in rows.items() if l <= u]
        windows = [times[i] for i in keep]
        chains = _conflict_chains(windows, [rows[i] for i in keep])
        witness = "mean_heat"
        positive = _conflict_chains(windows, [activities[i] for i in keep])
        if len(positive) < len(chains):
            chains, witness = positive, "log_activity"
        return dict(hit_ceiling=len(chains), witness=witness, excluded=sorted(set(range(len(times)))-set(keep)),
                    conflicting_chains=[[keep[k] for k in c] for c in chains if len(c) > 1])

    constant = _constant_heat_ceiling(times, activities, pure=(tm_low, tm_high, h_low, h_high))
    result = dict(nonnegative_log_activity_excluded=[i for i in range(len(times)) if i not in means],
                  mean_heat_J_mol=[_out(means[i]) if i in means else None for i in range(len(times))],
                  constant_heat_hit_ceiling=constant,
                  nondecreasing_heat=monotone(True), nonincreasing_heat=monotone(False))
    if hits is not None and hits <= len(means):
        # At least one of any k hits has lower endpoint >= the k-th
        # smallest lower endpoint. A mean cannot exceed the peak heat.
        peak = sorted(l for l, _ in means.values())[hits-1]
        result["maximum_fusion_heat_lower_J_mol"] = eq.outward(peak, True)
    return result


def _solute_activities(solute, observations, counts, parameters, temperature_slices, fix):
    """Binary liquid ln(a) bounds, independent of saturation and crystal state."""
    check((counts is None) == (parameters is None), "expected both group counts and parameters", fix)
    times, activities, models = [], [], {}
    modified = isinstance(parameters, dict) and parameters.get("model") == "dortmund"
    for row in observations:
        check(isinstance(row, dict) and row.keys() == {"solvent", "x_solute", "temperature_K"}
              and eq.identifier(row["solvent"]) and row["solvent"] != solute, "invalid solvent row", fix)
        for key, lo, hi in (("temperature_K", 1, 1e4), ("x_solute", 1e-12, 1-1e-12)):
            v = row[key]
            check(isinstance(v, list) and len(v) == 2 and all(bounded(z, lo, hi) for z in v)
                  and v[0] <= v[1], "invalid solute interval", fix)
        ts = tuple(map(Fraction, row["temperature_K"]))
        xs = tuple(map(Fraction, row["x_solute"]))
        times.append(ts)
        if counts is None:
            activities.append((_ln_bound(xs[0], False), _ln_bound(xs[1], True)))
            continue
        solvent = row["solvent"]
        if solvent not in models:
            pair = [solute, solvent]
            check(isinstance(counts, dict) and counts.keys() >= set(pair), "missing species counts", fix)
            selected = {k: counts[k] for k in pair}
            pure, matrix, _ = _binary_activity_data(pair, selected, parameters)
            models[solvent] = pure, matrix
        pure, interactions = models[solvent]
        slices = temperature_slices if ts[0] != ts[1] else 1
        knots = [ts[0]+(ts[1]-ts[0])*k/slices for k in range(slices+1)]
        bounds = [_solute_box(pure, interactions, (lo, hi), xs, modified=modified)
                  for lo, hi in zip(knots, knots[1:])]
        activities.append((min(a for a, _ in bounds), max(b for _, b in bounds)))

    model = "Dortmund_UNIFAC" if modified else "original_UNIFAC"
    return times, activities, "ideal" if counts is None else model


def solute_order(solute, pressure_Pa, observations, counts=None, parameters=None, *,
                 temperature_slices=1, required_hits=None, fusion_reference=None):
    """Upper bound on joint consistency without specifying the pure solute fusion law."""
    fix = ("Supply one pressure, one common pure solute solid and binary liquid mole fraction "
           "and temperature intervals. Check phase identities and solvent activities.")
    check(eq.identifier(solute) and bounded(pressure_Pa, 1e-9, 1e12) and isinstance(observations, list)
          and 2 <= len(observations) <= 256, "invalid solute experiment", fix)
    check(type(temperature_slices) is int and 1 <= temperature_slices <= 16
          and (required_hits is None or type(required_hits) is int and 1 <= required_hits <= len(observations)),
          "invalid subdivision or hit target", "Use 1 to 16 slices and a hit target within the panel size.")
    times, activities, model = _solute_activities(solute, observations, counts, parameters, temperature_slices, fix)
    chains = _conflict_chains(times, activities)
    details = {}
    if temperature_slices > 1:
        details["temperature_slices"] = temperature_slices
    if required_hits is not None:
        details["heat_limits"] = _heat_limits(times, activities, required_hits)
    if fusion_reference is not None:
        details["anchored_heat_limits"] = _anchored_heat_limits(times, activities, fusion_reference, required_hits)
    return report(solute=solute, pressure_Pa=pressure_Pa, model=model,
                  **details,
                  rows=len(times), maximum_possible_hits_upper_bound=len(chains),
                  minimum_misses_lower_bound=len(times)-len(chains),
                  conflicting_chains=[c for c in chains if len(c) > 1],
                  ln_activity_intervals=list(map(_out, activities)),
                  basis="Zero-based row indices. One common pure solid reference with positive fusion "
                        "heat throughout. Temperature increases and activity decreases along each "
                        "chain, so at most one row per chain can agree. Compatibility is not established.")


def solubility_order(pair, pressure_Pa, observations):
    """Within a binary, test ordinary solubility order without an activity or fusion model."""
    pair_check(pair)
    fix = ("Supply temperature and dissolved first-component mole fraction intervals for one "
           "binary. Verify pressure, purity, phases and a common increasing equilibrium branch.")
    check(bounded(pressure_Pa, 1e-9, 1e12) and isinstance(observations, list)
          and 2 <= len(observations) <= 256, "invalid solubility series", fix)
    times, fractions = [], []
    for row in observations:
        check(isinstance(row, dict) and row.keys() == {"temperature_K", "x_first"},
              "invalid binary observation", fix)
        for key, target, low, high in (("temperature_K", times, 1, 1e4), ("x_first", fractions, 0, 1)):
            band = row[key]
            check(isinstance(band, list) and len(band) == 2 and all(bounded(x, low, high) for x in band)
                  and band[0] <= band[1], "invalid solubility interval", fix)
            target.append(tuple(map(Fraction, band)))

    # At fixed pressure, d ln x / dT = partial_fusion_H / (RT^2 * activity_log_slope).
    # Positive partial fusion heat and positive liquid curvature give the sign.
    # The most separated pair can differ for the two axes.
    conflicts = [(fractions[i][0]-fractions[j][1], cold-warm, i, j)
                 for i, (_, warm) in enumerate(times) for j, (cold, _) in enumerate(times)
                 if warm < cold and fractions[i][0] > fractions[j][1]]
    chains = _conflict_chains(times, fractions)

    def witness(axis):
        if not conflicts:
            return None
        worst = max(conflicts, key=lambda row: row[axis])
        return dict(rows=list(worst[2:]), gap_lower=eq.outward(worst[axis], True),
                    uniform_half_width_lower=eq.outward(worst[axis]/2, True))

    return report(pair=pair, pressure_Pa=pressure_Pa, rows=len(times), conflicting_pairs=len(conflicts),
                  conflicting_chains=[c for c in chains if len(c) > 1],
                  minimum_misses_lower_bound=len(times)-len(chains), x_first=witness(0), temperature_K=witness(1),
                  basis="Zero-based rows from cold to warm. One stable branch with positive partial fusion heat. "
                        "Each width is extra on every row when widening only that axis. "
                        "Overlapping or touching intervals do not establish order.")


def solute_bath(solute, pressure_Pa, T_K, observations, counts=None, parameters=None, *,
                heat_upper_J_mol=None, temperature_slices=1):
    """Test whether saturated solutions can share one pure solid chemical potential."""
    fix = ("Supply one bath, one pure solute solid and liquid composition intervals. "
           "For uncertain temperatures bound positive fusion heat over the entire range.")
    check(bounded(T_K, 1, 1e4) and (heat_upper_J_mol is None or bounded(heat_upper_J_mol, 1e-9, 1e12)),
          "invalid bath or heat bound", fix)
    result = solute_order(solute, pressure_Pa, observations, counts, parameters,
                          temperature_slices=temperature_slices)
    bath = Fraction(T_K)
    limits = []
    for row, bounds in zip(observations, result["ln_activity_intervals"], strict=True):
        cold, warm = map(Fraction, row["temperature_K"])
        check(heat_upper_J_mol is not None or cold == warm == bath,
              "need a heat bound to move a saturation observation to another temperature", fix)
        # Integrate d ln(a_sat)/dT = H_fus/(R T^2) only in the direction
        # allowed by the row. The heat may vary arbitrarily within its bound.
        h = Fraction(heat_upper_J_mol or 0)/Fraction(R)
        left = Fraction(bounds[0])+h*min(0, 1/warm-1/bath)
        right = Fraction(bounds[1])+h*max(0, 1/cold-1/bath)
        limits.append((left, right))
    low = max(range(len(limits)), key=lambda i: limits[i][0])
    high = min(range(len(limits)), key=lambda i: limits[i][1])
    gap = max(0, limits[low][0]-limits[high][1])
    ceiling = max(sum(l <= x <= u for l, u in limits) for x, _ in limits)
    return report(solute=solute, pressure_Pa=pressure_Pa, T_K=T_K, model=result["model"],
                  heat_upper_J_mol=heat_upper_J_mol, rows=len(limits),
                  bath_ln_activity_intervals=list(map(_out, limits)),
                  maximum_possible_hits_upper_bound=ceiling, minimum_misses_lower_bound=len(limits)-ceiling,
                  conflicting_rows=[low, high] if gap else [],
                  potential_gap_lower_J_mol=eq.outward(gap*Fraction(R)*bath, True),
                  basis="Zero-based rows. One common pure solid at fixed pressure. Positive fusion heat. "
                        "No liquid stability filter. Overlap alone cannot establish equilibrium.")


def _group_activity_bounds(pair, counts, parameters, ts, fractions):
    """Original UNIFAC ln(a_i) over independent T and liquid composition intervals."""
    known = {k:counts[k] for k in pair}
    groups, _ = group_models(pair, known, parameters)
    check(len(groups.a) <= 2 and all(a >= 0 for row in groups.a for a in row),
          "unsupported transfer interactions",
          "Supply at most two active main groups with nonnegative directed interactions.")
    pure = _group_totals([known[k] for k in pair], parameters["subgroups"])
    def bound(i, upper):
        lo, hi = fractions[pair[i]]
        x = hi if upper else lo
        if x is None:
            return None
        r, q, area = pure[i]
        s, u, other = pure[1-i]
        # Size contribution grows to zero with x. Shape and residual
        # shrink to zero, so take their opposite endpoints. Residual
        # is largest at low T. Missing lower x means a pure partner.
        size = -_capacity_factor(Fraction(1), r/(x*r+(1-x)*s), not upper)
        w = (lo or 0) if upper else hi
        bulk = w*q+(1-w)*u
        ratio = r*bulk/(q*(w*r+(1-w)*s))
        shape = 5*q*_capacity_factor(Fraction(1), ratio, upper)
        residual = 0
        if len(groups.a) == 2:
            for j in range(2):
                y = (w*area[j]+(1-w)*other[j])/bulk
                z = area[j]/q
                residual += q*_residual_bound(y,z,groups.a[1-j][j],ts[0 if upper else 1],upper)
        return _ln_bound(x,upper) + size + shape + residual

    return {k:(bound(i,False), bound(i,True)) for i,k in enumerate(pair)}


def _mixed_solid_requirement(margins, cold_end):
    # At the warmer event, mu_i(liquid) lies at least RT*margin_i
    # below the corresponding pure crystal. Weight by any candidate
    # crystal composition. Only the second test assumes ideal mixing.
    required = Fraction(R)*cold_end*min(margins.values())
    a,b = margins
    u,v = (_boltzmann_bound(m, True) for m in margins.values())
    ranges = {a:_out((1-v,u)), b:_out((1-u,v))} if u+v >= 1 else None
    return dict(stabilization_J_mol_lower=eq.outward(required, True),
                ideal_solid_excluded=ranges is None, ideal_solid_mole_fraction_limits=ranges)


def _insertion_ratio(cold, warm, temperatures):
    """Upper bound on cold / warm for all positive decreasing pure paths.

    Each map contains lower or upper coefficients of the same binary Y(T)'s.
    Order the actual anchor temperatures. A decreasing positive Y is a positive
    baseline plus nonnegative jumps on cold prefixes. A ratio bound on each
    prefix therefore holds on their sum. At most four distinct anchors occur.
    """
    keys = sorted(cold.keys() | warm.keys())
    best = Fraction(0)
    for mask in range(1, 1 << len(keys)):
        inside = [k for i, k in enumerate(keys) if mask & (1 << i)]
        cut = max(temperatures[k][0] for k in inside)
        # Equal temperatures cannot straddle a jump. Shared anchors always
        # enter both sums at once, even when their temperature bands are wide.
        if any(temperatures[k][1] <= cut for k in keys if k not in inside):
            continue
        num = sum(cold.get(k, 0) for k in inside)
        den = sum(warm.get(k, 0) for k in inside)
        if not den:
            return None
        best = max(best, num/den)
    return best


def insertion_order(solute, pressure_Pa, anchors, mixtures):
    """Test q_mix = z q_a + (1-z) q_b without choosing pure fusion data."""
    fix = ("Supply one common pure last solid at fixed pressure. Identify each binary anchor, "
           "the solvent-only mole share of the first anchor and the solute mole fraction in each liquid.")
    check(eq.identifier(solute) and bounded(pressure_Pa, 1e-9, 1e12)
          and isinstance(anchors, dict) and 2 <= len(anchors) <= 64
          and isinstance(mixtures, dict) and 1 <= len(mixtures) <= 64
          and not anchors.keys() & mixtures.keys(), "invalid insertion experiment", fix)
    temperatures, fractions, terms = {}, {}, {}

    def interval(v, low, high):
        check(isinstance(v, list) and len(v) == 2 and all(bounded(a, low, high) for a in v)
              and v[0] <= v[1], "invalid insertion interval", fix)
        return tuple(map(Fraction, v))

    for key, row in (anchors | mixtures).items():
        extra = {"solvent"} if key in anchors else {"binary", "first_share"}
        check(eq.identifier(key) and isinstance(row, dict)
              and row.keys() == {"temperature_K", "x_solute"} | extra, "invalid insertion row", fix)
        temperatures[key] = interval(row["temperature_K"], 1e-6, 1e6)
        fractions[key] = interval(row["x_solute"], 1e-15, 1-1e-15)
    for key, row in anchors.items():
        check(eq.identifier(row["solvent"]) and row["solvent"] != solute, "invalid solvent", fix)
        terms[key] = ({key: Fraction(1)}, {key: Fraction(1)})
    for key, row in mixtures.items():
        pair = row["binary"]
        check(isinstance(pair, list) and len(pair) == 2 and all(eq.identifier(k) and k in anchors for k in pair)
              and anchors[pair[0]]["solvent"] != anchors[pair[1]]["solvent"],
              "need two binary anchors with distinct solvents", fix)
        z, u = interval(row["first_share"], 1e-15, 1-1e-15)
        # Y_mix = sum(z_i x_i Y_i) / x_mix. Independent outward
        # coefficient bounds relax shared composition errors conservatively.
        terms[key] = tuple({k: share * fractions[k][i] / fractions[key][1-i]
                            for k, share in zip(pair, weights, strict=True)}
                           for i, weights in enumerate(((z, 1-u), (u, 1-z))))

    conflicts = []
    compared = 0
    for cold in sorted(terms):
        for warm in sorted(terms):
            gap = temperatures[warm][0] - temperatures[cold][1]
            if gap <= 0 or (cold in anchors and warm in anchors):
                continue
            compared += 1
            ratio = _insertion_ratio(terms[cold][1], terms[warm][0], temperatures)
            if ratio is None or ratio > 1:
                continue
            # If each predicted ternary q can move by a relative amount d,
            # require ratio*(1+d) > 1-d. Binary readings never get a correction.
            scale = (ratio if cold in mixtures else 0) + int(warm in mixtures)
            conflicts.append(dict(cold=cold, warm=warm, gap_K_lower=eq.outward(gap, True),
                                  cold_over_warm_upper=eq.outward(ratio, False),
                                  relative_change_required_above=eq.outward((1-ratio)/scale, True)))
    return report(solute=solute, pressure_Pa=pressure_Pa, anchors=len(anchors), mixtures=len(mixtures),
                  ordered_pairs=compared, conflicts=conflicts, excluded=bool(conflicts),
                  basis="Necessary pairwise test. One liquid, same pure solid path and positive fusion heat. "
                        "Fixed binary references and locally constant inverse activity coefficients. "
                        "Relative change applies only to each predicted mixture inverse activity coefficient. "
                        "No contradiction does not establish joint feasibility.")


def _transfer_conflicts(rows, assigned, *, logarithms=False):
    """Each possible warm last crystal needs its own colder counterexample."""
    conflicts = []
    # A stable colder liquid constrains EVERY species present, including
    # those that were not the assigned solid. Insert it once. For each
    # species keep the greatest lower activity, preferring the colder
    # row in a tie, so a strict temperature gap is never lost.
    order = sorted(range(len(rows)), key=lambda i: rows[i][0][1])
    cursor, best = 0, {}
    for j in sorted(order, key=lambda i: rows[i][0][0]):
        warm, components = rows[j]
        while cursor < len(order) and rows[order[cursor]][0][1] <= warm[0]:
            i = order[cursor]
            cold, other = rows[i]
            for name, (lean, _) in other.items():
                if lean is not None:
                    candidate = lean, -cold[1], i
                    if name not in best or candidate > best[name]:
                        best[name] = candidate
            cursor += 1
        blockers, margins = {}, {}
        for name, (_, rich) in components.items():
            if rich is None or assigned[j] not in (None, name):
                continue
            if name not in best:
                break
            lean, neg_upper, i = best[name]
            gap = warm[0]+neg_upper
            # A point row can enter its own pool. It can never block
            # itself because a temperature tie requires strict reversal.
            if lean < rich or (lean == rich and gap == 0):
                break
            margin = lean-rich if logarithms else max(0, _ln_bound(lean/rich, False))
            margins[name] = margin
            blockers[name] = dict(colder_index=i, temperature_gap_K=eq.outward(gap, True),
                                  ln_activity_cold_over_warm_lower=eq.outward(margin, True))
        else:
            mixed = _mixed_solid_requirement(margins, warm[0]) if len(margins) == 2 else None
            conflicts.append(dict(warmer_index=j, blockers=blockers, mixed_solid=mixed))
    return dict(excluded=bool(conflicts), conflicts=sorted(conflicts, key=lambda c:c["warmer_index"]))


def _ideal_error_floor(rows, assigned):
    """Necessary extra half-width even after allowing arbitrary positive fusion heat curves."""
    best, witness = Fraction(0), None
    for j, ((warm, _), components) in enumerate(rows):
        blockers = {}
        for name, (_, rich) in components.items():
            if rich is None or assigned[j] not in (None, name):
                continue
            # Choose the lowest upper temperature among colder liquids
            # guaranteed at least as rich, independent of row assignment.
            cold, index = min(((hi, i) for i, ((_, hi), other) in enumerate(rows)
                               if name in other and other[name][0] is not None and other[name][0] >= rich),
                              default=(warm, None))
            if cold >= warm:
                break
            blockers[name] = (warm-cold)/2, index
        else:
            # One warm species must saturate. Its required shift cannot
            # be less than the smallest of the per-species requirements.
            error = min(v[0] for v in blockers.values())
            if error > best:
                best = error
                witness = dict(warmer_index=j, colder_indices={k: v[1] for k, v in blockers.items()})
    return dict(additional_half_width_K_lower=eq.outward(best, True), witness=witness)


def liquidus_transfer(pressure_Pa, observations, counts=None, parameters=None, *, error_floor=False):
    """Screen binary last-solid events sharing species, with optional assignments and no pure constants."""
    fix = ("Supply binary species pairs, liquid mole fractions and kelvin intervals at one pressure. "
           "Confirm common species identities, the thermal event and available pure forms independently.")
    check(bounded(pressure_Pa, 1e-9, 1e12) and isinstance(observations, list)
          and 2 <= len(observations) <= 512 and isinstance(error_floor, bool), "invalid transfer readings", fix)
    rows, assigned = [], []
    for row in observations:
        fields = {"pair","pressure_Pa","temperature_K","x_first"}
        if isinstance(row,dict) and "last_solid" in row:
            fields.add("last_solid")
        ts, xs = _liquidus_reading(row, pressure_Pa, fields, fix)
        pair = row["pair"]
        pair_check(pair)
        a,b = map(Fraction, xs)
        # None means zero mole fraction (log activity of minus infinity).
        fractions = {pair[0]:(a or None,b or None), pair[1]:(1-b or None,1-a or None)}
        if "last_solid" in row:
            k = row["last_solid"]
            check(k in pair and fractions[k][1] is not None, "invalid last solid", fix)
        rows.append((ts,fractions))
        assigned.append(row.get("last_solid"))
    group = {}
    if counts is not None or parameters is not None:
        check(isinstance(counts,dict) and counts.keys() == {k for _,xs in rows for k in xs},
              "inconsistent species in group transfer",
              "Provide one subgroup count table per species and one common original UNIFAC parameter set.")
        activities = [(ts, _group_activity_bounds(list(xs), counts, parameters, ts, xs)) for ts,xs in rows]
        group["unifac"] = _transfer_conflicts(activities, assigned, logarithms=True)
    ideal = _transfer_conflicts(rows, assigned)
    if error_floor:
        ideal.update(_ideal_error_floor(rows, assigned))
    return report(pressure_Pa=pressure_Pa, readings=len(rows), assigned=sum(k is not None for k in assigned),
                  ideal=ideal, **group,
                  basis="Necessary at equilibrium for one liquid, separate stable pure crystals and positive "
                        "fusion enthalpies throughout, including changes of stable form. Each warmer row "
                        "needs saturation of its named last solid or at least one species if unnamed. "
                        "A colder row need only be undersaturated "
                        "or saturated. Mixed solid stabilization is relative to separate pure solids at the "
                        "same composition. Only its composition limits assume ideal solid mixing. "
                        "Indices are zero based. Absence of a conflict is inconclusive.")


def liquidus_heat_contrast(pair, pressure_Pa, observations):
    """Necessary positive liquid minus solid Cp from three readings, with no supplied pure cards."""
    pair_check(pair)
    fix = ("Supply 3 to 32 last-solid readings with liquid mole fractions, kelvin bounds and one pressure. "
           "Check the crystal form, calorimetry and liquid activities independently.")
    check(bounded(pressure_Pa, 1e-9, 1e12) and isinstance(observations, list)
          and 3 <= len(observations) <= 32, "invalid heat comparison", fix)
    rows = [_liquidus_reading(row, pressure_Pa, {"pressure_Pa","x_first","temperature_K"}, fix)
            for row in observations]

    witnesses = {}
    for side,key in enumerate(pair):
        # Store outward bounds on R ln(x) in increasing order of this
        # component's mole fraction. An unbounded log at zero cannot
        # support a finite contrast in either direction.
        points = []
        for idx, (ts,xs) in enumerate(rows):
            lo, hi = xs[::-1] if side else xs
            lean, rich = eq.mixing_shift(lo,side), eq.mixing_shift(hi,side)
            if lean is not None:
                points.append((idx,ts,lean[0],rich[1]))
        best, witness = 0, None
        for j,(b0,b1),lj,uj in points:
            for k,(c0,c1),lk,uk in points:
                if lj <= uk or b0 <= c1:
                    continue
                # X_j > X_k yet T_j > T_k. The other species has both
                # less concentration and a higher temperature at j, so
                # cannot be saturated there. This species must be last.
                cold = (uj-lk)/(1/c1-1/b0)
                for i,(_,a1),li,_ in points:
                    if li <= uj or a1 <= b0:
                        continue
                    # X_i > X_j > X_k. At i and k the same pure phase
                    # may be undersaturated. At j equality is forced.
                    warm = (li-uj)/(1/b0-1/a1)
                    if warm <= cold:
                        continue
                    # Average heats are uniform in 1/T. Their temperature
                    # centroids lie between the harmonic and arithmetic
                    # means. The span bound increases with the middle T.
                    span = (a1+b1)/2 - 2*b1*c0/(b1+c0)
                    required = (warm-cold)/span
                    if required > best:
                        best = required
                        witness = dict(row_indices=[i,j,k], warm_mean_heat_J_mol_lower=eq.outward(warm,True),
                            cold_mean_heat_J_mol_upper=eq.outward(cold,False),
                            centroid_distance_K_upper=eq.outward(span,False),
                            required_delta_cp_J_mol_K_lower=eq.outward(required,True))
        witnesses[key] = witness
    return report(pair=pair, pressure_Pa=pressure_Pa, readings=len(rows), witnesses=witnesses,
                  constant_heat_excluded=any(witnesses.values()),
                  basis="Necessary under ideal liquid, separate accessible pure crystals, positive continuous "
                        "fusion heat and no intervening solid transition. Witness indices are zero based, "
                        "warm to cold. Liquid minus crystal heat capacity must reach this bound somewhere. "
                        "A null witness leaves the model unresolved. Confirm by phase identification and calorimetry.")


def _invariant_line(t, tm, heat, lower):
    """Outer bound on 1/Tm_target as an affine function of 1/H_target."""
    # x_partner = exp(H_partner/R * (1/Tm_partner - 1/T)).
    # For a lower bound on log(1-x_partner), round x_partner upward.
    exponent = heat / Fraction(R) * (1/tm - 1/t)
    with localcontext() as ctx:
        ctx.prec = 60
        up = ctx.next_plus if lower else ctx.next_minus
        down = ctx.next_minus if lower else ctx.next_plus
        arg = up(Decimal(exponent.numerator) / Decimal(exponent.denominator))
        other = down(1 - up(arg.exp()))
        check(other > 0, "unresolved dilute eutectic", "Resolve the partner's melting interval more precisely.")
        slope = Fraction(0) if other >= 1 else Fraction(R)*Fraction(down(other.ln()))
    return 1/t, slope


def eutectic_bounds(target, pressure_Pa, tm_K, fusion_J_mol, partners, observations):
    """Project all permitted ideal binary invariants onto ONE target pure card."""
    fix = ("Supply one pressure and a distinct partner card per binary. Use positive ordered intervals "
           "in K and J/mol and temperatures of the same eutectic, not liquidus readings.")
    check(eq.identifier(target) and bounded(pressure_Pa, 1e-9, 1e12)
          and isinstance(partners, dict) and 1 <= len(partners) <= 32 and target not in partners
          and all(eq.identifier(k) for k in partners)
          and isinstance(observations, list) and 1 <= len(observations) <= 1024,
          "invalid invariant comparison", fix)

    def band(v, low, high):
        check(isinstance(v, list) and len(v) == 2 and all(bounded(x, low, high) for x in v)
              and v[0] <= v[1], "invalid pure or eutectic interval", fix)
        return tuple(map(Fraction, v))

    t0, t1 = band(tm_K, 150, 500)
    h0, h1 = band(fusion_J_mol, 1000, 500000)
    cards = {}
    for name, card in partners.items():
        check(isinstance(card, dict) and card.keys() == {"tm_K", "fusion_J_mol"}, "invalid partner card", fix)
        cards[name] = band(card["tm_K"], 150, 500), band(card["fusion_J_mol"], 1000, 500000)
    # Repeated samples of the same invariant must admit a common T before
    # inferring either pure property. Do not count them as separate binaries.
    common = {}
    for row in observations:
        check(isinstance(row, dict) and row.keys() == {"partner", "pressure_Pa", "temperature_K"}
              and eq.identifier(row["partner"]) and row["partner"] in cards
              and bounded(row["pressure_Pa"], 1e-9, 1e12) and row["pressure_Pa"] == pressure_Pa,
              "inconsistent partner or pressure", fix)
        name = row["partner"]
        a, b = band(row["temperature_K"], 1, 1000)
        lo, hi = common.get(name, (a, b))
        common[name] = max(lo, a), min(hi, b)
    check(common.keys() == cards.keys(), "partner lacks observations", fix)
    summary = dict(target=target, pressure_Pa=pressure_Pa, readings=len(observations),
                   common_temperature_K={k: [float(a), float(b)] if a <= b else None
                                         for k, (a, b) in common.items()},
                   basis="One ideal liquid, separate pure crystals, constant positive fusion heats. "
                         "Marginal bounds only. Check solid forms, pressure, calorimetry and liquid activities independently.")

    def excluded(reason, names):
        return report(**summary, excluded=True, conflict=reason, implicated=sorted(set(names)))

    inconsistent = [k for k, (a, b) in common.items() if a > b]
    if inconsistent:
        return excluded("no common temperature within repeated readings", inconsistent)
    # 1/Tm = 1/T + (R/H) log(1-x_partner). The RHS decreases with T
    # and increases with both partner properties below its melting point.
    lows = [(1/t1, Fraction(0), target)]
    highs = [(1/t0, Fraction(0), target)]
    for name in sorted(cards):
        (cold, hot), ((m0, m1), (p0, p1)) = common[name], cards[name]
        if cold >= m1:
            return excluded("invariant must be below partner fusion", [name])
        highs.append((*_invariant_line(cold, m1, p1, False), name))
        if hot < m0:  # Otherwise x_partner can approach one from below.
            lows.append((*_invariant_line(hot, m0, p0, True), name))

    # Fourier–Motzkin elimination of 1/Tm. Every lower line must lie
    # below every upper line at the SAME z = 1/H across all partners.
    z0, z1 = 1/h1, 1/h0
    left = right = (target,)
    for a, b, first in lows:
        for c, d, second in highs:
            if b == d:
                if a > c:
                    return excluded("incompatible parallel constraints", [first, second])
                continue
            cross = (c-a)/(b-d)
            if b < d and cross > z0:
                z0, left = cross, (first, second)
            if b > d and cross < z1:
                z1, right = cross, (first, second)
    if z0 > z1:
        return excluded("no shared fusion heat and melting temperature", left + right)
    # Both envelopes are nonincreasing, so both extrema are at endpoints.
    minimum = 1/min(a+b*z0 for a, b, _ in highs)
    maximum = 1/max(a+b*z1 for a, b, _ in lows)
    return report(**summary, excluded=False,
                  tm_K=[eq.outward(minimum, True), eq.outward(maximum, False)],
                  fusion_J_mol=[eq.outward(1/z1, True), eq.outward(1/z0, False)])


def _project_heat(halfplanes, constrain):
    """Eliminate H from inequalities a*H + b*omega <= c, retaining the source rows."""
    lower, upper = [], []
    for a, b, c, trace in halfplanes:
        if a == 0:
            constrain(b, c, trace)
        else:
            (lower if a < 0 else upper).append((-b/a, c/a, trace))
    for ml, cl, left in lower:
        for mu, cu, right in upper:
            constrain(ml-mu, cu-cl, left | right)


def _positive_interval(values, fix):
    check(isinstance(values, list) and len(values) == 2 and all(bounded(v, 1e-6, 1e12) for v in values)
          and values[0] <= values[1], "expected a positive interval", fix)
    return tuple(map(Fraction, values))


def _pure_intervals(card, fix):
    check(isinstance(card, dict) and card.keys() == {"tm_K", "fusion_J_mol"}, "invalid pure bounds", fix)
    return _positive_interval(card["tm_K"], fix), _positive_interval(card["fusion_J_mol"], fix)


def branch_consistency(pair, pressure_Pa, pure, observations):
    """Can ONE pair of pure reference states satisfy all the assigned last-solid observations?"""
    pair_check(pair)
    fix = ("Supply common-pressure fusion heat and melting intervals and one to 24 liquid compositions "
           "with assigned pure last crystals and temperature intervals.")
    check(bounded(pressure_Pa, 1e-9, 1e12) and isinstance(pure, dict) and pure.keys() == set(pair)
          and isinstance(observations, list) and 1 <= len(observations) <= 24,
          "invalid branch comparison", fix)

    # Only the most restrictive half-lines matter after projecting onto Omega.
    lo = hi = None
    left = right = impossible = None

    def constrain(b, c, trace):
        nonlocal lo, hi, left, right, impossible
        if b == 0:
            if c < 0 and impossible is None:
                impossible = trace
        elif b > 0:
            if hi is None or c/b < hi:
                hi, right = c/b, trace
        elif lo is None or c/b > lo:
            lo, left = c/b, trace

    for i, key in enumerate(pair):
        (t0,t1), (h0,h1) = _pure_intervals(pure[key], fix)
        zero = Fraction(0)
        planes = [(-1, zero, -h0, set()), (1, zero, h1, set())]
        # S = H/Tm is common to all rows for this solid. Each affine
        # bound on S is specified by H coefficient, Omega coefficient, offset.
        lower = [(1/t1, zero, zero, set())]
        upper = [(1/t0, zero, zero, set())]
        for j, row in enumerate(observations):
            check(isinstance(row, dict) and row.keys() == {"pressure_Pa","temperature_K","x_first","crystal"}
                  and bounded(row["pressure_Pa"], 1e-9, 1e12) and row["pressure_Pa"] == pressure_Pa
                  and row["crystal"] in pair,
                  "inconsistent pressure, composition or solid", fix)
            cold, warm = _positive_interval(row["temperature_K"], fix)
            x = row["x_first"]
            xs = x if isinstance(x, list) else [x, x]
            check(len(xs) == 2 and all(bounded(v, 0, 1) for v in xs) and 0 < xs[0] <= xs[1] < 1,
                  "expected interior mole fractions in ascending order", fix)
            # At the actual transition, convexity makes each chemical
            # potential nondecreasing in its own mole fraction. At fixed
            # composition D_i = H_i - T*S_i + RT ln(x_i) + Omega*x_j²
            # decreases with T. Thus use the lean end at warm for both
            # solids and the rich end at cold for the assigned crystal.
            lean, rich = xs[0], xs[1]
            if i:
                lean, rich = rich, lean
            far = (Fraction(lean) if i else 1-Fraction(lean))**2
            near = (Fraction(rich) if i else 1-Fraction(rich))**2
            lower.append((1/warm, far/warm, eq.mixing_shift(lean, i)[0], {j}))
            if row["crystal"] == key:
                upper.append((1/cold, near/cold, eq.mixing_shift(rich, i)[1], {j}))
            # Necessary relaxed constraints for ordinary fusion at this
            # composition and liquid convexity at the actual crossing.
            planes.append((-1, -near, zero, {j}))
            constrain(1, 2*Fraction(R)*warm, {j})
        for a, b, c, first in lower:
            for d, e, f, second in upper:
                planes.append((a-d, b-e, f-c, first | second))
        _project_heat(planes, constrain)

    conflict = impossible is not None or lo > hi
    witness = impossible if impossible is not None else left | right if conflict else set()
    return report(pair=pair, pressure_Pa=pressure_Pa, count=len(observations),
                  ideal_excluded=conflict or not lo <= 0 <= hi, regular_excluded=conflict,
                  necessary_interaction_J_mol=None if conflict else [eq.outward(lo, True), eq.outward(hi, False)],
                  conflicting_rows=sorted(witness), lower_rows=sorted(left), upper_rows=sorted(right),
                  basis="Point or interval mole fractions, one constant fusion heat per pure solid, ordinary fusion, "
                        "convex liquid with one temperature-independent regular interaction. Zero-based rows. "
                        "Nonempty projections are necessary only. No interaction estimated or fitted.")


def liquidus_branches(pair, pressure_Pa, pure, observations):
    """Eliminate unknown last-crystal assignments under the assumptions of branch_consistency."""
    pair_check(pair)
    fix = ("Supply pure temperature and fusion heat intervals, up to 24 observations with exact liquid "
           "mole fractions including at least one interior point, and a common pressure.")
    check(isinstance(pure, dict) and pure.keys() == set(pair) and isinstance(observations, list)
          and 1 <= len(observations) <= 24, "invalid liquidus branch inputs", fix)
    for key in pair:
        _pure_intervals(pure[key], fix)
    shape = liquidus_shape(pair, pressure_Pa, observations)
    # At a given composition the last-solid temperature is single valued,
    # including at the intersection of the two branches.
    intervals = {}
    for row in observations:
        x, (lo,hi) = row["x_first"], row["temperature_K"]
        prev = intervals.get(x, (lo,hi))
        intervals[x] = [max(lo,prev[0]), min(hi,prev[1])]
    xs = sorted(x for x in intervals if 0 < x < 1)
    check(xs, "expected an interior composition", fix)
    cards, conflicts = dict(pure), []
    for x,key in ((0,pair[1]), (1,pair[0])):
        if x in intervals:
            lo, hi = pure[key]["tm_K"]
            lo, hi = max(lo,intervals[x][0]), min(hi,intervals[x][1])
            if lo > hi:
                conflicts.append(key)
            else:
                cards[key] = dict(pure[key], tm_K=[lo,hi])

    # With convex liquid G, a component's chemical potential increases
    # with its own fraction. For ordinary fusion its equilibrium branch
    # rises with that fraction. Hence B can be last on a prefix, A on
    # the suffix. The two may tie, and the switch need not be sampled.
    survivors = []
    if not shape["curve_excluded"] and not conflicts:
        after, before = shape["turn_after_x_first"], shape["turn_before_x_first"]
        for split in range(len(xs)+1):
            if after is not None and split < len(xs) and xs[split] <= after:
                continue
            if before is not None and split and xs[split-1] >= before:
                continue
            assigned = [dict(x_first=x, pressure_Pa=pressure_Pa, temperature_K=intervals[x],
                             crystal=pair[1] if i < split else pair[0]) for i,x in enumerate(xs)]
            out = branch_consistency(pair, pressure_Pa, cards, assigned)
            if not out["regular_excluded"]:
                survivors.append(dict(second_crystal_count=split, ideal_excluded=out["ideal_excluded"],
                                      necessary_interaction_J_mol=out["necessary_interaction_J_mol"]))
    return report(pair=pair, pressure_Pa=pressure_Pa, interior_x_first=xs, readings=len(observations),
                  curve_excluded=shape["curve_excluded"], pure_endpoint_conflicts=conflicts,
                  regular_excluded=not survivors, ideal_excluded=all(s["ideal_excluded"] for s in survivors),
                  surviving_splits=survivors,
                  basis="Separate pure crystals with constant fusion heats and one convex regular liquid. "
                        "The second species is last on the indicated prefix of sorted distinct interior "
                        "fractions. Remaining rows take the first. Surviving splits and interaction intervals "
                        "are necessary only. Confirm temperature, composition and solid identity independently.")


def cell_energies(cells, pressure, t):
    """Evaluate relative Gibbs energies with fixed total molecule count."""
    fix = ("Supply both pure endpoints and each mixed inventory once, with the same cell size, "
           "energy reference, pressure and microstate counting convention.")
    check(isinstance(cells, list) and 3 <= len(cells) <= 1026, "invalid cell table", fix)
    spectra = {}
    size = None
    for cell in cells:
        check(isinstance(cell, dict) and cell.keys() == {"counts", "states"}
              and isinstance(cell["counts"], list) and len(cell["counts"]) == 2
              and all(type(n) is int and 0 <= n <= 10**6 for n in cell["counts"]),
              "invalid binary inventory", fix)
        a, b = cell["counts"]
        if size is None:
            size = a+b
        check(size == a+b and 2 <= size <= 10**6 and a not in spectra, "inconsistent cell inventory", fix)
        spectra[a] = eq.spectrum(cell["states"], pressure)
    check(0 in spectra and size in spectra, "missing pure cell reference", fix)
    # Remove a linear combination of the pure baselines while the energies
    # are still rational. A large molecular zero cancels before exponentiation.
    spectra = eq.common_measure(spectra)
    ha, hb = (spectra[i][0][0] for i in (size, 0))

    def gibbs(n):
        zero = (n*ha+(size-n)*hb)/size
        return eq.cell_bounds(spectra[n], t, size, zero).gibbs

    ga, gb = gibbs(size), gibbs(0)
    table = {Fraction(0): (0, 0), Fraction(1): (0, 0)}
    for n in sorted(spectra):
        if n in (0, size):
            continue
        x = Fraction(n, size)
        lo, hi = gibbs(n)
        table[x] = lo-x*ga[1]-(1-x)*gb[1], hi-x*ga[0]-(1-x)*gb[0]
        check(max(map(abs, table[x])) <= 10**15, "mixing energy outside the molar energy range", fix)
    return table


def convex_table(samples):
    fix = ("Supply stable liquid mixing Gibbs energies relative to the two pure liquids, "
           "including mixing entropy. Resolve demixing or inconsistent uncertainties.")
    check(isinstance(samples, list) and 1 <= len(samples) <= 1024, "invalid Gibbs table size", fix)
    table = {Fraction(0): (0, 0), Fraction(1): (0, 0)}
    for row in samples:
        check(isinstance(row, dict) and row.keys() == {"x_first", "mixing_G_J_mol"}
              and bounded(row["x_first"], 0, 1) and 0 < row["x_first"] < 1,
              "expected interior liquid samples", fix)
        x = Fraction(row["x_first"])
        check(x not in table, "duplicate liquid composition", fix)
        table[x] = eq.interval(row["mixing_G_J_mol"])
    return table


def _lower_chain(points):
    hull = []
    for x, g in points:
        while len(hull) >= 2:
            (a, ga), (b, gb) = hull[-2:]
            if (gb-ga)*(x-b) < (g-gb)*(b-a):
                break
            hull.pop()
        hull.append((x, g))
    return hull


def feasible(table):
    """Greatest convex minorant of upper limits must meet all lower limits."""
    hull = _lower_chain((x, table[x][1]) for x in sorted(table))
    segment = 1
    for x in sorted(table):
        while x > hull[segment][0]:
            segment += 1
        (a, ga), (b, gb) = hull[segment-1:segment+1]
        if table[x][0]*(b-a) > ga*(b-x)+gb*(x-a):
            return False
    return True


def limits(x, table):
    # Lowering g(x) can force a chord from x to a more distant upper
    # limit below a neighboring lower limit. Each such chord gives a
    # necessary lower bound. Together they suffice by convex_table.
    g = table[x][0]
    if g < table[x][1] and not feasible(table | {x: (g, g)}):
        for z, (floor, _) in table.items():
            if z in (0, x, 1):
                continue
            for w, (_, cap) in table.items():
                if w < z < x or x < z < w:
                    g = max(g, floor+(floor-cap)*(x-z)/(z-w))
    # A supporting line g + m*(z-x) lies below every upper limit.
    # The outer intercept extrema occur at the smallest feasible g.
    left = max((g-hi)/(x-z) for z, (_, hi) in table.items() if z < x)
    right = min((hi-g)/(z-x) for z, (_, hi) in table.items() if z > x)
    check(max(abs(left), abs(right)) < 10**290, "unresolved slope at trace composition",
          "Rescale the energy inputs or resolve the dilute limit separately.")
    return g, left, right


def _liquid_plane(pressure_Pa, T_K, x_first, samples=None, cells=None):
    check(bounded(pressure_Pa, 1e-9, 1e12) and bounded(T_K, 1e-6, 1e6)
          and bounded(x_first, 0, 1) and 0 < x_first < 1, "invalid state or mole fraction")
    check((samples is None) != (cells is None), "supply either liquid Gibbs samples or cell spectra")
    if cells is not None:
        table = cell_energies(cells, pressure_Pa, T_K)
        # Resolve the wire representation once. Slopes use actual inventories.
        x = next((z for z in table if float(z) == x_first), None)
    else:
        table = convex_table(samples)
        x = Fraction(x_first)
    check(feasible(table), "no convex liquid fits the table",
          "Resolve demixing or inconsistent uncertainties on the pure-liquid energy reference.")
    check(x in table, "missing target composition", "Calculate a liquid energy interval at the target.")
    return x, *limits(x, table)


def solvent_contrast(pressure_Pa, T_K, cold, warm, probes=None):
    """Eliminate the common pure solid at one temperature, without pure calorimetry."""
    fix = ("Use disjoint temperature bands at one pressure, same solute first, different solvents, "
           "and identify the warm last solid. Resolve the composition reversal independently.")
    check(bounded(pressure_Pa, 1e-9, 1e12) and bounded(T_K, 1, 1000), "invalid comparison state", fix)
    fields = {"pair", "temperature_K", "pressure_Pa", "x_first"}
    ct, cx = _liquidus_reading(cold, pressure_Pa, fields, fix)
    wt, wx = _liquidus_reading(warm, pressure_Pa, fields | {"last_solid"}, fix)
    pair_check(cold["pair"])
    pair_check(warm["pair"])
    solute, c = cold["pair"]
    other, w = warm["pair"]
    check(solute == other == warm["last_solid"] and c != w and ct[1] < T_K < wt[0]
          and 0 < wx[0] <= wx[1] <= cx[0] <= cx[1] < 1, "no common solvent contrast", fix)
    # At fixed liquid composition d[(mu_L - mu_S)/T]/dT = -(h_L - h_S)/T².
    # At the common T the cold liquid has negative drive and the warm one
    # positive drive. Convexity preserves those signs as we dilute the
    # former or enrich the latter. The pure crystal term cancels exactly.
    left, right = Fraction(wx[1]), Fraction(cx[0])
    extra = {}
    if probes is not None:
        fix = ("Supply one independent Gibbs table or cell spectrum per solvent at the common T and P, "
               "at solute mole fractions inside the separating range.")
        check(isinstance(probes, dict) and probes.keys() == {c, w}, "wrong probe solvents", fix)

        def partial(solvent):
            data = probes[solvent]
            check(isinstance(data, dict) and data.keys() in ({"x_first", "cells"}, {"x_first", "samples"}),
                  "invalid liquid probe", fix)
            x, g, a, b = _liquid_plane(pressure_Pa, T_K, **data)
            return x, (g+(1-x)*a, g+(1-x)*b)

        xc, cold_mu = partial(c)
        xw, warm_mu = partial(w)
        check(left <= xw <= xc <= right, "probe outside separating range", fix)
        left, right = xw, xc
        diff = _difference(warm_mu, cold_mu)
        extra = dict(delta_mu_J_mol=_out(diff),
                     ordering="excluded" if diff[1] <= 0 else "consistent" if diff[0] > 0 else "unresolved")
    ratio = right/left
    floor = eq.CELL_R*Fraction(T_K)*_ln_bound(ratio, False)
    return report(solute=solute, pressure_Pa=pressure_Pa, T_K=T_K,
                  probe_x={w: float(left), c: float(right)},
                  gamma_warm_over_cold_strict_lower=eq.outward(ratio, True),
                  excess_mu_warm_minus_cold_J_mol_strict_lower=eq.outward(floor, True), **extra,
                  basis="At the listed probes, warm-solvent minus cold-solvent solute chemical potential "
                        "must be positive. Assumes equilibrium, common accessible pure crystal and pure liquid "
                        "reference, positive partial fusion heats along both temperature paths, and convex "
                        "homogeneous liquid continuations even under supersaturation. A consistent sign alone "
                        "cannot establish saturation, phase identity or bulk convergence.")


def liquid_support(pair, pressure_Pa, T_K, x_first, samples=None, phases=None, cells=None):
    """Necessary bounds for partial chemical potentials, without a mixing law."""
    pair_check(pair)
    x, g, left, right = _liquid_plane(pressure_Pa, T_K, x_first, samples, cells)
    if phases is not None:
        check(isinstance(phases, dict) and phases.keys() == set(pair)
              and all(eq.valid_phase_data(v) and v["pressure_Pa"] == pressure_Pa for v in phases.values()),
              "incompatible phase identities or pressures", eq.REPAIR)
    spectral = cells is not None or (phases and any("molecules_per_cell" in v for v in phases.values()))
    gas_constant = eq.CELL_R if spectral else Fraction(R)
    rt = gas_constant*Fraction(T_K)
    components = []
    a, b = left, right
    for i, (key, arm) in enumerate(zip(pair, (1-x, -x), strict=True)):
        low, high = sorted(((g+arm*left)/rt, (g+arm*right)/rt))
        shift_lo, shift_hi = eq.mixing_shift(x if cells is not None else x_first, i, gas_constant)
        row = dict(species=key, ln_activity_interval=[eq.outward(low, True), eq.outward(high, False)],
                   ln_gamma_interval=[eq.outward(low-shift_hi/gas_constant, True),
                                      eq.outward(high-shift_lo/gas_constant, False)])
        if phases is not None:
            point, = eq.phase_activity(key, phases[key], [T_K])["points"]
            # The saturation and liquid sides must divide by the same RT.
            # Molar phase data use the historical floating-point R, whereas
            # a microscopic partition sum uses exact SI constants.
            gas = eq.CELL_R if "molecules_per_cell" in phases[key] else Fraction(R)
            sat = row["ln_saturation_interval"] = [
                eq.outward(Fraction(v)*gas/gas_constant, i == 0)
                for i, v in enumerate(point["ln_activity_interval"])]
            row["below_saturation"] = high < sat[0]
            # Both chemical potentials must come from one line. Check
            # the most permissive crystal limits, including their uncertainties.
            bound = (Fraction(sat[1])*rt-g)/arm
            if i:
                a = max(a, bound)
            else:
                b = min(b, bound)
        components.append(row)
    extra = {}
    if phases is not None:
        status = "unresolved"
        if a > b:
            status = "liquid_excluded"
        elif all(r["below_saturation"] for r in components):
            status = "undersaturated"
        extra["pure_crystals"] = status
    return report(pair=pair, pressure_Pa=pressure_Pa, T_K=T_K, x_first=x_first, components=components,
                  inputs=("finite-cell spectra, bulk convergence untested" if cells is not None
                          else "molar mixing Gibbs energies"),
                  minimum_mixing_G_J_mol=eq.outward(g, True),
                  slope_interval_J_mol=[eq.outward(left, True), eq.outward(right, False)], **extra,
                  basis="Outer bounds from stable liquid Gibbs energies on a single pure-liquid reference. "
                        "Intervals are simultaneous input assumptions. Mixed solids and kinetics excluded.")


def _calorimetry_phases(pair, pressure, temperatures, cards):
    """Build all constant-heat crystal continuations relative to a pure-liquid zero."""
    pair_check(pair)
    fix = ("Use one fusion event and optionally an ordered sequence of lower-temperature solid "
           "transitions per substance at the same pressure. Supply kelvin and J/mol.")
    check(isinstance(cards, dict) and cards.keys() == set(pair) and bounded(pressure, 1e-9, 1e12),
          "missing calorimetry or invalid pressure", fix)
    grid = [temperatures[0], temperatures[-1]]
    t0 = Fraction(grid[0])

    def phase(h, s):
        g = h - t0*s
        return dict(g_ref_J_mol=[eq.outward(g, True), eq.outward(g, False)],
                    h_J_mol=[[eq.outward(h, True), eq.outward(h, False)] for _ in grid])

    result = {}
    for key in pair:
        card = cards[key]
        required = {"tm_K", "fusion_J_mol", "pressure_Pa"}
        check(isinstance(card, dict) and required <= card.keys() <= required | {"solid_transitions"}
              and card["pressure_Pa"] == pressure and bounded(card["tm_K"], 1e-6, 1e6)
              and bounded(card["fusion_J_mol"], 1e-6, 1e9), "incompatible pure calorimetry", fix)
        trans = card.get("solid_transitions")
        steps, = solid_steps([card["tm_K"]], [trans] if trans is not None else None)
        h = s = Fraction(0)
        crystals = {}
        for i, (t, q) in enumerate(((card["tm_K"], card["fusion_J_mol"]), *steps), 1):
            h -= Fraction(q)
            s -= Fraction(q)/Fraction(t)
            crystals[str(i)] = phase(h, s)
        result[key] = dict(pressure_Pa=pressure, grid_K=grid, liquid=phase(0, 0), crystals=crystals)
    return result


def liquidus_from_gibbs(pair, pressure_Pa, x_first, phases=None, temperatures_K=None, tables=None, cells=None,
                        *, calorimetry=None):
    """Bracket a last-solid transition without differentiating or fitting noisy liquid energies."""
    fix = ("Supply increasing temperatures at one pressure, both pure phase functions and "
           "either one Gibbs table per temperature or fixed cell spectra.")
    check(isinstance(temperatures_K, list) and 2 <= len(temperatures_K) <= 256
          and all(bounded(t, 1e-6, 1e6) for t in temperatures_K)
          and all(a < b for a, b in zip(temperatures_K, temperatures_K[1:]))
          and ((phases is None) != (calorimetry is None)) and ((tables is None) != (cells is None))
          and (tables is None or (isinstance(tables, list) and len(tables) == len(temperatures_K)
                                  and all(isinstance(table, list) for table in tables))),
          "invalid temperature series or liquid data", fix)
    if calorimetry is not None:
        phases = _calorimetry_phases(pair, pressure_Pa, temperatures_K, calorimetry)
    states = []
    lower = upper = None
    previous = [None, None]
    for index, t in enumerate(temperatures_K):
        state = liquid_support(pair, pressure_Pa, t, x_first,
                               samples=None if tables is None else tables[index], cells=cells, phases=phases)
        for i, row in enumerate(state["components"]):
            # At fixed liquid x, ln(a/a_sat) decreases with T if the
            # partial molar liquid enthalpy exceeds that of the crystal.
            al, ah = map(Fraction, row["ln_activity_interval"])
            sl, sh = map(Fraction, row["ln_saturation_interval"])
            if previous[i] is not None:
                check(al-sh <= previous[i], "driving force contradicts ordinary fusion",
                      "Check reference states, sampling and possible reentrant transitions.")
            previous[i] = ah-sl if previous[i] is None else min(ah-sl, previous[i])
        if state["pure_crystals"] == "liquid_excluded":
            lower = t
        elif state["pure_crystals"] == "undersaturated" and upper is None:
            upper = t
        states.append(state["pure_crystals"])
    check(lower is not None and upper is not None and lower < upper,
          "no single bracket resolved from liquid free energies",
          "Extend the temperature range, resolve reentry or refine compositions and energy intervals.")
    source = ("Pure calorimetry with constant transition heats. " if calorimetry is not None else "")
    return report(pair=pair, pressure_Pa=pressure_Pa, x_first=x_first, liquidus_interval_K=[lower, upper],
                  temperatures_K=temperatures_K, pure_crystals=states,
                  basis=source+"Conditional on positive partial fusion enthalpies through the bracket, "
                        "one homogeneous liquid and separate pure crystals. No interpolation. "
                        "Finite-cell, phase selection and sampling errors are outside these estimates.")


def group_models(pair, counts, parameters):
    check(isinstance(counts, dict) and counts.keys() == set(pair)
          and all(isinstance(row, dict) and row and all(type(n) is int and 1 <= n <= 10000
                  for n in row.values()) for row in counts.values()),
          "expected subgroup counts keyed by the supplied species")
    data = activity([counts[k] for k in pair], parameters)
    check(all(isinstance(row, dict) for row in data["interaction_K"].values()),
          "invalid interaction row")
    return Groups(**data), Mixture(**data)


def group_support(pair, pressure, t, x, models):
    """Cross-check analytical activities against independent bulk Gibbs evaluations."""
    groups, mixture = models
    check(1e-8 <= x <= 1-1e-8, "unresolved trace liquid composition",
          "Use pure endpoints or calculate a dilute-solution limit.")
    step = min(.001, min(x, 1-x)/4)
    xs = {x-step, x, x+step, *(i/16 for i in range(1, 16))}
    # Avoid nearly coincident samples in the numerical convexity check.
    profile = mixture.at(t)
    table = []
    for y in sorted(xs):
        if y not in (x-step, x, x+step) and abs(y-x) <= 1.01*step:
            continue
        g = profile([y, 1-y])[0]+R*t*(y*log(y)+(1-y)*log1p(-y))
        table.append(dict(x_first=y, mixing_G_J_mol=[g, g]))
    rows = liquid_support(pair, pressure, t, x, table)["components"]
    check_binary_tangent(x, groups, t, profile)
    gammas = groups.log_gamma([x, 1-x], t)
    for v, row in zip(gammas, rows, strict=True):
        a, b = row["ln_gamma_interval"]
        check(a <= v <= b, "group activity contradicts the liquid Gibbs surface",
              "Check directed parameters and investigate phase separation.")
    return gammas


class _DortmundGroups(Groups):
    """Fixed-T view of the already validated bulk model, with row = source group."""

    def __init__(self, bulk, t):
        self.temperature = t
        self.r, self.q, self.areas = bulk.r, bulk.q, bulk.areas
        self.volume = bulk.volume
        rows = list(zip(*bulk.interactions, strict=True))
        self.a = [[a+b*t+c*t*t for a, b, c in row] for row in rows]
        # -d ln(psi)/d(1/T). The linear term B drops out of this
        # derivative, but still changes every Boltzmann weight.
        self.energy = [[a-c*t*t for a, _, c in row] for row in rows]

    def log_gamma(self, x, t):
        check(t == self.temperature, "Dortmund interactions belong to a different temperature")
        parent = super().log_gamma(x, t)
        v, r = dot(x, self.volume), dot(x, self.r)
        # Replace only the derivative of the volume entropy. The shape
        # correction still uses R, exactly as in mixing.Mixture.at.
        return [g + (ri/r-vi/v) + log((vi/v)/(ri/r))
                for g, ri, vi in zip(parent, self.r, self.volume, strict=True)]


def _solute_models(pair, counts, parameters):
    """Return a group evaluator at T and the independent bulk Gibbs surface."""
    if isinstance(parameters, dict) and parameters.get("model") == "dortmund":
        check(isinstance(counts, dict) and counts.keys() == set(pair),
              "expected subgroup counts keyed by the supplied species")
        data = _activity_data([counts[k] for k in pair],
                              {k: v for k, v in parameters.items() if k != "model"},
                              named=True, modified=True)
        # Mixture reads all triples. Keep only the active directed pairs,
        # allowing components built from just one main group.
        keys = {v[0] for v in data["subgroups"].values()}
        data["interaction_K"] = {i: {j: data["interaction_K"][i][j] for j in keys if i != j} for i in keys}
        bulk = Mixture(**data, model="dortmund")
        return lambda t: _DortmundGroups(bulk, t), bulk
    groups, bulk = group_models(pair, counts, parameters)
    return lambda t: groups, bulk


def _partial_excess_heat(groups, x, t, component=0):
    """Partial H^E from R d ln(gamma)/d(1/T) at fixed pressure and composition."""
    psi = [[exp(-a/t) for a in row] for row in groups.a]
    columns = list(zip(*psi))
    area = groups.areas[component]
    energy = getattr(groups, "energy", groups.a)

    def partial(surfaces):
        total = fsum(surfaces)
        theta = [s/total for s in surfaces]
        den = [dot(theta, col) for col in columns]
        # Each column is a Boltzmann sum with its own mean interaction.
        mean = [fsum(w*p*a for w, p, a in zip(theta, col, energies, strict=True))/d
                for col, energies, d in zip(columns, zip(*energy), den, strict=True)]
        return fsum(s*(m + fsum(w*p*(a-e)/d for w, p, a, e, d in
                                zip(theta, row, energies, mean, den, strict=True)))
                    for s, m, row, energies in zip(area, mean, psi, energy, strict=True))

    bulk = [dot(x, col) for col in zip(*groups.areas)]
    return R*(partial(bulk)-partial(area))


def liquid_properties(pair, pressure_Pa, x_first, T_K, counts, parameters):
    """Consistent binary chemical potentials, molar and partial excess heats at one state."""
    pair_check(pair)
    fix = ("Supply a stable binary liquid composition at fixed temperature and pressure, "
           "with one consistent parameter family. Check phase separation by measurement.")
    check(bounded(pressure_Pa, 1e-9, 1e12) and bounded(T_K, 1, 1e4)
          and bounded(x_first, 1e-8, 1-1e-8), "invalid liquid state", fix)
    x = [x_first, 1-x_first]
    try:
        at, bulk = _solute_models(pair, counts, parameters)
        groups = at(T_K)
        profile = bulk.at(T_K)
        check_binary_tangent(x_first, groups, T_K, profile)
        gamma = groups.log_gamma(x, T_K)
        partial = [_partial_excess_heat(groups, x, T_K, i) for i in range(2)]
        g, h, cp = profile(x)
        check(all(isfinite(v) for v in partial) and abs(dot(x, partial)-h) <= 1e-8*max(1., abs(h)),
              "partial and molar excess heats disagree", fix)
    except DomainError:
        raise
    except (ArithmeticError, ValueError) as error:
        raise DomainError("unresolved liquid thermodynamics", fix) from error
    return report(pair=pair, pressure_Pa=pressure_Pa, x_first=x_first, T_K=T_K,
                  model="Dortmund_UNIFAC" if bulk.modified else "original_UNIFAC",
                  ln_gamma=gamma, ln_activity=[log(v)+a for v, a in zip(x, gamma, strict=True)],
                  partial_excess_H_J_mol=partial, excess_G_J_mol=g, excess_H_J_mol=h,
                  excess_Cp_J_mol_K=cp, integral_excess_H_per_mol_first=h/x_first,
                  basis="Pair order, pure liquids at the same T and P. No explicit pressure dependence. "
                        "Integral excess heat excludes any heat of fusion. Numerical liquid stability screen.")


def _crystal_drive(t, tm_K, fusion_J_mol, delta_cp_J_mol_K, path, fix):
    """Dimensionless pure fusion Gibbs energy and heat of the high-temperature form."""
    q = fusion_J_mol+delta_cp_J_mol_K*(t-tm_K)
    check(q > 0, "nonpositive pure fusion heat", fix)
    drive = (fusion_J_mol*(1/t-1/tm_K)-delta_cp_J_mol_K*(log(t/tm_K)+tm_K/t-1))/R
    return drive+solid_shift(path, t), q


def _activity_slope(x, groups, t):
    # At fixed solvent ratio the ideal-scaled tangent is a unit vector.
    # v' H v = d ln(a_first) / d ln(x_first) by Gibbs-Duhem.
    hessian = _group_curvature(x, groups, t)
    v = ([sqrt(x[1]), -sqrt(x[0])] if len(x) == 2 else
         [sqrt(1-x[0]), *(-sqrt(x[0]*z/(1-x[0])) for z in x[1:])])
    return dot(v, [dot(row, v) for row in hessian])


def _binary_vapor_liquid(feed, groups, profile, t):
    """Return common log activities and liquid mole shares before vapor withdrawal."""
    def potentials(x):
        u, v = groups.log_gamma([x, 1-x], t)
        return log(x)+u, log1p(-x)+v

    try:
        check_binary_tangent(feed, groups, t, profile)
    except DomainError:
        pass  # Test for a supported two-liquid state below.
    else:
        return potentials(feed), [(feed, 1.)]

    def mixing(x):
        return fsum((profile([x, 1-x])[0]/(R*t), x*log(x), (1-x)*log1p(-x)))

    # A hull chord proposes two contacts. Refine the equalities of both
    # component potentials, then screen the tangent over the entire binary.
    fix = "Measure the two liquid compositions or resolve a single phase and its activity."
    nodes = sorted({i/64 for i in range(1, 64)} |
                   {x for j in range(2, 10) for x in (10.**-j, 1-10.**-j)})
    chain = _lower_chain([(0., 0.), *((x, mixing(x)) for x in nodes), (1., 0.)])
    indices = {x: i for i, x in enumerate(nodes)}
    for (a, _), (b, _) in zip(chain, chain[1:]):
        # Near a binodal the feed may lie just outside the coarse chord.
        # Only the refined endpoints decide whether the lever rule applies.
        if a == 0 or b == 1 or indices[b] == indices[a]+1:
            continue
        for _ in range(32):
            ma, mb = potentials(a), potentials(b)
            f, g = ma[0]-mb[0], ma[1]-mb[1]
            if max(abs(f), abs(g)) <= 1e-12:
                if a <= feed <= b and b-a > 1e-7:
                    mid = (a+b)/2
                    _check_tangent_region(a, groups, t, profile, 0., mid)
                    _check_tangent_region(b, groups, t, profile, mid, 1.)
                    if feed in (a, b):
                        # At an incipient split the other phase has zero inventory.
                        return potentials(feed), [(feed, 1.)]
                    w = (b-feed)/(b-a)
                    check(0 < w < 1 and abs(w*a+(1-w)*b-feed) <= 1e-12, "invalid liquid shares", fix)
                    return ma, [(a, w), (b, 1-w)]
                break
            # d(mu1,mu2)/dx = (1-x,-x) G'' in RT units.
            ca = _activity_slope([a, 1-a], groups, t)/(a*(1-a))
            cb = _activity_slope([b, 1-b], groups, t)/(b*(1-b))
            if min(ca, cb) <= 0:
                break
            da = -(b*f+(1-b)*g)/((b-a)*ca)
            db = -(a*f+(1-a)*g)/((b-a)*cb)
            step = 1.
            while step >= 2**-20 and not (0 < a+step*da < b+step*db < 1):
                step *= .5
            if step < 2**-20:
                break
            a, b = a+step*da, b+step*db
    raise DomainError("unresolved liquid coexistence at feed", fix)


def binary_vapor(pair, T_K, x_first, pure_pressure_Pa, *, counts=None, parameters=None):
    """Condensable partial pressures in the ideal gas limit over equilibrated liquids."""
    pair_check(pair)
    fix = "Supply both pure vapor pressures at this temperature. Check gas ideality and liquid phases."
    check(bounded(T_K, 1, 1e4) and bounded(x_first, 1e-8, 1-1e-8)
          and isinstance(pure_pressure_Pa, dict) and pure_pressure_Pa.keys() == set(pair)
          and all(bounded(p, 1e-9, 1e12) for p in pure_pressure_Pa.values())
          and (counts is None) == (parameters is None), "invalid binary vapor inputs", fix)
    try:
        if counts is None:
            mu, phases, model = [log(x_first), log1p(-x_first)], [(x_first, 1.)], "ideal"
        else:
            at, bulk = _solute_models(pair, counts, parameters)
            mu, phases = _binary_vapor_liquid(x_first, at(T_K), bulk.at(T_K), T_K)
            model = "Dortmund_UNIFAC" if bulk.modified else "original_UNIFAC"
        partial = {k: pure_pressure_Pa[k]*exp(v) for k, v in zip(pair, mu, strict=True)}
        check(all(isfinite(p) and p > 0 for p in partial.values()), "unresolved partial pressure", fix)
        total = fsum(partial.values())
    except DomainError:
        raise
    except (ArithmeticError, ValueError) as error:
        raise DomainError("unresolved liquid or vapor state", fix) from error
    return report(pair=pair, T_K=T_K, x_first=x_first, model=model,
                  liquids=[dict(x_first=x, mole_share=w) for x, w in phases],
                  partial_pressure_Pa=partial, condensable_pressure_Pa=total,
                  y_first=partial[pair[0]]/total,
                  basis="Equilibrated binary liquids before vapor withdrawal. Ideal gas, negligible pressure "
                        "corrections, no solids. Condensable vapor fraction excludes carrier gas.")


def _dissolved_fraction(target, groups, profile, t, fix, blend=None):
    """Search along a fixed solvent ratio, then check stability across all compositions."""
    lo, hi = 1e-8, 1-1e-8
    if groups is None:
        check(log(lo) <= target <= log(hi), "unresolved trace solubility", fix)
        return exp(target), 1.

    def composition(x):
        return [x, 1-x] if blend is None else [x, (1-x)*(1-blend), (1-x)*blend]

    def residual(x):
        value = log(x)+groups.log_gamma(composition(x), t)[0]-target
        check(isfinite(value), "nonfinite solute potential", fix)
        return value

    # A miscibility gap can leave three crossings. The first or the
    # most concentrated need not be the stable one. The mesh proposes
    # candidates only. Tangent checks test competing compositions.
    knots = sorted({i/64 for i in range(1, 64)} |
                   {x for j in range(2, 9) for x in (10.**-j, 1-10.**-j)})
    values = [residual(x) for x in knots]
    for left, right, a, b in zip(knots, knots[1:], values, values[1:]):
        if a > 0 or b < 0:
            continue
        for _ in range(60):
            mid = (left+right)/2
            if mid in (left, right):
                break
            if residual(mid) < 0:
                left = mid
            else:
                right = mid
        x = min((left, right), key=lambda z: abs(residual(z)))
        if abs(residual(x)) > 1e-10:
            continue
        try:
            if blend is None:
                check_binary_tangent(x, groups, t, profile)
            else:
                check_ternary_tangent(composition(x), groups, t, profile)
        except DomainError:
            continue
        slope = _activity_slope(composition(x), groups, t)
        check(isfinite(slope) and slope > 0, "unresolved solute activity slope", fix)
        return x, slope
    raise DomainError("no supported solubility crossing resolved", fix)


def _liquid_hessian(x, groups, t):
    """Hessian of G_mix/RT in x[0], x[1], eliminating the last species."""
    matrix = _group_curvature(x, groups, t)

    def entry(i, j):
        return matrix[i][j]/sqrt(x[i]*x[j])

    def h(i, j):
        return entry(i, j)-entry(i, 2)-entry(2, j)+entry(2, 2)

    return h(0, 0), h(0, 1), h(1, 1)


def _liquid_displacement(x, groups, t, current, aim, fix):
    """Invert d(μ0−μ2, μ1−μ2) = H dx on the composition simplex."""
    a, b, c = _liquid_hessian(x, groups, t)
    det = a*c-b*b
    check(det > 0 and a > 0, "unstable trial liquid", fix)
    p, q, r = (y-z for y, z in zip(aim, current, strict=True))
    dx, dy = (c*(p-r)-b*(q-r))/det, (a*(q-r)-b*(p-r))/det
    return [dx, dy, -dx-dy]


def _fixed_liquid_contacts(fixed, lower, groups, profile, t):
    """Find two supporting contacts with one specified fraction in the first liquid."""
    fix = "Measure both liquid compositions at the same bath and resolve the branch or any trace component."
    sign = 1 if lower else -1

    def mu(x):
        return [log(z)+g for z, g in zip(x, groups.log_gamma(x, t), strict=True)]

    def solve(x, y):
        for _ in range(40):
            left, right = mu(x), mu(y)
            delta = [r-l for l, r in zip(left, right, strict=True)]
            if max(map(abs, delta)) <= 1e-11:
                return x, y
            # The specified fraction x2 stays fixed. Change x along
            # (1,-1,0) and recover the full dμ/dx0 from x·dμ=0.
            a, b, c = _liquid_hessian(x, groups, t)
            d0, d1 = a-b, b-c
            d2 = -x[0]*d0-x[1]*d1
            direction = [d0+d2, d1+d2, d2]
            # The common potential must also obey y·dμ_y=0.
            divisor = dot(y, direction)
            check(abs(divisor) > 1e-10, "singular liquid tie line", fix)
            shift = dot(y, delta)/divisor
            aim = [m+shift*d for m, d in zip(left, direction, strict=True)]
            dx = [shift, -shift, 0.]
            dy = _liquid_displacement(y, groups, t, right, aim, fix)
            step = min([1.] + [-.8*z/d for z, d in zip(x+y, dx+dy, strict=True) if d < 0])
            x, y = ([z+step*d for z, d in zip(zs, ds, strict=True)] for zs, ds in ((x, dx), (y, dy)))
            check(sign*(y[2]-fixed) > 1e-7, "coincident or reversed liquid branches", fix)
        raise DomainError("unresolved liquid tie line", fix)

    contacts = []
    # Seeds only. Never use the phase label or the separation of an
    # intermediate Newton iterate as evidence of a supported tie line.
    for v in (.9, .6, .3):
        w = fixed+(1-fixed)*v if lower else fixed*(1-v)
        for u in (.02, .15, .5, .85, .98):
            try:
                x, y = solve([(1-fixed)*u, (1-fixed)*(1-u), fixed], [(1-w)*u, (1-w)*(1-u), w])
                check(min(x+y) >= 1e-8 and all(abs(fsum(z)-1) < 1e-10 for z in (x, y)),
                      "unresolved trace or composition balance", fix)
                if any(max(abs(a-b) for a, b in zip(x+y, i+j, strict=True)) < 1e-8 for i, j in contacts):
                    continue
                check_ternary_tangent(x, groups, t, profile, second=y)
            except DomainError:
                continue
            contacts.append((x, y))
    check(contacts, "no supported tie line resolved on this branch", fix)
    check(len(contacts) == 1, "multiple tie lines match the specified fraction", fix)
    return contacts[0]


def liquid_tie_line(components, pressure_Pa, T_K, fixed_species, mole_fraction, branch, counts, parameters):
    """Ternary liquid compositions from a coordinate on one coexistence branch."""
    fix = ("Supply three distinct species, a measured lower or upper phase fraction of one named "
           "species and liquid parameters at this temperature and pressure.")
    check(isinstance(components, list) and len(components) == 3 and all(eq.identifier(k) for k in components)
          and len(set(components)) == 3 and fixed_species in components and branch in ("lower", "upper")
          and bounded(mole_fraction, 1e-8, 1-1e-8) and bounded(pressure_Pa, 1e-9, 1e12)
          and bounded(T_K, 1, 1e4), "invalid tie line request", fix)
    names = sorted(k for k in components if k != fixed_species)+[fixed_species]
    try:
        at, bulk = _solute_models(names, counts, parameters)
        x, y = _fixed_liquid_contacts(mole_fraction, branch == "lower", at(T_K), bulk.at(T_K), T_K)
    except DomainError:
        raise
    except (ValueError, ArithmeticError) as error:
        raise DomainError("unresolved ternary phase equilibrium", fix) from error
    lo, hi = (x, y) if branch == "lower" else (y, x)
    return report(pressure_Pa=pressure_Pa, T_K=T_K, fixed_species=fixed_species, branch=branch,
                  lower=dict(zip(names, lo, strict=True)), upper=dict(zip(names, hi, strict=True)),
                  model="Dortmund_UNIFAC" if bulk.modified else "original_UNIFAC",
                  basis="Two liquid compositions ordered by the fixed species. One within-layer mole fraction "
                        "supplied. No phase amounts. Numerical common tangent, "
                        "bounded root search, no solid or vapor competition or pressure corrections.")


def _coexisting_saturation(target, groups, profile, t, feed):
    """Two ternary liquids with one crystal. The crystal fixes the solute potential."""
    fix = "Measure the liquid phase compositions and relative amounts at crystal saturation."

    def mu(x):
        return [log(z)+g for z, g in zip(x, groups.log_gamma(x, t), strict=True)]

    def seed(u):
        # Propose a point on each solvent-rich branch. These roots
        # alone are neither stable phases nor observable answers.
        lo, hi = 1e-10, 1-1e-10
        for _ in range(48):
            z = (lo+hi)/2
            x = [z, (1-z)*(1-u), (1-z)*u]
            if mu(x)[0] < target:
                lo = z
            else:
                hi = z
        return x

    def contacts(u, v):
        x, y = seed(u), seed(v)
        for _ in range(48):
            left, right = mu(x), mu(y)
            # Gibbs-Duhem requires x·dμ = y·dμ = 0 at the respective
            # liquids. With μ0 fixed, solve for both common solvent μ.
            det = x[1]*y[2]-x[2]*y[1]
            check(det > 1e-8, "unresolved distinct solvent ratios", fix)
            a = dot(x, left)-x[0]*target
            b = dot(y, right)-y[0]*target
            aim = [target, (a*y[2]-b*x[2])/det, (x[1]*b-y[1]*a)/det]
            if all(abs(m-n) < 1e-11 for side in (left, right) for m, n in zip(side, aim, strict=True)):
                return x, y
            dx = _liquid_displacement(x, groups, t, left, aim, fix)
            dy = _liquid_displacement(y, groups, t, right, aim, fix)
            step = min([1.] + [-.8*z/d for z, d in zip(x+y, dx+dy, strict=True) if d < 0])
            x, y = ([z+step*d for z, d in zip(zs, ds, strict=True)] for zs, ds in ((x, dx), (y, dy)))
        raise DomainError("unresolved common potentials", fix)

    for u, v in ((.01, .99), (.1, .9), (.001, .999), (.01, .75), (.25, .99)):
        try:
            x, y = contacts(u, v)
            # The lever rule here uses moles of solvent, not of solution.
            a, b = (z[2]/(z[1]+z[2]) for z in (x, y))
            if not a <= feed <= b:
                continue
            check(all(1e-8 <= z <= 1-1e-8 for z in (x[0], y[0], a, b)),
                  "unresolved trace in coexisting liquids", fix)
            check_ternary_tangent(x, groups, t, profile, second=y)
            if feed in (a, b):
                single = x if feed == a else y
                return single[0], [(single, 1.)]
            left = (b-feed)/(1-x[0])
            right = (feed-a)/(1-y[0])
            w = left/(left+right)
            total = [w*i+(1-w)*j for i, j in zip(x, y, strict=True)]
            check(abs(fsum(total)-1) < 1e-10 and abs(total[2]/(total[1]+total[2])-feed) < 1e-10,
                  "invalid solvent balance", fix)
            return total[0], [(x, w), (y, 1-w)]
        except DomainError:
            continue
    raise DomainError("no supported two-liquid saturation resolved", fix)


def solute_solubility(pair, pressure_Pa, T_K, *, tm_K=None, fusion_J_mol=None, delta_cp_J_mol_K=0,
                      solid_transitions=None, reference=None, counts=None, parameters=None, cosolvent=None,
                      allow_liquid_split=False):
    """Invert the solute chemical potential at one bath, optionally using another solvent."""
    pair_check(pair)
    fix = ("Supply either a pure fusion card or a second saturated solution of the same solid "
           "at this temperature and pressure. Resolve liquid and solid identities and trace limits.")
    check(bounded(pressure_Pa, 1e-9, 1e12) and bounded(T_K, 1, 1e4)
          and bounded(delta_cp_J_mol_K, -1e6, 1e6), "invalid solubility conditions", fix)
    names = set(pair)
    check(type(allow_liquid_split) is bool and (not allow_liquid_split or cosolvent is not None),
          "liquid splitting here requires a solvent blend", fix)
    liquids = None
    blend = None
    components = list(pair)
    if cosolvent is not None:
        check(isinstance(cosolvent, dict) and cosolvent.keys() == {"solvent", "x_in_solvents"}
              and eq.identifier(cosolvent["solvent"]) and cosolvent["solvent"] not in names
              and bounded(cosolvent["x_in_solvents"], 1e-8, 1-1e-8),
              "invalid cosolvent or mole fraction", "Use a distinct solvent and its solute-free mole fraction.")
        components.append(cosolvent["solvent"])
        names.add(components[-1])
        blend = cosolvent["x_in_solvents"]
    if reference is None:
        check(bounded(tm_K, T_K, 1e4) and T_K < tm_K and bounded(fusion_J_mol, 1e-6, 1e9),
              "need a sub-melting bath and pure fusion card", fix)
        path, = solid_steps([tm_K], [solid_transitions] if solid_transitions is not None else None)
    else:
        check(isinstance(reference, dict) and reference.keys() == {"solvent", "x_first"}
              and eq.identifier(reference["solvent"]) and reference["solvent"] != pair[0]
              and (blend is not None or reference["solvent"] != pair[1])
              and bounded(reference["x_first"], 1e-8, 1-1e-8) and tm_K is None and fusion_J_mol is None
              and delta_cp_J_mol_K == 0 and solid_transitions is None, "invalid common-bath reference", fix)
        names.add(reference["solvent"])
    check((counts is None and parameters is None) or
          (isinstance(counts, dict) and counts.keys() == names and parameters is not None),
          "expected one consistent group assignment for every species", fix)

    def model(keys):
        if counts is None:
            return None, None
        at, bulk = _solute_models(keys, {k: counts[k] for k in keys}, parameters)
        return at(T_K), bulk.at(T_K)

    try:
        if reference is None:
            drive, _ = _crystal_drive(T_K, tm_K, fusion_J_mol, delta_cp_J_mol_K, path, fix)
            target = -drive
        else:
            ref, profile = model([pair[0], reference["solvent"]])
            z = reference["x_first"]
            target = log(z)
            if ref is not None:
                check_binary_tangent(z, ref, T_K, profile)
                target += ref.log_gamma([z, 1-z], T_K)[0]
        check(isfinite(target) and target < 0, "need a solid below pure liquid potential", fix)
        groups, profile = model(components)
        try:
            fraction, slope = _dissolved_fraction(target, groups, profile, T_K, fix, blend)
        except DomainError:
            if not allow_liquid_split or groups is None:
                raise
            fraction, liquids = _coexisting_saturation(target, groups, profile, T_K, blend)
            slope = None
    except DomainError:
        raise
    except (ArithmeticError, ValueError) as error:
        raise DomainError("unresolved isothermal solubility", fix) from error
    mixture = {}
    scope = "Numerical binary tangent check."
    if blend is not None:
        mixture = dict(cosolvent=cosolvent, liquid_mole_fractions={
            pair[0]: fraction, pair[1]: (1-fraction)*(1-blend), components[2]: (1-fraction)*blend})
        scope = "Fixed solvent ratio. Numerical ternary tangent check. Only homogeneous solutions returned."
        if liquids is not None:
            mixture["liquids"] = [dict(mole_share=w, mole_fractions=dict(zip(components, x, strict=True)))
                                  for x, w in liquids]
            scope = (("Two equilibrium liquids. " if len(liquids) == 2 else "At a liquid split boundary. ")
                     + "Fractions outside liquids are overall. No homogeneous log slope. "
                     "Numerical ternary tangent check.")
    return report(pair=pair, pressure_Pa=pressure_Pa, T_K=T_K, x_first=fraction, **mixture,
                  model=("Dortmund_UNIFAC" if isinstance(groups, _DortmundGroups) else
                         "original_UNIFAC" if groups is not None else "ideal"),
                  reference=reference, ln_saturation_activity=target, activity_log_slope=slope,
                  basis="One solute crystal at a common bath. Pure-liquid activity standard. "
                        f"{scope} Other solids may preempt saturation.")


def solute_saturation(pair, pressure_Pa, x_first, tm_K, fusion_J_mol, bracket_K, *,
                      delta_cp_J_mol_K=0, solid_transitions=None, counts=None, parameters=None,
                      liquid_scope="whole_binary"):
    """One specified pure solute crystal branch. No solvent fusion card is implied."""
    pair_check(pair)
    fix = ("Supply a liquid solute mole fraction, a temperature bracket for one ordinary melting "
           "crossing and compatible pure data at this pressure. Resolve any liquid separation.")
    check(bounded(pressure_Pa, 1e-9, 1e12) and bounded(x_first, 1e-8, 1-1e-8)
          and bounded(tm_K, 1, 1e4) and bounded(fusion_J_mol, 1e-6, 1e9)
          and bounded(delta_cp_J_mol_K, -1e6, 1e6)
          and isinstance(bracket_K, list) and len(bracket_K) == 2
          and all(bounded(t, 1, tm_K) for t in bracket_K) and bracket_K[0] < bracket_K[1],
          "invalid solute saturation inputs", fix)
    check(liquid_scope in ("whole_binary", "at_saturation"), "invalid liquid stability scope", fix)
    check((counts is None) == (parameters is None), "expected both group counts and parameters", fix)
    models = _solute_models(pair, counts, parameters) if counts is not None else None
    path, = solid_steps([tm_K], [solid_transitions] if solid_transitions is not None else None)
    x = [x_first, 1-x_first]
    lo, hi = bracket_K

    def state(t):
        # Constant liquid minus high-crystal heat capacity. Solid steps
        # add only below their own transition, with no extra heat capacity.
        drive, q = _crystal_drive(t, tm_K, fusion_J_mol, delta_cp_J_mol_K, path, fix)
        groups = models[0](t) if models else None
        gamma = groups.log_gamma(x, t)[0] if groups else 0.
        excess = _partial_excess_heat(groups, x, t) if groups else 0.
        partial = q+excess+fsum(h for u, h in path if t < u)
        residual = log(x_first)+gamma+drive
        check(isfinite(residual) and isfinite(partial) and partial > 0,
              "unresolved or nonpositive partial fusion heat", fix)
        return residual, gamma, excess, partial

    try:
        # A non-monotone drive or hidden solid switch can invalidate a
        # single bisection. Sample both smooth segments and the warm side
        # of each step, where that step no longer contributes enthalpy.
        probes = sorted({lo, hi, *(lo+(hi-lo)*i/16 for i in range(1, 16)),
                         *(u for u, _ in path if lo < u < hi)})
        values = [state(t)[0] for t in probes]
        check(values[0] >= 0 >= values[-1] and all(a >= b for a, b in zip(values, values[1:])),
              "bracket does not resolve ordinary solute saturation", fix)
        for _ in range(60):
            mid = (lo+hi)/2
            if mid in (lo, hi):
                break
            if state(mid)[0] > 0:
                lo = mid
            else:
                hi = mid
        t = hi
        residual, gamma, excess, partial = state(t)
        check(abs(residual) < 1e-9, "unresolved solute root", fix)
        factor = 1.
        if models:
            groups = models[0](t)
            if liquid_scope == "whole_binary":
                group_support(pair, pressure_Pa, t, x_first, (groups, models[1]))
            else:
                check_binary_tangent(x_first, groups, t, models[1].at(t))
            factor = _activity_slope(x, groups, t)
        check(factor > 0 and isfinite(factor), "unresolved solute activity slope", fix)
    except DomainError:
        raise
    except (ArithmeticError, ValueError) as error:
        raise DomainError("unresolved solute thermodynamics", fix) from error

    at_step = any(abs(t-u) <= 1e-12*t for u, _ in path)
    return report(pair=pair, pressure_Pa=pressure_Pa, x_first=x_first, saturation_K=t,
                  liquid_scope=liquid_scope,
                  model=("Dortmund_UNIFAC" if models[1].modified else "original_UNIFAC") if models else "ideal",
                  ln_gamma=gamma,
                  partial_excess_H_J_mol=excess, activity_log_slope=factor,
                  partial_fusion_H_J_mol=None if at_step else partial,
                  dT_dln_x_K=None if at_step else R*t*t*factor/partial,
                  basis="Solute saturation only. Other solids or liquids can preempt it. Positive partial "
                        "fusion heat and homogeneous liquid assumed, with sampled checks. At a crystal "
                        "switch the fusion heat and temperature derivative are not unique.")


def _bisect_curve(f, lo, hi, *, xtol):
    """Bracket either orientation. The caller also checks the physical residual."""
    fix = "Check the phase range and supply an isolated crossing with opposite endpoint signs."
    left, right = f(lo), f(hi)
    check(isfinite(left) and isfinite(right), "nonfinite phase bracket", fix)
    if not left or not right:
        return lo if not left else hi
    check((left < 0) != (right < 0), "phase root outside bracket", fix)
    for _ in range(96):
        mid = lo+(hi-lo)/2
        if hi-lo <= xtol or mid in (lo, hi):
            return mid
        value = f(mid)
        check(isfinite(value), "nonfinite phase residual", fix)
        if not value:
            return mid
        if (value < 0) == (left < 0):
            lo = mid
        else:
            hi = mid
    raise DomainError("unresolved phase bracket", fix)


def _phase_solvers():
    """Keep the reference solvers where installed. An incomplete installation is an error."""
    try:
        from scipy.optimize import brentq, minimize_scalar
    except ModuleNotFoundError as error:
        if error.name != "scipy":
            raise DomainError("incomplete SciPy installation", "Repair the installed SciPy dependencies.") from error
        return _bisect_curve, None
    except ImportError as error:
        raise DomainError("unusable SciPy installation", "Check scipy.optimize and its dependencies.") from error
    return brentq, minimize_scalar


def group_phase_curve(pair, phases, target_x, counts, parameters):
    """Empirical comparison. Assume one convex liquid and ordinary fusion for every branch."""
    pair_check(pair)
    check(isinstance(phases, dict) and phases.keys() == set(pair) and
          all(eq.valid_phase_data(v) for v in phases.values()), "invalid phase functions", eq.REPAIR)
    check(isinstance(target_x, list) and 1 <= len(target_x) <= 1024
          and all(bounded(x, 0, 1) for x in target_x), "invalid liquid fractions")
    prepared = [eq.prepare(k, **phases[k]) for k in pair]
    pressure = prepared[0][2]["pressure_Pa"]
    cold, hot = (float(prepared[0][0][i]) for i in [0, -1])
    other, _, origin = prepared[1]
    check(pressure == origin["pressure_Pa"] and cold == other[0] and hot == other[-1],
          "incompatible phase ranges or pressures", eq.REPAIR)
    pure = [eq.pure_result(*p) for p in prepared]
    at, bulk = _solute_models(pair, counts, parameters)
    fix = "Extend phase data or check liquid stability, fusion heats and directed interactions."
    # The same temperatures recur across compositions and the four
    # boundary comparisons. Keep these caches local to this request.
    at = lru_cache(maxsize=256)(at)
    floors = [min(d.min_heat for bounds in forms.values() for d in bounds) for _, forms, _ in prepared]

    def ordinary(x, i, t):
        # d[(mu_liquid - mu_crystal)/T]/dT = -partial_fusion_heat/T².
        # A temperature-dependent interaction contributes A-C*T², not
        # the value A+B*T+C*T² used by the activity itself.
        heat = _partial_excess_heat(at(t), [x, 1-x], t, i)
        check(isfinite(heat) and heat > -floors[i], "unresolved or nonpositive partial fusion heat", fix)

    def support(x, t):
        return group_support(pair, pressure, t, x, (at(t), bulk))

    @lru_cache(maxsize=4096)
    def drive(t, i, side):
        forms = prepared[i][1]
        d = max(curves[side].at(Fraction(t)) for curves in forms.values())
        return float(d/R)

    @lru_cache(maxsize=1024)
    def crossings(x, i, side):
        fraction = x if i == 0 else 1-x
        if not fraction:
            return cold
        shift = log(x) if not i else log1p(-x)

        def gap(t):
            return drive(t, i, side) + shift + at(t).log_gamma([x, 1-x], t)[i]

        if bulk.modified:
            for j in range(17):
                ordinary(x, i, cold+(hot-cold)*j/16)
        if gap(cold) <= 0:
            return cold
        check(gap(hot) < 0, "solid persists at upper bound", fix)
        root = solve(gap, cold, hot, xtol=1e-11)
        check(abs(gap(root)) < 1e-8, "unresolved group liquidus", fix)
        if bulk.modified:
            ordinary(x, i, root)
        return root

    def boundary(left, right):
        # The first pure-solid saturation T increases with x. The second
        # decreases. Their intersection is the eutectic for a convex liquid.
        def difference(x):
            return crossings(x, 0, left)-crossings(x, 1, right)
        x = solve(difference, 0, 1, xtol=1e-14)
        t = crossings(x, 0, left)
        check(t > cold and abs(difference(x)) < 1e-7, "unresolved group eutectic", fix)
        support(x, t)
        return t, x

    def point(x):
        if x in (0, 1):
            return eq.liquidus(prepared, x)
        lo, hi = (max(crossings(x, i, side) for i in (0, 1)) for side in (0, 1))
        check(cold < lo <= hi, "unresolved group liquidus bounds", fix)
        gamma = support(x, lo)
        if hi != lo:
            support(x, hi)
        possible = []
        for i, name in enumerate(pair):
            shift = gamma[i]+(log(x) if not i else log1p(-x))
            for form, (_, upper) in sorted(prepared[i][1].items()):
                if float(upper.at(Fraction(lo))/R)+shift >= -1e-8:
                    possible.append(dict(smiles=name, crystal=form))
        check(possible, "no solid resolved at upper driving force", fix)
        return dict(x_first=x, liquidus_interval_K=[lo, hi], possible_last_solids=possible)

    solve, _ = _phase_solvers()
    try:
        low, _ = boundary(0, 0)
        high, _ = boundary(1, 1)
        _, xmin = boundary(1, 0)
        _, xmax = boundary(0, 1)
        check(low <= high and xmin <= xmax, "inverted group boundary", fix)
        points = [point(x) for x in target_x]
    except DomainError:
        raise
    except (ArithmeticError, ValueError, RuntimeError) as error:
        raise DomainError("unresolved empirical phase curve", fix) from error
    model = "Dortmund UNIFAC" if bulk.modified else "Original UNIFAC"
    details = {}
    if bulk.modified or solve is _bisect_curve:
        details["root_solver"] = "bisection" if solve is _bisect_curve else "scipy.optimize.brentq"
    return report(pair=pair, pressure_Pa=pressure, pure=pure, points=points, **details,
                  eutectic=dict(temperature_interval_K=[low, high], x_first_interval=[xmin, xmax]),
                  basis=f"{model}, separate pure solids. Conditional on a convex homogeneous liquid "
                        "and positive partial fusion heats. Sampled stability checks cannot establish either "
                        "over the continuum. No parameter or model error included.")


def _solid_support(pair, pressure, t, drives, models, feed):
    # With no liquid left we still need to check that no amount of
    # liquid could lower G. A supporting tangent with both intercepts
    # above the pure solids is sufficient. Try the feed first.
    def gaps(x):
        a, b = models[0].log_gamma([x, 1-x], t) if models else (0., 0.)
        return drives[0]+log(x)+a, drives[1]+log1p(-x)+b

    if min(gaps(feed)) > 1e-10:
        return  # support at the feed was already checked by phase_partition

    def slope(x):
        left, right = gaps(x)
        return left-right

    # At the minimum of the molar energy both intercepts are equal.
    # If too close to a pure end, try a resolved tangent next to it.
    lo, hi = 1e-8, 1-1e-8
    if slope(lo) >= 0:
        x = lo
    elif slope(hi) <= 0:
        x = hi
    else:
        x = _bisect_curve(slope, lo, hi, xtol=1e-15)
    if models:
        group_support(pair, pressure, t, x, models)
    check(min(gaps(x)) > 1e-10, "unresolved all-solid equilibrium",
          "Resolve the eutectic, verify liquid stability and check the pure phases at this bath.")


def _partition(pair, masses, w, t, drives, pressure, models, minimize_scalar):
    """Minimize total G per initial mole in RT units, relative to the two pure solids."""
    stock = (w, 1-w)
    moles = [g/m for g,m in zip(stock, masses, strict=True)]
    initial = sum(moles)
    profile = models[1].at(t) if models else None
    fix = "Resolve the temperature away from coexistence and check liquid stability and pure phase data."

    def residual(i, removed):
        remaining = list(moles)
        remaining[i] *= 1-removed
        n = sum(remaining)
        return n, [v/n for v in remaining]

    def energy(i, removed):
        n, x = residual(i, removed)
        excess = profile(x)[0]/(R*t) if profile else 0.
        g = fsum([excess, *(v*(d+log(v)) for v,d in zip(x, drives, strict=True) if v)])
        return g*n/initial

    def stationary(i):
        # Along this edge dG/dz = -n_i(feed) * (mu_i(liquid) - mu_i(solid)).
        # Convexity makes the gap decrease as the crystal amount increases.
        def gap(z):
            _, x = residual(i, z)
            if not x[i]:
                return -1.  # limit of the clipped log as i vanishes
            gamma = models[0].log_gamma(x, t)[i] if models else 0.
            value = drives[i] + log(x[i]) + gamma
            check(isfinite(value), "nonfinite chemical potential", fix)
            return max(-1., value)

        return 0. if gap(0.) <= 0 else _bisect_curve(gap, 0., 1., xtol=1e-15)

    # At fixed liquid composition, total G is linear in liquid amount.
    # The minimum is all solid or exhausts at least one stock into the liquid.
    # On either resulting edge only one pure crystal can be present.
    candidates = [(energy(0, 0), 0, 0.)]
    for i in range(2):
        if minimize_scalar is None:
            z = stationary(i)
            value = energy(i, z)
        else:
            result = minimize_scalar(lambda z, i=i: energy(i, z), bounds=(0., 1.), method="bounded",
                                     options={"xatol": 1e-13})
            check(result.success, "unresolved liquid partition", fix)
            value, z = float(result.fun), float(result.x)
        candidates.extend([(value, i, z), (energy(i, 1.), i, 1.)])
    check(all(isfinite(c[0]) for c in candidates), "nonfinite liquid partition", fix)
    minimum, index, amount = min(candidates)
    check(abs(minimum) > 1e-10, "indeterminate phase amounts near the eutectic", fix)
    if minimum > 0:
        _solid_support(pair, pressure, t, drives, models, moles[0]/initial)
        solid = list(stock)
        liquid_x = None
    else:
        # A bounded optimizer can stop a few ulps inside a liquid endpoint.
        # Test the actual endpoint and require strictly negative potentials there.
        if candidates[0][0]-minimum <= 1e-12:
            amount = 0.
        solid = [0., 0.]
        solid[index] = amount*stock[index]
        liquid = [(g-s)/m for g,s,m in zip(stock, solid, masses, strict=True)]
        liquid_x = liquid[0]/sum(liquid)
        check(1e-8 <= liquid_x <= 1-1e-8, "unresolved trace composition in liquid", fix)
        gamma = group_support(pair, pressure, t, liquid_x, models) if models else (0., 0.)
        # All-liquid requires two strict inequalities. With a crystal only
        # that species may be at equality. Also check extensive Gibbs energy.
        for i, shift in enumerate((log(liquid_x), log1p(-liquid_x))):
            gap = drives[i]+shift+gamma[i]
            check((solid[i] > 1e-8 and abs(gap) < 1e-6) or (solid[i] == 0 and gap < -1e-8),
                  "indeterminate phase amounts at a branch boundary", fix)
        tangent = fsum(n * (d+log(n/sum(liquid))+g) for n, d, g in zip(liquid, drives, gamma, strict=True))
        check(abs(tangent/initial-minimum) <= 1e-9*max(1., abs(minimum)),
              "chemical potentials disagree with bulk partition energy", fix)
    return dict(liquid_mass_fraction=1-sum(solid), liquid_x_first=liquid_x,
                solid_mass_fractions=dict(zip(pair, solid, strict=True)))


def _phase_masses(pair, masses):
    """The entire binary mass dependence is through the ratio M_second/M_first."""
    fix = "Supply a positive g/mol value or a [low, high] interval for each component."
    check(isinstance(masses, dict) and masses.keys() == set(pair), "invalid molar masses", fix)
    bands = {}
    for k in pair:
        v = masses[k]
        bounds = v if isinstance(v, list) else [v, v]
        check(len(bounds) == 2 and all(bounded(x, 1e-6, 1e9) for x in bounds)
              and bounds[0] <= bounds[1], "invalid molar masses", fix)
        bands[k] = bounds
    (a_lo, a_hi), (b_lo, b_hi) = (bands[k] for k in pair)
    corners = [(a_hi, b_lo)]
    if a_lo != a_hi or b_lo != b_hi:
        corners.append((a_lo, b_hi))
    details = {}
    if any(isinstance(v, list) for v in masses.values()):
        details = dict(molar_mass_g_mol=bands,
                       mass_scope="Independent mass intervals. Extrema use opposite ends of the two ranges. "
                                  "Shared isotope or source constraints could narrow them.")
    return corners, details


def _feed_mole(w, masses, *, lower=None):
    a, b = map(Fraction, masses)
    x = w*b / (w*b + (1-w)*a)
    return float(x) if lower is None else eq.outward(x, lower)


def _amount_range(pair, ends):
    """Fixed bath, varying mass ratio. Each pure solid is largest at its own end."""
    fractions = [p["liquid_mass_fraction"] for p in ends]
    xs = [p["liquid_x_first"] for p in ends if p["liquid_x_first"] is not None]
    check(not xs or len(xs) == len(ends), "inconsistent all-solid equilibrium across molar masses",
          "Resolve the eutectic and check the single-liquid assumption at this temperature.")
    solids = {}
    for k in pair:
        values = [p["solid_mass_fractions"][k] for p in ends]
        solids[k] = [min(values), max(values)]
    # Above the eutectic the liquid composition is the feed clipped to
    # the saturation interval. On the first-solid side its mass fraction
    # is 1-w + (1-w)*x_sat/((1-x_sat)*ratio). The second side reverses
    # the monotonicity. A fully liquid interval can lie BETWEEN two
    # feeds that each leave a different crystal.
    upper = 1. if all(lo == 0 for lo, _ in solids.values()) else max(fractions)
    return dict(liquid_mass_fraction_interval=[min(fractions), upper],
                liquid_x_first_interval=[min(xs), max(xs)] if xs else None,
                solid_mass_fraction_intervals=solids)


def phase_partition(pair, phases, molar_mass_g_mol, counts, parameters, mass_fraction_first, temperature_K):
    """Calculate actual model amounts at a single bath temperature, with no switch inferred from a curve."""
    prepared, _, _, _ = eq.prepare_binary(pair, phases, "separate", None, None)
    pressure = prepared[0][2]["pressure_Pa"]
    grid = prepared[0][0]
    check(bounded(temperature_K, grid[0], grid[-1]) and bounded(mass_fraction_first, 0, 1)
          and 0 < mass_fraction_first < 1, "expected interior binary feed and temperature on the phase grid")
    cases, details = _phase_masses(pair, molar_mass_g_mol)
    t, drives = Fraction(temperature_K), []
    for _, forms, _ in prepared:
        lo, hi = [max(curves[side].at(t) for curves in forms.values()) for side in (0, 1)]
        check(lo == hi, "a single phase partition needs point Gibbs differences",
              "Evaluate distinct pure scenarios separately or use phase_contrast for intervals.")
        drives.append(float(lo/R))
    try:
        at, bulk = _solute_models(pair, counts, parameters)
        models = at(temperature_K), bulk
        # Use the same precise edge roots at both mass extrema. Keep
        # the historical original-model minimizer on scalar inputs.
        minimize = None if bulk.modified or details else _phase_solvers()[1]
        rows = []
        for masses in cases:
            first, second = mass_fraction_first/masses[0], (1-mass_fraction_first)/masses[1]
            group_support(pair, pressure, temperature_K, first/(first+second), models)
            args = (pair, masses, mass_fraction_first, temperature_K, drives, pressure)
            rows.append(dict(ideal=_partition(*args, None, minimize), group=_partition(*args, models, minimize)))
    except DomainError:
        raise
    except (ImportError, ArithmeticError, ValueError, RuntimeError) as error:
        raise DomainError("unresolved phase partition",
                          "Check liquid Gibbs parameters and the supplied calculation range.") from error
    states = rows[0]
    if details:
        details["mass_cases"] = [dict(molar_mass_g_mol=dict(zip(pair, ab, strict=True)), **row)
                                 for ab, row in zip(cases, rows, strict=True)]
        w = Fraction(mass_fraction_first)
        details["feed_x_first_interval"] = [_feed_mole(w, cases[0], lower=True),
                                            _feed_mole(w, cases[-1], lower=False)]
        states = {k: _amount_range(pair, [row[k] for row in rows]) for k in ("ideal", "group")}
    if minimize is None:
        details.update(partition_solver="chemical_potential_bisection",
                       group_model="Dortmund_UNIFAC" if bulk.modified else "original_UNIFAC")
    return report(pair=pair, pressure_Pa=pressure, mass_fraction_first=mass_fraction_first, **details,
                  temperature_K=temperature_K, **states,
                  basis="Equilibrium with separate pure crystals and one convex liquid. Mass fractions of "
                        "the entire feed. Numerical minimization, no claim about rates or detectability.")


def phase_readout(pair, scenarios, molar_mass_g_mol, counts, parameters, mass_fraction_first,
                  mass_fraction_error, temperature_K, temperature_error_K, decision_mass_fraction,
                  assay_error):
    """Evaluate an entered set point, without optimizing it or replacing it by the window midpoint."""
    check(bounded(temperature_K, 0, 1e6) and temperature_K > 0, "expected positive bath temperature in K")
    check(bounded(decision_mass_fraction, 0, 1) and 0 < decision_mass_fraction < 1
          and bounded(assay_error, 0, 1), "expected an interior solid cutoff and absolute assay error")
    fix = ("Check phase equilibrium and solid identities, measure the feed and bath bounds and "
           "calibrate solid mass recovery against a blank and a known solid fraction.")

    def window(required):
        data = phase_contrast(pair, scenarios, molar_mass_g_mol, counts, parameters,
                              [mass_fraction_first], mass_fraction_error, required, temperature_error_K)
        option = data["feeds"][0]["one_liquid"]
        if option is None:
            return None
        # Use both ends of the actual temperature band, including rounding of the requested setting.
        margin = min(temperature_K - option["above_K"], option["below_K"] - temperature_K) - temperature_error_K
        if margin <= 1e-7:
            return None
        return dict(pressure_Pa=data["pressure_Pa"], margin_K=margin,
                    ideal=option["ideal_solid"], group=option["group_solid"])

    state = window(0)
    check(state is not None, "no common liquid versus solid contrast at this bath setting", fix)
    solid_model = "group" if state["ideal"] is None else "ideal"
    clear_model = "ideal" if solid_model == "group" else "group"
    species = state[solid_model]
    # Independently minimize total Gibbs energy for each point card. At fixed
    # temperature the lever rule is monotone in feed on a single solid branch.
    # With increasing solubility the hot end gives the least solid.
    cases, details = _phase_masses(pair, molar_mass_g_mol)
    by_scenario = {}
    for name, phases in scenarios.items():
        amounts = []
        for dw in (-1, 0, 1):
            w = mass_fraction_first + dw*mass_fraction_error
            for dt in (-1, 0, 1):
                t = temperature_K + dt*temperature_error_K
                result = phase_partition(pair, phases, molar_mass_g_mol, counts, parameters, w, t)
                if "partition_solver" in result:
                    details.update(group_model=result["group_model"], partition_solver=result["partition_solver"])
                for row in result.get("mass_cases", [result]):
                    masses = row.get("molar_mass_g_mol", molar_mass_g_mol)
                    a, b = (masses[k] for k in pair)
                    for key in ("ideal", "group"):
                        phase = row[key]
                        crystal = phase["solid_mass_fractions"]
                        liquid = phase["liquid_mass_fraction"]
                        x = phase["liquid_x_first"]
                        check(x is not None and abs(liquid + sum(crystal.values()) - 1) < 1e-10
                              and abs(liquid*a*x/(a*x+b*(1-x)) + crystal[pair[0]] - w) < 1e-10,
                              "partition does not recover the feed", fix)
                        if key == clear_model:
                            check(liquid == 1 and sum(crystal.values()) == 0, "unexpected solid on clear branch", fix)
                        else:
                            check(sum(crystal.values()) == crystal[species] > 0, "unexpected residual solid", fix)
                            amounts.append(crystal[species])
        by_scenario[name] = [min(amounts), max(amounts)]

    least = min(row[0] for row in by_scenario.values())
    most = max(row[1] for row in by_scenario.values())
    cutoff, error = map(Fraction, (decision_mass_fraction, assay_error))
    # For readings to straddle the same fixed cutoff c, e < c and f_min > c+e.
    # Require the second inequality on the full feed band via the residual
    # liquid composition as well as the separate numerical partition check.
    required = eq.outward(cutoff + error, False)
    strong = window(required) if error < cutoff and required < 1 else None
    lower = eq.outward(max(Fraction(0), Fraction(least)-error), True)
    upper = eq.outward(min(Fraction(1), Fraction(most)+error), False)
    resolved = (strong is not None and strong[solid_model] == species and strong[clear_model] is None
                and lower > decision_mass_fraction)
    limit = max(Fraction(0), min(cutoff, Fraction(least)-cutoff))
    return report(pair=pair, pressure_Pa=state["pressure_Pa"], mass_fraction_first=mass_fraction_first, **details,
                  temperature_K=temperature_K, mass_fraction_error=mass_fraction_error,
                  temperature_error_K=temperature_error_K, decision_mass_fraction=decision_mass_fraction,
                  assay_error=assay_error, solid_model=solid_model, solid_species=species,
                  checks_per_model=9*len(scenarios)*len(cases), solid_mass_fraction_by_scenario=by_scenario,
                  reading_intervals={clear_model: [0, assay_error], solid_model: [lower, upper]},
                  estimated_bands_disjoint=lower > assay_error,
                  estimated_band_contact_error=least/2,
                  estimated_assay_error_limit_exclusive=eq.outward(limit, True),
                  resolved=resolved, margin_K=strong["margin_K"] if resolved else None,
                  basis="Model comparison at the supplied bath. Fractions refer to the whole feed. "
                        "Assumes separate pure solids, a convex liquid, monotone solubility, equilibrium "
                        "and bounded absolute assay error. Numerical estimates only. No kinetic or optical claim.")


def _residual_activity(pair, scenarios, masses, species, feed, bath, solid):
    """Invert the assay without using either liquid model or its predicted amount."""
    i = pair.index(species)
    low, high = feed if i == 0 else (1-feed[1], 1-feed[0])
    if solid[1] >= low:
        # As the residual liquid loses its last molecule of i, ln(x_i)
        # is unbounded below. Do not clip x to a convenient epsilon.
        return dict(unresolved="assay reaches exhaustion of the identified component")
    cases, _ = _phase_masses(pair, masses)

    def composition(w, removed, case):
        a, b = (Fraction(case[j]) for j in (i, 1-i))
        dissolved = (w-removed)/a
        return dissolved/(dissolved + (1-w)/b)

    # The identified species is leanest when it has the greatest molar
    # mass, the least initial stock and the largest precipitated mass.
    xlo = composition(low, solid[1], cases[-1] if i else cases[0])
    xhi = composition(high, solid[0], cases[0] if i else cases[-1])
    xs = [eq.outward(xlo, True), eq.outward(xhi, False)]
    if not 0 < xs[0] <= xs[1] < 1:
        return dict(unresolved="unresolved trace composition in the residual liquid")
    # x is already the identified species' residual mole fraction. Enclose
    # ln(x) on those exact ratios before subtracting it from ln(a_sat).
    log_lo = eq.mixing_shift(xlo, 0, Fraction(1))[0]
    log_hi = eq.mixing_shift(xhi, 0, Fraction(1))[1]
    required = {}
    for name, phases in scenarios.items():
        # Positive fusion enthalpy is checked by prepare(). Thus ln(a_sat)
        # increases with T, including across switches of the stable pure form.
        cold, hot = eq.phase_activity(species, phases[species], bath)["points"]
        lower = Fraction(cold["ln_activity_interval"][0]) - log_hi
        upper = Fraction(hot["ln_activity_interval"][1]) - log_lo
        required[name] = dict(ln_gamma_interval=[eq.outward(lower, True), eq.outward(upper, False)],
                              includes_ideal=lower <= 0 <= upper)
    return dict(species=species, liquid_mole_fraction=xs, required_by_scenario=required)


def phase_assay(assay_readings, identified_solid=None, **settings):
    """Screen bounded repeat readings of ONE equilibrium specimen against the supplied point cards."""
    fix = ("Repeat the solid mass assay on the same equilibrated specimen with a calibrated blank, "
           "check recovery and independently identify any residual crystal.")
    check(isinstance(assay_readings, list) and 1 <= len(assay_readings) <= 64
          and all(bounded(v, 0, 1) for v in assay_readings), "expected 1–64 solid mass fractions", fix)
    prediction = phase_readout(**settings)
    pair = prediction["pair"]
    check(identified_solid is None or identified_solid in pair, "unrecognized solid identity", fix)
    # Intersect inclusive measurement bands at the reported decimal precision.
    # Replication does not shrink a shared bound by sqrt(n).
    error = Fraction(str(prediction["assay_error"]))
    lo = max(Fraction(0), Fraction(str(max(assay_readings)))-error)
    hi = min(Fraction(1), Fraction(str(min(assay_readings)))+error)
    matches = dict(ideal=[], group=[])
    result = report(prediction=prediction, assay_readings=assay_readings, identified_solid=identified_solid,
                    compatible_scenarios=matches, assay_interval=None, inversion=None,
                    basis="Repeated readings at one state with bounded absolute error. Numerical model "
                          "compatibility only, conditional on equilibrium, a single pure residual solid "
                          "and the supplied point cards. No custody, assay or mechanism validation.")
    if lo > hi or (identified_solid is not None and hi == 0):
        return dict(result, status="inconsistent_observations", next_actions=[fix])
    result["assay_interval"] = [eq.outward(lo, True), eq.outward(hi, False)]
    solid_model = prediction["solid_model"]
    clear_model = "group" if solid_model == "ideal" else "ideal"
    for name, (least, most) in prediction["solid_mass_fraction_by_scenario"].items():
        if lo == 0 and identified_solid is None:
            matches[clear_model].append(name)
        # Keep the disconnected union of card ranges. No synthetic card
        # interpolates between the low end of one and the high end of another.
        if (identified_solid in (None, prediction["solid_species"])
                and lo <= Fraction(str(most)) and hi >= Fraction(str(least))):
            matches[solid_model].append(name)
    allowed = [model for model, names in matches.items() if names]
    result["status"] = "both" if len(allowed) == 2 else allowed[0]+"_only" if allowed else "neither"
    if not allowed:
        result["next_actions"] = [fix]
    if identified_solid is not None and lo > 0:
        w, dw = map(Fraction, (prediction["mass_fraction_first"], prediction["mass_fraction_error"]))
        t, dt = prediction["temperature_K"], prediction["temperature_error_K"]
        result["inversion"] = _residual_activity(pair, settings["scenarios"], settings["molar_mass_g_mol"],
                                                  identified_solid, (w-dw, w+dw), [t-dt, t+dt], (lo, hi))
    return result


def _contrast_limits(curves, coordinates):
    """Allow one common bath across all supplied variants of the pure inputs."""
    lo, hi, first, second = coordinates
    above = max(c["eutectic"]["temperature_interval_K"][1] for c in curves)
    clear = max(c["at"][x][1] for c in curves for x in (lo, hi))

    def ceiling(x, i):
        if x is None:
            return None
        # The lever-rule endpoint must still be on the specified branch.
        # Using the other branch's temperature here creates a false solid.
        for curve in curves:
            left, right = curve["eutectic"]["x_first_interval"]
            if (x-right if i == 0 else left-x) <= 1e-10:
                return None
        return min(c["at"][x][0] for c in curves)

    return dict(above_eutectic_K=above, liquid_above_K=clear,
                first_below_K=ceiling(first, 0), second_below_K=ceiling(second, 1))


def _contrast_window(pair, ideal, group, error, opposite):
    """For each pair of readouts intersect open bounds, then tolerate bath error."""
    choices = [(0, 1), (1, 0)] if opposite else [(None, 0), (None, 1), (0, None), (1, None)]
    best = None
    for i, j in choices:
        lower, upper = [], []
        for model, index in ((ideal, i), (group, j)):
            if index is None:
                lower.append(model["liquid_above_K"])
            else:
                lower.append(model["above_eutectic_K"])
                upper.append(model[("first_below_K", "second_below_K")[index]])
        if None in upper:
            continue
        cold, hot = max(lower), min(upper)
        mid = (cold+hot)/2
        margin = min(mid-cold, hot-mid)-error
        if best is None or margin > best["margin_K"]:
            # Strictly inside the two boundaries, with a guard for numerical roots.
            resolved = margin > 1e-7
            best = dict(ideal_solid=None if i is None else pair[i], group_solid=None if j is None else pair[j],
                        above_K=cold, below_K=hot, margin_K=margin, resolved=resolved,
                        setpoint_K=mid if resolved else None)
    return best


def _opposite_cuts(rows, error):
    """A feed at which neither required branch has headroom separates the two feasible sets."""
    cuts = []
    for first, second in (("ideal", "group"), ("group", "ideal")):
        for row in rows:
            a, b = row["limits"][first], row["limits"][second]
            need = max(a["above_eutectic_K"], b["above_eutectic_K"]) + 2*error
            # Decreasing the feed can only worsen the first requirement,
            # increasing it can only worsen the second. A missing bound means
            # the specified solid fraction cannot be resolved on that branch.
            upper = (a["first_below_K"], b["second_below_K"])
            if all(t is None or t <= need for t in upper):
                cuts.append(dict(first_solid_model=first, second_solid_model=second,
                                 mass_fraction_first=row["mass_fraction_first"]))
                break
    return cuts


def phase_contrast(pair, scenarios, molar_mass_g_mol, counts, parameters, mass_fractions_first,
                   mass_fraction_error, minimum_solid_mass_fraction, temperature_error_K):
    """Compare ideal and group liquids at the same finite temperature and uncertain feed."""
    pair_check(pair)
    check(isinstance(scenarios, dict) and 1 <= len(scenarios) <= 16
          and all(eq.identifier(k) for k in scenarios), "expected one to 16 named pure-phase scenarios")
    cases, details = _phase_masses(pair, molar_mass_g_mol)
    check(bounded(mass_fraction_error, 0, 1) and bounded(minimum_solid_mass_fraction, 0, 1)
          and minimum_solid_mass_fraction < 1 and bounded(temperature_error_K, 0, 1e6),
          "expected absolute weighing and temperature errors and a solid fraction below one")
    check(isinstance(mass_fractions_first, list) and 1 <= len(mass_fractions_first) <= 256
          and all(bounded(v, 0, 1) for v in mass_fractions_first)
          and len(set(mass_fractions_first)) == len(mass_fractions_first), "expected 1–256 distinct feed fractions")
    e, f = Fraction(mass_fraction_error), Fraction(minimum_solid_mass_fraction)

    def mole(w, lower):
        if not 0 < w < 1:
            return None
        return _feed_mole(w, cases[0] if lower else cases[-1], lower=lower if details else None)

    feeds = []
    for w in mass_fractions_first:
        lo, hi = Fraction(w)-e, Fraction(w)+e
        check(0 < lo <= hi < 1, "weighing band reaches a pure endpoint",
              "Specify a resolved binary feed throughout the weighing range.")
        # Removing mass fraction f of first or second pure crystal leaves
        # mass 1-f of liquid. The lean end for each solid is limiting.
        feeds.append((mole(lo, True), mole(hi, False),
                      mole((lo-f)/(1-f), True), mole(hi/(1-f), False)))
    xs = sorted({x for feed in feeds for x in feed if x is not None})
    check(xs[0] >= 1e-8 and xs[-1] <= 1-1e-8, "unresolved trace liquid composition",
          "Choose a feed and solid detection limit farther from either pure endpoint.")
    curves = {"ideal": [], "group": []}
    pressure = None
    for phases in scenarios.values():
        ideal = eq.phase_curve(pair, phases, xs)
        if pressure is None:
            pressure = ideal["pressure_Pa"]
        check(pressure == ideal["pressure_Pa"], "phase scenarios use different pressures")
        group = group_phase_curve(pair, phases, xs, counts, parameters)
        if "root_solver" in group:
            family = "Dortmund_UNIFAC" if parameters.get("model") == "dortmund" else "original_UNIFAC"
            details.update(root_solver=group["root_solver"], group_model=family)
        for name, curve in (("ideal", ideal), ("group", group)):
            curves[name].append(dict(eutectic=curve["eutectic"],
                                     at={p["x_first"]: p["liquidus_interval_K"] for p in curve["points"]}))
    rows = []
    for w, coords in zip(mass_fractions_first, feeds, strict=True):
        limits = {name: _contrast_limits(data, coords) for name, data in curves.items()}
        item = dict(mass_fraction_first=w, limits=limits)
        if "molar_mass_g_mol" in details:
            item["feed_x_first_interval"] = list(coords[:2])
        for key in ("opposite", "one_liquid"):
            item[key] = _contrast_window(pair, **limits, error=temperature_error_K, opposite=key == "opposite")
        rows.append(item)
    screens = {}
    for key in ("opposite", "one_liquid"):
        hits = [r for r in rows if r[key] and r[key]["resolved"]]
        best = max(hits, key=lambda r: r[key]["margin_K"], default=None)
        screens[key] = dict(resolved=len(hits), best=None if best is None else
                            dict(mass_fraction_first=best["mass_fraction_first"], **best[key]))
    cuts = _opposite_cuts(rows, temperature_error_K)
    screens["opposite"]["cuts"] = cuts
    for cut in cuts:
        for item in rows:
            choice = item["opposite"]
            if choice and choice["resolved"]:
                first = "ideal" if choice["ideal_solid"] == pair[0] else "group"
                check(first != cut["first_solid_model"], "contradictory contrast bounds",
                      "Check liquid convexity and temperature monotonicity.")
    return report(pair=pair, pressure_Pa=pressure, scenarios=list(scenarios), feeds=rows, screens=screens, **details,
                  minimum_solid_mass_fraction=minimum_solid_mass_fraction, mass_fraction_error=mass_fraction_error,
                  temperature_error_K=temperature_error_K,
                  basis="Finite candidate list. One common bath for all named pure inputs. Null solid denotes liquid. "
                        "Assumes one convex liquid, separate pure solids, positive partial fusion heats, equilibrium "
                        "and no loss. Sampled UNIFAC stability checks only. No kinetic or optical guarantee.")

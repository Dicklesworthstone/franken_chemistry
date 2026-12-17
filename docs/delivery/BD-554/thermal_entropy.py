"""Cross experiment entropy limits for a stable binary liquid at common T and P."""
from fractions import Fraction
from itertools import product
from math import exp, fsum, isfinite, log, log1p

from thermal_activity import _lower_chain, _strip_ceiling, pair_check
from thermal_estimates import R, bounded, check, report

FIX = ("Supply paired total pressure and condensable vapor fractions, both pure vapor pressures, "
       "log fugacity and pressure corrections to the calorimetry bath, and integral mixing heats. "
       "Check composition, calibration, equilibrium and phase identity.")
EPS = 1e-11  # Numerical comparison in units of RT, not measurement uncertainty.


def _band(v, low, high, fix=FIX):
    check(isinstance(v, list) and len(v) == 2 and all(bounded(x, low, high) for x in v)
          and v[0] <= v[1], "expected a finite ordered two-endpoint interval", fix)
    return tuple(v)


def _two(data, pair, low, high):
    check(isinstance(data, dict) and data.keys() == set(pair), "wrong reference species", FIX)
    return [_band(data[k], low, high) for k in pair]


def _fraction(v):
    return _band(v, 1e-9, 1-1e-9)


def _virial_rows(pair, t, bath, pure, vapor, model):
    """First order in gas pressure. Liquid volumes bound the entire integration path."""
    fix = ("Supply second virial coefficients at the bath temperature and pressure-path bounds "
           "on liquid volumes in cm3/mol. For dense vapor supply an independent ln_correction instead.")
    check(isinstance(model, dict) and model.keys() ==
          {"pure_B_cm3_mol", "cross_B_cm3_mol", "pure_volume_cm3_mol"}, "invalid virial inputs", fix)
    diag = _two(model["pure_B_cm3_mol"], pair, -1e7, 1e7)
    cross = _band(model["cross_B_cm3_mol"], -1e7, 1e7)
    volume = _two(model["pure_volume_cm3_mol"], pair, 1e-9, 1e7)
    scale = 1e-6/(R*t)
    rows = []
    for row in vapor:
        check(isinstance(row, dict) and row.keys() ==
              {"x_first", "y_first", "pressure_Pa", "partial_volume_cm3_mol"},
              "expected partial volumes without separate log corrections", fix)
        partial = _two(row["partial_volume_cm3_mol"], pair, -1e7, 1e7)
        ys = _fraction(row["y_first"])
        pressures = _band(row["pressure_Pa"], 1e-9, 1e10)
        # Low-density screening convention. Small second terms alone do
        # not constrain the omitted third and higher virial coefficients.
        check(all(scale*max(map(abs, b))*max(pressures[1], s[1]) <= .1
                  for b, s in zip(diag, pure, strict=True))
              and scale*max(map(abs, cross))*pressures[1] <= .1,
              "second virial term outside dilute gas screen", fix)
        corrections = {}
        for i, name in enumerate(pair):
            # RT ln(phi_i) = P [Bii + y_j^2 (2 Bij - Bii - Bjj)].
            # After subtracting the pure vapor term the correction is
            # multi-affine in P, Psat, y_j^2, the B's and volumes. Keep
            # repeated pressures together and choose each signed endpoint.
            limits = []
            for p, ps, y in product(pressures, pure[i], ys):
                w = p*((1-y) if i == 0 else y)**2
                terms = ((p-ps-w, diag[i]), (2*w, cross), (-w, diag[1-i]),
                         (ps-bath, volume[i]), (bath-p, partial[i]))
                for side in (min, max):
                    limits.append(scale*fsum(side(c*l, c*h) for c, (l, h) in terms))
            corrections[name] = [min(limits), max(limits)]
        rows.append(dict(x_first=row["x_first"], y_first=row["y_first"], pressure_Pa=row["pressure_Pa"],
                         ln_correction=corrections))
    return rows


def _support(row, pair, pure):
    """Extrema of z ln a1 + (1-z) ln a2 over one measured vapor interval."""
    check(isinstance(row, dict) and row.keys() == {"x_first", "y_first", "pressure_Pa", "ln_correction"},
          "expected a binary vapor observation and explicit corrections", FIX)
    x = _fraction(row["x_first"])
    y0, y1 = _fraction(row["y_first"])
    p, q = _band(row["pressure_Pa"], 1e-9, 1e10)
    (a, b), (c, d) = _two(row["ln_correction"], pair, -100, 100)
    (s, t), (u, v) = pure
    # A stable phase cannot exceed either pure activity. Enforce this
    # before dropping the shared pressure and y, 1-y dependence.
    y0 = max(y0, 1-v*exp(-c)/p-EPS)
    y1 = min(y1, t*exp(-a)/p+EPS)
    check(y0 <= y1, "no vapor composition respects both pure liquids", FIX)

    def line(z, upper):
        def vapor(y):
            return z*log(y)+(1-z)*log1p(-y)

        # Concave in y. The maximum is at y = z or the nearer endpoint.
        if upper:
            return z*(log(q/s)+b)+(1-z)*(log(q/u)+d)+vapor(min(max(z, y0), y1))
        return z*(log(p/t)+a)+(1-z)*(log(p/v)+c)+min(vapor(y0), vapor(y1))

    # The saturation pressure ratio is common across rows and cancels.
    slopes = (log(y0)-log1p(-y0)+a-d, log(y1)-log1p(-y1)+b-c)
    dy = log1p(-y0)-log1p(-y1)
    kink = dy/(log(y1)-log(y0)+dy) if y1 > y0 else y0
    return x, line, slopes, kink


def _envelope(observations):
    caps = {0.: 0., 1.: 0.}
    for (l, h), line, (_, slope), _ in observations:
        for (_, r), _, (other, _), _ in observations:
            check(r >= l or other <= slope+EPS, "reversed activity ratio on disjoint feeds", FIX)
        # The observation touches g at an unknown a in [l,h]. Project to l
        # along the chord from 0 to a. Its height l*(u+(1/a-1)*v) for
        # log activities u,v <= 0 increases with a. Reflect for h.
        for x, bound in ((l, l/h*line(h, True)), (h, (1-h)/(1-l)*line(l, True))):
            caps[x] = min(caps.get(x, 0.), bound)
    return _chord_cap(caps)


def _chord_cap(caps):
    hull = _lower_chain(sorted(caps.items()))

    def upper(x):
        for (a, ga), (b, gb) in zip(hull, hull[1:]):
            if x <= b:
                return ((b-x)*ga+(x-a)*gb)/(b-a)
        raise AssertionError("outside hull")

    return upper


def entropy_chords(pair, T_K, pressure_Pa, readings):
    """Necessary convexity test with uncertain x, heat and total entropy."""
    pair_check(pair)
    fix = "Check the composition, integral heats and total mixing entropy intervals at a common liquid bath."
    check(bounded(T_K, 1, 1e4) and bounded(pressure_Pa, 1e-9, 1e10)
          and isinstance(readings, list) and 1 <= len(readings) <= 128, "invalid chord panel", fix)
    caps = {0.: 0., 1.: 0.}
    floors = []
    for row in readings:
        check(isinstance(row, dict) and row.keys() == {"x_first", "excess_H_J_mol", "mixing_S_J_mol_K"},
              "expected feed, integral heat and total entropy intervals", fix)
        l, h = _fraction(row["x_first"])
        a, b = _band(row["excess_H_J_mol"], -1e7, 1e7)
        c, d = _band(row["mixing_S_J_mol_K"], -1e6, 1e6)
        floors.append((l, h, a-T_K*d))
        # Project the largest possible Gibbs energy at the unknown feed
        # to each end of its box via the opposite limiting composition.
        cap = min(0., b-T_K*c)
        for x, g in ((l, cap*l/h), (h, cap*(1-h)/(1-l))):
            caps[x] = min(caps.get(x, 0.), g)
    upper = _chord_cap(caps)
    gaps = [g-max(upper(l), upper(h)) for l, h, g in floors]
    blocked = [i for i, gap in enumerate(gaps) if gap > 1e-7]
    return report(pair=pair, T_K=T_K, pressure_Pa=pressure_Pa, blocked_indices=blocked,
                  largest_gap_J_mol=max(gaps) if blocked else 0.,
                  status="incompatible" if blocked else "unresolved",
                  basis="Necessary numerical convexity test on independent intervals. Zero-based feed indices. "
                        "An empty list does not show joint feasibility or identify phases.")


def _line_radius(boxes, sign):
    """Least additional heat half-width for H = b + m z, m >= 0 and z = sign*x."""
    # For a feasible intercept b, low - m*z_max <= b <= high - m*z_min.
    # The gap is a sum of two upper envelopes. Each term has form
    # max(m*u - v), changing active point only at lower hull slopes.
    # If all x boxes overlap on an open interval, an arbitrarily steep
    # line can cross every box. Otherwise the final slope is nonnegative.
    lower, upper = {}, {}
    for l, h, low, high in boxes:
        a, b = (l, h) if sign > 0 else (-h, -l)
        lower[-b] = min(-low, lower.get(-b, -low))
        upper[a] = min(high, upper.get(a, high))
    if max(lower)+max(upper) < 0:
        return Fraction(0)
    hulls = [_lower_chain(sorted(pts.items())) for pts in (lower, upper)]
    slopes = {Fraction(0)}
    for hull in hulls:
        slopes.update((d-c)/(b-a) for (a, c), (b, d) in zip(hull, hull[1:]) if d > c)
    gap = min(sum(max(m*u-v for u, v in hull) for hull in hulls) for m in slopes)
    return max(Fraction(0), gap/2)


def vapor_reference_ceiling(pair, T_K, vapor):
    """Best possible joint count over all common positive pure pressure multipliers."""
    pair_check(pair)
    fix = ("Pair each predicted pressure and vapor fraction with acceptable intervals at the same "
           "liquid composition and temperature. Check both pure pressure references and gas ideality.")
    check(bounded(T_K, 1, 1e4) and isinstance(vapor, list) and 1 <= len(vapor) <= 128,
          "invalid vapor reference panel", fix)
    strips = []
    for row in vapor:
        check(isinstance(row, dict) and row.keys() ==
              {"predicted_pressure_Pa", "predicted_y_first", "pressure_Pa", "y_first"}
              and bounded(row["predicted_pressure_Pa"], 1e-9, 1e12)
              and bounded(row["predicted_y_first"], 1e-9, 1-1e-9), "invalid vapor prediction", fix)
        # Compute from the supplied decimal representations. With partials A,B
        # and multipliers u,v > 0, set h=u/v, s=1/v. Then P=(Ah+B)/s
        # and y=Ah/(Ah+B). The y band clips the pressure strip in h.
        p, y = (Fraction(str(row[k])) for k in ("predicted_pressure_Pa", "predicted_y_first"))
        a, b = p*y, p*(1-y)
        low, high = (Fraction(str(v)) for v in _band(row["pressure_Pa"], 1e-9, 1e12, fix))
        l, r = (Fraction(str(v)) for v in _band(row["y_first"], 0, 1, fix))
        if l == 1 or r == 0:
            continue  # Positive partial pressures cannot give pure vapor.
        left = b*l/(a*(1-l))
        right = None if r == 1 else b*r/(a*(1-r))
        strips.append((b/high, a/high, b/low, a/low, left, right))
    ceiling = _strip_ceiling(strips, positive=True)
    return report(pair=pair, T_K=T_K, total=len(vapor), maximum_joint_hits=ceiling,
                  minimum_misses=len(vapor)-ceiling,
                  basis="Arbitrary common positive rescaling of the two pure pressures, ideal vapor, "
                        "fixed liquid activities, compositions and phase choices. Decimal input values. "
                        "A ceiling on hits gives no fitted forecast or phase identification.")


def _widest_tie(limits, anchor):
    """Each (l,h) forbids a < l and b > h simultaneously, for open tie (a,b)."""
    # For fixed a the largest b is the least active h. Between consecutive
    # l values this cap stays constant, so the leftmost a wins. At a == l
    # the constraint is still inactive. Group equal l before the sweep.
    caps = {0: 1}
    for lo, hi in limits:
        caps[lo] = min(caps.get(lo, 1), hi)
    width, interval, b = 0, None, 1
    for a in sorted(caps, reverse=True):
        if anchor is None or a < anchor < b:
            span = Fraction(b)-Fraction(a)
            if span > width:
                width, interval = span, [a, b]
        b = min(b, caps[a])
    return dict(max_width=float(width), interval=interval)


def _plateau_outliers(rows):
    """Minimum number of P,y boxes to omit for a common point. Never used to filter a score."""
    # Slide any common point left to the greatest left P edge among
    # its boxes. At that pressure count overlaps of closed y intervals.
    best = 0
    for (_, (p, _), _) in rows:
        events = [(y, order) for _, (lo, hi), ys in rows if lo <= p <= hi for order, y in enumerate(ys)]
        count = 0
        for _, order in sorted(events):
            count += 1 if order == 0 else -1
            best = max(best, count)
    return len(rows)-best


def tie_vapor(pair, T_K, tie_x_first, vapor, *, anchor=None):
    """Necessary isothermal constraints on one binary liquid-liquid-vapor branch."""
    pair_check(pair)
    fix = ("Supply a single binary isotherm, proposed liquid endpoints, liquid and vapor mole fraction "
           "bands and total pressure bands in Pa. Check phase identity and sample temperatures.")
    a, b = _band(tie_x_first, 0, 1, fix)
    check(a < b and bounded(T_K, 1, 1e4) and isinstance(vapor, list) and 1 <= len(vapor) <= 256
          and (anchor is None or (bounded(anchor, 0, 1) and 0 < anchor < 1)), "invalid vapor tie test", fix)
    rows, inside, conflicts = [], [], []
    for i, row in enumerate(vapor):
        check(isinstance(row, dict) and row.keys() == {"x_first", "pressure_Pa", "y_first"},
              "expected liquid, pressure and vapor bands", fix)
        x = _band(row["x_first"], 0, 1, fix)
        p = _band(row["pressure_Pa"], 1e-9, 1e12, fix)
        y = _band(row["y_first"], 0, 1, fix)
        if a < x[0] and x[1] < b:
            inside.append(i)
        # Closed intervals share a point iff they intersect pairwise.
        # A conflicting pair cannot both be forced inside the same tie.
        for u, q, z in rows:
            if p[1] < q[0] or q[1] < p[0] or y[1] < z[0] or z[1] < y[0]:
                conflicts.append((min(x[0], u[0]), max(x[1], u[1])))
        rows.append((x, p, y))

    def widening(column):
        if inside:
            lo = max(inside, key=lambda i: rows[i][column][0])
            hi = min(inside, key=lambda i: rows[i][column][1])
            gap = rows[lo][column][0]-rows[hi][column][1]
            if gap > 0:
                return dict(extra_half_width=gap/2, witness=[lo, hi])
        return dict(extra_half_width=0, witness=[])

    outliers = _plateau_outliers([rows[i] for i in inside])
    return report(pair=pair, T_K=T_K, tie_x_first=tie_x_first, interior_rows=inside, anchor=anchor,
                  layer=dict(excluded=bool(inside), **_widest_tie((r[0] for r in rows), anchor)),
                  bulk=dict(excluded=bool(outliers), minimum_incompatible_rows=outliers,
                            pressure_Pa=widening(1), y_first=widening(2), **_widest_tie(conflicts, anchor)),
                  basis="One binary equilibrium bubble branch at common T, no carrier gas. Layer x cannot "
                        "lie strictly inside the tie. Bulk liquid x there requires common P and y. "
                        "Widths bound any surviving open tie, optionally containing anchor strictly. "
                        "A surviving interval does not establish coexistence. Row indices start at zero.")


def tie_compression(pair, T_K, pressure_Pa, tie_x_first, vapor, volume_span_cm3_mol, log_correction_span):
    """Test a proposed tie at a different pressure from each vapor sample."""
    pair_check(pair)
    fix = ("Supply one binary isotherm with pressure and both compositions, a common liquid reference "
           "pressure, and bounds on molar volume variation across compositions along each pressure "
           "path and on the span of log vapor fugacity coefficient ratios.")
    a, b = _band(tie_x_first, 0, 1, fix)
    check(a < b and bounded(pressure_Pa, 1, 1e10) and bounded(T_K, 1, 1e4)
          and bounded(volume_span_cm3_mol, 0, 1e7) and bounded(log_correction_span, 0, 1e3)
          and isinstance(vapor, list) and 2 <= len(vapor) <= 256, "invalid pressure transfer test", fix)
    limits = {}
    for i, row in enumerate(vapor):
        check(isinstance(row, dict) and row.keys() == {"x_first", "pressure_Pa", "y_first"},
              "expected paired pressure and fraction bands", fix)
        l, h = _band(row["x_first"], 0, 1, fix)
        p, q = _band(row["pressure_Pa"], 1, 1e10, fix)
        u, v = _band(row["y_first"], 1e-9, 1-1e-9, fix)
        if a < l and h < b:
            check(min(b-h, l-a) >= 1e-12, "unresolved distance to a tie endpoint", fix)
            dp = max(abs(pressure_Pa-p), abs(pressure_Pa-q))*1e-6
            limits[i] = (u, v, dp/(b-h), dp/(l-a))
    # The vapor supplies a support slope at x. Transporting its right
    # secant to b gives a lower bound on the common slope at P0. The
    # left secant to a gives an upper bound. RT times log odds cancels
    # the common gas standard states when comparing two such bounds.
    correction, volume, impossible = 0., 0., False
    witness, limiting = [], []
    for i, (y, _, right, _) in limits.items():
        for j, (_, z, _, left) in limits.items():
            if y <= z:
                continue
            gap = log1p((y-z)/z)+log1p((y-z)/(1-y))
            slope = (right+left)/(R*T_K)
            need = gap-slope*volume_span_cm3_mol
            if need > correction:
                correction, witness = need, [i, j]
            if gap > log_correction_span:
                if not slope:
                    impossible, limiting = True, [i, j]
                elif not impossible and (gap-log_correction_span)/slope > volume:
                    volume, limiting = (gap-log_correction_span)/slope, [i, j]
    check(isfinite(volume), "unresolved volume requirement", fix)
    status = "incompatible" if correction > log_correction_span else "unresolved"
    return report(pair=pair, T_K=T_K, pressure_Pa=pressure_Pa, tie_x_first=tie_x_first,
                  status=status if len(limits) >= 2 else "insufficient", included_indices=list(limits),
                  minimum_log_correction_span=correction, correction_witness=witness,
                  minimum_volume_span_cm3_mol=None if impossible else volume, volume_witness=limiting,
                  impossible_at_any_volume_span=impossible,
                  basis="Necessary secant test for one liquid tie at reference pressure. Assumes common T, "
                        "equilibrium vapor supports and a convex liquid Gibbs surface with bounded volume "
                        "variation throughout compression. No proof of coexistence. Zero-based row indices.")


def tie_heat(pair, T_K, pressure_Pa, tie_x_first, calorimetry):
    """Test the lever rule without predicting either phase's enthalpy."""
    pair_check(pair)
    fix = "Measure integral mixing heats for bulk feeds within one two-liquid interval at the same T and P."
    a, b = _fraction(tie_x_first)
    check(a < b and bounded(T_K, 1, 1e4) and bounded(pressure_Pa, 1e-9, 1e10)
          and isinstance(calorimetry, list) and 1 <= len(calorimetry) <= 128, "invalid tie-line test", fix)
    selected, boxes = [], []
    for i, row in enumerate(calorimetry):
        check(isinstance(row, dict) and row.keys() == {"x_first", "excess_H_J_mol"},
              "expected feed and heat intervals", fix)
        l, h = _fraction(row["x_first"])
        low, high = _band(row["excess_H_J_mol"], -1e7, 1e7)
        if a <= l and h <= b:
            selected.append(i)
            boxes.append(tuple(map(Fraction, (l, h, low, high))))
    status, radius = "insufficient", None
    if len(boxes) >= 2:
        radius = min(_line_radius(boxes, sign) for sign in (1, -1))
        status = "incompatible" if radius > 0 else "unresolved"
    return report(pair=pair, T_K=T_K, pressure_Pa=pressure_Pa, tie_x_first=tie_x_first,
                  status=status, total=len(calorimetry), included_indices=selected,
                  extra_half_width_J_mol=float(radius) if radius is not None else None,
                  basis="Test any affine integral mixing heat on a proposed two-liquid interval. "
                        "Only entire feed boxes inside the interval count. Zero-based indices. "
                        "A compatible line cannot establish coexistence or the endpoint heats.")


def capacity_shape(pair, T_K, pressure_Pa, pure_Cp_J_mol_K, calorimetry, *, tie_x_first=None):
    """Test a predicted excess Cp curve with shared pure references at fixed x."""
    pair_check(pair)
    fix = ("Supply absolute molar Cp intervals for both pure liquids and mixtures at the same T and P, "
           "with each feed's predicted excess Cp and the mole fraction of the first species.")
    check(bounded(T_K, 1, 1e4) and bounded(pressure_Pa, 1e-9, 1e10)
          and isinstance(calorimetry, list) and 1 <= len(calorimetry) <= 128
          and isinstance(pure_Cp_J_mol_K, dict) and pure_Cp_J_mol_K.keys() == set(pair),
          "invalid capacity panel", fix)

    def box(x, interval, excess=0):
        check(isinstance(interval, list) and len(interval) == 2
              and all(bounded(v, 0, 1e7) for v in interval) and interval[0] <= interval[1],
              "invalid absolute heat capacity interval", fix)
        x, lo, hi, shift = (Fraction(str(v)) for v in (x, *interval, excess))
        return x, lo-shift, hi-shift

    def test(rows):
        if len(rows) < 2:
            return dict(status="insufficient", extra_half_width_J_mol_K=None)
        # A line exists iff the concave envelope of lower bounds never
        # exceeds the convex envelope of upper bounds. The largest gap
        # occurs at a vertex of one of them. Keep the determining feeds.
        lower, upper = {}, {}
        for x, lo, hi in rows:
            lower[x] = max(lower.get(x, lo), lo)
            upper[x] = min(upper.get(x, hi), hi)
        gap, witness = max((lower[x]-upper[x], [x]) for x in lower)
        for sign, limits, targets in ((1, upper, lower), (-1, lower, upper)):
            hull = _lower_chain(sorted((x, sign*v) for x, v in limits.items()))
            for (a, u), (b, v) in zip(hull, hull[1:]):
                for x, y in targets.items():
                    if a < x < b:
                        d = sign*y-((b-x)*u+(x-a)*v)/(b-a)
                        if d > gap:
                            gap, witness = d, [a, x, b]
        return dict(status="incompatible" if gap > 0 else "unresolved",
                    extra_half_width_J_mol_K=float(max(0, gap)/2),
                    conflict_x_first=list(map(float, witness)) if gap > 0 else [])

    pure = [box(x, pure_Cp_J_mol_K[k]) for x, k in zip((1, 0), pair, strict=True)]
    if tie_x_first is not None:
        check(isinstance(tie_x_first, list) and len(tie_x_first) == 2
              and all(bounded(x, 0, 1) for x in tie_x_first) and tie_x_first[0] < tie_x_first[1],
              "invalid coexistence interval", fix)
    residuals, tie, indices = [], [], []
    for i, row in enumerate(calorimetry):
        check(isinstance(row, dict) and row.keys() == {"x_first", "Cp_J_mol_K", "excess_Cp_J_mol_K"}
              and bounded(row["x_first"], 1e-9, 1-1e-9) and bounded(row["excess_Cp_J_mol_K"], -1e7, 1e7),
              "invalid feed or excess heat capacity", fix)
        x = row["x_first"]
        residuals.append(box(x, row["Cp_J_mol_K"], row["excess_Cp_J_mol_K"]))
        if tie_x_first is not None and tie_x_first[0] < x < tie_x_first[1]:
            indices.append(i)
            tie.append(box(x, row["Cp_J_mol_K"]))
    return report(pair=pair, T_K=T_K, pressure_Pa=pressure_Pa, n=len(calorimetry),
                  shared_references=test(pure+residuals), unrestricted_references=test(residuals),
                  tie=None if tie_x_first is None else dict(x_first=tie_x_first, included_indices=indices, **test(tie)),
                  basis="At fixed x the absolute Cp minus predicted excess must be affine in x. "
                        "Widen all retained bands equally, including pure bands when supplied to the test. "
                        "Inside a persisting tie, test absolute Cp alone. A fit does not identify phases.")


def vapor_entropy(pair, T_K, pressure_Pa, pure_pressure_Pa, vapor, calorimetry, *, virial=None):
    """Return necessary mixing entropy intervals without a solution model."""
    pair_check(pair)
    check(bounded(T_K, 1, 1e4) and bounded(pressure_Pa, 1e-9, 1e10)
          and all(isinstance(rows, list) and 1 <= len(rows) <= 128 for rows in (vapor, calorimetry)),
          "invalid common bath or panel size", FIX)
    pure = _two(pure_pressure_Pa, pair, 1e-9, 1e10)
    if virial is not None:
        vapor = _virial_rows(pair, T_K, pressure_Pa, pure, vapor, virial)
    obs = [_support(row, pair, pure) for row in vapor]
    upper = _envelope(obs)

    def lower(l, h):
        # Minimum of each concave lower support over the composition box.
        return max(min(line(l, False), line(h, False)) for _, line, _, _ in obs)

    # A lower support is piecewise linear with one possible interior kink.
    for ends, _, _, kink in obs:
        for z in (*ends, kink, 0., 1.):
            check(lower(z, z) <= upper(z)+EPS, "activity support exceeds a Gibbs chord", FIX)
    rows = []
    for row in calorimetry:
        check(isinstance(row, dict) and row.keys() == {"x_first", "excess_H_J_mol"},
              "expected calorimetry intervals", FIX)
        l, h = _fraction(row["x_first"])
        low, high = _band(row["excess_H_J_mol"], -1e7, 1e7)
        floor, cap = lower(l, h), max(upper(l), upper(h))
        check(floor <= cap+EPS, "inconsistent Gibbs limits at calorimetry feed", FIX)
        g = [R*T_K*(floor-EPS), R*T_K*(cap+EPS)]
        rows.append(dict(x_first=[l, h], mixing_G_J_mol=g,
                         mixing_S_J_mol_K=[(low-g[1])/T_K, (high-g[0])/T_K]))
    basis = ("Necessary numerical bounds conditional on stable binary liquids at the stated bath. "
             "Pure liquid references. Interval overlap cannot establish joint consistency or phase identity. ")
    extra = {}
    if virial is None:
        basis += "Supplied log corrections include gas fugacity and pressure transfer."
    else:
        extra["ln_corrections"] = [r["ln_correction"] for r in vapor]
        basis += ("Second virial approximation and bounded pressure-path volumes. Higher vapor terms omitted. "
                  "Correction intervals detached from the vapor inputs after pressure transfer.")
    return report(pair=pair, T_K=T_K, pressure_Pa=pressure_Pa, rows=rows, basis=basis, **extra)

"""Isothermal two-cell mixing, nucleation and readout. All endpoints are conditional estimates."""
from math import exp, expm1, fsum, isfinite, log, log1p, pi, ulp
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from thermal_estimates import binary, bounded, check, invariant, mw, report


def diffusion(temperature_K, viscosity_Pa_s, radius_m, density_kg_m3, area_m2, length_m):
    """Dilute no-slip sphere + 1-D quiescent channel. Neither is a measured mutual diffusivity."""
    check(bounded(temperature_K, 150, 500) and bounded(viscosity_Pa_s, 1e-6, 1e3)
          and bounded(radius_m, 1e-11, 1e-4) and bounded(density_kg_m3, 1, 2e4)
          and bounded(area_m2, 1e-14, 10) and bounded(length_m, 1e-9, 10),
          "invalid transport geometry or liquid properties")
    d = 1.380649e-23 * temperature_K / (6 * pi * viscosity_Pa_s * radius_m)
    return report(diffusivity_m2_s=d, exchange_g_s=1000 * density_kg_m3 * d * area_m2 / length_m,
                  basis="Stokes-Einstein scale and steady diffusion through a channel")


def _window(grams, acid_window):
    check(isinstance(acid_window, (list, tuple)) and len(acid_window) == 2
          and all(bounded(x, 0, 1) for x in acid_window),
          "use a liquid region in acid mass fractions")
    avg = fsum(row[0] for row in grams) / fsum(map(sum, grams))
    margin = min(avg - acid_window[0], acid_window[1] - avg)
    check(margin > 1e-10, "no resolved mixing margin",
          "Check pooled composition, units, and the liquidus margin at the read temperature.")
    return [a/(a+b) for a, b in grams], avg, margin


def _contact(grams, hold_s, acid_window, progress):
    """Intersect the two open composition constraints with a shared progress interval."""
    starts, pool, _ = _window(grams, acid_window)
    lo, hi = acid_window
    # Each trajectory is linear in progress and ends strictly inside. Hence
    # the later entry is the only crossing needed, even for unequal masses.
    crossings = [(lo-w)/(pool-w) if w <= lo else (w-hi)/(w-pool) if w >= hi else 0.
                 for w in starts]
    boundary = max(crossings)
    required = -log1p(-boundary) / fsum(1/sum(row) for row in grams)
    already = all(lo < w < hi for w in starts)
    rate = required/hold_s if hold_s else (0. if already else None)
    check(rate is None or isfinite(rate), "unresolvable exchange threshold")
    # The extrema of signed clearance occur at interval ends for each
    # individual inequality. Near a boundary avoid a definite classification.
    def clearance(p):
        values = [w + p*(pool-w) for w in starts]
        return min(min(values)-lo, hi-max(values))

    pad = 8 * ulp(1.)
    state = ("inside" if clearance(progress[0]) > pad else
             "outside" if clearance(progress[1]) < -pad else "unresolved")
    return dict(acid_window=list(acid_window), pooled_acid_fraction=pool,
                entry_progress_by_cell=crossings, entry_g_s=rate, already_inside=already,
                status=state, basis="strict interior for both well-mixed cells at the stated hold")


def exchange(grams, exchange_g_s, hold_s, acid_window=None):
    """Solve d(wA-wB)/dt = -k (1/mA + 1/mB) (wA-wB) for acid mass fractions."""
    check(len(grams) == 2 and all(len(row) == 2 and all(bounded(g, 1e-6, 1e6) for g in row)
                                  for row in grams), "need two binary premixes in grams")
    check(bounded(exchange_g_s, 0, 1e6) and bounded(hold_s, 0, 1e8), "invalid exchange or hold")
    masses = [sum(row) for row in grams]
    # Computing one column as 1 - mean_w can destroy a trace component.
    means = [fsum(column) / sum(masses) for column in zip(*grams)]
    rate = exchange_g_s * fsum(1/m for m in masses)
    half = log(2) / rate if rate else None
    check(exchange_g_s == 0 or (half is not None and isfinite(half)), "unresolvable exchange rate",
          "Check the rate and mass units. Use zero only for an intact barrier.")
    progress = -expm1(-rate * hold_s)
    mixed = []
    for row, mass in zip(grams, masses):
        # Convex combinations avoid catastrophic cancellation near either pure endpoint.
        mixed.append([(1-progress)*g + progress*w*mass for g, w in zip(row, means)])
    for old, new in zip(zip(*grams), zip(*mixed)):
        check(abs(sum(old) - sum(new)) <= 1e-9 * sum(old), "ill-conditioned component balance",
              "Use a resolvable composition and a balance with adequate dynamic range.")
    result = report(progress=progress, mixed_g=mixed, half_s=half)
    if acid_window is not None:
        result["contact"] = _contact(grams, hold_s, acid_window, (progress, progress))
    return result


def rebalance(grams, acid_window, hold_s):
    """Keep both feed compositions and total mass. Change the relative loading of the cells."""
    exchange(grams, 0, hold_s)
    check(hold_s > 0 and isinstance(acid_window, (list, tuple)) and len(acid_window) == 2
          and all(bounded(w, 0, 1) for w in acid_window), "expected a positive hold and two mass limits")
    lo, hi = acid_window
    total = fsum(map(sum, grams))
    starts = [a/(a+b) for a, b in grams]
    a, b = sorted(starts)
    check(a < lo < hi < b and hi-lo > 1e-9, "feed compositions must straddle an open window",
          "Measure an interior liquid interval and use separate low and high premixes.")

    def load(pool):
        rows = []
        for w, other in zip(starts, reversed(starts)):
            mass = total * ((other-pool)/(other-w))
            rows.append([mass*w, mass*(1-w)])
        result = exchange(rows, 0, hold_s, acid_window)["contact"]
        return dict(grams=rows, margin=min(pool-lo, hi-pool), contact=result)

    # A moves up by p*(pool-a) while B moves down by p*(b-pool).
    # Equalize the required p's. For constant exchange this also minimizes
    # the required contact time at fixed rate (see thermal_witness.phase_design).
    share = (lo-a) / ((lo-a) + (b-hi))
    return report(simultaneous=load(a + (b-a)*share), centered=load((lo+hi)/2),
                  basis="new inventories at fixed total mass and feed fractions, recheck after weighing")


def assay_window(grams, acid_window, assays, inventory_error_g, source):
    """Bound both bulk means by recovery and conservation, without a rate or a mixing path."""
    exchange(grams, 0, 0)
    check(isinstance(acid_window, (list, tuple)) and len(acid_window) == 2
          and all(bounded(w, 0, 1) for w in acid_window) and acid_window[0] < acid_window[1],
          "expected an ordered open interval of acid mass fractions")
    masses = [sum(row) for row in grams]
    total = sum(masses)
    acid = fsum(row[0] for row in grams)
    check(isinstance(assays, list) and len(assays) == 2 and any(v is not None for v in assays)
          and bounded(inventory_error_g, 0, total) and isinstance(source, str) and source.strip(),
          "supply two assay slots, a total acid error in grams and a source",
          "Measure one or both recovered mixtures and bound total free acid at isolation.")
    # Widen before subtracting nearly equal inventories. No decisive call at roundoff distance.
    pad = 16 * ulp(total)
    low, high = max(0., acid-inventory_error_g-pad), min(total, acid+inventory_error_g+pad)
    bounds = []
    for mass, assay in zip(masses, assays):
        if assay is None:
            bounds.append((0., mass))
            continue
        check(isinstance(assay, dict) and assay.keys() == {"fraction", "error", "unrecovered_g"}
              and all(bounded(assay[k], 0, 1) for k in ("fraction", "error"))
              and bounded(assay["unrecovered_g"], 0, mass) and assay["unrecovered_g"] < mass,
              "invalid recovered acid assay",
              "Supply a representative recovered fraction, absolute error and missing mass bound per cell.")
        y, e, d = assay["fraction"], assay["error"], assay["unrecovered_g"]
        bounds.append((max(0., (mass-d)*max(0., y-e)-pad),
                       min(mass, (mass-d)*min(1., y+e)+d+pad)))
    # Project the box intersected with low <= qA + qB <= high onto each coordinate.
    fractions = []
    for mass, (a, b), (c, d) in zip(masses, bounds, reversed(bounds)):
        left, right = max(a, low-d), min(b, high-c)
        check(left <= right, "acid assays conflict with total inventory",
              "Recheck the assay, acid balance, recovery and isolated cell masses.")
        fractions.append([left/mass, right/mass])
    lo, hi = acid_window
    inside = all(lo < a and b < hi for a, b in fractions)
    # The projections alone do not decide feasibility of the simultaneous constraints.
    clipped = [(max(a, lo*m), min(b, hi*m)) for m, (a, b) in zip(masses, bounds)]
    outside = (any(a > b for a, b in clipped) or sum(a for a, _ in clipped) > high
               or sum(b for _, b in clipped) < low)
    return report(status="inside" if inside else "outside" if outside else "unresolved",
                  acid_fractions=fractions, acid_window=list(acid_window), source=source,
                  numerical_pad_g=pad,
                  basis="fixed isolated cell masses, bounded free acid, bulk means only")


def infer_exchange(grams, hold_s, acid_fractions, absolute_errors, source, acid_window=None):
    """Intersect both concentration constraints on ONE shared progress variable before inversion."""
    exchange(grams, 0, hold_s)
    check(hold_s > 0 and len(acid_fractions) == len(absolute_errors) == 2 and
          all(bounded(v, 0, 1) for v in (*acid_fractions, *absolute_errors))
          and isinstance(source, str) and source.strip(), "expected two bounded acid assays and a positive hold")
    masses = list(map(sum, grams))
    initial = [row[0] / mass for row, mass in zip(grams, masses)]
    contrast = initial[1] - initial[0]
    check(abs(contrast) > 1e-10, "no resolvable initial contrast",
          "Use distinct premixes and resolve both pre-contact mass fractions.")
    low, high = 0., 1.
    # Expand in concentration space BEFORE dividing by the contrast. Even exact
    # simulated assays round independently after a series of sums and divisions.
    pad = 8 * ulp(1.)
    for i, (value, err) in enumerate(zip(acid_fractions, absolute_errors)):
        change = (contrast if i == 0 else -contrast) * masses[1-i] / sum(masses)
        ends = [((value - initial[i]) + delta) / change for delta in (-err-pad, err+pad)]
        low, high = max(low, min(ends)), min(high, max(ends))
    check(low <= high and low < 1, "no common finite exchange consistent with both cells",
          "Check assay errors, elapsed time, mass loss, retained solids and cell weights.")
    factor = hold_s * fsum(1/m for m in masses)
    check(factor > 0, "unresolvable exposure time")
    lower = -log1p(-low)/factor
    upper = -log1p(-high)/factor if high < 1 else None
    check(isfinite(lower) and (upper is None or isfinite(upper)), "unresolvable exchange interval")
    result = report(progress=[low, high], lower_g_s=lower, upper_g_s=upper, source=source,
                    numerical_pad_mass_fraction=pad,
                    basis="conditional on fixed cell masses, bounded assays and constant liquid exchange")
    if acid_window is not None:
        result["contact"] = _contact(grams, hold_s, acid_window, (low, high))
    return result


def lamella(grams, diffusivity_m2_s, thickness_m, hold_s, acid_window):
    """Sufficient uniformity in a sealed planar bilayer at constant density, with no advection.

    The nth cosine mode is bounded by 2|wA-wB|/(pi*n) times exp(-n²*pi²*D*t/L²).
    Replacing n² by n and 1/n by 1 gives a geometric majorant, valid at every position.
    """
    exchange(grams, 0, 0)
    check(bounded(diffusivity_m2_s, 1e-18, 1e-5) and bounded(thickness_m, 1e-9, 1.)
          and bounded(hold_s, 0, 1e8), "invalid thickness, diffusivity or dwell")
    (w1, w2), avg, margin = _window(grams, acid_window)
    initial = max(abs(w1-avg), abs(w2-avg))
    if acid_window[0] < min(w1, w2) and max(w1, w2) < acid_window[1]:
        # The maximum principle preserves the initial range, even for an
        # asymmetric window where a symmetric deviation bound is too loose.
        return report(acid_mass_fraction=avg, margin=margin, deviation_bound=initial,
                      sufficient_s=0., sufficient_thickness_m=None, inside_window=True,
                      basis="both layers already inside, no diffusion thickness constraint")
    scale = 2 * abs(w1-w2) / pi
    decay = pi*pi*diffusivity_m2_s
    needed = log1p(scale / margin)
    exponent = decay*hold_s / (thickness_m**2)
    bound = min(initial, scale / expm1(min(700., exponent))) if exponent else initial
    return report(acid_mass_fraction=avg, margin=margin, deviation_bound=bound,
                  sufficient_s=needed*thickness_m**2/decay, sufficient_thickness_m=(decay*hold_s/needed)**.5,
                  inside_window=exponent > 0 and bound < margin,
                  basis="conditional Fourier majorant, nominal inputs")


def induction(trials):
    """Constant hazard MLE with independent right censoring at one temperature and cell geometry."""
    check(1 <= len(trials) <= 10000, "need induction observations",
          "Report first-crystal times and event-free holds under identical conditions.")
    seen, times, events = set(), [], 0
    for r in trials:
        check(set(r) == {"specimen", "seconds", "event"} and type(r["event"]) is bool and
              bounded(r["seconds"], 1e-9, 1e8) and isinstance(r["specimen"], str) and
              r["specimen"].strip() and r["specimen"] == r["specimen"].strip()
              and r["specimen"] not in seen, "invalid, repeated or missing trial")
        seen.add(r["specimen"])
        times.append(r["seconds"])
        events += r["event"]
    total = fsum(times)
    # Zero events can constrain a high rate. They do not establish an infinite induction time.
    return report(events=events, exposure_s=total, hazard_per_s=events/total if events else None,
                  zero_event_upper95_per_s=-log(.05)/total if not events else None)


def transmission(dark, clear, sample, error_counts):
    """Worst-case normalization over independent bounded detector errors, with shared dark level."""
    check(all(bounded(v, 0, 1e12) for v in (dark, clear, sample, error_counts)) and
          clear - dark > 2 * error_counts, "reference and dark intervals overlap",
          "Measure a dark and a resolved blank in the same unsaturated linear exposure.")
    # For physical T, sample = (1-T)*dark + T*clear. Independent bounded
    # errors contribute e + (1-T)*e + T*e = 2e counts to that residual.
    # Difference first: perturbing a large common offset can round two
    # distinct endpoints into a zero denominator.
    span, signal = clear - dark, sample - dark
    low, high = (signal - 2*error_counts)/span, (signal + 2*error_counts)/span
    check(low <= 1 and high >= 0, "signal incompatible with blank",
          "Check detector saturation, dark drift and the reference path.")
    return report(lower=max(0., low), upper=min(1., high))


def read_photos(cold, warm, threshold, source):
    """A clear warm reading counts only after two resolved cold witnesses. Order A, B."""
    check(len(cold) == len(warm) == 2 and bounded(threshold, 0, 1)
          and isinstance(source, str) and source.strip(), "need two paired cold and warm readings")
    def classify(row):
        interval = transmission(**row)
        return ("visible" if interval["upper"] <= threshold else
                "clear" if interval["lower"] > threshold else "ambiguous")
    before, after = [list(map(classify, rows)) for rows in (cold, warm)]
    outcome = "unresolved"
    if before == ["visible"] * 2:
        if after == ["clear"] * 2:
            outcome = "both cleared"
        elif after == ["visible"] * 2:
            outcome = "both retained"
    return report(cold=before, warm=after, pattern=outcome, source=source,
                  interpretation="optical pattern only, trigger and composition unverified")


def check_optics(threshold, error, full_solid_T):
    check(bounded(threshold, 0, 1) and bounded(error, 0, 1), "invalid optical cut or uncertainty")
    check(bounded(full_solid_T, 1e-9, 1-1e-9) and full_solid_T + error < threshold < 1 - error,
          "optics need a resolved contrast",
          "Measure transmission for a liquid blank and known solid fractions at the same path length.")


def _visibility(eq, cold_s, hazard, growth_s, read_s, melt_s, full_solid_T, threshold, error):
    """Invert a monotone growth/remelt map, retaining the probability of no nucleus."""
    check_optics(threshold, error, full_solid_T)
    survival = exp(-read_s / melt_s)

    def prob(cut):
        if cut >= 1:
            return 1.
        if cut <= full_solid_T:
            return 0.
        required = log(cut) / log(full_solid_T)
        if required > eq:
            if not survival or required - eq >= (1 - eq) * survival:
                return 0.
            required = eq + (required - eq) / survival
        if required >= 1:
            return 0.
        latest = cold_s + growth_s * log1p(-required)
        return -expm1(-hazard * max(0., latest))

    return [prob(threshold-error), prob(threshold+error)]


def joint_both(intervals):
    """Fréchet bounds with no independence assumption between the two cells."""
    (l1, h1), (l2, h2) = intervals
    return [max(0., fsum((l1, l2, -1.))), min(h1, h2)]


def history(cards, grams, *, hot_K, hot_s, exchange_g_s, cold_K, cold_s, read_K, read_s,
            hazards_per_s, growth_s, melt_s, source, optics=None, acid_window=None, delay_s=0):
    """Hot, homogeneous cells exchange during a hold and are isolated again before the cold hold."""
    check(isinstance(source, str) and source.strip(), "rate source missing",
          "Identify the scenario or matched induction, mixing and growth measurements.")
    check(all(bounded(t, 150, 500) for t in (hot_K, cold_K, read_K)) and
          all(bounded(t, 0, 1e8) for t in (cold_s, read_s)), "invalid temperature or duration")
    check(isinstance(hazards_per_s, (list, tuple)) and len(hazards_per_s) == 2
          and all(bounded(h, 0, 1e6) for h in hazards_per_s) and
          all(bounded(t, 1e-9, 1e8) for t in (growth_s, melt_s)), "missing or invalid rate information",
          "Measure first-crystal times in each cooled cell and growth and melting time constants.")
    te, _ = invariant(cards)
    check(cold_K < te < read_K < hot_K, "require a sub-eutectic hold and a warmer readout",
          "Obtain the equilibrium diagram and specify separated cold, read and hot temperatures.")
    check(bounded(hot_s, 0, 1e8) and bounded(delay_s, 0, hot_s), "invalid exposure or delay",
          "Measure elapsed time until both cells are liquid and connected within the hot exposure.")
    mix = exchange(grams, exchange_g_s, hot_s-delay_s, acid_window)
    if delay_s:
        mix.update(delay_s=delay_s, contact_s=hot_s-delay_s)

    def last(feed):
        n, m = [g / p.g_mol for g, p in zip(feed, cards)]
        return binary(cards, n/(n+m))

    check(all(hot_K > last(row) for row in grams), "premix could retain crystals during exchange",
          "Measure last-crystal disappearance and equilibration before applying a liquid exchange model.")
    cells = []
    for feed, hazard in zip(mix["mixed_g"], hazards_per_s):
        _, liquid = mw["equilibrium"](cards, feed, read_K)
        eq = max(0., 1-liquid/sum(feed))
        # Median over the exponential first-arrival distribution, including an atom at zero growth.
        available = max(0., cold_s - log(2)/hazard) if hazard else 0.
        before = -expm1(-available/growth_s)
        after = min(before, eq + (before-eq)*exp(-read_s/melt_s)) if before > eq else before
        item = dict(equilibrium_solid=eq, last_K=last(feed), no_nucleus=exp(-hazard*cold_s),
                    median_cold_solid=before, median_read_solid=after, median_read_g=after*sum(feed))
        if optics is not None:
            item["visible"] = _visibility(eq, cold_s, hazard, growth_s, read_s, melt_s, **optics)
            item["cold_visible"] = _visibility(eq, cold_s, hazard, growth_s, 0., melt_s, **optics)
            # Both events correspond to nested intervals of the same first-arrival time.
            lo, hi = item["cold_visible"]
            left, right = item["visible"]
            item["visible_then_clear"] = [max(0., lo-right), max(0., hi-left)]
        cells.append(item)
    if optics is None:
        readout = report(refusal="FCHEM-RUNG-OUT-OF-DOMAIN", cause="no optical contrast model",
                         fix="Measure same-path blank and crystal transmission, detector error and decision threshold.")
    else:
        visible = [c["visible"] for c in cells]
        readout = report(both_visible=joint_both(visible),
                         both_clear=joint_both([(1-hi, 1-lo) for lo, hi in visible]),
                         both_visible_then_clear=joint_both([c["visible_then_clear"] for c in cells]),
                         basis="conditional exponential attenuation, arbitrary joint dependence")
    return report(source=source, cells=cells, exchange=mix, readout=readout)

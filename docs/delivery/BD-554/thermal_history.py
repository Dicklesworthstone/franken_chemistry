"""Isothermal two-cell mixing, nucleation and readout. All endpoints are conditional estimates."""
from math import exp, expm1, fsum, log, log1p, pi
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


def exchange(grams, exchange_g_s, hold_s):
    """Solve d(wA-wB)/dt = -k (1/mA + 1/mB) (wA-wB) for acid mass fractions."""
    check(len(grams) == 2 and all(len(row) == 2 and all(bounded(g, 1e-6, 1e6) for g in row)
                                  for row in grams), "need two binary premixes in grams")
    check(bounded(exchange_g_s, 0, 1e6) and bounded(hold_s, 0, 1e8), "invalid exchange or hold")
    masses = [sum(row) for row in grams]
    mean_w = fsum(row[0] for row in grams) / sum(masses)
    rate = exchange_g_s * fsum(1/m for m in masses)
    progress = -expm1(-rate * hold_s)
    mixed = []
    for (a, b), mass in zip(grams, masses):
        # Convex combinations avoid catastrophic cancellation near either pure endpoint.
        mixed.append([(1-progress)*a + progress*mean_w*mass, (1-progress)*b + progress*(1-mean_w)*mass])
    for old, new in zip(zip(*grams), zip(*mixed)):
        check(abs(sum(old) - sum(new)) <= 1e-9 * sum(old), "ill-conditioned component balance",
              "Use a resolvable composition and a balance with adequate dynamic range.")
    return report(progress=progress, mixed_g=mixed, half_s=log(2) / rate if rate > 0 else None)


def lamella(grams, diffusivity_m2_s, thickness_m, hold_s, acid_window):
    """Sufficient uniformity in a sealed planar bilayer at constant density, with no advection.

    The nth cosine mode is bounded by 2|wA-wB|/(pi*n) times exp(-n²*pi²*D*t/L²).
    Replacing n² by n and 1/n by 1 gives a geometric majorant, valid at every position.
    """
    exchange(grams, 0, 0)
    check(bounded(diffusivity_m2_s, 1e-18, 1e-5) and bounded(thickness_m, 1e-9, 1.)
          and bounded(hold_s, 1e-6, 1e8), "invalid thickness, diffusivity or dwell")
    check(len(acid_window) == 2 and all(bounded(x, 0, 1) for x in acid_window),
          "use a liquid region in acid mass fractions")
    w1, w2 = [a/(a+b) for a, b in grams]
    avg = fsum(row[0] for row in grams) / fsum(map(sum, grams))
    margin = min(avg - acid_window[0], acid_window[1] - avg)
    check(margin > 1e-10 and abs(w1-w2) > 1e-10, "no resolved mixing margin",
          "Check pooled composition, units, and the liquidus margin at the read temperature.")
    scale = 2 * abs(w1-w2) / pi
    decay = pi*pi*diffusivity_m2_s
    needed = log1p(scale / margin)
    exponent = decay*hold_s / (thickness_m**2)
    bound = min(max(abs(w1-avg), abs(w2-avg)), scale / expm1(min(700., exponent)))
    return report(acid_mass_fraction=avg, margin=margin, deviation_bound=bound,
                  sufficient_s=needed*thickness_m**2/decay, sufficient_thickness_m=(decay*hold_s/needed)**.5,
                  inside_window=bound < margin, basis="conditional Fourier majorant, nominal inputs")


def induction(trials):
    """Constant hazard MLE with independent right censoring at one temperature and cell geometry."""
    check(1 <= len(trials) <= 10000, "need induction observations",
          "Report first-crystal times and event-free holds under identical conditions.")
    seen, times, events = set(), [], 0
    for r in trials:
        check(set(r) == {"specimen", "seconds", "event"} and type(r["event"]) is bool and
              bounded(r["seconds"], 1e-9, 1e8) and isinstance(r["specimen"], str) and
              r["specimen"].strip() and r["specimen"] not in seen, "invalid, repeated or missing trial")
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
    values = [(s-d)/(c-d) for d in (dark-error_counts, dark+error_counts)
              for c in (clear-error_counts, clear+error_counts)
              for s in (sample-error_counts, sample+error_counts)]
    check(min(values) <= 1 and max(values) >= 0, "signal incompatible with blank",
          "Check detector saturation, dark drift and the reference path.")
    return report(lower=max(0., min(values)), upper=min(1., max(values)))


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
    return [max(0., l1+l2-1), min(h1, h2)]


def history(cards, grams, *, hot_K, hot_s, exchange_g_s, cold_K, cold_s, read_K, read_s,
            hazards_per_s, growth_s, melt_s, source, optics=None):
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
    mix = exchange(grams, exchange_g_s, hot_s)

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

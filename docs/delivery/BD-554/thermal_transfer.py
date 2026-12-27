"""Common-reference solute transfer between single-phase binary liquids."""
from fractions import Fraction
from itertools import combinations

from thermal_activity import _boltzmann_bound, _difference, _ln_bound, _out, _solute_activities
from thermal_equilibrium import identifier, outward
from thermal_estimates import bounded, check, report


FIX = ("Use independently assayed, equilibrated binary liquids at one temperature and pressure. "
       "Check for crystals and liquid splitting. Supply a common sensor blank, positive solute "
       "signals after subtraction and log corrections to the same fugacity convention.")


def _band(values, low, high):
    check(isinstance(values, list) and len(values) == 2
          and all(bounded(v, low, high) for v in values) and values[0] <= values[1],
          "expected a finite ordered pair of bounds", FIX)
    return tuple(map(Fraction, values))


def _signals(vapor, names):
    check(isinstance(vapor, dict) and vapor.keys() == {"blank_Pa", "readings"}
          and isinstance(vapor["readings"], dict) and vapor["readings"].keys() == set(names),
          "match one vapor record to each named liquid", FIX)
    blank = _band(vapor["blank_Pa"], -1e12, 1e12)
    signals = {}
    for name in names:
        row = vapor["readings"][name]
        check(isinstance(row, dict) and row.keys() == {"partial_pressure_Pa", "ln_correction"},
              "expected solute partial pressure and explicit log correction", FIX)
        p = _band(row["partial_pressure_Pa"], 0, 1e12)
        check(p[0] > blank[1], "uncertain sign of blank-subtracted solute signal", FIX)
        signals[name] = p, _band(row["ln_correction"], -100, 100)
    return blank, signals


def _observed(a, b, blank, fractions):
    # For given indications p, q, (p-z)/(q-z) is monotone in the common z.
    (p, s), c = a
    (q, t), d = b
    lo = min((p-z)/(t-z) for z in blank)
    hi = max((s-z)/(q-z) for z in blank)
    def corrected(low, high):
        return _ln_bound(low, False)+c[0]-d[1], _ln_bound(high, True)+c[1]-d[0]

    # Cancel the mole-fraction ratio before taking logs. Exact equality
    # then gives zero even for two different, non-unit fractions.
    x, y = fractions
    return corrected(lo, hi), corrected(lo*y[0]/x[1], hi*y[1]/x[0])


def _factor(correction, activity, upper):
    # exp(correction - ln activity), or exp(correction) for ideal liquids.
    exponent = correction-activity
    check(abs(exponent) <= 500, "unresolved pressure scale", FIX)
    if exponent > 0:
        return 1/_boltzmann_bound(exponent, not upper)
    return _boltzmann_bound(-exponent, upper)


def _common_blank(blank, lower, upper):
    # A single unknown positive pure fugacity / gain must lie between every
    # lower and upper line. Eliminate it with all inequalities, not a new
    # blank per pair. Rows constrain opposite ends of the same interval.
    lo, hi = blank
    left = right = ()
    for i, (a, p) in lower.items():
        for j, (b, q) in upper.items():
            # a*(p-z) <= b*(q-z)
            delta = a*p-b*q
            if a == b:
                if delta > 0:
                    return None, [i, j]
            elif a > b and delta > lo*(a-b):
                lo, left = delta/(a-b), (i, j)
            elif a < b and delta > hi*(a-b):
                hi, right = delta/(a-b), (i, j)
            if lo > hi:
                return None, sorted(set(left+right))
    return _out((lo, hi)), []


def _needed(blank, lower, upper):
    """Least extra common per-reading log half-width for the relaxed envelopes."""
    # Widening by e scales the lower lines down by exp(-e) and upper
    # lines up by exp(e). Between switches of either envelope the ratio
    # is linear-fractional with positive denominator, hence monotone.
    knots = set(blank)
    for lines in (lower, upper):
        for (a, p), (b, q) in combinations(lines.values(), 2):
            if a != b:
                z = (a*p-b*q)/(a-b)
                if blank[0] < z < blank[1]:
                    knots.add(z)

    def ratio(z):
        return max(a*(p-z) for a, p in lower.values()) / min(b*(q-z) for b, q in upper.values())

    return outward(max(0, _ln_bound(min(map(ratio, knots)), False))/2, True)


def _screen(blank, signals, activities, fractions):
    lower, upper = {}, {}
    for key, ((p, q), (c, d)) in signals.items():
        if fractions is None:
            x, y = activities[key]
            a, b = _factor(c, y, False), _factor(d, x, True)
        else:
            x, y = fractions[key]
            a, b = _factor(c, 0, False)/y, _factor(d, 0, True)/x
        lower[key], upper[key] = (a, p), (b, q)
    possible, conflicts = _common_blank(blank, lower, upper)
    return dict(excluded=possible is None, possible_blank_Pa=possible, conflicting_samples=conflicts,
                extra_ln_half_width_lower=_needed(blank, lower, upper) if conflicts else 0.0)


def _contrast(i, j, models, fractions, blank, signals):
    x, y = fractions[i], fractions[j]
    intervals = {"ideal": (_ln_bound(x[0]/y[1], False), _ln_bound(x[1]/y[0], True))}
    for name, rows in models.items():
        if name != "ideal":
            intervals[name] = _difference(rows[i], rows[j])
    out = dict(numerator=i, denominator=j, predicted_ln_fugacity_ratio={k: _out(v) for k, v in intervals.items()})
    if len(intervals) > 1:
        # Each single reading can err by e in ln f, so each ln ratio
        # expands by 2e. Distinguishing two predictions costs 4e.
        distance = min(max(0, a-d, c-b) for (a, b), (c, d) in combinations(intervals.values(), 2))
        out["separates_all_below_ln_half_width"] = outward(distance/4, True)
    if signals:
        observed, gamma = _observed(signals[i], signals[j], blank, (x, y))
        out["measured_ln_fugacity_ratio"] = _out(observed)
        out["measured_ln_gamma_ratio"] = _out(gamma)
    return out


def solute_transfer(args):
    """Compare vapor signals at a common bath without estimating a solid free energy."""
    required = {"solute", "pressure_Pa", "temperature_K", "solutions"}
    check(required <= args.keys() <= required | {"group_models", "vapor"},
          "expected a solute, pressure, temperature interval and named liquids", FIX)
    solute, pressure, liquids = args["solute"], args["pressure_Pa"], args["solutions"]
    check(identifier(solute) and bounded(pressure, 1e-9, 1e12) and isinstance(liquids, dict)
          and 2 <= len(liquids) <= 16 and all(map(identifier, liquids)), "invalid transfer panel", FIX)
    _band(args["temperature_K"], 1, 1e4)
    names = sorted(liquids)
    rows = []
    for name in names:
        row = liquids[name]
        check(isinstance(row, dict) and row.keys() == {"solvent", "x_solute"},
              "expected solvent and solute mole fraction interval", FIX)
        rows.append(dict(row, temperature_K=args["temperature_K"]))
    groups = args.get("group_models", [])
    check(isinstance(groups, list) and len(groups) <= 2, "expected at most two group models", FIX)
    blank, signals = _signals(args["vapor"], names) if "vapor" in args else (None, {})

    _, ideal, _ = _solute_activities(solute, rows, None, None, 1, FIX)
    fractions = {k: tuple(map(Fraction, liquids[k]["x_solute"])) for k in names}
    models = {"ideal": dict(zip(names, ideal, strict=True))}
    for group in groups:
        check(isinstance(group, dict) and group.keys() == {"counts", "parameters"}
              and isinstance(group["counts"], dict) and isinstance(group["parameters"], dict),
              "supply a complete group count and parameter set per model", FIX)
        _, bounds, model = _solute_activities(solute, rows, group["counts"], group["parameters"], 1, FIX)
        check(model not in models, "duplicate liquid model", FIX)
        models[model] = dict(zip(names, bounds, strict=True))

    result = {}
    if signals:
        result["panel"] = {
            model: _screen(blank, signals, bounds, fractions if model == "ideal" else None)
            for model, bounds in models.items()
        }
    return report(solute=solute, pressure_Pa=pressure, temperature_K=args["temperature_K"],
                  solutions=liquids, contrasts=[_contrast(i, j, models, fractions, blank, signals)
                                               for i, j in combinations(names, 2)], **result,
                  basis="Common T and P, same pure liquid reference, binary single-phase equilibrium. "
                        "A common positive gain cancels. Log corrections include gas and sampling effects. "
                        "Exclusion tests outer bounds. Overlap cannot establish stability, saturation, "
                        "crystal identity or model validity.",
                  next_experiment=FIX)

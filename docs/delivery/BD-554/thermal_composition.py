"""Liquid composition and the coefficient required by a proposed last crystal."""
from decimal import localcontext
from fractions import Fraction

import thermal_equilibrium as eq
from thermal_estimates import bounded, check


BASIS = ("Use either mole_fraction [lo, hi] for the named substance, or total_g and ingredients "
         "keyed by name with grams and molar_mass_g_mol intervals. Include the exact target name.")
JOINT = ("Check the balance total, molar masses and any independent total_mol assay on the same liquid. "
         "Supply simultaneous intervals that share a possible composition.")


def _pair(values, lo, hi):
    check(isinstance(values, list) and len(values) == 2 and all(bounded(v, lo, hi) for v in values)
          and values[0] <= values[1], "invalid composition interval", BASIS)
    # Use the same shortest-decimal convention for every composition constraint.
    # A fixed 0.1 g plus 0.2 g must fit 0.3 g without tolerating a different total.
    return tuple(Fraction(str(v)) for v in values)


def _supports(rest, upper):
    """Lines c + s*r bounding the moles in r grams of all non-target ingredients.

    Start at the required masses. Fill the cheapest mol/g first for the lower envelope,
    most expensive first for the upper. Thus the minimum is a maximum of lines and
    the maximum a minimum of lines on the reachable mass interval.
    """
    if not rest:
        return [(Fraction(0), Fraction(0))]
    rows = sorted(((rates[upper], low, high) for (low, high), rates in rest), reverse=upper)
    grams = sum(low for _, low, _ in rows)
    moles = sum(rate * low for rate, low, _ in rows)
    lines = []
    for rate, low, high in rows:
        lines.append((moles - rate * grams, rate))
        grams += high - low
        moles += rate * (high - low)
    return lines


def _weighed(target, composition):
    keys = {"total_g", "ingredients"}
    check(keys <= composition.keys() <= keys | {"total_mol"} and bounded(composition["total_g"], 1e-12, 1e12),
          "expected a positive fixed liquid mass", BASIS)
    total = Fraction(str(composition["total_g"]))
    rows = composition["ingredients"]
    check(isinstance(rows, dict) and 1 <= len(rows) <= 64 and all(map(eq.identifier, rows)) and target in rows,
          "identify the target and all other ingredients of the liquid", BASIS)
    parts = {}
    for name, row in rows.items():
        check(isinstance(row, dict) and row.keys() == {"grams", "molar_mass_g_mol"},
              "each ingredient needs masses and molar masses", BASIS)
        light, heavy = _pair(row["molar_mass_g_mol"], 1e-9, 1e12)
        parts[name] = _pair(row["grams"], 0, 1e12), (1 / heavy, 1 / light)
    (low, high), (slow, fast) = parts.pop(target)
    rest = parts.values()
    low = max(low, total - sum(m[1] for m, _ in rest))
    high = min(high, total - sum(m[0] for m, _ in rest))
    check(low <= high, "the ingredient mass intervals cannot sum to total_g", JOINT)

    lower, upper = _supports(rest, False), _supports(rest, True)
    assay = "total_mol" in composition
    if assay:
        n_min, n_max = _pair(composition["total_mol"], 0, 1e24)
        # At target mass t, feasibility needs slow*t + L(total-t) <= n_max
        # and fast*t + U(total-t) >= n_min. Intersect every linear inequality.
        for lines, rate, limit, sign in ((lower, slow, n_max, 1), (upper, fast, n_min, -1)):
            for intercept, slope in lines:
                a = sign * (rate - slope)
                b = sign * (limit - intercept - slope * total)
                if a > 0:
                    high = min(high, b / a)
                elif a < 0:
                    low = max(low, b / a)
                else:
                    check(b >= 0, "inconsistent total amount for every mass split", JOINT)
        check(low <= high, "no common liquid satisfies both totals", JOINT)

    # At fixed t, minimize x by taking least target and most remainder, subject
    # to the same assay. As t grows each target extremum increases and each
    # remainder extremum decreases, so the two end masses suffice after clipping.
    least = slow * low
    most_other = min(c + s * (total - low) for c, s in upper)
    most = fast * high
    least_other = max(c + s * (total - high) for c, s in lower)
    if assay:
        least = max(least, n_min - most_other)
        most_other = min(most_other, n_max - least)
        most = min(most, n_max - least_other)
        least_other = max(least_other, n_min - most)
    limits = dict(basis="fixed_liquid_mass", total_g=composition["total_g"],
                  target_grams_interval=[eq.outward(low, True), eq.outward(high, False)])
    if assay:
        limits["total_mol"] = composition["total_mol"]
    return least / (least + most_other), most / (most + least_other), limits


def phase_composition(args):
    """Compare one homogeneous liquid to the activity required at each specified T."""
    check(args.keys() == {"smiles", "phase_data", "temperatures_K", "composition"}
          and eq.identifier(args["smiles"]) and isinstance(args["composition"], dict),
          "expected phase_activity inputs and one explicit liquid composition", BASIS)
    supplied = args["composition"]
    if supplied.keys() == {"mole_fraction"}:
        lo, hi = _pair(supplied["mole_fraction"], 0, 1)
        limits = dict(basis="mole_fraction")
    else:
        lo, hi, limits = _weighed(args["smiles"], supplied)
    check(lo > 0, "the named substance can be absent",
          "Identify a strictly positive lower amount of this substance in the liquid before taking ln(x).")
    limits["mole_fraction_interval"] = [eq.outward(lo, True), eq.outward(hi, False)]
    out = eq.phase_activity(args["smiles"], args["phase_data"], args["temperatures_K"])
    with localcontext() as ctx:
        ctx.prec = 48
        # For x near one, converting x to Decimal can erase the trace remainder.
        # Integrating 1/t from x to 1 gives 1-x <= -ln(x) <= (1-x)/x exactly.
        log_lo = max(eq.log_bound(lo, True), (lo - 1) / lo)
        log_hi = min(eq.log_bound(hi, False), hi - 1)
    for row in out["points"]:
        a, b = map(Fraction, row["ln_activity_interval"])
        left, right = a - log_hi, b - log_lo
        low, high = eq.outward(left, True), eq.outward(right, False)
        row["ln_gamma_interval"] = [low, high]
        row["required_gamma"] = "above_one" if low > 0 else "below_one" if high < 0 else "unresolved"
    out["composition"] = limits
    out["basis"] = ("Required activity = mole fraction times coefficient, relative to the pure liquid. "
                    "Assumes one liquid of the stated composition and the named substance as a pure last crystal. "
                    "Activity above one conflicts with stable equilibrium. Overlap proves neither stability "
                    "nor phase identity. Other substances and solid solutions are not tested.")
    return out

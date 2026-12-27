"""Binary equilibrium amounts at fixed T and P, with separate pure crystals."""
from bisect import bisect_left, bisect_right
from fractions import Fraction
from math import isfinite, isqrt, log

import thermal_activity as act
import thermal_equilibrium as eq
from thermal_crystal import _binary_curvature_floor, check_group_curvature
from thermal_estimates import DomainError, bounded, check, report


REPAIR = "Resolve liquid splitting, check the directed interaction units or narrow the phase bounds."
ZERO, ONE = Fraction(0), Fraction(1)
# Allow unresolved last digits of a coexistence composition. Do not
# use a nearly vanishing chemical potential to select a unique phase.
PAD = Fraction(1, 10**13)


def _check_liquid(groups, t):
    """A positive tangent at the feed alone need not rule out two other liquids."""
    check(all(isfinite(a) and abs(a) <= 700*t for row in groups.a for a in row),
          "interaction outside numerical range", REPAIR)
    floor = _binary_curvature_floor(groups, t)
    todo = [(0., 1.)]
    for _ in range(1024):
        a, b = todo.pop()
        bound = floor(a, b)
        check(isfinite(bound), "nonfinite liquid curvature", REPAIR)
        if bound <= 0:
            x = (a+b)/2
            check(a < x < b, "unresolved liquid curvature", REPAIR)
            check_group_curvature([x, 1-x], groups, t)
            todo.extend(((a, x), (x, b)))
        if not todo:
            return
    raise DomainError("unresolved single-liquid region", REPAIR)


def _saturation(i, d, t, model):
    """Root of d + ln(y gamma_i) in the component's OWN mole fraction."""
    if d <= 0:
        return ONE, ONE
    if model is None:
        if d > 1000:
            return ZERO, PAD
        return max(ZERO, act._boltzmann_bound(d, False)-PAD), min(ONE, act._boltzmann_bound(d, True)+PAD)

    groups, (pure, matrix, modified) = model
    lo, hi = 0., 1.
    for _ in range(50):
        y = (lo+hi)/2
        x = [1-y, y] if i else [y, 1-y]
        value = float(d)+log(y)+groups.log_gamma(x, t)[i]
        check(isfinite(value), "nonfinite chemical potential", REPAIR)
        if value < 0:
            lo = y
        else:
            hi = y

    # Use the fast bisection only as a proposal. Recompute the sign
    # on each side from the decoded group sums and directed bounds.
    def residual(y, side):
        activity = act._solute_box(pure[::-1] if i else pure, matrix, (Fraction(t),)*2,
                                   (y, y), modified=modified)
        return d+activity[side]

    for radius in (PAD, 100*PAD, 10000*PAD):
        a, b = max(ZERO, Fraction(lo)-radius), min(ONE, Fraction(hi)+radius)
        if (not a or residual(a, 1) <= 0) and (b == 1 or residual(b, 0) >= 0):
            return a, b
    raise DomainError("unresolved saturation bracket", REPAIR)


def _caps(drives, t, model):
    for i, (low, high) in enumerate(drives):
        # Increasing pure driving force makes the component less soluble.
        left = _saturation(i, high, t, model)
        right = left if high == low else _saturation(i, low, t, model)
        yield left[0], right[1]


def _complement(interval):
    return 1-interval[1], 1-interval[0]


def _solid(w, ratio, saturation):
    """Remaining solid mass per gram when all of the other species is liquid."""
    if saturation == 1:
        return ZERO
    return max(ZERO, w-(1-w)*saturation/((1-saturation)*ratio))


def _amounts(pair, weights, ratios, feed, caps):
    # A liquid can exist for 1-s_B <= x_A <= s_A. Strict reversal means
    # all solid. At equality, any amount up to the lever maximum is allowed.
    u, v = caps[0], _complement(caps[1])
    dry = u[0] <= v[1]
    solids, melted = {}, {}
    for i, k in enumerate(pair):
        w = _complement(weights) if i else weights
        r = (1/ratios[1], 1/ratios[0]) if i else ratios
        least = w[0] if u[1] < v[0] else _solid(w[0], r[0], caps[i][1])
        most = w[1] if dry else _solid(w[1], r[1], caps[i][0])
        solids[k] = least, most
        # The fraction of this species crystallized increases with its
        # feed weight and with the partner / species molar mass ratio.
        melted[k] = 1-most/w[1], 1-least/w[0]

    if u[1] < v[0]:
        liquid, x = (ZERO, ZERO), None
    else:
        # Clip the feed to the saturation window. The extreme feasible
        # windows may themselves be at coexistence within the input box.
        x = (max(v[0], min(feed[0], max(v[0], u[0]))),
             min(u[1], max(feed[1], min(v[1], u[1]))))
        # When liquid is required only one solid is present. Both solid
        # minima may vanish at an interior feed even if neither end clears.
        liquid = (ZERO if dry else 1-max(hi for lo, hi in solids.values()),
                  1-sum(lo for lo, hi in solids.values()))
    return dict(saturation_mole_fraction_intervals=dict(zip(pair, map(act._out, caps), strict=True)),
                all_solid_possible=dry, eutectic_possible=dry and u[1] >= v[0],
                liquid_x_first_interval=act._out(x) if x else None,
                liquid_mass_fraction_interval=act._out(liquid),
                solid_mass_fraction_intervals={k: act._out(z) for k, z in solids.items()},
                melted_fraction_by_species={k: act._out(z) for k, z in melted.items()})


class Charge:
    """One closed charge, including all competing phases on their supplied grids."""

    def __init__(self, pair, phases, molar_mass_g_mol, mass_fraction_first, *, mass_fraction_error=0,
                 counts=None, parameters=None):
        act.pair_check(pair)
        check(isinstance(phases, dict) and phases.keys() == set(pair)
              and all(eq.valid_phase_data(p) for p in phases.values()), "invalid binary phase data", eq.REPAIR)
        self.pair = pair
        # A single bath needs coverage of T, not a bracket on either
        # pure melting point or identical endpoints on both grids.
        self.prepared = [eq.prepare(k, **phases[k]) for k in pair]
        self.gas = eq.gas_constant(self.prepared)
        self.pressure = self.prepared[0][2]["pressure_Pa"]
        check(self.prepared[1][2]["pressure_Pa"] == self.pressure, "phase pressures disagree", eq.REPAIR)
        check(all(bounded(v, 0, 1) for v in (mass_fraction_first, mass_fraction_error)),
              "expected a mass fraction and nonnegative error")
        w, e = Fraction(mass_fraction_first), Fraction(mass_fraction_error)
        check(0 < w-e <= w+e < 1, "the entire feed must be an interior binary mixture",
              "Supply mass fractions and an absolute weighing error that exclude both pure endpoints.")
        self.weights = w-e, w+e
        corners, self.details = act._phase_masses(pair, molar_mass_g_mol)
        self.details.setdefault("molar_mass_g_mol", molar_mass_g_mol)
        self.ratios = tuple(Fraction(b)/Fraction(a) for a, b in (corners[0], corners[-1]))
        self.feed = tuple(w*r/(1-w+w*r) for w, r in zip(self.weights, self.ratios, strict=True))
        check((counts is None) == (parameters is None), "expected both group counts and parameters")
        self.groups = None
        if counts is not None:
            self.groups, self.bulk = act._solute_models(pair, counts, parameters)
            self.data = act._binary_activity_data(pair, counts, parameters)
            self.details["group_model"] = "Dortmund_UNIFAC" if self.bulk.modified else "original_UNIFAC"

    def at(self, t):
        drives, pure = [], {}
        for grid, forms, source in self.prepared:
            check(bounded(t, grid[0], grid[-1]), "temperature outside a phase grid",
                  "Supply phase calculations covering the bath at the same pressure for both components.")
            values = {k: tuple(f.at(Fraction(t))/self.gas for f in curves) for k, curves in forms.items()}
            low, high = (max(row) for row in zip(*values.values(), strict=True))
            drives.append((low, high))
            pure[source["smiles"]] = dict(**source, liquid_minus_solid_over_RT=act._out((low, high)),
                                          possible_lowest_crystals=[k for k, (_, h) in values.items() if h >= low])

        def amounts(model):
            return _amounts(self.pair, self.weights, self.ratios, self.feed, tuple(_caps(drives, t, model)))

        states = dict(ideal=amounts(None))
        if self.groups:
            groups = self.groups(t)
            _check_liquid(groups, t)
            act.group_support(self.pair, self.pressure, t, .5, (groups, self.bulk))
            states["group"] = amounts((groups, self.data))
        return report(pair=self.pair, temperature_K=t, pressure_Pa=self.pressure,
                      mass_fraction_first_interval=act._out(self.weights),
                      feed_x_first_interval=act._out(self.feed), pure=pure, **self.details, **states,
                      basis="Separate pure crystals, one convex liquid at equilibrium. Outer ranges, not joint "
                            "states. Mass fractions refer to the whole charge. Melted fractions are per species. "
                            "Liquid composition applies only if liquid is present. No rate or detection claim.")


def phase_inventory(temperature_K, **inputs):
    try:
        return Charge(**inputs).at(temperature_K)
    except DomainError:
        raise
    except (ArithmeticError, ValueError, TypeError, LookupError) as error:
        raise DomainError("unresolved phase inventory", REPAIR) from error


def _product(a, b):
    return act._range(x*y for x in a for y in b)


def _sum(rows):
    return tuple(map(sum, zip(*rows, strict=True)))


def _blend(w, a, b):
    """Outer range of w*a + (1-w)*b without losing the common weight."""
    return act._range(x*y+(1-x)*z for x in w for y, z in zip(a, b, strict=True))


def _residual_column(area, terms):
    """One pure column denominator and temperature derivative, in K."""
    lower = upper = low = high = ZERO
    for weight, (loss, energy) in zip(area, terms, strict=True):
        if not weight:
            continue
        a, b = (act._boltzmann_bound(loss, side) if loss >= 0
                else 1/act._boltzmann_bound(-loss, not side) for side in (False, True))
        lower += weight*a
        upper += weight*b
        low += weight*min(a*energy, b*energy)
        high += weight*max(a*energy, b*energy)
    return (lower, upper), _product((low, high), (1/upper, 1/lower))


def _shape(xs, first, second):
    """Range of x(1-x)/(x D1 + (1-x) D2) over a liquid composition interval."""
    def at(x, a, b):
        return x*(1-x)/(x*a+(1-x)*b)

    low = min(at(x, first[1], second[1]) for x in xs)
    a, b = first[0], second[0]
    high = max(at(x, a, b) for x in xs)
    # The peak is at sqrt(b)/(sqrt(a)+sqrt(b)). Locate it by the
    # derivative sign and round sqrt(ab) down in the peak denominator.
    left, right = ((1-x)**2*b-x*x*a for x in xs)
    if left > 0 > right:
        z = a*b
        scale = 1 << 96
        root = Fraction(isqrt(z.numerator*z.denominator*scale**2), z.denominator*scale)
        high = 1/(a+b+2*root)
    return low, high


def _excess_heat(data, t, xs, gas):
    """Liquid excess J/mol, after subtracting both pure references analytically."""
    pure, matrix, modified = data
    area, other = pure[0][2], pure[1][2]
    total = []
    for a, b, column in zip(area, other, zip(*matrix, strict=True), strict=True):
        terms = []
        for value in column:
            if modified:
                u, v, w = value
                # B changes the weights but drops out of d(loss)/d(1/T).
                loss, energy = u/t+v+w*t, u-w*t*t
            else:
                loss, energy = value/t, value
            check(abs(loss) <= 700, "interaction outside numerical range", REPAIR)
            terms.append((loss, energy))
        d1, e1 = _residual_column(area, terms)
        d2, e2 = _residual_column(other, terms)
        # For each column, the mixture contribution minus the pure
        # contributions factors as (b D1 - a D2)(E1 - E2) x(1-x)/D.
        cross = b*d1[0]-a*d2[1], b*d1[1]-a*d2[0]
        coefficient = _product(cross, act._difference(e1, e2))
        total.append(_product(coefficient, _shape(xs, d1, d2)))
    return tuple(gas*v for v in _sum(total))


def _enthalpies(prepared, records, bath):
    """Bounds for the pure liquid and each possible lowest-G solid at this bath."""
    t = Fraction(bath["temperature_K"])
    result = {}
    for grid, forms, source in prepared:
        k = source["smiles"]
        candidates = bath["pure"][k]["possible_lowest_crystals"]
        if "molecules_per_cell" in source:
            # Each state has the same energy zero at both temperatures.
            liquid = forms[candidates[0]][0].liquid(t).enthalpy
            solids = [forms[name][0].solid(t).enthalpy for name in candidates]
        else:
            left, right = bisect_right(grid, t)-1, bisect_left(grid, t)

            def moments(record):
                # Only monotonicity is known between enthalpy nodes.
                _, lo, hi = eq.phase(record, len(grid))
                return lo[left], hi[right]

            liquid = moments(records[k]["liquid"])
            solids = [moments(records[k]["crystals"][name]) for name in candidates]
        result[k] = liquid, act._range(h for band in solids for h in band)
    return result


def _liquid_heat(charge, bath, model, masses):
    """Convert molar mixing enthalpy using only the moles actually dissolved."""
    row = bath[model]
    if row["liquid_x_first_interval"] is None:
        return (ZERO, ZERO), dict(liquid_mol_g=[0, 0], excess_H_J_mol=None, mixing_J_g=[0, 0])
    xs = tuple(map(Fraction, row["liquid_x_first_interval"]))
    mean_mass = _blend(xs, *masses)
    mass = tuple(map(Fraction, row["liquid_mass_fraction_interval"]))
    moles = mass[0]/mean_mass[1], mass[1]/mean_mass[0]
    if model == "ideal":
        excess = ZERO, ZERO
    else:
        excess = _excess_heat(charge.data, Fraction(bath["temperature_K"]), xs, charge.gas)
    heat = _product(moles, excess)
    return heat, dict(liquid_mol_g=act._out(moles), excess_H_J_mol=act._out(excess), mixing_J_g=act._out(heat))


def _heat(charge, model, baths, enthalpies, batch):
    masses, changes, per_gram = [], {}, []
    for k in charge.pair:
        value = charge.details["molar_mass_g_mol"][k]
        m = tuple(map(Fraction, value)) if isinstance(value, list) else (Fraction(value),)*2
        masses.append(m)
        endpoints = []
        for bath, pure in zip(baths, enthalpies, strict=True):
            melted = tuple(map(Fraction, bath[model]["melted_fraction_by_species"][k]))
            endpoints.append(_blend(melted, *pure[k]))
        # Subtract before converting to floats or multiplying by mass
        # bounds. A large per-species enthalpy offset cancels exactly.
        delta = act._difference(endpoints[1], endpoints[0])
        changes[k] = act._out(delta)
        per_gram.append(_product(delta, (1/m[1], 1/m[0])))
    pure = _blend(charge.weights, *per_gram)
    (start, a), (end, b) = [_liquid_heat(charge, bath, model, masses) for bath in baths]
    mixing = act._difference(end, start)
    total = _sum([pure, mixing])
    heating = baths[0]["temperature_K"] < baths[1]["temperature_K"]
    low, high = total if heating else (-total[1], -total[0])
    order = "decrease_on_heating" if high < 0 else "nondecreasing" if low >= 0 else "unresolved"
    result = dict(component_change_J_mol=changes, pure_phase_change_J_g=act._out(pure),
                  initial_liquid=a, final_liquid=b, mixing_change_J_g=act._out(mixing),
                  heat_J_g=act._out(total), enthalpy_order=order)
    if batch is not None:
        result["heat_J"] = act._out(_product(total, batch))
    return result


def phase_heat(initial_K, final_K, *, batch_g=None, **inputs):
    """Signed endpoint heat for one closed charge with only pressure-volume work."""
    try:
        check(initial_K != final_K, "expected two different bath temperatures")
        batch = None
        if batch_g is not None:
            values = batch_g if isinstance(batch_g, list) else [batch_g, batch_g]
            check(len(values) == 2 and all(bounded(x, 1e-12, 1e12) for x in values) and values[0] <= values[1],
                  "expected a positive batch mass or ordered interval in grams")
            batch = tuple(map(Fraction, values))
        charge = Charge(**inputs)
        baths = [charge.at(t) for t in (initial_K, final_K)]
        enthalpies = [_enthalpies(charge.prepared, inputs["phases"], bath) for bath in baths]
        results = {model: _heat(charge, model, baths, enthalpies, batch)
                   for model in ("ideal", "group") if model in baths[0]}
        if batch is not None:
            results["batch_g"] = act._out(batch)
        return report(initial=baths[0], final=baths[1], **results,
                      basis="Final minus initial enthalpy at one pressure, positive for heat entering the charge. "
                            "Only pressure-volume work. Outer estimates can lose correlations between baths. "
                            "Decreasing enthalpy on heating contradicts stable equilibrium. Endpoint order alone "
                            "does not establish stability between baths, rates or deliverable heat.")
    except DomainError:
        raise
    except (ArithmeticError, ValueError, TypeError, LookupError) as error:
        raise DomainError("unresolved equilibrium heat", "Check the two baths, masses and phase inputs.") from error

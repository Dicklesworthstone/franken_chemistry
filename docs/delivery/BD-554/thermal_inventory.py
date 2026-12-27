"""Binary equilibrium amounts at fixed T and P, with separate pure crystals."""
from bisect import bisect_left, bisect_right
from fractions import Fraction
from math import isfinite, isqrt, log
from typing import NamedTuple

import thermal_activity as act
import thermal_equilibrium as eq
from thermal_crystal import _binary_curvature_floor, check_group_curvature
from thermal_estimates import DomainError, bounded, check, report


REPAIR = "Resolve liquid splitting, check the directed interaction units or narrow the phase bounds."
ZERO, ONE = Fraction(0), Fraction(1)
# Allow unresolved last digits of a coexistence composition. Do not
# use a nearly vanishing chemical potential to select a unique phase.
PAD = Fraction(1, 10**13)


class _Gap(NamedTuple):
    left: tuple
    right: tuple
    potentials: tuple

    def arms(self, i, d):
        """Each activity increases on the outer arms and is constant across the tie."""
        left, right = self.left, self.right
        if i:
            left, right = _complement(right), _complement(left)
        low, high = self.potentials[i]
        if d+low > 0:
            return [(ZERO, left[1])]
        if d+high < 0:
            return [(right[0], ONE)]
        # A pure crystal may be in equilibrium with both liquids.
        # Include both ends even when the feed is strictly between them.
        return [(ZERO, left[1]), (right[0], ONE)]

    def inventory(self, pair, pooled):
        """Liquid mole shares, ordered by composition, never by density."""
        layers = []
        possible = required = False
        if pooled is not None:
            a, b = map(Fraction, pooled)
            l, r = self.left, self.right
            possible = a < r[1] and b > l[0]
            required = l[1] < a and b < r[0]
            # Clip the lever rule to the single-phase arms. The share
            # of the left liquid increases with either contact x.
            low = max(ZERO, min(ONE, (r[0]-b)/(r[0]-l[0])))
            high = max(ZERO, min(ONE, (r[1]-a)/(r[1]-l[1])))
            for cut, arm, share in ((min, l, (low, high)), (max, r, _complement((low, high)))):
                if share[1]:
                    composition = cut(a, arm[0]), cut(b, arm[1])
                    layers.append(dict(x_first_interval=act._out(composition),
                                       mole_share_interval=act._out(share)))
        return dict(contact_x_first_intervals=[act._out(self.left), act._out(self.right)],
                    common_ln_activities=dict(zip(pair, map(act._out, self.potentials), strict=True)),
                    split_possible=possible, split_required_if_liquid=required, layers=layers)


def _bracket_tie(data, t, contacts):
    """Check the two proposed contacts by bracketing a common tangent slope."""
    pure, matrix, modified = data
    ts = (Fraction(t),)*2

    def point(x):
        a = act._solute_box(pure, matrix, ts, (x, x), modified=modified)
        b = act._solute_box(pure[::-1], matrix, ts, (1-x, 1-x), modified=modified)
        return _blend((x, x), a, b), act._difference(a, b)

    centers = [Fraction(x) for x, _ in contacts]
    states = [point(x) for x in centers]
    for radius in (PAD, 100*PAD, 10000*PAD, 1000000*PAD):
        left, right = bands = [(x-radius, x+radius) for x in centers]
        if not 0 < left[0] < left[1] < right[0] < right[1] < 1:
            break
        # For every m between lo and hi each outer branch contains
        # a stationary point of G(x) - m x. Check convexity separately.
        lo = max(point(a)[1][1] for a, _ in bands)
        hi = min(point(b)[1][0] for _, b in bands)
        if lo >= hi:
            continue

        def intercept(i, m):
            # At x_i the tangent lower-bounds the branch minimum and
            # the value upper-bounds it. Its minimizer lies in the band.
            g, slopes = states[i]
            loss = radius*max(abs(s-m) for s in slopes)
            return g[0]-m*centers[i]-loss, g[1]-m*centers[i]

        first, last = intercept(0, lo), intercept(0, hi)
        if first[1] < intercept(1, lo)[0] and last[0] > intercept(1, hi)[1]:
            # The right intercept decreases faster. At their unique
            # crossing mu_B is the intercept, mu_A the intercept plus m.
            # Their slope derivatives are -x and 1-x respectively.
            a = first[0]+lo-PAD, last[1]+hi+PAD
            b = last[0]-PAD, first[1]+PAD
            return _Gap(left, right, (a, b))
    raise DomainError("unresolved liquid contact intervals", REPAIR)


def _check_liquid(groups, t, split=None):
    """A positive tangent at the feed alone need not rule out two other liquids."""
    check(all(isfinite(a) and abs(a) <= 700*t for row in groups.a for a in row),
          "interaction outside numerical range", REPAIR)
    floor = _binary_curvature_floor(groups, t)
    pending = [(0., 1.)]
    gap = None
    for _ in range(1024):
        a, b = pending.pop()
        bound = floor(a, b)
        check(isfinite(bound), "nonfinite liquid curvature", REPAIR)
        if bound <= 0:
            x = (a+b)/2
            check(a < x < b, "unresolved liquid curvature", REPAIR)
            try:
                check_group_curvature([x, 1-x], groups, t)
            except DomainError:
                if split is None or gap is not None:
                    raise
                # A negative curvature point provides a feed inside
                # the gap even when the charge is on a stable outer arm.
                data, bulk = split
                _, contacts = act._binary_vapor_liquid(x, groups, bulk.at(t), t)
                check(len(contacts) == 2 and all(1e-8 <= z <= 1-1e-8 for z, _ in contacts),
                      "unresolved liquid contacts", REPAIR)
                gap = _bracket_tie(data, t, contacts)
                # The flash screened the common tangent on the whole
                # binary. Now require convexity outside this one tie.
                pending = [(0., eq.outward(gap.left[1], False)), (eq.outward(gap.right[0], True), 1.)]
            else:
                pending.extend(((a, x), (x, b)))
        if not pending:
            return gap
    raise DomainError("unresolved single-liquid region", REPAIR)


def _saturation(i, d, t, model):
    """Root of d + ln(y gamma_i) in the component's OWN mole fraction."""
    if d <= 0:
        return ONE, ONE
    if model is None:
        if d > 1000:
            return ZERO, PAD
        return max(ZERO, act._boltzmann_bound(d, False)-PAD), min(ONE, act._boltzmann_bound(d, True)+PAD)

    groups, data, gap = model
    if gap is None:
        return _arm_root(i, d, t, groups, data, ZERO, ONE)
    arms = gap.arms(i, d)
    roots = [_arm_root(i, d, t, groups, data, a, b) for a, b in arms]
    if len(roots) == 1:
        return roots[0]
    a, b = gap.left[0], gap.right[1]
    if i:
        a, b = 1-b, 1-a
    return min(a, roots[0][0]), max(b, roots[1][1])


def _arm_root(i, d, t, groups, data, start, end):
    """Increasing potential on a convex arm, clipped at the contacts."""
    pure, matrix, modified = data
    lo, hi = float(start), float(end)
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
        a, b = max(start, Fraction(lo)-radius), min(end, Fraction(hi)+radius)
        if (a == start or residual(a, 1) <= 0) and (b == end or residual(b, 0) >= 0):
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


_UNSET = object()


def _bounds(value):
    return tuple(map(Fraction, value)) if isinstance(value, list) else (Fraction(value),)*2


def _mass(value):
    ends = value if isinstance(value, list) else [value, value]
    check(len(ends) == 2 and all(bounded(x, 1e-12, 1e12) for x in ends) and ends[0] <= ends[1],
          "expected a positive batch mass or ordered interval in grams")
    return _bounds(value)


def _absolute(pair, feed, ratios, caps, dry, wet):
    """Lever amounts for two independent feed intervals, in grams or moles."""
    def liquid(i, a, b, j):
        # The partner limits how much can dissolve. At unit saturation
        # there is no such limit. Both species can stay solid at a tie.
        if not wet or (dry and j == 0):
            return ZERO
        s = caps[i][j]
        ratio = 1/ratios[j] if i else ratios[1-j]
        return a if s == 1 else min(a, b*s/((1-s)*ratio))

    dissolved, solid = {}, {}
    for i, key in enumerate(pair):
        own, other = feed[i], feed[1-i]
        dissolved[key] = liquid(i, own[0], other[0], 0), liquid(i, own[1], other[1], 1)
        solid[key] = (own[0]-liquid(i, own[0], other[1], 1),
                      own[1]-liquid(i, own[1], other[0], 0))

    # Total liquid increases with either weighing. When liquid is
    # required only one component can have a residual solid. At the
    # upper corner the two dissolved maxima can be realized together:
    # either a common ratio clears both, or one solid always remains.
    total = ZERO if dry else _sum(feed)[0]-max(feed[i][0]-dissolved[k][0] for i, k in enumerate(pair))
    return dissolved, solid, (total, _sum(dissolved.values())[1])


class _Weighings:
    def __init__(self, pair, grams, masses):
        check(isinstance(grams, dict) and grams.keys() == set(pair), "expected grams for both components")
        self.pair = pair
        self.grams = tuple(_mass(grams[k]) for k in pair)
        self.batch = _sum(self.grams)
        check(self.batch[1] <= 10**12, "batch mass exceeds the gram range")
        self.moles = tuple((a/d, b/c) for (a, b), (c, d) in zip(self.grams, masses, strict=True))
        (a, b), (c, d) = self.grams
        self.weights = a/(a+d), b/(b+c)

    def amounts(self, ratios, caps, row):
        dry = row["all_solid_possible"]
        wet = row["liquid_x_first_interval"] is not None
        values = {}
        for unit, feed, rs in (("g", self.grams, ratios), ("mol", self.moles, (ONE, ONE))):
            dissolved, solids, total = _absolute(self.pair, feed, rs, caps, dry, wet)
            values["liquid_"+unit] = act._out(total)
            for label, amounts in (("dissolved_", dissolved), ("solid_", solids)):
                values[label+unit] = {k: act._out(v) for k, v in amounts.items()}
        return values


class Charge:
    """One closed charge, including all competing phases on their supplied grids."""

    def __init__(self, pair, phases, molar_mass_g_mol, mass_fraction_first=_UNSET, *,
                 mass_fraction_error=_UNSET, grams=_UNSET, counts=None, parameters=None, allow_liquid_split=False):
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
        corners, self.details = act._phase_masses(pair, molar_mass_g_mol)
        self.details.setdefault("molar_mass_g_mol", molar_mass_g_mol)
        self.masses = tuple(_bounds(molar_mass_g_mol[k]) for k in pair)
        self.weighed = None
        if grams is not _UNSET:
            check(mass_fraction_first is _UNSET and mass_fraction_error is _UNSET,
                  "give either two weighings or a mass fraction, not both")
            self.weighed = _Weighings(pair, grams, self.masses)
            self.weights = self.weighed.weights
            self.details.update(grams=grams, batch_g=act._out(self.weighed.batch))
        else:
            if mass_fraction_error is _UNSET:
                mass_fraction_error = 0
            check(all(bounded(v, 0, 1) for v in (mass_fraction_first, mass_fraction_error)),
                  "expected a mass fraction and nonnegative error")
            w, e = Fraction(mass_fraction_first), Fraction(mass_fraction_error)
            check(0 < w-e <= w+e < 1, "the entire feed must be an interior binary mixture",
                  "Supply mass fractions and an absolute weighing error that exclude both pure endpoints.")
            self.weights = w-e, w+e
        self.ratios = tuple(Fraction(b)/Fraction(a) for a, b in (corners[0], corners[-1]))
        self.feed = tuple(w*r/(1-w+w*r) for w, r in zip(self.weights, self.ratios, strict=True))
        check((counts is None) == (parameters is None), "expected both group counts and parameters")
        check(isinstance(allow_liquid_split, bool) and (not allow_liquid_split or counts is not None),
              "allow_liquid_split requires a group liquid model and a boolean flag")
        self.allow_split = allow_liquid_split
        self.groups = None
        if counts is not None:
            self.groups, self.bulk = act._solute_models(pair, counts, parameters)
            self.data = act._binary_activity_data(pair, counts, parameters)
            self.details["group_model"] = "Dortmund_UNIFAC" if self.bulk.modified else "original_UNIFAC"

    def batch(self, batch_g):
        if self.weighed:
            check(batch_g is None, "the two weighings already specify the batch mass")
            return self.weighed.batch
        return _mass(batch_g) if batch_g is not None else None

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
            caps = tuple(_caps(drives, t, model))
            row = _amounts(self.pair, self.weights, self.ratios, self.feed, caps)
            if self.weighed:
                row.update(self.weighed.amounts(self.ratios, caps, row))
            return row

        states = dict(ideal=amounts(None))
        liquid = "one convex liquid at equilibrium."
        if self.groups:
            groups = self.groups(t)
            gap = _check_liquid(groups, t, (self.data, self.bulk) if self.allow_split else None)
            if gap is None:
                act.group_support(self.pair, self.pressure, t, .5, (groups, self.bulk))
            group = amounts((groups, self.data, gap))
            if gap is not None:
                group["miscibility_gap"] = gap.inventory(self.pair, group["liquid_x_first_interval"])
                liquid = ("one supported liquid tie. Liquid x is pooled. Layers are ordered by first mole "
                          "fraction. Each share is relative to liquid moles, conditional on liquid.")
            states["group"] = group
        return report(pair=self.pair, temperature_K=t, pressure_Pa=self.pressure,
                      mass_fraction_first_interval=act._out(self.weights),
                      feed_x_first_interval=act._out(self.feed), pure=pure, **self.details, **states,
                      basis=f"Separate pure crystals, {liquid} Outer ranges, not joint "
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


def _liquid_heat(charge, bath, model):
    """Convert molar mixing enthalpy using only the moles actually dissolved."""
    row = bath[model]
    if row["liquid_x_first_interval"] is None:
        extra = dict(liquid_mol=[0, 0], mixing_J=[0, 0]) if charge.weighed else {}
        return (ZERO, ZERO), dict(liquid_mol_g=[0, 0], excess_H_J_mol=None, mixing_J_g=[0, 0], **extra)
    xs = tuple(map(Fraction, row["liquid_x_first_interval"]))
    mean_mass = _blend(xs, *charge.masses)
    mass = tuple(map(Fraction, row["liquid_mass_fraction_interval"]))
    moles = mass[0]/mean_mass[1], mass[1]/mean_mass[0]
    details = {}
    if model == "ideal":
        excess = ZERO, ZERO
    elif "miscibility_gap" in row:
        # Evaluate enthalpy at each layer. The pooled composition may
        # be unstable and is not a homogeneous liquid on the tie.
        heats = []
        layers = []
        for layer in row["miscibility_gap"]["layers"]:
            share = tuple(map(Fraction, layer["mole_share_interval"]))
            x = tuple(map(Fraction, layer["x_first_interval"]))
            h = _excess_heat(charge.data, Fraction(bath["temperature_K"]), x, charge.gas)
            heats.append(h)
            layers.append(dict(**layer, liquid_mol_g=act._out(_product(moles, share)),
                               excess_H_J_mol=act._out(h)))
            if charge.weighed:
                layers[-1]["liquid_mol"] = act._out(_product(_bounds(row["liquid_mol"]), share))
        details["layers"] = layers
        first = tuple(map(Fraction, layers[0]["mole_share_interval"]))
        excess = heats[0] if len(heats) == 1 else _blend(first, *heats)
    else:
        excess = _excess_heat(charge.data, Fraction(bath["temperature_K"]), xs, charge.gas)
    heat = _product(moles, excess)
    if charge.weighed:
        absolute = _product(_bounds(row["liquid_mol"]), excess)
        details.update(liquid_mol=row["liquid_mol"], mixing_J=act._out(absolute))
    return heat, dict(liquid_mol_g=act._out(moles), excess_H_J_mol=act._out(excess),
                      mixing_J_g=act._out(heat), **details)


def _intersection(a, b):
    lo, hi = max(a[0], b[0]), min(a[1], b[1])
    check(lo <= hi, "inconsistent heat bounds", REPAIR)
    return lo, hi


def _component_heat(key, moles, states, enthalpies):
    """Change at one common mole amount, allowing a different split at each bath."""
    cuts = set(moles)
    parts = []
    for state, pure in zip(states, enthalpies, strict=True):
        d, s = (_bounds(state[label][key]) for label in ("dissolved_mol", "solid_mol"))
        parts.append((d, s, pure[key]))
        # At fixed n, dissolved moles lie in [d0,d1] intersected
        # with [n-s1,n-s0]. Its endpoints change slope here.
        cuts.update((d[0]+s[1], d[1]+s[0]))

    def enthalpy(n, dissolved, solid, phases):
        lo, hi = _intersection(dissolved, (n-solid[1], n-solid[0]))
        return act._range(x*l+(n-x)*s for x in (lo, hi) for l, s in zip(*phases, strict=True))

    # On each section the two enthalpy limits and their differences
    # are affine. Subtract at the same n before rounding.
    values = []
    for n in cuts:
        if moles[0] <= n <= moles[1]:
            initial, final = (enthalpy(n, *part) for part in parts)
            values.extend(act._difference(final, initial))
    return act._range(values)


def _joint_heat(specific, absolute, batch):
    """The extensive and per-gram estimates can independently tighten each other."""
    whole = _intersection(absolute, _product(specific, batch))
    return _intersection(specific, _product(whole, (1/batch[1], 1/batch[0]))), whole


def _heat(charge, model, baths, enthalpies, batch):
    changes, per_gram, absolute = {}, [], []
    for i, (k, m) in enumerate(zip(charge.pair, charge.masses, strict=True)):
        endpoints = []
        for bath, pure in zip(baths, enthalpies, strict=True):
            melted = tuple(map(Fraction, bath[model]["melted_fraction_by_species"][k]))
            endpoints.append(_blend(melted, *pure[k]))
        # Subtract before converting to floats or multiplying by mass
        # bounds. A large per-species enthalpy offset cancels exactly.
        delta = act._difference(endpoints[1], endpoints[0])
        changes[k] = act._out(delta)
        per_gram.append(_product(delta, (1/m[1], 1/m[0])))
        if charge.weighed:
            n = charge.weighed.moles[i]
            full = _component_heat(k, n, [bath[model] for bath in baths], enthalpies)
            absolute.append(_intersection(full, _product(n, delta)))
    pure = _blend(charge.weights, *per_gram)
    (start, a), (end, b) = [_liquid_heat(charge, bath, model) for bath in baths]
    mixing = act._difference(end, start)
    extra = {}
    if charge.weighed:
        pure, pure_j = _joint_heat(pure, _sum(absolute), batch)
        mixed_j = act._difference(_bounds(b["mixing_J"]), _bounds(a["mixing_J"]))
        mixing, mixed_j = _joint_heat(mixing, mixed_j, batch)
        total, whole = _joint_heat(_sum([pure, mixing]), _sum([pure_j, mixed_j]), batch)
        extra.update(pure_phase_change_J=act._out(pure_j), mixing_change_J=act._out(mixed_j),
                     heat_J=act._out(whole))
    else:
        total = _sum([pure, mixing])
        if batch is not None:
            extra["heat_J"] = act._out(_product(total, batch))
    heating = baths[0]["temperature_K"] < baths[1]["temperature_K"]
    low, high = total if heating else (-total[1], -total[0])
    order = "decrease_on_heating" if high < 0 else "nondecreasing" if low >= 0 else "unresolved"
    return dict(component_change_J_mol=changes, pure_phase_change_J_g=act._out(pure),
                initial_liquid=a, final_liquid=b, mixing_change_J_g=act._out(mixing),
                heat_J_g=act._out(total), enthalpy_order=order, **extra)


def phase_heat(initial_K, final_K, *, batch_g=None, **inputs):
    """Signed endpoint heat for one closed charge with only pressure-volume work."""
    try:
        check(initial_K != final_K, "expected two different bath temperatures")
        charge = Charge(**inputs)
        batch = charge.batch(batch_g)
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


PROBE_FIX = ("Give a positive constant probe heat capacity in J/K and the charge mass. "
             "Cover every possible final temperature on both phase grids at one pressure.")
ORDER_FIX = ("Check sensible heats, phase identities and the temperature dependence of mixing. "
             "A passive equilibrium charge cannot lose enthalpy on warming.")


def _balance_probe(demand, initial, probe, capacity, limit, target):
    """Invert a nondecreasing uptake, allowing jumps at coexistence."""
    p = Fraction(probe)

    def span(t):
        return abs(p-Fraction(t))

    last = demand(limit)
    check(last[0] >= capacity[1]*span(limit), "probe may take the charge outside its grids", PROBE_FIX)

    def edge(c, first):
        # Walk from charge towards probe, including for a cold probe.
        # The earliest possible balance uses the largest uptake. The
        # latest uses the smallest. No interpolation across a jump.
        a, b = initial, limit
        for _ in range(48):
            t = (a+b)/2
            if t == a or t == b or abs(a-b) <= 1e-9:
                break
            low, high = demand(t)
            if (high if first else low) < c*span(t):
                a = t
            else:
                b = t
        return a if first else b

    def balance(c):
        if last[1] == 0:
            return probe, probe
        return edge(c, True), edge(c, False)

    # For each fixed realization a larger capacity takes the charge
    # farther and transfers at least as much heat. Keep each temperature
    # bracket paired with its own capacity when using the probe balance.
    a, b = balance(capacity[0])
    c, d = balance(capacity[1]) if capacity[1] != capacity[0] else (a, b)
    q = capacity[0]*span(b), min(last[1], capacity[1]*span(c))
    check(q[0] <= q[1], "inconsistent probe balance", ORDER_FIX)
    signed = q if probe >= initial else (-q[1], -q[0])
    row = dict(final_K=act._out(sorted((a, d))), heat_J=act._out(signed))
    if target is not None:
        required = tuple(v/span(target) for v in demand(target))
        status = ("short" if capacity[1] < required[0] else
                  "beyond" if capacity[0] > required[1] else "unresolved")
        row["target"] = dict(temperature_K=target, balance_capacity_J_K=act._out(required), status=status)
    return row


def phase_contact(initial_K, probe_K, probe_capacity_J_K, *, target_K=None, batch_g=None, **inputs):
    """Insulated constant-pressure contact. Equilibrium only, no contact time."""
    try:
        charge = Charge(**inputs)
        batch = charge.batch(batch_g)
        check(batch is not None, "finite contact requires a batch mass", PROBE_FIX)
        values = probe_capacity_J_K
        values = values if isinstance(values, list) else [values, values]
        check(len(values) == 2 and all(bounded(v, 1e-12, 1e12) for v in values) and values[0] <= values[1],
              "invalid probe heat capacity", PROBE_FIX)
        capacity = _bounds(values)
        initial = charge.at(initial_K)
        check(bounded(probe_K, 1e-6, 1e6), "invalid probe temperature", PROBE_FIX)
        heating = probe_K >= initial_K
        ends = [float(grid[-1] if heating else grid[0]) for grid, _, _ in charge.prepared]
        limit = (min if heating else max)(probe_K, *ends)
        if target_K is not None:
            check(bounded(target_K, 1e-6, 1e6) and min(initial_K, probe_K) < target_K < max(initial_K, probe_K)
                  and min(initial_K, limit) <= target_K <= max(initial_K, limit),
                  "choose a supported target strictly between charge and probe", PROBE_FIX)
        pure = _enthalpies(charge.prepared, inputs["phases"], initial)
        models = [k for k in ("ideal", "group") if k in initial]
        cache = {initial_K: dict.fromkeys(models, (ZERO, ZERO))}

        def sample(t):
            if t not in cache:
                state = charge.at(t)
                end = _enthalpies(charge.prepared, inputs["phases"], state)
                cache[t] = {}
                for model in models:
                    change = _heat(charge, model, [initial, state], [pure, end], batch)
                    lo, hi = _bounds(change["heat_J"])
                    if not heating:
                        lo, hi = -hi, -lo
                    check(hi >= 0, "enthalpy decreases on heating", ORDER_FIX)
                    cache[t][model] = max(ZERO, lo), hi
            return cache[t]

        for i in range(1, 8):
            sample(initial_K+(limit-initial_K)*i/8)
        results = {}
        for model in models:
            results[model] = _balance_probe(lambda t, key=model: sample(t)[key], initial_K, probe_K,
                                            capacity, limit, target_K)
        # Reject any observed contradiction, even if endpoints alone
        # are ordered. Sampling cannot certify order between trials.
        floor = dict.fromkeys(models, ZERO)
        for t in sorted(cache, reverse=not heating):
            for model, (lo, hi) in cache[t].items():
                floor[model] = max(floor[model], lo)
                check(floor[model] <= hi, "inconsistent equilibrium enthalpy order", ORDER_FIX)

        return report(initial=initial, batch_g=act._out(batch), probe_K=probe_K,
                      probe_capacity_J_K=act._out(capacity), **results,
                      basis="Insulated equilibrium at constant pressure. Positive heat enters the charge. "
                            "Constant probe heat capacity. Requires nondecreasing equilibrium enthalpy, "
                            "checked only at evaluated temperatures. Coexistence can absorb or release heat "
                            "without changing temperature. No duration, heat loss or supercooling model.")
    except DomainError:
        raise
    except (ArithmeticError, ValueError, TypeError, LookupError) as error:
        raise DomainError("unresolved finite probe balance", PROBE_FIX) from error

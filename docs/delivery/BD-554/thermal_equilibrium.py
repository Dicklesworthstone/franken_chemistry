"""Fixed-pressure phase competition from Gibbs energies, cell spectra or coupling paths."""
from bisect import bisect_left
from decimal import Decimal, localcontext
from fractions import Fraction
from functools import lru_cache
from math import gcd, inf, nextafter
from typing import NamedTuple

from regular import Phase
from thermal_estimates import R, DomainError, bounded, check, report


REPAIR = ("Calculate liquid and competing crystal Gibbs energies at the first grid temperature "
          "and their enthalpies on one common molar reference at the specified pressure.")


def identifier(value):
    return isinstance(value, str) and 0 < len(value) <= 256 and value.strip() == value


def interval(values):
    check(isinstance(values, list) and len(values) == 2
          and all(bounded(v, -1e15, 1e15) for v in values) and values[0] <= values[1],
          "expected ordered finite molar energy bounds in J/mol", REPAIR)
    return tuple(map(Fraction, values))


def monotone(samples, error, fix):
    """Intersect simultaneous bounds with nondecreasing order, including nonadjacent nodes."""
    lower, upper = map(list, zip(*(interval(v) for v in samples)))
    for i in range(1, len(lower)):
        lower[i] = max(lower[i], lower[i-1])
    for i in reversed(range(len(lower)-1)):
        upper[i] = min(upper[i], upper[i+1])
    check(all(a <= b for a, b in zip(lower, upper, strict=True)), error, fix)
    return lower, upper


def integrate(path):
    """Bound G(1) for a *linear*, fixed-support classical Hamiltonian at fixed T,p."""
    fix = ("Supply normalized G(0) and simultaneous bounds on the ensemble mean of U1-U0 "
           "at each coupling including 0 and 1, in J/mol at the first grid temperature.")
    check(isinstance(path, dict) and path.keys() == {"g0_J_mol", "lambda", "mean_delta_u_J_mol"},
          "expected linear coupling data", fix)
    nodes, means = path["lambda"], path["mean_delta_u_J_mol"]
    check(isinstance(nodes, list) and 2 <= len(nodes) <= 1024
          and all(bounded(v, 0, 1) for v in nodes) and nodes[0] == 0 and nodes[-1] == 1
          and all(a < b for a, b in zip(nodes, nodes[1:]))
          and isinstance(means, list) and len(means) == len(nodes), "invalid coupling path", fix)
    # G' = <U1-U0>, G'' = -beta Var(U1-U0) <= 0 for the full cell.
    # In reverse coupling order, the derivative must be nondecreasing.
    lo, hi = monotone(reversed(means), "coupling slope contradicts free-energy concavity", fix)
    lo.reverse()
    hi.reverse()
    lower, upper = interval(path["g0_J_mol"])
    nodes = list(map(Fraction, nodes))
    for a, b, right, left in zip(nodes[:-1], nodes[1:], lo[1:], hi[:-1], strict=True):
        lower += (b-a)*right
        upper += (b-a)*left
    return lower, upper


def phase(record, size):
    check(isinstance(record, dict) and record.keys() in ({"g_ref_J_mol", "h_J_mol"},
                                                         {"linear_coupling", "h_J_mol"})
          and isinstance(record["h_J_mol"], list) and len(record["h_J_mol"]) == size,
          "each phase needs one Gibbs reference or coupling path and enthalpy bounds at every node", REPAIR)
    lower, upper = monotone(record["h_J_mol"], "phase enthalpy bounds violate thermal stability",
                            "Check phase identity and molar references. Supply one continuous stable or metastable branch.")
    g = (integrate(record["linear_coupling"]) if "linear_coupling" in record
         else interval(record["g_ref_J_mol"]))
    return g, lower, upper


class Drive:
    """One bounding curve of (G_liquid - G_solid)/T, decreasing in T."""

    def __init__(self, grid, initial, heat):
        self.grid, self.heat = grid, heat
        self.min_heat = min(heat)
        self.loss = [-initial]
        for a, b, h in zip(grid[:-1], grid[1:], heat, strict=True):
            self.loss.append(self.loss[-1] + h*(1/a - 1/b))

    def crossing(self, shift):
        """Root after adding the mixing chemical potential divided by T."""
        i = bisect_left(self.loss, shift)
        if i == 0:
            return self.grid[0]  # below the grid, never a reportable last crossing
        check(i < len(self.grid), "liquid stability at the upper endpoint is unresolved",
              "Extend phase calculations to higher temperature or tighten energy bounds.")
        return 1/(1/self.grid[i-1] - (shift-self.loss[i-1])/self.heat[i-1])

    def at(self, t):
        i = max(0, bisect_left(self.grid, t)-1)
        return -self.loss[i] - self.heat[i]*(1/self.grid[i] - 1/t)

    def shifted(self, delta):
        return Drive(self.grid, -self.loss[0]+delta/self.grid[0], [v+delta for v in self.heat])


def outward(value, lower):
    """Round a rational endpoint outward relative to the decoded inputs."""
    result = float(value)
    if (lower and result > value) or (not lower and result < value):
        return nextafter(result, -inf if lower else inf)
    return result


AVOGADRO = 602214076000000000000000
CELL_R = Fraction("1.380649e-23")*AVOGADRO
MOLAR_CM3_PER_A3 = Fraction("1e-24")*AVOGADRO


def spectrum(states, pressure):
    """Finite-cell phase partition function. States must share a counting measure across phases."""
    fix = "Supply complete cell energy levels, volumes and degeneracies on one common reference."
    check(isinstance(states, list) and 1 <= len(states) <= 1024, "expected finite cell states", fix)
    levels = {}
    for s in states:
        check(isinstance(s, dict) and s.keys() == {"energy_eV", "volume_A3", "degeneracy"}
              and bounded(s["energy_eV"], -1e9, 1e9) and bounded(s["volume_A3"], 1e-9, 1e12)
              and isinstance(s["degeneracy"], int) and not isinstance(s["degeneracy"], bool)
              and 1 <= s["degeneracy"] <= 10**300, "invalid cell microstate", fix)
        # SI definitions. Work per mole of whole cells until the final division.
        enthalpy = (Fraction(s["energy_eV"])*Fraction("1.602176634e-19")
                    + Fraction(pressure)*Fraction(s["volume_A3"])*Fraction("1e-30"))*AVOGADRO
        # Equal E+pV need not mean equal V. Retain the first volume
        # moment of the degenerate states for the local pressure response.
        n, volume_sum = levels.get(enthalpy, (0, 0))
        levels[enthalpy] = (n+s["degeneracy"], volume_sum+s["degeneracy"]*Fraction(s["volume_A3"]))
    return sorted((h, n, v/n) for h, (n, v) in levels.items())


def common_measure(spectra):
    """Remove only a factor shared by *all* competing phase or inventory sums."""
    factor = gcd(*(n for levels in spectra.values() for _, n, _ in levels))
    return {key: [(h, n//factor, v) for h, n, v in levels] for key, levels in spectra.items()}


def log_bound(z, lower):
    if z == 1:
        return Fraction(0)
    # Bracket division and the correctly rounded Decimal logarithm separately.
    step = Decimal.next_minus if lower else Decimal.next_plus
    return Fraction(step(step(Decimal(z.numerator)/Decimal(z.denominator)).ln()))


class CellMoments(NamedTuple):
    gibbs: tuple
    enthalpy: tuple
    partition: tuple
    volume_sum: tuple
    volume_support: tuple


def cell_bounds(levels, t, count, zero):
    """Bound molar G, H and the volume numerator relative to the shifted partition sum."""
    base = levels[0][0]
    rt = CELL_R*Fraction(t)
    with localcontext() as ctx:
        # Preserve even a one-count difference between large single levels.
        ctx.prec = max(54, len(str(levels[0][1]))+24) if len(levels) == 1 else 54
        z_lo = z_hi = Fraction(levels[0][1])
        h_lo = h_hi = Fraction(0)
        v_lo = v_hi = z_lo*levels[0][2]
        for h, n, volume in levels[1:]:
            gap = h-base
            exponent = -gap/rt
            if exponent < -1000:
                # exp(-1000) < 10^-400. Keep the tail on the upper side
                # without materializing an arbitrarily large denominator.
                lo, hi = 0, Fraction(n, 10**400)
            else:
                arg = Decimal(exponent.numerator)/Decimal(exponent.denominator)
                lo = n*Fraction(arg.next_minus().exp().next_minus())
                hi = n*Fraction(arg.next_plus().exp().next_plus())
            z_lo += lo
            z_hi += hi
            h_lo += gap*lo
            h_hi += gap*hi
            v_lo += volume*lo
            v_hi += volume*hi
        offset = base-zero
        scale = MOLAR_CM3_PER_A3/count
        volumes = [v for _, _, v in levels]
        return CellMoments(
            ((offset-rt*log_bound(z_hi, False))/count, (offset-rt*log_bound(z_lo, True))/count),
            ((offset+h_lo/z_hi)/count, (offset+h_hi/z_lo)/count),
            (z_lo, z_hi), (v_lo*scale, v_hi*scale), (min(volumes)*scale, max(volumes)*scale))


def cell_phase(levels, count, zero):
    """Share phase evaluations between crystals and the two sides of each bound."""
    if len(levels) == 1:
        state = cell_bounds(levels, 1, count, zero)
        h = state.enthalpy[0]
        return lambda t: state._replace(gibbs=tuple(h+t*(v-h) for v in state.gibbs))

    @lru_cache(maxsize=256)
    def evaluate(t):
        return cell_bounds(levels, t, count, zero)
    return evaluate


def fusion_heat(liquid, solid, a, b):
    # H is nondecreasing within each restricted ensemble. The *difference*
    # need not be monotone, even if both endpoint differences are positive.
    return (liquid(a).enthalpy[0]-solid(b).enthalpy[1],
            liquid(b).enthalpy[1]-solid(a).enthalpy[0])


def volume_bounds(phase, a, b):
    # Each weight exp(-(H-Hmin)/RT) is nondecreasing. Bound numerator
    # and denominator separately because their ratio can turn inside.
    cold, hot = phase(a), phase(b)
    v_min, v_max = cold.volume_support
    return (max(v_min, cold.volume_sum[0]/hot.partition[1]), min(v_max, hot.volume_sum[1]/cold.partition[0]))


def heat_floor(grid, liquid, solid):
    pending = list(zip(grid[:-1], grid[1:], strict=True))
    floors = []
    subdivisions = 0
    while pending:
        a, b = pending.pop()
        least, most = fusion_heat(liquid, solid, a, b)
        if least > 0:
            floors.append(least)
            continue
        check(most > 0 and subdivisions < 1024
              and all(fusion_heat(liquid, solid, t, t)[0] > 0 for t in (a, b)),
              "ordinary positive fusion enthalpy is unresolved",
              "Narrow the temperature range or investigate reentrant transitions.")
        mid = (a+b)/2
        pending.extend(((a, mid), (mid, b)))
        subdivisions += 1
    return min(floors)


def shared_ladder(liquid, solid, count):
    """Recognize the same excitation spectrum up to a fixed energy and multiplicity factor."""
    if len(liquid) != len(solid):
        return None
    gap = liquid[0][0]-solid[0][0]
    ratio = Fraction(liquid[0][1], solid[0][1])
    for (hl, nl, _), (hs, ns, _) in zip(liquid, solid, strict=True):
        if hl-hs != gap or nl*ratio.denominator != ns*ratio.numerator:
            return None
    # At this pressure Z_l/Z_s = ratio * exp(-gap/RT). The shared factor
    # cancels before any independent temperature or state-sum bounds.
    with localcontext() as ctx:
        ctx.prec = max(54, len(str(ratio.denominator))+24, len(str(ratio.numerator))+24)
        entropy = tuple(CELL_R*log_bound(ratio, side)/count for side in (False, True))
    return gap/count, entropy


class CellDrive:
    """Evaluate (G_liquid - G_solid)/T from both partition sums at the requested T."""

    def __init__(self, grid, liquid, solid, side, floor, delta=0, entropy=None):
        self.grid, self.liquid, self.solid = grid, liquid, solid
        self.side, self.min_heat, self.delta = side, floor, delta
        self.entropy = entropy  # With a common ladder, min_heat is the exact fusion enthalpy.

    def at(self, t):
        if self.entropy is not None:
            return self.min_heat/t-self.entropy
        return (self.liquid(t).gibbs[self.side]-self.solid(t).gibbs[1-self.side]+self.delta)/t

    def shifted(self, delta):
        return CellDrive(self.grid, self.liquid, self.solid, self.side, self.min_heat+delta,
                         self.delta+delta, self.entropy)

    def crossing(self, shift):
        a, b = self.grid[0], self.grid[-1]
        start = self.at(a)+shift
        if start <= 0:
            return a
        check(self.at(b)+shift <= 0, "liquid stability at the upper endpoint is unresolved",
              "Extend phase calculations to higher temperature or tighten energy bounds.")
        if self.entropy is not None:
            return self.min_heat/(self.entropy-shift)
        low, high = fusion_heat(self.liquid, self.solid, a, b)
        if low == high:  # constant enthalpy, affine drive in 1/T
            return 1/(1/a-start/(low+self.delta))
        # The heat bound certifies monotonicity of the physical drive. A
        # lower curve may keep only a positive witness, an upper only a
        # nonpositive one. Never report a midpoint as the crossing.
        for _ in range(104):
            mid = (a+b)/2
            if self.at(mid)+shift > 0:
                a = mid
            else:
                b = mid
        return b if self.side else a


def prepare(smiles, pressure_Pa, grid_K, liquid, crystals, *, keep_forms=False, **extra):
    """Gibbs–Helmholtz bounds over the named condensed phases of one substance."""
    check(identifier(smiles) and bounded(pressure_Pa, 1e-9, 1e12), "invalid substance or fixed pressure", REPAIR)
    check(isinstance(grid_K, list) and 2 <= len(grid_K) <= 256
          and all(bounded(t, 1e-6, 1e6) for t in grid_K)
          and all(a < b for a, b in zip(grid_K, grid_K[1:])), "expected an increasing kelvin grid", REPAIR)
    check(isinstance(crystals, dict) and 1 <= len(crystals) <= 32
          and all(identifier(name) for name in crystals), "identify each competing solid form", REPAIR)
    grid = list(map(Fraction, grid_K))
    drives = {}
    if extra:
        count = extra.get("molecules_per_cell")
        check(extra.keys() == {"molecules_per_cell"} and isinstance(count, int) and not isinstance(count, bool)
              and 1 <= count <= 10**6 and isinstance(liquid, list) and liquid and isinstance(liquid[0], dict),
              "expected the same positive molecular count and full cell spectra for every phase", REPAIR)
        spectra = common_measure({k: spectrum(v, pressure_Pa) for k, v in [(None, liquid), *crystals.items()]})
        liquid_levels = spectra.pop(None)
        zero = liquid_levels[0][0]
        fluid = cell_phase(liquid_levels, count, zero)
        for name, levels in spectra.items():
            solid = cell_phase(levels, count, zero)
            shared = shared_ladder(liquid_levels, levels, count)
            if shared is None:
                floor, entropy = heat_floor(grid, fluid, solid), (None, None)
            else:
                floor, entropy = shared
                check(floor > 0, "ordinary positive fusion enthalpy is unresolved",
                      "Check the energy offset between the two phase spectra.")
            drives[name] = tuple(CellDrive(grid, fluid, solid, side, floor, entropy=entropy[side])
                                 for side in (0, 1))
        return grid, drives, dict(smiles=smiles, pressure_Pa=pressure_Pa, **extra,
                                  inputs="finite isothermal-isobaric cell spectra, bulk convergence untested")
    g, lo, hi = phase(liquid, len(grid))
    solids = {name: phase(record, len(grid)) for name, record in crystals.items()}
    for name, (solid_g, s_lo, s_hi) in solids.items():
        # Inside [i,i+1], H_liq >= its left lower bound and H_s <= its right upper bound.
        least = [a-b for a, b in zip(lo[:-1], s_hi[1:], strict=True)]
        most = [a-b for a, b in zip(hi[1:], s_lo[:-1], strict=True)]
        check(min(least) > 0, "ordinary positive fusion enthalpy is unresolved",
              "Refine the temperature grid and phase energies or investigate reentrant transitions.")
        # A solid with strictly higher initial G and no higher H throughout
        # than another form stays dominated. The liquid term cancels.
        # A dominated pure form can still coexist in a *shared* lattice.
        if not keep_forms and any(solid_g[0] > other[1] and all(a <= b for a, b in zip(
                s_hi[1:], h_min[:-1], strict=True)) for other, h_min, _ in solids.values()):
            continue
        drives[name] = (Drive(grid, (g[0]-solid_g[1])/grid[0], most),
                        Drive(grid, (g[1]-solid_g[0])/grid[0], least))
    integrated = {}
    for name, record in [(None, liquid), *crystals.items()]:
        if "linear_coupling" in record:
            low, high = g if name is None else solids[name][0]
            integrated[name] = [outward(low, True), outward(high, False)]
    origin = "linear coupling and molar phase functions" if integrated else "supplied molar phase functions"
    provenance = dict(smiles=smiles, pressure_Pa=pressure_Pa, inputs=origin)
    if integrated:
        provenance["integrated_g_ref_J_mol"] = [dict(crystal=k, interval=v) for k, v in integrated.items()]
    return grid, drives, provenance


def last_crossing(roots, start):
    # The stable solid has the lowest chemical potential, hence the largest
    # liquid-minus-solid difference. A metastable crossing cannot melt it.
    lower = max(a for a, _ in roots.values())
    upper = max(b for _, b in roots.values())
    check(lower > start, "solid stability at the lower endpoint is unresolved",
          "Extend phase calculations to lower temperature or tighten energy bounds.")
    return ([outward(lower, True), outward(upper, False)],
            sorted(name for name, (_, last) in roots.items() if last >= lower))


def check_liquidus(upper, minimum_K):
    """Compare the unrounded bounds, including when both render as the same float."""
    check(minimum_K is None or upper >= minimum_K,
          "melting result lies below the pure-crystal equilibrium constraint",
          "Check crystal identity, pressure and equilibrium. Recalculate liquid and solid free energies.")


def pure_result(grid, drives, provenance, *, minimum_K=None):
    roots = {s: (a.crossing(0), b.crossing(0)) for s, (a, b) in drives.items()}
    bounds, candidates = last_crossing(roots, grid[0])
    check_liquidus(max(b for _, b in roots.values()), minimum_K)
    method = "fixed-pressure Gibbs–Helmholtz bounds"
    if "molecules_per_cell" in provenance:
        method = "fixed-pressure finite-cell partition sums"
        first = max(a for a, _ in roots.values())
        heats, responses = [], []
        for name in candidates:
            d = drives[name][0]
            last = roots[name][1]
            if d.entropy is not None:
                heat = d.min_heat, d.min_heat
            else:
                low, high = fusion_heat(d.liquid, d.solid, first, last)
                heat = max(low, d.min_heat), high
            heats.append(heat)
            # The fixed-pressure factorization need not survive a change of
            # pressure. Keep all original volume moments, even for a shared ladder.
            vl = volume_bounds(d.liquid, first, last)
            vs = volume_bounds(d.solid, first, last)
            dv = vl[0]-vs[1], vl[1]-vs[0]
            # At a simple crossing, dT/dP = T ΔV/ΔH. One MPa cm³ is
            # one joule. At a tie these are separate branch derivatives.
            slopes = [t*v/h for t in (first, last) for v in dv for h in heat]
            responses.append(dict(crystal=name,
                                  fusion_enthalpy_interval_J_mol=[outward(heat[0], True), outward(heat[1], False)],
                                  fusion_volume_interval_cm3_mol=[outward(dv[0], True), outward(dv[1], False)],
                                  d_tm_d_p_interval_K_MPa=[outward(min(slopes), True), outward(max(slopes), False)]))
        heat = [outward(min(a for a, _ in heats), True), outward(max(b for _, b in heats), False)]
        provenance = dict(provenance, fusion_enthalpy_interval_J_mol=heat, pressure_response=responses,
                          pressure_basis="Local branch derivatives for fixed cell states. "
                                         "No bulk convergence, pressure extrapolation or unique slope at ties assumed.")
    return report(**provenance, tm_interval_K=bounds, possible_last_solids=candidates, method=method,
                  basis="Conditional on complete condensed phases, common reference, Cp >= 0 and positive fusion heat.")


def fusion(smiles, pressure_Pa, grid_K, liquid, crystals, *, minimum_K=None, **extra):
    return pure_result(*prepare(smiles, pressure_Pa, grid_K, liquid, crystals, **extra), minimum_K=minimum_K)


def gas_constant(prepared):
    # Keep the historical molar calculation on its decoded constant. A
    # binary calculation involving spectra must use the same R as E+pV.
    return CELL_R if any("molecules_per_cell" in p for _, _, p in prepared) else Fraction(R)


def mixing_shift(x, complement, gas=Fraction(R)):
    """Enclose R ln(x) or R ln(1-x), preserving even a very dilute solute."""
    with localcontext() as ctx:
        if isinstance(x, Fraction):
            ctx.prec = 48
            value = 1-x if complement else x
            if not value:
                return None
            return gas*log_bound(value, True), gas*log_bound(value, False)
        ctx.prec = 1100  # exact subtraction for any decoded binary64 mole fraction
        fraction = 1-Decimal(x) if complement else Decimal(x)
        if fraction == 0:
            return None
        if fraction == 1:
            return 0, 0
        ctx.prec = 48
        value = fraction.ln()
        return gas*Fraction(value.next_minus()), gas*Fraction(value.next_plus())


def liquidus(prepared, x):
    roots = {}
    gas = gas_constant(prepared)
    for i, (_, drives, provenance) in enumerate(prepared):
        shift = mixing_shift(x, i, gas)
        if shift is not None:
            for name, (a, b) in drives.items():
                roots[provenance["smiles"], name] = a.crossing(shift[0]), b.crossing(shift[1])
    bounds, possible = last_crossing(roots, prepared[0][0][0])
    return dict(x_first=x, liquidus_interval_K=bounds,
                possible_last_solids=[dict(smiles=k, crystal=s) for k, s in possible])


def phase_activity(smiles, phase_data, temperatures_K):
    """Liquid activity required for a pure crystal to coexist at a given temperature."""
    check(valid_phase_data(phase_data), "expected only phase data", REPAIR)
    grid, drives, provenance = prepare(smiles, **phase_data)
    check(isinstance(temperatures_K, list) and 1 <= len(temperatures_K) <= 1024
          and all(bounded(t, grid[0], grid[-1]) for t in temperatures_K),
          "temperatures must lie on or inside the calculated interval", REPAIR)
    rows = []
    gas = CELL_R if "molecules_per_cell" in provenance else Fraction(R)
    for temp in temperatures_K:
        t = Fraction(temp)
        values = {name: (a.at(t), b.at(t)) for name, (a, b) in drives.items()}
        minimum = max(a for a, _ in values.values())
        maximum = max(b for _, b in values.values())
        # Positive ln(a) is diagnostic. Clamping to the pure liquid would
        # hide a temperature incompatible with stable equilibrium.
        low, high = -maximum/gas, -minimum/gas
        rows.append(dict(T_K=temp, ln_activity_interval=[outward(low, True), outward(high, False)],
                         above_pure_liquid=low > 0,
                         possible_solids=sorted(s for s, (_, b) in values.items() if b >= minimum)))
    return report(**provenance, points=rows,
                  basis="Activity relative to pure liquid at the same temperature and pressure. "
                        "A positive lower log activity excludes stable equilibrium with that pure crystal. "
                        "No mole fraction or assay inferred.")


def eutectic(prepared, liquid=(0, 0)):
    """Lowest temperature at which any composition can remain liquid."""
    grid = prepared[0][0]
    gas = gas_constant(prepared)

    def drive(i, t, side):
        return max(d[side].at(t) for d in prepared[i][1].values()) / gas

    def saturation(d):
        if d <= 0:
            return Decimal(1)  # saturated even as a pure liquid
        return (Decimal(-d.numerator)/Decimal(d.denominator)).exp()

    def bracket(side):
        def liquid_possible(t):
            if liquid[side]:
                # The liquid free energy relative to the two stable pure
                # solids has its minimum where both chemical potentials
                # have the same offset from their respective solids.
                a, b = drive(0, t, side), drive(1, t, side)
                chi = float(liquid[side]/(gas*t))
                intercept = Phase(1, chi).support(-float(abs(a-b)))[0]
                return min(a, b) <= -intercept
            return saturation(drive(0, t, side)) + saturation(drive(1, t, side)) >= 1

        a, b = grid[0], grid[-1]
        check(not liquid_possible(a), "eutectic may fall below the temperature grid",
              "Extend the phase calculations to lower temperatures or tighten the Gibbs bounds.")
        # Pure fusion has already been bracketed for both compounds.
        for _ in range(72):
            mid = (a+b)/2
            if liquid_possible(mid):
                b = mid
            else:
                a = mid
        return a, b

    with localcontext() as ctx:
        ctx.prec = 48
        low, _ = bracket(0)
        _, high = bracket(1)
        if any(liquid):
            # At coexistence logit(x) + chi*(1-2*x) = D_B - D_A.
            tilt_low = drive(1, high, 0) - drive(0, low, 1)
            tilt_high = drive(1, low, 1) - drive(0, high, 0)
            chis = [w/(gas*t) for w in liquid for t in (low, high)]
            xs, = contact_ranges(float(tilt_low), float(tilt_high), float(min(chis)), float(max(chis)))
            return dict(temperature_interval_K=[outward(low, True), outward(high, False)],
                        x_first_interval=xs)
        # Saturation increases with T and decreases with the pure-phase drive.
        x_min = saturation(drive(0, low, 1))
        x_max = saturation(drive(0, high, 0))
        return dict(temperature_interval_K=[outward(low, True), outward(high, False)],
                    x_first_interval=[outward(x_min, True), outward(x_max, False)])


def contact_ranges(tilt_low, tilt_high, chi_low, chi_high):
    """Enclose stable end-member fractions. Keep disconnected wells separate."""
    # Minimize g_mix(y)/RT - tilt*y. The selected fraction increases with
    # tilt and moves away from 1/2 with increasing repulsion at fixed tilt.
    intervals = []
    if tilt_low <= 0:
        left = Phase(1, chi_high).support(tilt_low)[1]
        right = Phase(1, chi_low).support(min(0, tilt_high))[1]
        # Numerically indistinguishable roots can round in either order.
        intervals.append(sorted((left, right)))
    if tilt_high >= 0:
        left = Phase(1, chi_low).support(max(0, tilt_low))[2]
        right = Phase(1, chi_high).support(tilt_high)[2]
        left, right = sorted((left, right))
        if intervals and left <= intervals[0][1]:
            intervals[0][1] = max(intervals[0][1], right)
        else:
            intervals.append([left, right])
    return intervals


def mixed_liquidus(prepared, x, interactions):
    """First stable substitutional crystal at fixed liquid composition."""
    (grid, first, _), (_, second, _) = prepared
    if x in (0, 1):
        state = prepared[1-int(x)]
        result = pure_result(*state)
        names = result["possible_last_solids"]
        return dict(x_first=x, liquidus_interval_K=result["tm_interval_K"], possible_lattices=names,
                    solid_compositions=[dict(lattice=k, x_first_intervals=[[x, x]]) for k in names])
    gas = gas_constant(prepared)
    shifts = [mixing_shift(x, i, gas) for i in range(2)]

    def drive(i, name, side, t):
        return ((first, second)[i][name][side].at(t)+shifts[i][side])/gas

    def crossing(name, side):
        # A larger mixing penalty lowers the crossing. At zero penalty,
        # retain the direct sum of Boltzmann factors for the ideal solid.
        omega = interactions[name][1-side]

        def unstable(t):
            if omega:
                a, b = drive(0, name, side, t), drive(1, name, side, t)
                # Subtract the larger endpoint first. This leaves a
                # nonpositive tilt and avoids loss of small differences.
                chi = float(omega/(gas*t))
                intercept = Phase(1, chi).support(-float(abs(a-b)))[0]
                return max(a, b) >= intercept
            total = Decimal(0)
            for i in (0, 1):
                d = drive(i, name, side, t)
                if d >= 0:
                    return True
                total += (Decimal(d.numerator)/Decimal(d.denominator)).exp()
            return total >= 1

        lo, hi = grid[0], grid[-1]
        check(not unstable(hi), "mixed crystal persists at the upper endpoint",
              "Calculate all phase functions to higher temperature or tighten the energy bounds.")
        if not unstable(lo):
            return lo
        for _ in range(72):
            mid = (lo+hi)/2
            if unstable(mid):
                lo = mid
            else:
                hi = mid
        return hi if side else lo

    with localcontext() as ctx:
        ctx.prec = 48
        roots = {s: (crossing(s, 0), crossing(s, 1)) for s in first}
    interval_K, possible = last_crossing(roots, grid[0])
    compositions = []
    start = max(a for a, _ in roots.values())
    for name in possible:
        stop = roots[name][1]
        # For a candidate to be last its crossing must lie in [start, stop].
        # Each individual drive decreases in T. The difference need not.
        low = drive(0, name, 0, stop) - drive(1, name, 1, start)
        high = drive(0, name, 1, start) - drive(1, name, 0, stop)
        w_min, w_max = interactions[name]
        ranges = contact_ranges(float(low), float(high), float(w_min/(gas*stop)), float(w_max/(gas*start)))
        compositions.append(dict(lattice=name, x_first_intervals=ranges))
    return dict(x_first=x, liquidus_interval_K=interval_K, possible_lattices=possible,
                solid_compositions=compositions)


def interaction_bounds(prepared, supplied):
    """Require monotonicity of the support gap in reciprocal temperature."""
    first, second = (p[1] for p in prepared)
    fix = ("Give each common lattice a nonnegative [low, high] mixing energy coefficient in J/mol. "
           "Use independent solid free energies at known composition.")
    check(isinstance(supplied, dict) and supplied.keys() == first.keys(), "missing or extra lattice interaction", fix)
    bounds = {}
    for name, values in supplied.items():
        check(isinstance(values, list) and len(values) == 2 and all(bounded(v, 0, 1e15) for v in values)
              and values[0] <= values[1], "invalid solid interaction bounds", fix)
        lo, hi = map(Fraction, values)
        # At fixed y the derivative is y*dH_A + (1-y)*dH_B - omega*y*(1-y).
        h_min = min(first[name][1].min_heat, second[name][1].min_heat)
        check(hi < 4*h_min, "a single last-crystal crossing is unresolved",
              "Refine enthalpy and interaction bounds or investigate reentrant phase transitions.")
        bounds[name] = lo, hi
    return bounds


def liquid_bounds(prepared, supplied, interactions):
    if supplied is None:
        return (0, 0)
    low, high = interval(supplied)
    check(high < 2*gas_constant(prepared)*prepared[0][0][0], "liquid convexity unresolved",
          "Use a single-phase range or calculate the liquid miscibility gap.")
    for _, forms, _ in prepared:
        for name, (_, upper) in forms.items():
            penalty = interactions[name][1]/4 if interactions else 0
            check(upper.min_heat+min(0, low) > penalty, "mixing may reverse the fusion heat",
                  "Refine enthalpy and mixing bounds or investigate reentrant phase transitions.")
    return low, high


def at_composition(prepared, x, liquid):
    """At fixed x, add partial excess enthalpies to both G and H of the liquid."""
    if not any(liquid) or x in (0, 1):
        return prepared
    adjusted = []
    for (grid, forms, origin), other in zip(prepared, (1-Fraction(x), Fraction(x)), strict=True):
        shifts = [w*other**2 for w in liquid]
        adjusted_forms = {}
        for name, curves in forms.items():
            adjusted_forms[name] = tuple(d.shifted(delta) for d, delta in zip(curves, shifts, strict=True))
        adjusted.append((grid, adjusted_forms, origin))
    return adjusted


def prepare_binary(pair, phases, solid_model, solid_interaction_J_mol, liquid_interaction_J_mol):
    """Use the same phases and stability conditions for temperature and composition searches."""
    check(isinstance(pair, list) and len(pair) == 2 and all(identifier(k) for k in pair)
          and pair[0] != pair[1] and isinstance(phases, dict) and phases.keys() == set(pair),
          "expected two distinct species and phase data keyed by those species", REPAIR)
    check(solid_model in ("separate", "shared_lattices", "regular_lattices"), "unknown solid model",
          "Choose separate, shared_lattices or regular_lattices.")
    regular = solid_model == "regular_lattices"
    check(regular == (solid_interaction_J_mol is not None), "interaction inputs and solid model disagree",
          "Supply solid_interaction_J_mol only with regular_lattices.")
    shared = solid_model != "separate"
    prepared = []
    for k in pair:
        check(valid_phase_data(phases[k]), "expected only phase data for each component", REPAIR)
        prepared.append(prepare(k, keep_forms=shared, **phases[k]))
    (a, _, first), (b, _, second) = prepared
    check(first["pressure_Pa"] == second["pressure_Pa"] and (a[0], a[-1]) == (b[0], b[-1]),
          "phase pressures or temperature limits disagree",
          "Use one pressure and the same lower and upper calculation temperatures for both species.")
    pure = [pure_result(*state) for state in prepared]
    interactions = {}
    if shared:
        check(prepared[0][1].keys() == prepared[1][1].keys(), "different lattice sets",
              "Supply both end members for each common lattice or choose separate solids.")
        interactions = (interaction_bounds(prepared, solid_interaction_J_mol) if regular
                        else {name: (0, 0) for name in prepared[0][1]})
    liquid = liquid_bounds(prepared, liquid_interaction_J_mol, interactions)
    return prepared, interactions, liquid, pure


def binary_point(prepared, interactions, liquid, x):
    state = at_composition(prepared, x, liquid)
    return mixed_liquidus(state, x, interactions) if interactions else liquidus(state, x)


def phase_curve(pair, phases, target_x, *, solid_model="separate", solid_interaction_J_mol=None,
                liquid_interaction_J_mol=None):
    """Direct phase competition in a convex binary liquid."""
    check(isinstance(target_x, list) and 1 <= len(target_x) <= 1024
          and all(bounded(x, 0, 1) for x in target_x), "invalid first-component mole fractions")
    prepared, interactions, liquid, pure = prepare_binary(
        pair, phases, solid_model, solid_interaction_J_mol, liquid_interaction_J_mol)
    first = prepared[0][2]
    extra = {"liquid_interaction_J_mol": liquid_interaction_J_mol} if any(liquid) else {}
    description = "Convex regular liquid" if any(liquid) else "Ideal homogeneous liquid"
    try:
        if not interactions:
            boundary = eutectic(prepared, liquid)
        points = [binary_point(prepared, interactions, liquid, x) for x in target_x]
        if not interactions:
            return report(pair=pair, pressure_Pa=first["pressure_Pa"], pure=pure,
                          eutectic=boundary, points=points, **extra,
                          basis=f"{description}, separate pure crystals, no compounds or solid solutions. "
                                "Conditional phase bounds exclude model, sampling and finite-size error.")
        return report(pair=pair, pressure_Pa=first["pressure_Pa"], pure=pure, solid_model=solid_model,
                      points=points, solid_interaction_J_mol=solid_interaction_J_mol, **extra,
                      basis=f"{description} and substitutional solids on each assumed common lattice. "
                            "Intervals describe possible first crystal compositions, not proportions. "
                            "No concentration-dependent excess terms beyond the supplied regular interaction.")
    except ImportError as error:
        raise DomainError("missing support solver", "Install SciPy for regular solutions.") from error


def valid_phase_data(data):
    required = {"pressure_Pa", "grid_K", "liquid", "crystals"}
    return isinstance(data, dict) and required <= data.keys() <= required | {"molecules_per_cell"}


def activity_contrast(temperatures, fractions):
    """Strongest two-row lower bound on gamma(warm)/gamma(cold)."""
    # Along pure-crystal saturation d ln(a)/dT = H_fus/(RT²) > 0.
    # For each warm row, among strictly colder rows only the largest
    # lower mole fraction can maximize x(cold)/x(warm).
    order = sorted(range(len(temperatures)), key=lambda i: temperatures[i][1])
    cursor, cold, best = 0, None, None
    for warm in sorted(order, key=lambda i: temperatures[i][0]):
        while cursor < len(order) and temperatures[order[cursor]][1] < temperatures[warm][0]:
            i = order[cursor]
            if cold is None or fractions[i][0] > fractions[cold][0]:
                cold = i
            cursor += 1
        if cold is not None and fractions[cold][0] >= fractions[warm][1]:
            ratio = fractions[cold][0]/fractions[warm][1]
            if best is None or ratio > best[0]:
                best = ratio, cold, warm
    if best is None:
        return None
    ratio, cold, warm = best
    # The ratio itself can overflow for trace components.
    with localcontext() as ctx:
        ctx.prec = 48
        quotient = Decimal(ratio.numerator)/Decimal(ratio.denominator)
        log_bound = max(0, quotient.next_minus().ln().next_minus())
    return dict(colder_index=cold, warmer_index=warm,
                temperature_gap_K=outward(temperatures[warm][0]-temperatures[cold][1], True),
                ln_gamma_warm_over_cold_lower=outward(log_bound, True))


def liquidus_constraint(smiles, pressure_Pa, observations):
    return liquidus_bound(smiles, pressure_Pa, observations)[0]


def liquidus_bound(smiles, pressure_Pa, observations):
    """Necessary lower limit for ordinary fusion. A mixed crystal supplies no such bound."""
    fix = "Supply equilibrium temperatures and uncertainties for the specified pure crystal in liquid at one pressure."
    check(identifier(smiles) and bounded(pressure_Pa, 1e-9, 1e12)
          and isinstance(observations, list) and 1 <= len(observations) <= 4096,
          "expected pure-crystal liquidus observations", fix)
    include_x = any(isinstance(row, dict) and "x_interval" in row for row in observations)
    fields = {"pure_crystal", "pressure_Pa", "T_K", "uncertainty_K"}
    if include_x:
        fields.add("x_interval")
        fix += " Include the named species' liquid mole fraction interval on every row."
    bounds, fractions = [], []
    for row in observations:
        check(isinstance(row, dict) and row.keys() == fields
              and row["pure_crystal"] == smiles and bounded(row["pressure_Pa"], 1e-9, 1e12)
              and row["pressure_Pa"] == pressure_Pa and bounded(row["T_K"], 1e-6, 1e6)
              and bounded(row["uncertainty_K"], 0, row["T_K"]) and row["uncertainty_K"] < row["T_K"],
              "incompatible phase, pressure or uncertainty", fix)
        t, u = Fraction(row["T_K"]), Fraction(row["uncertainty_K"])
        bounds.append((t-u, t+u))
        if include_x:
            xs = row["x_interval"]
            check(isinstance(xs, list) and len(xs) == 2 and all(bounded(v, 0, 1) for v in xs)
                  and xs[0] <= xs[1] and xs[1] > 0, "invalid liquid mole fraction bounds", fix)
            fractions.append(tuple(map(Fraction, xs)))
    extra = {}
    if include_x:
        extra["ideality_conflict"] = activity_contrast(bounds, fractions)
        extra["activity_basis"] = ("Positive fusion enthalpy throughout, stable pure crystals at one pressure. "
                                   "Indices start at zero. A witness excludes ideal liquid under these conditions. "
                                   "Absence of a witness cannot establish ideality.")
    floor = max(a for a, _ in bounds)
    result = report(smiles=smiles, pressure_Pa=pressure_Pa, rows=len(bounds),
                    nominal_floor_K=max(row["T_K"] for row in observations),
                    conditional_floor_K=outward(floor, True), **extra,
                    basis="Necessary if the named pure crystal is at stable equilibrium and all stated limits hold. "
                          "No simultaneous confidence or upper limit inferred.")
    return result, floor

"""Fixed-pressure liquid windows and two-cell controls. Equilibrium only."""
from fractions import Fraction
from math import fsum, log, log1p, sqrt, ulp

import thermal_equilibrium as eq
import thermal_history as history
from thermal_estimates import DomainError, R, bounded, check, report


class Isotherm:
    """Worst liquid tangent excess over every allowed solid, in units of RT."""

    def __init__(self, system, temperature, side):
        prepared, interactions, liquid, _ = system
        grid = prepared[0][0]
        check(bounded(temperature, grid[0], grid[-1]), "temperature outside phase data", eq.REPAIR)
        t = Fraction(temperature)
        gas = eq.gas_constant(prepared)
        rt = gas*t
        self.chi = float(liquid[side]/rt)
        self.drives = [{name: float(curves[side].at(t)/gas) for name, curves in forms.items()}
                       for _, forms, _ in prepared]
        # Larger liquid and smaller solid interactions favor precipitation
        # for every possible contact, including an off-composition crystal.
        self.solids = {name: eq.Phase(1, float(bounds[1-side]/rt)) for name, bounds in interactions.items()}
        self.pad = max(1e-10, 64*ulp(max(abs(v) for v in (
            self.chi, *(p.omega for p in self.solids.values()), *(v for d in self.drives for v in d.values())))))

    def excess(self, x):
        first, second = self.drives
        if x == 0:
            return max(second.values())
        if x == 1:
            return max(first.values())
        a = log(x)+self.chi*(1-x)**2
        b = log1p(-x)+self.chi*x*x
        if not self.solids:
            return max(max(first.values())+a, max(second.values())+b)
        values = []
        for name, phase in self.solids.items():
            da, db = first[name]+a, second[name]+b
            intercept = phase.support(-abs(da-db))[0]
            values.append(max(da, db)-intercept)
        return max(values)

    def worst(self, lo, hi):
        """Maximize over the whole path without a composition grid."""
        worst = max((self.excess(x), x) for x in (lo, hi))
        # At crystal composition y, the tangent to convex liquid g at x
        # is highest at x = clamp(y, lo, hi). Endpoints cover exterior y.
        # For y inside the segment the ideal entropy cancels at x=y.
        # The remaining quadratic can have an interior maximum only if
        # the liquid repels more strongly than the solid.
        for name, phase in self.solids.items():
            diff = self.chi-phase.omega
            if diff > 0:
                a, b = [d[name] for d in self.drives]
                y = .5+.5*(a-b)/diff
                if lo < y < hi:
                    gap = fsum((a*y, b*(1-y), diff*y*(1-y)))
                    worst = max(worst, (gap, y))
        return worst

    def component(self, anchor, *, conservative):
        """Connected liquid interval around anchor. Preserve any internal exclusion."""
        cutoff = -self.pad if conservative else self.pad
        if self.excess(anchor) >= cutoff:
            return None

        def edge(end):
            def acceptable(x):
                return self.worst(min(x, anchor), max(x, anchor))[0] < cutoff

            if acceptable(end):
                return end
            inside, outside = anchor, end
            for _ in range(56):
                mid = (inside+outside)/2
                if mid == inside or mid == outside:
                    break
                if acceptable(mid):
                    inside = mid
                else:
                    outside = mid
            return inside if conservative else outside

        return [edge(0.), edge(1.)]

    def blocking_lattice(self):
        """A solid below the liquid even at equal composition excludes every blend."""
        for name, phase in self.solids.items():
            a, b = [d[name] for d in self.drives]
            diff = self.chi-phase.omega
            minimum = min(a, b)
            if diff < 0:
                x = .5+.5*(a-b)/diff
                if 0 < x < 1:
                    minimum = min(minimum, fsum((a*x, b*(1-x), diff*x*(1-x))))
            if minimum > self.pad:
                return dict(lattice=name, minimum_excess_over_RT=minimum)
        return None

    def necessary_interactions(self, temperature):
        """Lower limits for any composition to clear when both pure end members prefer solid."""
        limits = {}
        for name in self.solids:
            a, b = [d[name] for d in self.drives]
            if min(a, b) > self.pad:
                # Minimize a/(1-x) + b/x at equal liquid and solid composition.
                # A distinct solid composition can make this necessary test insufficient.
                limits[name] = dict(minimum_solid_J_mol=R*temperature*(self.chi+(sqrt(a)+sqrt(b))**2),
                                    minimizing_x=sqrt(b)/(sqrt(a)+sqrt(b)))
        return limits


def window(system, cold, warm, anchor):
    favorable = Isotherm(system, warm, 0)
    lower = favorable.component(anchor, conservative=False)
    upper = Isotherm(system, cold, 1).component(anchor, conservative=True)
    check(upper is None or (lower is not None and lower[0] <= upper[0] <= anchor <= upper[1] <= lower[1]),
          "inconsistent liquid window bounds", eq.REPAIR)
    return dict(conservative_x=upper, optimistic_x=lower, blocking_lattice=favorable.blocking_lattice(),
                necessary_interactions=favorable.necessary_interactions(warm))


def phase_window(pair, phases, temperature_K, x_first, *, solid_model="separate",
                 solid_interaction_J_mol=None, liquid_interaction_J_mol=None):
    """Locate one connected liquid interval at fixed temperature and pressure."""
    check(bounded(x_first, 0, 1) and 0 < x_first < 1, "expected an interior first mole fraction")
    system = eq.prepare_binary(pair, phases, solid_model, solid_interaction_J_mol, liquid_interaction_J_mol)
    try:
        limits = window(system, temperature_K, temperature_K, x_first)
    except ImportError as error:
        raise DomainError("missing support solver", "Install SciPy for regular solutions.") from error
    return report(pair=pair, pressure_Pa=phases[pair[0]]["pressure_Pa"], temperature_K=temperature_K,
                  x_first=x_first, **limits,
                  basis="Open mole fraction intervals connected to the specified composition. "
                        "Null means no connected interval at that bound. Other liquid regions can exist. "
                        "Assumes a convex homogeneous liquid and the supplied competing crystals.")


def classify(optimistic, conservative):
    return "meets" if conservative else "unresolved" if optimistic else "misses"


def phase_witness(pair, phases, molar_masses_g_mol, grams, *, hot_K, read_K, guard_K, separation_K,
                  hot_s, exchange_g_s, source, delay_s=0, solid_model="separate", solid_interaction_J_mol=None,
                  liquid_interaction_J_mol=None, recovery=None):
    """Screen an intact pair, a directly pooled control and partial exchange on the same phase system."""
    system = eq.prepare_binary(pair, phases, solid_model, solid_interaction_J_mol, liquid_interaction_J_mol)
    check(isinstance(molar_masses_g_mol, dict) and molar_masses_g_mol.keys() == set(pair)
          and all(bounded(v, 1, 1e6) for v in molar_masses_g_mol.values()),
          "supply positive molar masses keyed by both species")
    check(isinstance(source, str) and source.strip(), "identify the phase and exchange assumptions")
    check(bounded(hot_s, 0, 1e8) and bounded(delay_s, 0, hot_s) and hot_s > delay_s,
          "no liquid contact time", "Measure time after opening and complete melting.")
    check(all(bounded(t, 1e-6, 1e6) for t in (hot_K, read_K)) and bounded(guard_K, 0, 1e6)
          and bounded(separation_K, 0, 1e6) and read_K > guard_K and read_K+guard_K < hot_K,
          "invalid read, guard or write temperatures")
    exchange = history.exchange(grams, exchange_g_s, hot_s-delay_s)
    masses = [molar_masses_g_mol[k] for k in pair]

    def mole(row):
        a, b = [g/m for g, m in zip(row, masses, strict=True)]
        x = a/(a+b)
        check(1e-10 < x < 1-1e-10, "unresolved trace ingredient", "Resolve trace amounts independently.")
        return x

    def mass(x):
        return x*masses[0]/(x*masses[0]+(1-x)*masses[1])

    initial = [mole(row) for row in grams]
    pooled = mole([fsum(col) for col in zip(*grams)])
    final = [mole(row) for row in exchange["mixed_g"]]
    prepared, interactions, liquid, pure = system
    try:
        # Full contact traverses the entire interval. Limited contact
        # traverses only the two end segments, which can be disjoint.
        paths = [sorted((x, y)) for x, y in zip(initial, final, strict=True)]
        hot = [Isotherm(system, hot_K, side) for side in (0, 1)]

        def hot_path(segments):
            worst = [max(h.worst(*s) for s in segments) for h in hot]
            return dict(status=classify(worst[0][0] < hot[0].pad, worst[1][0] < -hot[1].pad),
                        worst_excess_over_RT=[w[0] for w in worst], worst_x=[w[1] for w in worst])

        full = hot_path([sorted(initial)])
        partial = hot_path(paths)
        targets = [*initial, pooled]
        if partial["status"] == "meets":
            targets.extend(final)
        points = [eq.binary_point(prepared, interactions, liquid, x) for x in targets]
        intact = points[:2]
        minimum = [min(p["liquidus_interval_K"][s] for p in intact) for s in (0, 1)]
        limits = [min(read_K-guard_K, t-separation_K) for t in minimum]
        bounds = window(system, *limits, pooled)
    except ImportError as error:
        raise DomainError("missing support solver", "Install SciPy for regular solutions.") from error

    def screen(rows):
        last = [max(p["liquidus_interval_K"][s] for p in rows) for s in (0, 1)]
        gap = [minimum[0]-last[1], minimum[1]-last[0]]
        # A zero numerical margin is not a resolved pass or failure.
        margin = [min(minimum[i]-read_K-guard_K, limits[i]-last[1-i]) for i in (0, 1)]
        return dict(status=classify(margin[1] >= -1e-8, margin[0] > 1e-8), points=rows,
                    separation_interval_K=gap, margin_interval_K=margin)

    if recovery is not None:
        check(isinstance(recovery, dict) and recovery.keys() == {"assays", "inventory_error_g", "source"},
              "expected recovered assays, inventory error and source")
        # Check recovery even when no connected liquid window exists.
        history.assay_window(grams, [0, 1], **recovery)
    cases = {}
    for i, name in enumerate(("conservative", "optimistic")):
        xs = bounds[name+"_x"]
        case = dict(limit_K=limits[i], liquid_x=xs)
        if xs is not None:
            ws = list(map(mass, xs))
            check(min(mass(pooled)-ws[0], ws[1]-mass(pooled)) > 1e-10, "unresolved pooled margin",
                  "Resolve pure energies, pooled composition or temperature more precisely.")
            case.update(first_mass_window=ws)
            if full["status"] == "meets":
                case["contact"] = history.exchange(grams, exchange_g_s, hot_s-delay_s, ws)["contact"]
            if recovery is not None:
                case["recovery"] = history.assay_window(grams, ws, **recovery)
        cases[name] = case
    if partial["status"] != "meets":
        mixed = report(refusal="FCHEM-RUNG-OUT-OF-DOMAIN", cause="hot path may encounter crystals",
                       fix="Confirm liquid contact throughout exchange or model coupled solid transport.")
    else:
        mixed = dict(screen(points[3:]), exchange=exchange)
    return report(pair=pair, pressure_Pa=phases[pair[0]]["pressure_Pa"], source=source,
                  hot_K=hot_K, read_K=read_K, guard_K=guard_K, separation_K=separation_K,
                  contact_s=hot_s-delay_s, exchange_g_s=exchange_g_s, pure=pure,
                  intact=intact, pooled=screen([points[2]]), hot_path=partial,
                  hot_path_to_pool=full, partial=mixed, windows=cases, blocking_lattice=bounds["blocking_lattice"],
                  necessary_interactions=bounds["necessary_interactions"],
                  basis="Fixed cell masses, constant exchange, one homogeneous liquid. First species is "
                        "the assayed ingredient. Windows concern the connected region around the pool. "
                        "Entry rates require a liquid path to the pool and exclude the intact guard. "
                        "No nucleation, solid transport, visibility or independent measurement claim.")


def quantize(grams, total, step):
    """Give remaining whole balance increments to the largest fractional remainders."""
    check(bounded(step, 1e-6, total), "invalid weighing increment", "Specify balance resolution in grams.")
    count = round(total/step)
    check(abs(count*step-total) <= 8*ulp(total), "total mass is not a whole number of weighing increments",
          "Choose an increment compatible with the original total.")
    values = [g/step for row in grams for g in row]
    units = [int(v) for v in values]
    remainder = count-sum(units)
    check(0 <= remainder <= len(units), "unresolved rounding of the new load")
    for i in sorted(range(len(units)), key=lambda i: units[i]-values[i])[:remainder]:
        units[i] += 1
    check(min(units) > 0, "weighing increment would remove an ingredient",
          "Use a finer balance or a larger batch.")
    step = Fraction(str(step))
    weights = [float(n*step) for n in units]
    return [weights[:2], weights[2:]]


def phase_design(grams, increment_g, *, additional_window=None, **inputs):
    """Minimize the exchange threshold at fixed total mass and two fixed stock compositions."""
    check("recovery" not in inputs, "assay data belong to one loading only",
          "Use phase_witness with the actual recovered batch.")
    if additional_window is not None:
        check(isinstance(additional_window, dict) and additional_window.keys() == {"first_mass_window", "source"}
              and isinstance(additional_window["source"], str) and additional_window["source"].strip(),
              "identify the additional mass window")
        limits = additional_window["first_mass_window"]
        check(isinstance(limits, list) and len(limits) == 2 and all(bounded(x, 0, 1) for x in limits)
              and limits[0] < limits[1], "invalid additional mass window")

    def constraints(state):
        check(state["hot_path_to_pool"]["status"] == "meets", "cannot ensure liquid exchange to the pool",
              "Check hot-path crystal disappearance before rebalancing.")
        check(min(p["liquidus_interval_K"][0] for p in state["intact"]) >
              state["read_K"]+state["guard_K"]+1e-8, "stock clearing temperatures do not resolve the intact guard",
              "Change the stock compositions or measure last-solid temperatures more precisely.")
        region = state["windows"]["conservative"].get("first_mass_window")
        check(region is not None, "no conservative liquid interval around this pool",
              "Use phase_window to test a different anchor composition or refine the phase functions.")
        lo, hi = region
        if additional_window is not None:
            lo, hi = max(lo, limits[0]), min(hi, limits[1])
        check(hi-lo > 1e-9, "no resolved common liquid interval",
              "Measure the phase diagram or check the two sets of conditions.")
        return [lo, hi]

    baseline = phase_witness(grams=grams, **inputs)
    window = constraints(baseline)
    hold = baseline["contact_s"]
    # For high-stock share f and normalized lower boundary A, the low
    # stock requires k > total/hold * (1-f)*f*log(f/(f-A)).
    # f*log(f/(f-A)) decreases since log(1+u)<u. The other stock's
    # bound increases by symmetry, so simultaneous entry minimizes k.
    solution = history.rebalance(grams, window, hold)["simultaneous"]
    rounded = quantize(solution["grams"], fsum(map(sum, grams)), increment_g)
    # Rounding changes the stock compositions and therefore the guards.
    # A failed check must not discard the failed proposal or its controls.
    proposed = None
    try:
        proposed = phase_witness(grams=rounded, **inputs)
        final_window = constraints(proposed)
        contact = history.exchange(rounded, baseline["exchange_g_s"], hold, final_window)["contact"]
    except DomainError as error:
        contact = error.detail
        if proposed is None:
            proposed = error.detail
    # An equilibrium pass alone does not cover a narrower independent
    # assay window. A failed conservative screen can still be unresolved.
    inside = (contact.get("status") == "inside" and
              all(proposed[key].get("status") == "meets" for key in ("pooled", "partial")))
    rate = baseline["exchange_g_s"]
    delay_limit = None
    if "entry_g_s" in contact and rate > 0:
        delay_limit = inputs["hot_s"] - hold*contact["entry_g_s"]/rate
        check(abs(delay_limit) < 1e300, "unresolved contact time", "Check rate and time units.")
    return report(original=baseline, first_mass_window=window, additional_window=additional_window,
                  continuous=solution, increment_g=increment_g, proposed_g=rounded,
                  proposed=proposed, proposed_contact=contact,
                  meets_design_screen=inside, delay_limit_s=delay_limit,
                  basis="The original recipe identifies only the baseline. New inventories require a new command. "
                        "The continuous optimum concerns only this connected window and fixed stocks. "
                        "Delay must be strictly below the contact limit, which can be negative. "
                        "The screen requires all guards and the conservative window after rounding. "
                        "The solver rechecks rounding but does not optimize over discrete loads.")

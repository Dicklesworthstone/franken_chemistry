"""Joint liquidus bounds and measurement choices for pressure panels."""
from collections import defaultdict
from decimal import Decimal, localcontext
from fractions import Fraction
from itertools import combinations, product
from typing import NamedTuple

from thermal_equilibrium import log_bound, outward
from thermal_estimates import DomainError, bounded, check, report
from thermal_pressure import _density_paths, pure_series, query, series, trace_key


def _design_levels(pair, molar_mass_g_mol, T_K, profiles):
    fix = ("Provide 3 to 12 interior compositions measured at 2 to 8 shared pressures, "
           "using density bands at three equally spaced temperatures in one liquid phase.")
    check(isinstance(profiles, list) and 3 <= len(profiles) <= 12, "invalid design panel", fix)
    paths, levels = _density_paths(pair, molar_mass_g_mol, T_K, profiles, fix)
    check(0 < min(paths) and max(paths) < 1 and len(levels) <= 8, "unsupported design grid", fix)
    return levels


def _calorimetry_choices(pair, molar_mass_g_mol, T_K, profiles, *, calibration=False, adjacent=None):
    levels = _design_levels(pair, molar_mass_g_mol, T_K, profiles)
    cold, t, hot = (Fraction(str(v)) for v in T_K)
    h = t-cold
    if adjacent is None:
        yield from _integrate_designs(pair, molar_mass_g_mol, profiles, levels, calibration, t/h**2, (-1, 2, -1))
        return

    fix = ("Supply the next triplet as adjacent with T_K and profiles. Repeat both shared "
           "temperatures, compositions, pressures and density bands exactly.")
    check(isinstance(adjacent, dict) and adjacent.keys() == {"T_K", "profiles"}, "invalid adjacent grid", fix)
    other = _design_levels(pair, molar_mass_g_mol, **adjacent)
    rows = {p["x_first"]: p["isobars"] for p in adjacent["profiles"]}
    check(other == levels and T_K[1:] == adjacent["T_K"][:2] and rows.keys() == {p["x_first"] for p in profiles},
          "inconsistent adjacent coordinates", fix)
    joined = []
    for p in profiles:
        grid = []
        for left, right in zip(p["isobars"], rows[p["x_first"]], strict=True):
            lband, rband = left["density_kg_m3"], right["density_kg_m3"]
            check(lband[1:] == rband[:2], "different densities for a shared cell", fix)
            grid.append(dict(density_kg_m3=lband+rband[2:]))
        joined.append(dict(x_first=p["x_first"], isobars=grid))
    # Superpose adjacent second differences before varying the same
    # reading twice. Each of these ratios eliminates one shared cell.
    for a, b in ((2, 1), (1, 2)):
        total = a*hot+b*t
        stencil = (-a, 2*a-b, 2*b-a, -b)
        scale = t*hot/(total*h**2)
        for design, mid, moments in _integrate_designs(pair, molar_mass_g_mol, joined, levels, True, scale, stencil):
            design["Cp_weights"] = [float(a*hot/total), float(b*t/total)]
            design["volume_stencil"] = list(stencil)
            yield design, mid, moments


def _integrate_designs(pair, molar_mass_g_mol, profiles, levels, calibration, scale, stencil):

    # Keep the pressure integral rational for ranking. A vanishing chord
    # must not acquire a fictitious precision target from cancellation.
    m, n = (Fraction(str(molar_mass_g_mol[k])) for k in pair)
    cumulative = {}
    minimum = None
    for profile in profiles:
        x = Fraction(str(profile["x_first"]))
        mass = x*m+(1-x)*n
        totals = [(0,)*5 if calibration else (0,)*3]
        prev = None
        for i, row in enumerate(profile["isobars"]):
            densities = [(Fraction(str(lo)), Fraction(str(hi))) for lo, hi in row["density_kg_m3"]]
            centers = [(lo+hi)/2 for lo, hi in densities]
            minimum = min(centers) if minimum is None else min(minimum, *centers)
            # -T V_TT in J/mol/K per MPa. Every term is a signed
            # coefficient divided by density, including both endpoint knots.
            terms = [(scale*1000*mass*w, d) for w, d in zip(stencil, centers, strict=True)]
            mid = sum(c/d for c, d in terms)
            if calibration:
                derivative = (mid, -sum(c/d**2 for c, d in terms), sum(c/d**3 for c, d in terms),
                              sum(abs(c)/d**2 for c, d in terms), sum(abs(c)/d**3 for c, d in terms))
            else:
                a, b, c = [(1000*mass/hi, 1000*mass/lo) for lo, hi in densities]
                derivative = (mid, scale*(2*b[0]-a[1]-c[1]), scale*(2*b[1]-a[0]-c[0]))
            if prev is not None:
                half = (Fraction(str(levels[i]))-Fraction(str(levels[i-1])))/2000000
                totals.append(tuple(v+half*(p+q) for v, p, q in zip(totals[-1], prev, derivative, strict=True)))
            prev = derivative
        cumulative[x] = totals

    for i, j in combinations(range(len(levels)), 2):
        # Subtract like extrema: shared earlier trapezoids cancel exactly.
        change = {x: tuple(b-a for a, b in zip(v[i], v[j], strict=True)) for x, v in cumulative.items()}
        for a, x, b in combinations(sorted(change), 3):
            w = (x-a)/(b-a)
            anchors = [(1-w)*u+w*v for u, v in zip(change[a], change[b], strict=True)]
            mid = change[x][0]-anchors[0]
            design = dict(feeds=list(map(float, (a, x, b))), pressures_Pa=[levels[i], levels[j]], estimate=float(mid))
            if calibration:
                # The shared coefficients cancel with their signs. Independent
                # errors can align, so their absolute sensitivities add.
                yield design, mid, (change[x][1]-anchors[1], change[x][2]-anchors[2],
                                    change[x][3]+anchors[3], change[x][4]+anchors[4], minimum)
            else:
                yield design, mid, (change[x][1]-anchors[2], change[x][2]-anchors[1])


def calorimetry_design(pair, molar_mass_g_mol, T_K, profiles):
    """Choose three density knots and two pressures to distinguish curvature from zero."""
    best = stable = None
    count = 0
    for design, mid, (lo, hi) in _calorimetry_choices(pair, molar_mass_g_mol, T_K, profiles):
        separation = max(0, lo, -hi)
        count += 1
        # Each response has a six-cell contrast with L1 norm four.
        # Disjoint prediction bands require 8 times the error below the gap.
        design["interval"] = [float(lo), float(hi)]
        if mid and (not best or abs(mid) > best[0]):
            best = abs(mid), dict(design, strict_half_width_J_mol_K=float(abs(mid)/8))
        if separation and (not stable or separation > stable[0]):
            stable = separation, dict(design, strict_half_width_J_mol_K=float(separation/8))
    return report(pair=pair, T_K=T_K[1], choices=count, midpoint=best and best[1], across_bands=stable and stable[1],
                  basis="Three feeds at two pressures. To separate zero from predicted curvature, every "
                        "Cp reading needs absolute error strictly below the stated half-width. Null means "
                        "no separation. Density variation only, conditional on the volume interpolation and phase.")


def calorimetry_precision(pair, molar_mass_g_mol, T_K, profiles, shared_offset_kg_m3, reading_error_kg_m3,
                          Cp_error_J_mol_K=0, adjacent=None):
    """Bracket tolerable independent density error for six- or twelve-reading designs."""
    errors = shared_offset_kg_m3, reading_error_kg_m3, Cp_error_J_mol_K
    fix = ("Supply nonnegative absolute error limits and keep the sum of shared and per-reading "
           "density errors below every midpoint density.")
    check(all(bounded(v, 0, 1e6) for v in errors), "invalid absolute error", fix)
    s, r, cp = (Fraction(str(v)) for v in errors)
    best = best_cp = None
    ceiling = cp_ceiling = separated = overlap = count = 0
    choices = _calorimetry_choices(pair, molar_mass_g_mol, T_K, profiles, calibration=True, adjacent=adjacent)
    for design, mid, moments in choices:
        linear, quadratic, k, absolute_quadratic, d = moments
        check(s+r < d, "density could reach zero", fix)
        count += 1
        # Expand c/(rho+e) through e², with |e| <= s. Bound the exact
        # remainder |c e³/(rho³ (rho+e))| only after signed cancellation.
        drift = s*abs(linear)+s**2*abs(quadratic)+s**3*k/(d*(d-s))
        margin = abs(mid)-8*cp
        gap = margin-drift
        # Each independent change is <= r |c| / ((rho-s)(rho-s-r)).
        # Sum and invert using the panel minimum d. Strict inequality
        # excludes touching measurement intervals, even at zero error.
        sensitivity = k*(d/(d-s))**2
        # At fixed r the closest signed corner uses density changes
        # e + sign(mid*c)*r. Keep the 2er cross term: the shared offset
        # moving the center toward zero can also reduce its sensitivity.
        sign = 1 if mid >= 0 else -1
        center = abs(mid)-r*k+sign*r**2*quadratic
        tilt = s*abs(sign*linear+2*r*absolute_quadratic)
        remainder = (s+r)**3*k/(d*(d-s-r))
        lower = max(abs(mid)-drift-r*sensitivity/(1-r/(d-s)),
                    center-tilt-s**2*abs(quadratic)-remainder)
        cp_limit = lower/8
        if cp_limit > 0 and (not best_cp or cp_limit > best_cp[0]):
            best_cp = cp_limit, dict(design, sufficient_below_J_mol_K=outward(cp_limit, True))
        if cp_limit > cp:
            separated += 1
        if gap > 0 or cp_limit > cp:
            limit = gap/(sensitivity+gap/(d-s)) if gap > 0 else 0
            # Separation at r implies separation for every smaller box.
            if cp_limit > cp:
                limit = max(limit, r)
            if not best or limit > best[0]:
                best = limit, dict(design, sufficient_below_kg_m3=outward(limit, True),
                                   shared_change_bound_J_mol_K=outward(drift, False))
        # A counterexample needs only zero shared offset. Move every
        # reciprocal toward closing the gap. Continuity gives overlap
        # once r*k/(1+r/d) reaches the margin.
        # The endpoint minimizing the linear term gives another witness.
        upper = min(abs(mid)-r*k/(1+r/d), center-tilt+sign*s**2*quadratic+remainder)
        cp_ceiling = max(cp_ceiling, upper/8)
        if upper <= 8*cp:
            overlap += 1
        if ceiling is not None and margin > 0:
            ceiling = max(ceiling, margin/(k-margin/d)) if margin < k*(d-s)/(1+(d-s)/d) else None
    return report(pair=pair, Cp_T_K=T_K[1:] if adjacent else [T_K[1]], choices=count, separated=separated, overlap=overlap,
                  unresolved=count-separated-overlap, best=best and best[1],
                  impossible_from_kg_m3=None if ceiling is None else outward(ceiling, False),
                  best_Cp=best_cp and best_cp[1], impossible_from_J_mol_K=outward(cp_ceiling, False),
                  shared_offset_kg_m3=shared_offset_kg_m3, reading_error_kg_m3=reading_error_kg_m3,
                  Cp_error_J_mol_K=Cp_error_J_mol_K,
                  basis="Replace density bands by their midpoints plus one common additive offset and "
                        "individual errors. Count disjoint contrast ranges at these limits for a single bath "
                        "or both adjacent-bath combinations that eliminate one shared density. "
                        "Vary one error at a time, holding the others fixed. Best ranks density tolerance, "
                        "best_Cp ranks calorimetry. Impossibility applies to all searched designs within "
                        "the positive-density domain. Null means no such bound.")


REPAIR = ("Supply both pure melting bands at every mixture condition. Check pressure, "
          "liquid composition, solid identity and simultaneous temperature intervals.")


class Choice(NamedTuple):
    row: int
    vertex: tuple            # species, pressure
    floor: Fraction
    edges: tuple             # other vertex, ratio, pressure distance, source row


def _choices(rows, ordered):
    groups = defaultdict(list)
    for i, r in enumerate(rows):
        for name, partner, x in [(r.pair[0], r.pair[1], r.x), (r.pair[1], r.pair[0], 1-r.x)]:
            groups[name, partner].append((i, x))

    choices = [[] for _ in rows]
    for (name, _), group in groups.items():
        for i, x in group:
            # If this species is last, the branch must reach L_i. Each
            # equal (or richer, when ordered) liquid gives an upper cap.
            best = {}
            for j, y in group:
                if y == x or (ordered and y > x):
                    q = rows[j].pressure
                    if q not in best or rows[j].high < rows[best[q]].high:
                        best[q] = j
            p, lo = rows[i].pressure, rows[i].low
            edges = tuple(((name, q), lo/rows[j].high, abs(Fraction(p)-Fraction(q))/1_000_000, j)
                          for q, j in best.items())
            choices[i].append(Choice(i, (name, p), lo, edges))
    return choices


def _forced(choices):
    for pair in choices:
        # At this pressure a colder liquid richer in i rules out i.
        # If it rules out the partner, i must be last on the warm row.
        blocked = [next((j for _, ratio, d, j in opt.edges if not d and ratio > 1), None)
                   for opt in pair]
        check(None in blocked, "composition ordering fails at one pressure",
              "Use liquidus_shape to check the last-solid event and composition at each pressure.")
        if blocked == [None, None]:
            continue
        side = blocked.index(None)
        yield pair[side], blocked[1-side]


def pressure_contrast(observations):
    """Eliminate the pure curves by comparing two forced last crystals of the same species."""
    rows, pressures = series(observations)
    check(len(pressures) >= 2, "expected multiple pressures", REPAIR)
    edges = defaultdict(list)
    forced = 0
    for (i, (name, p), _, limits), blocker in _forced(_choices(rows, True)):
        forced += 1
        for (_, q), _, d, j in limits:
            if d:
                edges[name, p, q].append((i, blocker, j))

    count = conflicts = 0
    strongest, width = None, Fraction(0)
    best = Fraction(0)
    for (name, p, q), forward in sorted(edges.items()):
        if p >= q:
            continue
        distance = (Fraction(q)-Fraction(p))/1_000_000
        for f, g in product(forward, edges.get((name, q, p), ())):
            count += 1
            a, b, c = (rows[i] for i in f)
            x, y, z = (rows[i] for i in g)
            # At zero drift, x.low/z.high <= pure(q)/pure(p) <= c.high/a.low.
            # With log-rate k, each inequality can relax by exp(k*d).
            delta = x.low*a.low-c.high*z.high
            if delta <= 0:
                continue
            conflicts += 1
            # Widen each band by e. Either forced assignment can be lost,
            # or (x.low-e)(a.low-e) <= (c.high+e)(z.high+e). The e² terms cancel.
            extra = min((a.low-b.high)/2, (x.low-y.high)/2,
                        delta/(a.low+x.low+c.high+z.high))
            width = max(width, extra)
            with localcontext() as ctx:
                ctx.prec = 60
                rate = log_bound(x.low*a.low/(c.high*z.high), True)/(2*distance)
            if rate > best:
                best = rate
                strongest = dict(species=name, pressures_Pa=[p, q], at_lower_pressure=list(f),
                                 at_higher_pressure=list(g), minimum_log_rate_per_MPa_lower=outward(rate, True),
                                 required_extra_half_width_K_lower=outward(extra, True))
    return report(readings=len(rows), forced=forced, comparisons=count, conflicts=conflicts,
                  strongest=strongest, extra_half_width_K_lower=outward(width, True),
                  basis="No pure inputs. Stable ordered branches and separate pure crystals, nominal liquid "
                        "fractions, simultaneous bands. Each triple indexes the forced row, same-pressure "
                        "blocker and opposite-pressure upper limit, starting at zero. Width is necessary "
                        "for zero drift. Absence of a two-pressure conflict is inconclusive.")


def _discount(k, distance):
    """Lower bound on exp(-k*d). A failed relaxed test proves exclusion."""
    if not distance or k == 0:
        return Fraction(1)
    if k is None or k*distance > 64:
        return Fraction(0)
    v = -k*distance
    return Fraction((Decimal(v.numerator)/Decimal(v.denominator)).next_minus().exp().next_minus())


class Panel:
    def __init__(self, rows, pure, ordered, *, partial=False):
        self.limits = {}
        for r in rows:
            for name in r.pair:
                limit = pure.get(name, {}).get(r.pressure)
                check(partial or limit is not None, "missing pure pressure match", REPAIR)
                # Free pure points can always be raised to the smallest L.
                # A branch at that temperature or below cannot exceed any U.
                self.limits[name, r.pressure] = limit
        if partial:
            floor = min(row.low for row in rows)
            self.limits = {v: band or (floor, None) for v, band in self.limits.items()}
        self.choices = _choices(rows, ordered)
        self.levels = len({r.pressure for r in rows})
        self.budget = 4_000_000

    def decide(self, k):
        """Return shared pure values or mixture indices proving a contradiction."""
        discounts = {d: _discount(k, d) for d in
                     {e[2] for pair in self.choices for opt in pair for e in opt.edges}}
        floors = {v: lo for v, (lo, _) in self.limits.items()}
        ceilings = {v: hi for v, (_, hi) in self.limits.items()}
        clauses = []
        for pair in self.choices:
            clause = []
            blocked = set()
            for opt in pair:
                i, v, lo, edges = opt
                if ceilings[v] is not None and lo > ceilings[v]:
                    continue
                links = []
                for u, ratio, d, j in edges:
                    # Same-pressure ordering conflicts cannot be repaired by drift.
                    weight = ratio*discounts[d]
                    if (u == v and weight > 1) or (ceilings[v] is not None and weight*floors[u] > ceilings[v]):
                        blocked.add(j)
                        break
                    if u != v and (ceilings[u] is None or weight*ceilings[u] > floors[v]):
                        links.append((u, weight, j))
                else:
                    clause.append((i, v, lo, links))
            if not clause:
                return None, blocked | {pair[0].row}
            clauses.append((clause, blocked))
        clauses.sort(key=lambda c: len(c[0]))

        def bound(opt, point):
            i, v, lo, edges = opt
            self.budget -= 1+len(edges)
            check(self.budget >= 0, "joint pressure search unresolved",
                  "Measure a narrower pure band or test a smaller set of blends and pressures.")
            source = i
            for u, weight, j in edges:
                value = weight*point[u]
                if value > lo:
                    lo, source = value, j
            return lo, source

        def propagate(point, active):
            # Start at the least point for the previous assignments. Only
            # this species can change. With no amplifying cycle all maximal
            # paths can be simple, including the initial floor constraint.
            used = set()
            for _ in range(self.levels+1):
                moved = False
                for opt in active:
                    v = opt[1]
                    value, j = bound(opt, point)
                    if value > point[v]:
                        used.update((opt[0], j))
                        if ceilings[v] is not None and value > ceilings[v]:
                            return False, used
                        point[v] = value
                        moved = True
                if not moved:
                    return True, used
            return False, used

        def search(point, active):
            # A violated reading must choose a last solid. Explore both
            # alternatives unless one is already impossible at the least
            # point. Recheck unassigned readings after every propagation.
            for clause, blocked in clauses:
                for opt in clause:
                    if bound(opt, point)[0] <= point[opt[1]]:
                        break
                else:
                    conflict = blocked | {clause[0][0]}
                    for opt in clause:
                        name = opt[1][0]
                        trial = point.copy()
                        selected = active.get(name, ()) + (opt,)
                        ok, used = propagate(trial, selected)
                        conflict.update(used)
                        if ok:
                            solution, reason = search(trial, {**active, name: selected})
                            if solution is not None:
                                return solution, set()
                            conflict.update(reason)
                    return None, conflict
            return point, set()

        return search(floors, {})

    def witness(self, point):
        # Recompute the rate for these exact pure values, independently of
        # exponential rounding in decide(). Every selected row lower bound
        # is then reachable using the maximum allowable scale functions.
        required, labels = Fraction(0), []
        for pair in self.choices:
            allowed = []
            for _, v, lo, edges in pair:
                if point[v] < lo:
                    continue
                rate = Fraction(0)
                for u, ratio, d, _ in edges:
                    factor = ratio*point[u]/point[v]
                    if factor > 1:
                        if not d:
                            break
                        rate = max(rate, log_bound(factor, False)/d)
                else:
                    allowed.append((rate, v[0]))
            check(allowed, "unresolved joint pressure witness", REPAIR)
            k, label = min(allowed)
            required = max(required, k)
            labels.append(label)
        return required, labels


def pressure_panel(observations, pure, ordered=False):
    """Minimize the largest log-rate over shared pure points and unknown crystal assignments."""
    rows, _ = series(observations)
    check(type(ordered) is bool, "expected boolean ordering", REPAIR)
    problem = Panel(rows, pure_series(pure), ordered)
    result = report(ordered=ordered, readings=len(rows),
                    compositions=len({trace_key(r.pair, r.x) for r in rows}),
                    basis="One pure temperature per species and pressure. Separate pure solids, positive "
                          "branch factors at most one. Ordered mode assumes a nondecreasing branch in its "
                          "own liquid fraction. Simultaneous bands and exact nominal conditions. Lower "
                          "conflict rows are zero based. Witness branches cover each lower limit and do "
                          "not identify the actual last crystal.")
    with localcontext() as ctx:
        ctx.prec = 60
        point, reason = problem.decide(Fraction(0))
        low = Fraction(0)
        if point is None:
            point, impossible = problem.decide(None)
            if point is None:
                return dict(result, minimum_log_rate_per_MPa=None, constant_excluded=True,
                            conflicting_rows=sorted(impossible), upper_witness=None)
            high, _ = problem.witness(point)
            # Only failed relaxed decisions advance the lower endpoint.
            # A fresh direct evaluation supplies the final upper endpoint.
            while high-low > max(Fraction(1, 10**12), high/10**12):
                mid = (low+high)/2
                trial, conflict = problem.decide(mid)
                if trial is None:
                    low, reason = mid, conflict
                else:
                    high, point = mid, trial
        upper, labels = problem.witness(point)
    pure_values = [dict(species=k, pressure_Pa=p, temperature_K=[outward(t, True), outward(t, False)])
                   for (k, p), t in sorted(point.items())]
    return dict(result, constant_excluded=bool(reason), conflicting_rows=sorted(reason),
                minimum_log_rate_per_MPa=[outward(low, True), outward(upper, False)],
                upper_witness=dict(pure=pure_values, covers_lower_bound=labels))


def _ratios(name, pressures, forced, anchors):
    """Necessary lower bounds on m(p)/m(q) from any blend containing this species."""
    ratios = {(p, p): Fraction(1) for p in pressures}
    for p, q in product(anchors, repeat=2):
        if p != q:
            ratios[p, q] = anchors[p][0]/anchors[q][1]
    for _, (species, p), _, edges in forced.values():
        if species == name:
            for (_, q), ratio, _, _ in edges:
                ratios[p, q] = max(ratios.get((p, q), 0), ratio)
    # Feasibility excludes a product above one around a closed path.
    for via in pressures:
        for p in pressures:
            if (p, via) in ratios:
                for q in pressures:
                    if (via, q) in ratios:
                        value = ratios[p, via]*ratios[via, q]
                        ratios[p, q] = max(ratios.get((p, q), 0), value)
    return ratios


def projection_panel(observations, pure=None):
    """Prepare the shared constraints once for all omissions in one training set."""
    rows, pressures = series(observations)
    anchors = {} if pure is None else pure_series(pure)
    check(all(p in pressures for values in anchors.values() for p in values),
          "unmatched projection anchor", "Supply pure bands at pressures present in the panel.")
    problem = Panel(rows, anchors, True, partial=True)
    point, _ = problem.decide(Fraction(0))
    check(point is not None, "inconsistent constant ordered branches",
          "Check composition, temperature bands and last crystal. Test pressure drift with pressure_contrast.")
    forced = {opt.row: opt for opt, _ in _forced(problem.choices)}
    return rows, pressures, anchors, forced


def project(panel, target):
    (a, b, x), q = query(target)
    rows, pressures, anchors, forced = panel
    blends = {}
    for i, row in enumerate(rows):
        first, second, y = trace_key(row.pair, row.x)
        if (first, second) == (a, b):
            blends[i] = y
    check(x in blends.values(), "unmeasured composition", "Measure this composition at a reference pressure.")
    check(q in pressures, "unmeasured pressure", "Measure another blend at the target pressure.")
    check(all(y != x or rows[i].pressure != q for i, y in blends.items()), "target already observed",
          "Choose a missing composition and pressure condition.")
    check(anchors.keys() <= {a, b}, "unmatched projection anchor", "Supply pure bands for the requested pair.")
    ratios = {name: _ratios(name, pressures, forced, anchors.get(name, {})) for name in (a, b)}
    caps = {name: series_[q][1] for name, series_ in anchors.items() if q in series_}
    lower = Fraction(0)
    for i, y in blends.items():
        p = rows[i].pressure
        floors = []
        for name, richer, leaner in ((a, y >= x, y <= x), (b, y <= x, y >= x)):
            # A richer row caps this branch regardless of its last solid.
            if richer and (p, q) in ratios[name]:
                limit = rows[i].high/ratios[name][p, q]
                caps[name] = min(caps.get(name, limit), limit)
            # A leaner row supplies a floor only if this branch was last.
            if i not in forced or forced[i].vertex[0] == name:
                floors.append(rows[i].low*ratios[name].get((q, p), 0) if leaner else 0)
        lower = max(lower, min(floors))
    missing = sorted({a, b}-caps.keys())
    if missing or not lower:
        error = DomainError("insufficient pressure ratio support",
                            "Measure pure bands at reference and target pressures for the uncapped branches. "
                            "For a missing lower limit resolve both ratios or identify the reference crystal.")
        error.detail.update(uncapped_species=missing, missing_lower=not lower)
        raise error
    upper = max(caps.values())
    check(Fraction(1, 10**300) <= lower <= upper <= 10**300, "extreme temperature projection", REPAIR)
    return report(temperature_K=[outward(lower, True), outward(upper, False)],
                  pure_readings=sum(map(len, anchors.values())),
                  basis="Outer bounds from ordered branches with constant factors, separate pure crystals, "
                        "nominal conditions and simultaneous bands. No sharpness or confidence claim.")


def pressure_projection(observations, target, pure=None):
    """Bound a missing temperature using other measured mixtures and optional pure inputs."""
    return project(projection_panel(observations, pure), target)

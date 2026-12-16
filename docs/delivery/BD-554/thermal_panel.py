"""Joint liquidus bounds with one pure melting curve per species."""
from collections import defaultdict
from decimal import Decimal, localcontext
from fractions import Fraction
from itertools import product
from typing import NamedTuple

from thermal_equilibrium import log_bound, outward
from thermal_estimates import check, report
from thermal_pressure import pure_series, series, trace_key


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


def pressure_contrast(observations):
    """Eliminate the pure curves by comparing two forced last crystals of the same species."""
    rows, pressures = series(observations)
    check(len(pressures) >= 2, "expected multiple pressures", REPAIR)
    edges = defaultdict(list)
    forced = 0
    for pair in _choices(rows, True):
        # At this pressure a colder liquid richer in i rules out i.
        # If it rules out the partner, i must be last on the warm row.
        blocked = [next((j for _, ratio, d, j in opt.edges if not d and ratio > 1), None)
                   for opt in pair]
        check(None in blocked, "composition ordering fails at one pressure",
              "Use liquidus_shape to check the last-solid event and composition at each pressure.")
        if blocked == [None, None]:
            continue
        forced += 1
        side = blocked.index(None)
        i, (name, p), _, limits = pair[side]
        for (_, q), _, d, j in limits:
            if d:
                edges[name, p, q].append((i, blocked[1-side], j))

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
    def __init__(self, rows, pure, ordered):
        self.limits = {}
        for r in rows:
            for name in r.pair:
                check(r.pressure in pure[name], "missing pure pressure match", REPAIR)
                self.limits[name, r.pressure] = pure[name][r.pressure]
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
                if lo > ceilings[v]:
                    continue
                links = []
                for u, ratio, d, j in edges:
                    # Same-pressure ordering conflicts cannot be repaired by drift.
                    weight = ratio*discounts[d]
                    if (u == v and weight > 1) or weight*floors[u] > ceilings[v]:
                        blocked.add(j)
                        break
                    if u != v and weight*ceilings[u] > floors[v]:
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
                        if value > ceilings[v]:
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
    rows, pressures = series(observations)
    check(type(ordered) is bool and len(pressures) >= 2, "expected pressure series and boolean ordering", REPAIR)
    problem = Panel(rows, pure_series(pure), ordered)
    result = report(ordered=ordered, readings=len(rows),
                    compositions=len({trace_key(r.pair, r.x) for r in rows}),
                    basis="One pure temperature per species and pressure. Separate pure solids, positive "
                          "branch factors at most one. Ordered mode assumes a nondecreasing branch in its "
                          "own liquid fraction. Simultaneous bands and exact nominal conditions. Lower "
                          "conflict rows are zero based. Upper witness is one possible assignment only.")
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
            while high-low > max(Fraction(1, 10**12), high/10**10):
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
                upper_witness=dict(pure=pure_values, possible_last_solid=labels))

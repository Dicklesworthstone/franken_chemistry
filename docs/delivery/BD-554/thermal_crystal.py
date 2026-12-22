"""Conditional melting estimates for straight chains, with parity-matched references."""
import re
from dataclasses import dataclass
from itertools import combinations
from math import exp, fsum, hypot, isfinite, log, sqrt

from liquidus import Groups, dot, liquidus
from mixing import Mixture
from thermal_estimates import (
    DomainError,
    R,
    Solid,
    bounded,
    check,
    mw,
    report,
    triglyceride,
)

# Broadhurst's n-alkane limit and offset, transferred here as hypotheses.
# See docs/lab-notebook/thermal-memory/extension/CRYSTAL.md for falsification tests.
LIMIT_K = 414.3
OFFSET = 5.0


def activity(counts, parameters):
    return _activity_data(counts, parameters, named=True)


def _activity_data(counts, parameters, *, named, modified=False):
    """Bind only the subgroups used by this pair. Never fill a missing directed coefficient."""
    expected = {"CH3": "1", "CH2": "1", "CH": "1", "CH=CH": "2", "CH2COO": "11",
                "OH": "5", "ACH": "3", "AC": "3", "ACCH3": "4", "CH3CO": "9",
                "COOH": "20", "HCOOH": "20"}
    fix = "Supply original UNIFAC subgroup [main group string, R, Q] and both directions in kelvin."
    if modified:
        expected = {"CH3": "1", "CH2": "1", "ACH": "3", "AC": "3", "ACCH3": "4",
                    "OH (P)": "5", "CH3CO": "9", "CY-CH2": "42", "CY-CH2O": "43", "CHCL3": "45"}
        fix = "Use Dortmund subgroups and directed [A (K), B, C (1/K)] triples from one parameter set."
    elif named:
        expected.update({"CH2O": "13", "CHCL3": "23", "ACCH2": "4", "ACCH": "4", "ACOH": "8"})
    if named:
        expected.update({"CH": "1", "C": "1", "CH3OH": "6"})
        if modified:
            expected["OH (S)"] = "5"
    check(isinstance(counts, list) and 1 <= len(counts) <= 64
          and all(isinstance(row, dict) and row and all(isinstance(k, str) and k.strip() == k and k
                  and type(n) is int and 1 <= n <= 10000 for k, n in row.items()) for row in counts),
          "invalid subgroup counts", fix)
    check(isinstance(parameters, dict) and parameters.keys() == {"subgroups", "interaction_K"}
          and all(isinstance(v, dict) for v in parameters.values()), "invalid parameter tables", fix)
    groups, interactions = {}, parameters["interaction_K"]
    for name in sorted(set().union(*counts)):
        entry = parameters["subgroups"].get(name)
        check(isinstance(entry, list) and len(entry) == 3 and isinstance(entry[0], str)
              and entry[0] and entry[0] == entry[0].strip()
              and (entry[0] == expected.get(name) or (not named and name not in expected))
              and bounded(entry[1], 1e-6, 100) and bounded(entry[2], 0 if not named or name == "C" else 1e-6, 100),
              "missing or mismatched subgroup", fix)
        groups[name] = entry
    # A quaternary alkane carbon has zero exposed group area. Each
    # molecule still needs positive total area for its pure reference.
    check(all(any(groups[k][2] > 0 for k in row) for row in counts), "missing molecular surface", fix)
    main = {g[0] for g in groups.values()}

    def valid(value):
        if modified:
            return (isinstance(value, list) and len(value) == 3 and bounded(value[0], -1e5, 1e5)
                    and bounded(value[1], -1e3, 1e3) and bounded(value[2], -10, 10))
        return bounded(value, -10000, 10000)

    for i in main:
        row = interactions.get(i, {})
        check(isinstance(row, dict) and all(valid(row.get(j)) for j in main if i != j),
              "missing or invalid directed interaction", fix)
    return {"counts": counts, "subgroups": groups, "interaction_K": interactions}


def solid_steps(tm_K, solid_transitions):
    """One connected sequence per molecule, starting from the highest-temperature crystal."""
    if solid_transitions is None:
        return [()] * len(tm_K)
    fix = "Use a descending path below each pure melting point with positive heating enthalpies in J/mol."
    check(isinstance(solid_transitions, list) and len(solid_transitions) == len(tm_K)
          and any(s is not None for s in solid_transitions), "supply one transition slot per component", fix)
    paths = []
    for tm, path in zip(tm_K, solid_transitions, strict=True):
        steps = []
        if path is not None:
            if isinstance(path, dict):
                path = [path]
            check(isinstance(path, list) and 1 <= len(path) <= 31, "expected 1–31 solid transitions or null", fix)
            previous = tm
            for event in path:
                check(isinstance(event, dict) and event.keys() == {"transition_K", "transition_J_mol"},
                      "each solid step needs temperature and heating enthalpy", fix)
                t, h = event["transition_K"], event["transition_J_mol"]
                check(bounded(t, 1e-6, 1e6) and t < previous and bounded(h, 1e-6, 1e9),
                      "expected decreasing solid temperatures and positive heats", fix)
                steps.append((t, h))
                previous = t
        paths.append(tuple(steps))
    return paths


class _CrystalDrive:
    """Add the solid contribution at the frozen solver's log-activity callback."""
    def __init__(self, paths, liquid):
        self.paths = paths
        self.liquid = liquid

    def log_gamma(self, x, t):
        # This combined shift is used only inside the last-solid equation.
        # Ordered temperatures make the active terms a connected prefix.
        liquid = self.liquid.log_gamma(x, t) if self.liquid else [0.] * len(x)
        return [g + solid_shift(path, t)
                for g, path in zip(liquid, self.paths, strict=True)]


def solid_shift(path, t):
    return fsum(q/R * (1/t - 1/u) for u, q in path if t < u)


@dataclass(frozen=True)
class _PathSolid:
    """Adapter for the melt-window material balance at fixed temperature."""
    pure: Solid
    steps: tuple
    warm: bool

    @property
    def g_mol(self):
        return self.pure.g_mol

    def transformed(self, t):
        return fsum(q for u, q in self.steps if t > u or (self.warm and t == u))

    def at(self, t):
        log_x, heat = self.pure.fusion(t)
        log_x -= solid_shift(self.steps, t)
        check(log_x > -700, "unresolved saturation on cold crystal branch",
              "Resolve trace liquid concentrations or use a warmer bath.")
        remaining = fsum(q for u, q in self.steps if t < u or (not self.warm and t == u))
        return exp(min(1., log_x)), heat + remaining


def transition_partition(grams, molar_mass_g_mol, tm_K, fusion_J_mol, temperatures_K, solid_transitions=None):
    """Ideal liquid with immiscible pure solids. Latent heat uses one fixed all-cold reference."""
    fix = "Supply positive masses, molar masses, fusion temperatures and heats in matching component order."
    check(isinstance(grams, list) and 1 <= len(grams) <= 64
          and all(isinstance(col, list) and len(col) == len(grams)
                  and all(bounded(z, 1e-9, 1e9) for z in col)
                  for col in (grams, molar_mass_g_mol, tm_K, fusion_J_mol)), "invalid pure data or feed", fix)
    check(isinstance(temperatures_K, list) and 1 <= len(temperatures_K) <= 1024
          and all(bounded(t, 1e-6, 1e6) for t in temperatures_K), "invalid bath temperatures")
    paths = solid_steps(tm_K, solid_transitions)
    pure = [Solid(*row) for row in zip(molar_mass_g_mol, tm_K, fusion_J_mol, strict=True)]
    total = fsum(grams)
    states = []
    for t in temperatures_K:
        # At a switch the coexisting solids have equal G but different H.
        # The liquid amount is fixed except at an invariant melting point.
        if len(pure) == 1 and t == pure[0].tm_K:
            before = fsum(q for _, q in paths[0])
            latent = [h/pure[0].g_mol for h in (before, before + pure[0].fusion_J_mol)]
            fractions = [0., 1.]
        else:
            latent = []
            switch = any(t == u for path in paths for u, _ in path)
            for warm in ((False, True) if switch else (False,)):
                solids = [_PathSolid(p, path, warm) for p, path in zip(pure, paths, strict=True)]
                try:
                    energy, liquid = mw["equilibrium"](solids, grams, t)
                except ValueError as exc:
                    raise DomainError(str(exc), "Resolve coexistence by measuring phase amounts or shift the bath.") from exc
                # All moles have paid the solid steps below T. Only dissolved
                # moles pay the remaining steps and the final fusion heat.
                baseline = fsum(g/p.g_mol*p.transformed(t) for g, p in zip(grams, solids, strict=True))
                latent.append((baseline+energy)/total)
            check(0 <= liquid <= total*(1+1e-12), "liquid mass balance failed", fix)
            fractions = [min(1., liquid/total)]*2
            latent = [min(latent), max(latent)]
        states.append({"T_K": t, "liquid_mass_fraction": fractions, "latent_J_g": latent})
    return report(states=states, basis="Ideal liquid at fixed pressure, connected pure crystals, constant heats. "
                  "Latent J/g of total feed relative to all lowest-temperature crystals, excluding sensible heat. "
                  "Ranges describe phase coexistence only. No kinetics or input uncertainty included.")


def path_liquidus(x, tm_K, fusion_J_mol, bracket_K, groups=None, *, solid_transitions=None):
    if solid_transitions is not None:
        groups = _CrystalDrive(solid_steps(tm_K, solid_transitions), groups)
    return liquidus(x, tm_K, fusion_J_mol, bracket_K, groups=groups)


def _group_curvature(x, groups, t):
    """Second variation of G_mix/RT for UNIFAC at fixed T and P.

    Write dx_i = sqrt(x_i) v_i. The ideal term is then the identity.
    Subtracting a constant from a gradient does not change it on sum(dx)=0.
    Center every excess term so the extra radial direction has eigenvalue one.
    """
    scale = [sqrt(z) for z in x]

    def centered(values, mean):
        return [s*(v-mean) for s, v in zip(scale, values, strict=True)]

    def relative(values):
        mean = dot(x, values)
        return [v/mean for v in centered(values, mean)]

    dr, dq = relative(groups.r), relative(groups.q)
    q = dot(x, groups.q)
    diff = [r-a for r, a in zip(dr, dq, strict=True)]
    # Dortmund replaces r by r**0.75 only in the volume entropy.
    dv = relative(groups.volume) if hasattr(groups, "volume") else dr
    # Combinatorial contribution: (d ln v)^2 - 5q (d ln r - d ln q)^2.
    # The residual's q ln q contributes q (d ln q)^2.
    products = [(1., dv, dv), (-5*q, diff, diff), (q, dq, dq)]
    for area, interactions in zip(zip(*groups.areas), zip(*groups.a), strict=True):
        # The remaining nonlinear term is -A_k ln D_k with
        # D_k = sum_j A_j exp(-a_jk/T). Pure references are linear.
        psi = [exp(-v/t) for v in interactions]
        dd = relative([dot(row, psi) for row in groups.areas])
        a = dot(x, area)
        da = centered(area, a)
        products.extend(((a, dd, dd), (-1., da, dd), (-1., dd, da)))
    return [[float(i == j) + fsum(w*u[i]*v[j] for w, u, v in products)
             for j in range(len(x))] for i in range(len(x))]


def check_group_curvature(x, groups, t):
    """Cholesky on the ideal-scaled tangent form. Refuse marginal pivots."""
    fix = "Check directed interactions and resolve liquid separation near this composition."
    matrix = _group_curvature(x, groups, t)
    check(all(isfinite(z) for row in matrix for z in row), "nonfinite liquid curvature", fix)
    tolerance = 1e-11 * max(1., max(abs(z) for row in matrix for z in row))
    lower = []
    for i, row in enumerate(matrix):
        factors = []
        for j, prev in enumerate(lower):
            factors.append((row[j]-dot(factors, prev[:-1]))/prev[j])
        pivot = row[i]-dot(factors, factors)
        check(pivot >= -tolerance, "unstable liquid tangent at group liquidus", fix)
        check(pivot > tolerance, "unresolved liquid curvature at group liquidus", fix)
        lower.append([*factors, sqrt(pivot)])


def _binary_curvature_floor(groups, t):
    """Lower bound for (G_mix/RT)'' on [a,b] in exact arithmetic, evaluated in floats."""
    r, q = groups.r, groups.q
    volume = getattr(groups, "volume", r)
    dv, dq = volume[0]-volume[1], q[0]-q[1]
    cross = r[0]*q[1]-r[1]*q[0]  # q(x) dr - r(x) dq is constant.
    columns = []
    for area, energies in zip(zip(*groups.areas), zip(*groups.a), strict=True):
        psi = [exp(-v/t) for v in energies]
        den = [dot(row, psi) for row in groups.areas]
        columns.append((area, den, area[0]-area[1], den[0]-den[1]))

    def floor(a, b):
        # r, q, A_k and D_k are affine. Use endpoint extrema in each
        # signed term separately, including the cross term of -A_k ln D_k.
        def limits(values):
            return sorted(y*values[0]+(1-y)*values[1] for y in (a, b))

        y = min(b, max(a, .5))
        rmin, _ = limits(r)
        _, vmax = limits(volume)
        qmin, qmax = limits(q)
        terms = [1/(y*(1-y)), (dv/vmax)**2, -5*(cross/rmin)**2/qmin, dq*dq/qmax]
        for area, den, da, dd in columns:
            dmin, dmax = limits(den)
            terms.extend((limits(area)[0]*(dd/dmax)**2, min(-2*da*dd/dmin, -2*da*dd/dmax)))
        # Margin for cancellation. This is a numerical screen, not interval arithmetic.
        return fsum(terms)-1e-12*fsum(map(abs, terms))

    return floor


def check_binary_tangent(x, groups, t, profile):
    """Test one liquid against all binary splits, allowing nonconvexity elsewhere."""
    _check_tangent_region(x, groups, t, profile, 0., 1.)


def _check_tangent_region(x, groups, t, profile, left, right):
    """Support test on one interval containing a single point of contact."""
    fix = "Resolve liquid coexistence and its compositions, or supply more precise liquid data."
    check(0 <= left < x < right <= 1, "unresolved binary composition", fix)
    z = [x, 1-x]
    check_group_curvature(z, groups, t)
    mu = [log(v)+g for v, g in zip(z, groups.log_gamma(z, t), strict=True)]

    def gap(y):
        return fsum([profile(y)[0]/(R*t),
                     *(v*(log(v)-m) for v, m in zip(y, mu, strict=True) if v)])

    check(abs(gap(z)) <= 1e-9, "group activity and Gibbs energy disagree", fix)
    check(max(mu) <= 1e-10, "unstable liquid tangent against a pure liquid", fix)
    floor = _binary_curvature_floor(groups, t)
    stack = [(left, x), (x, right)]
    for _ in range(1024):
        if not stack:
            return
        a, b = stack.pop()
        low = floor(a, b)
        check(isfinite(low), "unresolved liquid curvature bound", fix)
        if a <= x <= b and low > 0:
            continue  # g(x) touches its tangent and the entire interval is convex.
        mid = (a+b)/2
        check(a < mid < b, "unresolved liquid tangent", fix)
        y = [mid, 1-mid]
        value = gap(y)
        check(value >= -1e-10, "unstable liquid tangent against another composition", fix)
        p, q = groups.log_gamma(y, t)
        slope = (log(y[0])+p-mu[0])-(log(y[1])+q-mu[1])
        # Integrate the lower curvature bound twice from the midpoint.
        # Minimize the resulting quadratic over the entire interval.
        offsets = [a-mid, b-mid]
        if low > 0 and offsets[0] < -slope/low < offsets[1]:
            offsets.append(-slope/low)
        bound = min(value+d*(slope+.5*low*d) for d in offsets)
        if not isfinite(bound) or bound <= 1e-11:
            stack.extend(((a, mid), (mid, b)))
    raise DomainError("unresolved liquid tangent", fix)


def _ternary_excess_terms(groups, t):
    """Excess Hessian in x0, x1 with x2 = 1-x0-x1, divided by RT."""
    r, q = groups.r, groups.q
    v = getattr(groups, "volume", r)
    columns = []
    for area, energies in zip(zip(*groups.areas), zip(*groups.a), strict=True):
        psi = [exp(-e/t) for e in energies]
        columns.append((area, [dot(row, psi) for row in groups.areas]))

    # Near the point where two liquid contacts merge, separate interval
    # extremes lose cancellations to first order in triangle diameter.
    # Interpolate the entire excess Hessian instead and bound only the
    # second-order remainder. Each term is a symmetric, constant matrix
    # times a(x)/d(x)^p. Both a and d are affine, and a is nonnegative.
    terms = []

    def add(u, w, factor, den, power=1, numerator=None):
        i, j = u[0]-u[2], u[1]-u[2]
        k, l = w[0]-w[2], w[1]-w[2]
        terms.append(((i*k, j*l, (i*l+j*k)/2), factor, den, power, numerator))

    # Expand the shape square in _group_curvature. The residual
    # q ln q changes the coefficient of dq² from -5/q to -4/q.
    add(v, v, 1, v, 2)
    add(r, r, -5, r, 2, q)
    add(r, q, 10, r)
    add(q, q, -4, q)
    for area, den in columns:
        add(den, den, 1, den, 2, area)
        add(area, den, -2, den)
    return terms


def _ternary_excess_intervals(terms, vertices):
    """Enclose each scalar coefficient over the convex hull of the vertices."""
    def limits(values):
        sums = [dot(x, values) for x in vertices]
        return min(sums), max(sums)

    for entries, factor, den, p, numerator in terms:
        d0, d1 = limits(den)
        n0, n1 = limits(numerator) if numerator is not None else (1., 1.)
        a, b = factor*n0/d1**p, factor*n1/d0**p
        yield entries, min(a, b), max(a, b)


def _interpolate_excess(terms, vertices, values):
    """Add vertex excess Hessians in place and bound interpolation error in operator norm."""
    remainder = 0.
    for (u, w, cross), factor, den, p, numerator in terms:
        d = [dot(z, den) for z in vertices]
        a = [dot(z, numerator) for z in vertices] if numerator is not None else [1.]*len(d)
        lo, hi = min(d), max(d)
        # For barycentric weights, E[a f(d)] - E[a] f(E[d])
        # equals cov(a,f(d)) + E[a] times the Jensen gap. Bound
        # covariance by the product of ranges / 4, and the gap
        # by max(f'') times range(d)^2 / 8 for f(d) = d^(-p).
        covariance = (max(a)-min(a))*(lo**-p-hi**-p)/4
        gap = p*(p+1)*(hi-lo)**2/(8*lo**(p+2))
        norm = abs(factor)*(max(abs(u), abs(w))+abs(cross))
        remainder += norm*(covariance+max(a)*gap)
        for row, n, divisor in zip(values, a, d, strict=True):
            z = factor*n/divisor**p
            row[0] += z*u
            row[1] += z*w
            row[2] += z*cross
    return remainder


def _ternary_curvature_floor(groups, t):
    """Bound the smaller eigenvalue of the mixing Hessian in x0, x1 with x2 = 1-x0-x1."""
    terms = _ternary_excess_terms(groups, t)

    def affine(vertices):
        # The tangent to 1/x at each coordinate midrange bounds the
        # positive ideal terms below, including on a simplex edge.
        mids = [(min(s)+max(s))/2 for s in zip(*vertices, strict=True)]
        values = []
        for x in vertices:
            a, b, c = ((2*m-z)/m**2 for m, z in zip(mids, x, strict=True))
            values.append([a+c, b+c, c])
        remainder = _interpolate_excess(terms, vertices, values)
        return min((a+b-hypot(a-b, 2*c))/2 for a, b, c in values)-remainder

    def floor(vertices, *, exchange_upper=False):
        # Ideal Hessian is a sum of positive rank-one terms. Bound each
        # 1/x_i from below, retaining the off-diagonal solvent contribution.
        a, b, c = (1/max(axis) for axis in zip(*vertices, strict=True))
        lower = [a+c, b+c, c]
        upper_cross = c
        # At fixed solute x0 the solvent exchange direction is (0, 1, -1).
        # Its ideal curvature is convex and maximized at a vertex.
        upper = max(1/x[1]+1/x[2] for x in vertices) if exchange_upper else None
        scale = a+b+2*c

        for entries, low, high in _ternary_excess_intervals(terms, vertices):
            for idx, z in enumerate(entries):
                left, right = z*low, z*high
                lower[idx] += min(left, right)
                scale += max(abs(left), abs(right))
                if idx == 1 and upper is not None:
                    upper += max(left, right)
                if idx == 2:
                    upper_cross += max(left, right)

        if upper is not None:
            return upper+1e-12*scale
        u, w, cross = lower
        low = (u+w-hypot(u-w, 2*max(abs(cross), abs(upper_cross))))/2
        if low <= 0 and all(max(s)-min(s) < .25 for s in zip(*vertices, strict=True)):
            low = max(low, affine(vertices))
        return low-1e-12*scale

    return floor


def check_ternary_tangent(x, groups, t, profile, *, second=None):
    """Test the whole simplex, including changes to the solvent ratio."""
    fix = "Resolve liquid coexistence and the composition of each liquid phase."
    check_group_curvature(x, groups, t)
    mu = [log(z)+g for z, g in zip(x, groups.log_gamma(x, t), strict=True)]
    floor = _ternary_curvature_floor(groups, t)

    def gap(y):
        return fsum([profile(y)[0]/(R*t),
                     *(z*(log(z)-m) for z, m in zip(y, mu, strict=True) if z)])

    check(abs(gap(x)) <= 1e-9, "group activity and Gibbs energy disagree", fix)
    check(max(mu) <= 1e-10, "unstable ternary tangent against pure liquid", fix)
    if second is not None:
        check_group_curvature(second, groups, t)
        other = groups.log_gamma(second, t)
        check(abs(gap(second)) <= 1e-9 and all(abs(log(z)+g-m) <= 1e-10
              for z, g, m in zip(second, other, mu, strict=True)), "different liquid tangent planes", fix)
    stack = [((1., 0., 0.), (0., 1., 0.), (0., 0., 1.))]
    for _ in range(16384):
        if not stack:
            return
        tri = stack.pop()
        # Convexity on the hull including the contact suffices. Else
        # bound the tangent distance by a Taylor expansion from the
        # centroid. A concave lower quadratic is minimized at a vertex.
        if floor((*tri, x)) > 0 or (second is not None and floor((*tri, second)) > 0):
            continue
        y = [fsum(axis)/3 for axis in zip(*tri, strict=True)]
        value = gap(y)
        check(value >= -1e-10, "unstable ternary tangent against another composition", fix)
        slope = [log(z)+g-m for z, g, m in zip(y, groups.log_gamma(y, t), mu, strict=True)]
        curvature = floor(tri)
        check(isfinite(curvature), "unresolved ternary curvature bound", fix)
        if all(value+dot([a-b for a, b in zip(vertex, y, strict=True)], slope)
               +.5*min(0., curvature)*sum((vertex[i]-y[i])**2 for i in (0, 1)) > 1e-11
               for vertex in tri):
            continue
        a, b, c = tri
        ab, bc, ca = (tuple((i+j)/2 for i, j in zip(p, q, strict=True))
                      for p, q in ((a, b), (b, c), (c, a)))
        stack.extend(((a, ab, ca), (b, bc, ab), (c, ca, bc), (ab, bc, ca)))
    raise DomainError("unresolved ternary liquid tangent", fix)


def _sample_tangent(x, groups, root, profile):
    fix = "Check directed interactions and resolve liquid separation."
    mu = [log(z)+g for z, g in zip(x, groups.log_gamma(x, root), strict=True)]

    def gap(y):
        # Compare the independently computed bulk Gibbs energy with the
        # tangent at the candidate liquid. A negative difference disproves it.
        return fsum([profile(y)[0]/(R*root),
                     *(v*(log(v)-m) for v, m in zip(y, mu, strict=True) if v)])

    check(abs(gap(x)) <= 1e-9, "group activity and Gibbs energy disagree", fix)
    check_group_curvature(x, groups, root)
    for i in range(len(x)):
        for weight in (.001, .0625, .25, .5, .75, .9375, .999, 1.):
            y = [(1-weight)*v for v in x]
            y[i] += weight
            check(gap(y) >= -1e-9, "unstable liquid tangent at group liquidus", fix)


def _screen_root(x, tm, heats, bracket, paths, data, groups, root):
    """A last solid needs a supporting liquid tangent and no further solid on heating."""
    fix = "Check directed interactions and resolve liquid separation or reentrant phase boundaries."
    profile = Mixture(**data).at(root)
    if len(x) == 2:
        check(abs(x[1]-(1-x[0])) <= 1e-14, "inconsistent binary composition", fix)
        check_binary_tangent(x[0], groups, root, profile)
    else:
        _sample_tangent(x, groups, root, profile)

    # A single bisection can converge below a second solid interval.
    # Check the bracket on both sides, including every crystal switch.
    drive = _CrystalDrive(paths, groups)
    lo, hi = bracket
    probes = {root+(end-root)*w for end in bracket for w in
              (.0001, .01, .0625, .125, .25, .375, .5, .625, .75, .875)}
    probes.update(u for path in paths for u, _ in path if lo < u < hi)
    for t in probes:
        delta = max(log(v)+g+h/R*(1/t-1/m) for v, g, h, m in
                    zip(x, drive.log_gamma(x, t), heats, tm, strict=True))
        check(isfinite(delta) and (delta >= -1e-9 if t < root else delta <= 1e-9),
              "multiple liquidus crossings in bracket", fix)


def path_forecast(x, tm_K, fusion_J_mol, bracket_K, solid_transitions=None, activity=None):
    check(isinstance(x, list) and 1 <= len(x) <= 64 and all(bounded(n, 0, 1) and n > 0 for n in x)
          and all(isinstance(v, list) and len(v) == len(x) and all(bounded(n, 1e-6, 1e9) for n in v)
                  for v in (tm_K, fusion_J_mol)) and isinstance(bracket_K, list) and len(bracket_K) == 2
          and all(bounded(v, 1e-6, 1e6) for v in bracket_K), "invalid transition inputs")
    args = x, tm_K, fusion_J_mol, bracket_K
    result = report(ideal_K=path_liquidus(*args, solid_transitions=solid_transitions),
                    linear_K=dot(x, tm_K), solid_transitions=solid_transitions,
                    basis="One homogeneous liquid, connected pure crystals, constant transition heats.")
    if activity is not None:
        check(isinstance(activity, dict) and activity.keys() == {"counts", "subgroups", "interaction_K"}
              and isinstance(activity["counts"], list) and len(activity["counts"]) == len(x),
              "expected one group inventory per liquid component")
        params = {k: activity[k] for k in ("subgroups", "interaction_K")}
        data = _activity_data(activity["counts"], params, named=False)
        try:
            groups = Groups(**data)
            root = path_liquidus(*args, groups=groups, solid_transitions=solid_transitions)
            _screen_root(x, tm_K, fusion_J_mol, bracket_K, solid_steps(tm_K, solid_transitions), data, groups, root)
        except DomainError:
            raise
        except (ArithmeticError, ValueError, TypeError, KeyError, AttributeError) as exc:
            raise DomainError("unresolved group liquidus", "Check subgroup data and temperature bracket.") from exc
        result["unifac_K"] = root
        result["basis"] += (" Original UNIFAC. Numerical binary tangent bounds, sampled multicomponent "
                            "tangents and sampled thermal crossings cannot certify stability or uniqueness.")
    return result


def second_crystals(tm, heats, transitions):
    """Equivalent intercepts and slopes for low-temperature crystal branches at constant heats."""
    fix = "Use separate calorimetric transition data below fusion, or null for a component with no second form."
    check(isinstance(transitions, list) and len(transitions) == 2 and any(t is not None for t in transitions),
          "expected two entries and at least one solid transition", fix)
    alternate_tm, alternate_heats = list(tm), list(heats)
    for i, item in enumerate(transitions):
        if item is None:
            continue
        check(isinstance(item, dict) and item.keys() == {"transition_K", "transition_J_mol"},
              "expected one solid transition per specified component", fix)
        tt, ht = item["transition_K"], item["transition_J_mol"]
        check(bounded(tt, 150, tm[i]) and tt < tm[i] and bounded(ht, 1, 500000),
              "solid transition must be below fusion with positive heating enthalpy", fix)
        # Add ht/R * (1/T - 1/tt) to the pure-solid drive. The original
        # (high-temperature) form still competes and wins for T above tt.
        alternate_heats[i] = heats[i] + ht
        alternate_tm[i] = alternate_heats[i] / (heats[i]/tm[i] + ht/tt)
    return alternate_tm, alternate_heats


def chain(smiles, *, exploratory=False):
    # Broader than the fragment-card domain. Do not extrapolate the heat model here.
    check(isinstance(exploratory, bool), "exploratory must be boolean")
    match = isinstance(smiles, str) and re.fullmatch(r"(C{6,24})((?:O|\(=O\)O)?)", smiles)
    check(match and (exploratory or (match[2] and len(match[1]) % 2 == 0)), "unsupported crystal series",
          "Use even C6–C24 straight alcohols or acids. Odd chains and n-alkanes require exploratory mode.")
    return len(match[1]), match[2]


def groups(smiles, *, exploratory=False):
    if smiles == "c1ccccc1-c2ccccc2":
        return {"ACH": 10, "AC": 2}
    triester = triglyceride(smiles)
    if triester:
        return triester["groups"]
    n, suffix = chain(smiles, exploratory=exploratory)
    return {"": {"CH3": 2, "CH2": n-2},
            "O": {"CH3": 1, "CH2": n-1, "OH": 1},
            "(=O)O": {"CH3": 1, "CH2": n-2, "COOH": 1}}[suffix]


def reference_geometry(n, counts):
    """Same distance limits for one explicit anchor, an explicit pair and the library selector."""
    distances = [abs(n - i) for i in counts]
    return min(distances) <= 6 and max(distances) <= 8 and max(counts) - min(counts) <= 4


def nearest_pair(n, available):
    """Among admissible pairs minimize the farther distance, then the nearer. Prefer shorter chains."""
    ordered = sorted(set(available) - {n}, key=lambda i: (abs(n - i), i))
    pairs = (pair for pair in combinations(ordered, 2) if reference_geometry(n, pair))
    return min(pairs, default=None, key=lambda pair: (abs(n - pair[1]), abs(n - pair[0]), *pair))


def melting(smiles, references_K, *, exploratory=False, reference_error_K=0.5):
    """Use one fixed offset or interpolate the reciprocal temperature gap with two anchors."""
    n, family = chain(smiles, exploratory=exploratory)
    check(bounded(reference_error_K, 0, 10), "expected a reference perturbation from 0 to 10 K")
    fix = "Supply one or two nearby members of the same family and carbon parity with comparable melting points in K."
    check(isinstance(references_K, dict) and 1 <= len(references_K) <= 2 and smiles not in references_K,
          "expected one or two homologs excluding the target", fix)
    values = {}
    for key, t in references_K.items():
        count, group = chain(key, exploratory=exploratory)
        check(group == family and n % 2 == count % 2 and bounded(t, 150, 400),
              "reference family, parity or temperature mismatch", fix)
        values[count] = t
    counts = sorted(values)
    check(reference_geometry(n, counts), "references too remote", fix)
    if len(counts) == 1:
        scale = (counts[0] + OFFSET) / (n + OFFSET)

        def predict(delta):
            return LIMIT_K - (LIMIT_K - values[counts[0]] - delta) * scale
    else:
        i, j = counts
        check(values[j] - values[i] > max(1, 2 * reference_error_K),
              "melting trend unresolved under reference perturbations", fix)
        weights = ((j - n) / (j - i), (n - i) / (j - i))

        def predict(delta):
            # T grows with the reciprocal gap. For extrapolation the two
            # weights have opposite signs, so the extreme corners are mixed.
            gap = fsum(w / (LIMIT_K - values[k] - (delta if w > 0 else -delta))
                       for k, w in zip(counts, weights))
            check(gap > 0, "reciprocal-gap extrapolation crosses a pole", fix)
            return LIMIT_K - 1 / gap

    low, tm, high = (predict(d) for d in (-reference_error_K, 0, reference_error_K))
    check(150 <= low <= tm <= high <= 400, "unsupported melting range under input perturbations", fix)
    return report(tm_K=tm, reference_carbons=counts, carbon=n, limit_K=LIMIT_K,
                  extrapolated=not counts[0] < n < counts[-1],
                  method="fixed offset 5" if len(counts) == 1 else "local reciprocal gap",
                  reference_error_K=reference_error_K, reference_stress_K=[low, high],
                  warning=f"±{reference_error_K:g} K reference sensitivity only. Model error and crystal form require independent DSC.")

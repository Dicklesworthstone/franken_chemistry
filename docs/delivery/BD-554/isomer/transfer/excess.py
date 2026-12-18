"""Post-reveal Redlich–Kister study. No ternary or quaternary input to the solver."""
import sys
from dataclasses import replace
from itertools import combinations
from math import exp, fsum, isfinite, log, sqrt
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import phase
from phase import check


def path(pure, steps):
    return {k: phase.Phase(replace(p, delta_cp_J_mol_K=p.fusion_J_mol/p.tm_K), steps.get(k, ()))
            for k, p in pure.items()}


def interaction(pair, phases, t, fractions):
    """Infer two dimensionless coefficients from one simultaneous coexistence event."""
    check(len(pair) == len(fractions) == 2 and len(set(pair)) == 2
          and all(0 < z < 1 for z in fractions) and abs(fsum(fractions)-1) < 1e-12
          and 150 < t < min(phases[k].pure.tm_K for k in pair), "invalid binary invariant",
          "Measure the liquid composition and temperature at equilibrium with both pure crystals.")
    x, y = fractions
    u, v = (phases[k].log_sat(t)-log(z) for k, z in zip(pair, fractions, strict=True))
    b = (u/y**2-v/x**2)/2
    a = u/y**2-b*(4*x-1)
    return a, b


def potential(x, terms):
    """g^E/RT, log activity coefficients and unconstrained Hessian of the excess term."""
    n = len(x)
    g, grad, h = 0., [0.]*n, [[0.]*n for _ in range(n)]
    for (i, j), (a, b) in terms.items():
        u, v = x[i], x[j]
        g += u*v*(a+b*(u-v))
        grad[i] += v*(a+b*(2*u-v))
        grad[j] += u*(a+b*(u-2*v))
        h[i][i] += 2*b*v
        h[j][j] -= 2*b*u
        h[i][j] += a+2*b*(u-v)
        h[j][i] = h[i][j]
    offset = g-fsum(z*v for z, v in zip(x, grad, strict=True))
    return g, [v+offset for v in grad], h


def positive(h, upper):
    """Cholesky on the basis e_i - e_last, including an ideal Hessian lower bound."""
    n = len(h)
    for i, u in enumerate(upper):
        h[i][i] += 1/u
    lower = [[0.]*(n-1) for _ in range(n-1)]
    for i in range(n-1):
        for j in range(i+1):
            value = h[i][j]-h[i][-1]-h[-1][j]+h[-1][-1]
            value -= fsum(lower[i][k]*lower[j][k] for k in range(j))
            if i == j:
                if not isfinite(value) or value <= 1e-9:
                    return False
                lower[i][j] = sqrt(value)
            else:
                lower[i][j] = value/lower[j][j]
    return True


def stability(n, terms):
    """Bound curvature on the whole simplex by bisecting the longest edge as needed.

    On each cell H_ex is affine, and 1/x_i >= 1/max_vertex(x_i). Positive tangent
    forms at every vertex with this common lower diagonal imply positivity inside.
    This is a floating point screen, not an interval certificate.
    """
    vertices = [[float(i == j) for i in range(n)] for j in range(n)]
    cells, stack = 0, [(vertices, 0)]
    while stack:
        cell, depth = stack.pop()
        upper = list(map(max, zip(*cell, strict=True)))
        cells += 1
        if all(positive(potential(v, terms)[2], upper) for v in cell):
            continue
        check(depth < 18 and cells < 8192, "liquid stability unresolved",
              "Test for liquid demixing or use a multiphase free energy calculation.")
        _, i, j = max((fsum((u-v)**2 for u, v in zip(cell[i], cell[j], strict=True)), i, j)
                      for i, j in combinations(range(n), 2))
        midpoint = [(u+v)/2 for u, v in zip(cell[i], cell[j], strict=True)]
        for end in (i, j):
            child = cell.copy()
            child[end] = midpoint
            stack.append((child, depth+1))
    return cells


def solve(phases, terms):
    """Find one liquid in equilibrium with all pure solids. Check every chemical potential."""
    n = len(phases)
    check(2 <= n <= 4 and set(terms) == set(combinations(range(n), 2)) and
          all(len(values) == 2 and all(isfinite(v) and abs(v) <= 10 for v in values) for values in terms.values()),
          "invalid interaction matrix", "Supply one ordered pair of supported coefficients per binary.")
    cells = stability(n, terms)
    x = [1/n]*n
    for _ in range(200):
        gamma = potential(x, terms)[1]
        def amounts(t, coefficients=gamma):
            return [exp(p.log_sat(t)-lg) for p, lg in zip(phases, coefficients, strict=True)]
        t = phase.crossing(lambda temp: fsum(amounts(temp))-1, max(p.pure.tm_K for p in phases))
        y = amounts(t)
        errors = [log(z)+lg-p.log_sat(t) for z, lg, p in zip(x, gamma, phases, strict=True)]
        if max(map(abs, errors)) < 1e-11 and abs(fsum(x)-1) < 1e-12:
            return phase.report(C=t-273.15, x=x, cells=cells, max_residual=max(map(abs, errors)))
        x = [(u+v)/2 for u, v in zip(x, y, strict=True)]
    check(False, "equilibrium iteration failed", "Resolve activities and solve full coexistence equations.")


def extrapolate(phases, binaries, key):
    terms = {}
    for i, j in combinations(range(len(key)), 2):
        pair = key[i]+key[j]
        check(pair in binaries, "missing binary", "Supply all binary eutectics in order.")
        row = binaries[pair]
        terms[i, j] = interaction(pair, phases, row["C"]+273.15, row["x"])
    return solve([phases[k] for k in key], terms)

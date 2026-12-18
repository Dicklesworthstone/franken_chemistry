"""Conditional tangent-plane search on a ternary simplex with explicit lever witnesses."""

import sys
from fractions import Fraction as F
from itertools import combinations
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import melt_window as mw
import route_phases as phases
from route_uncertainty import log_bound
from thermal_estimates import DomainError, check, report

FIX = "Complete every phase domain, identify the solid solutions and bound Gibbs energies on the same tangent plane."
REFINE = "Refine the unresolved composition cells or measure the listed phases before choosing a single liquid."
RT = F(str(mw.R)) * F("281.15")
X = (F(1, 4), F(1, 4), F(1, 2))
VERTICES = tuple(tuple(F(i == j) for i in range(3)) for j in range(3))
LIQ = "liquid_split"


def normalized(v):
    return tuple(F(x, sum(v)) for x in v)


def strings(v):
    return list(map(str, v))


def blend(a, b, w):
    return tuple(w * u + (1 - w) * v for u, v in zip(a, b, strict=True))


def entropy_term(x, center, upper):
    # Relative entropy per coordinate, continuous at zero. Minimum zero at center.
    if x == 0:
        return center
    return x * F(log_bound(x / center, upper)) - x + center


def polynomial(q, coeff):
    a, b, c = coeff
    return q * (a + q * (b + q * c))


def liquid(x, coeff, upper=True):
    check(len(x) == 3 and sum(x) == 1 and min(x) >= 0, "composition outside simplex", FIX)
    return RT * sum(entropy_term(v, w, upper) for v, w in zip(x, X, strict=True)) + polynomial(
        (x[0] - x[1]) ** 2, coeff
    )


def bound(cell, coeff):
    entropy = F()
    for axis, w in zip(zip(*cell, strict=True), X, strict=True):
        entropy += entropy_term(min(max(w, min(axis)), max(axis)), w, False)
    values = [m - t for m, t, _ in cell]
    lo = F() if min(values) <= 0 <= max(values) else min(v * v for v in values)
    hi = max(v * v for v in values)
    p = sum(min(k * lo**i, k * hi**i) for i, k in enumerate(coeff, 1))
    # D(x||X) >= ||x-X||²/2 >= (x_M-x_T)²/4, also on closed faces by continuity.
    a, b, c = coeff
    slope = RT / 4 + a + min(b * lo, b * hi) + min(c * lo**2, c * hi**2)
    return max(RT * entropy + p, min(slope * lo, slope * hi))


def divide(cell):
    a, b, c = cell
    d, e, f = (blend(u, v, F(1, 2)) for u, v in ((a, b), (b, c), (c, a)))
    return [(a, d, f), (b, e, d), (c, f, e), (d, e, f)]


def lever(name, y, upper, coeff):
    """Exhibit a finite alternative. The complementary phase is always on the liquid branch."""
    w = min(t / v for t, v in zip(X, y, strict=True) if v) / 2
    for _ in range(64):
        other = tuple((u - w * v) / (1 - w) for u, v in zip(X, y, strict=True))
        high = liquid(other, coeff)
        change = w * upper + (1 - w) * high
        if change < 0:
            check(blend(y, other, w) == X and min(other) >= 0, "species mismatch", FIX)
            return {
                "phase": name,
                "fraction": str(w),
                "composition": strings(y),
                "complement": strings(other),
                "upper_J_mol": strings([upper, high]),
                "total_upper_J_mol": str(change),
            }
        w /= 2
    return None


def finite(points):
    """Minimum G of finite phases at X by a checked rational LP."""
    check(
        1 <= len(points) <= 24 and all(len(x) == 3 and min(x) >= 0 and sum(x) == 1 for x, _ in points),
        "bad finite phases",
        FIX,
    )
    A, b = [], []
    for i in range(3):
        for sign in (-1, 1):
            A.append([sign * x[i] for x, _ in points])
            b.append(sign * X[i])
    energy = [g for _, g in points]
    limits = mw.region_extrema(A, b, energy, iter(range(2048)))
    check(limits is not None, "infeasible finite balance", FIX)
    return sum(w * g for w, g in zip(limits[0], energy, strict=True))


def determinant(a, b, c):
    return sum(a[i] * (b[i - 2] * c[i - 1] - b[i - 1] * c[i - 2]) for i in range(3))


def triangles(points):
    """Independent finite oracle for pools spanning the simplex, including the three vertices."""
    check(
        3 <= len(points) <= 24 and all(any(x == v for x, _ in points) for v in VERTICES),
        "missing lever vertices",
        FIX,
    )
    values = []
    for (a, g), (b, h), (c, k) in combinations(points, 3):
        d = determinant(a, b, c)
        if not d:
            continue
        weights = determinant(X, b, c) / d, determinant(a, X, c) / d, determinant(a, b, X) / d
        if min(weights) >= 0:
            values.append(sum(w * y for w, y in zip(weights, (g, h, k), strict=True)))
    check(values, "no feasible lever triangle", FIX)
    return min(values)


def example(mode):
    check(
        mode in ("stable", "remote", "mixed", "tie", "unknown", "cutoff", "solution"), "unsupported fixture", FIX
    )
    coeff = (-300, 0, 0)
    if mode in ("remote", "cutoff"):
        coeff = (1000, -25000, 24500)
    cards = {}
    for name, f in phases.FORMULAS.items():
        n = sum(f)
        value = -2 if mode == "mixed" and name == "3:2" else 0 if mode == "tie" and name == "1:3" else 50
        cards[name] = (normalized(f), F(n * value) / n)
    cards["other_solid"] = (normalized((1, 1, 1)), F(30))
    # Continuous solid solutions on declared binary segments. Quadratic Bernstein coefficients.
    for i, name in enumerate(phases.SOLUTIONS):
        start = normalized((i, 4 - i, 0))
        end = normalized((1 + i, 3 - i, 0))
        cards[name] = (start, end, (F(10), F(-20 if mode == "solution" and i == 0 else 1), F(10)))
    if mode == "unknown":
        cards.pop("M-in-1:3")
    return cards, tuple(map(F, coeff))


def solid(card):
    if len(card) == 2:
        return card
    x, y, (a, b, c) = card
    # Check the endpoints and the unique interior stationary point if it is a minimum.
    u = [F(0), F(1)]
    if a - 2 * b + c > 0:
        t = (a - b) / (a - 2 * b + c)
        if 0 < t < 1:
            u.append(t)
    t = min(u, key=lambda v: a * (1 - v) ** 2 + 2 * b * v * (1 - v) + c * v**2)
    return blend(y, x, t), a * (1 - t) ** 2 + 2 * b * t * (1 - t) + c * t * t


def search(mode, budget=256):
    return assess(*example(mode), budget=budget, mode=mode)


def assess(cards, coeff, *, budget=256, mode="custom"):
    """Synthetic inputs are rational differences from the target tangent in J/mol constituent."""
    check(type(budget) is int and 1 <= budget <= 1024, "invalid cell allowance", REFINE)
    required = set(phases.register()["phases"]) - {LIQ}
    check(
        isinstance(cards, dict)
        and set(cards) <= required
        and isinstance(coeff, tuple)
        and len(coeff) == 3
        and all(isinstance(x, F) for x in coeff),
        "unrecognized phase or polynomial",
        FIX,
    )
    for name, card in cards.items():
        solution = name in phases.SOLUTIONS
        check(
            isinstance(card, tuple)
            and len(card) == (3 if solution else 2)
            and all(
                isinstance(x, tuple)
                and len(x) == 3
                and all(isinstance(v, F) for v in x)
                and min(x) >= 0
                and sum(x) == 1
                for x in card[:-1]
            ),
            "missing phase domain",
            FIX,
        )
        if solution:
            check(
                card[0] != card[1]
                and isinstance(card[2], tuple)
                and len(card[2]) == 3
                and all(isinstance(v, F) for v in card[2]),
                "missing solid solution range",
                FIX,
            )
        else:
            check(
                isinstance(card[1], F)
                and (name not in phases.FORMULAS or card[0] == normalized(phases.FORMULAS[name])),
                "inconsistent formula",
                FIX,
            )
    missing = sorted(required - set(cards))
    # Keep the exact solid minima and all pending liquid cells in the lower bound.
    minima = {k: solid(card) for k, card in cards.items()}
    solid_floor = min((g for _, g in minima.values()), default=F(0))
    pending = [(bound(VERTICES, coeff), VERTICES)]
    visited = 0
    witness = None
    contacts = []
    for name, (x, g) in minima.items():
        if g == 0:
            contacts.append(name)
        if g < 0:
            witness = lever(name, x, g, coeff)
            if witness:
                break
    while not witness and pending and visited < budget:
        pending.sort(key=lambda item: item[0], reverse=True)
        floor, cell = pending.pop()
        visited += 1
        if floor >= 0:
            continue
        for x in cell:
            high = liquid(x, coeff)
            if high < 0:
                witness = lever(LIQ, x, high, coeff)
                if witness:
                    break
        if witness:
            pending.append((floor, cell))
            break
        pending.extend((bound(child, coeff), child) for child in divide(cell))
    lower = min([F(0), solid_floor] + [v for v, _ in pending])
    upper = F(witness["total_upper_J_mol"]) if witness else F()
    check(lower <= upper, "inverted energy bounds", FIX)
    points = [(X, F(0)), *((x, liquid(x, coeff)) for x in VERTICES), *minima.values()]
    if witness:
        points.extend(
            (tuple(map(F, witness[k])), F(g))
            for k, g in zip(("composition", "complement"), witness["upper_J_mol"], strict=True)
        )
    oracle = finite(points)
    check(oracle == triangles(points) and lower <= oracle <= upper, "finite hull disagreement", FIX)
    unresolved = bool(missing) or (not witness and lower < 0)
    status = (
        "lower alternative"
        if witness
        else "unresolved"
        if unresolved
        else "support with tie"
        if contacts
        else "conditional support"
    )
    limiting = min(pending, key=lambda item: item[0])[1] if pending and lower < 0 else None
    return report(
        scope="synthetic tangent plane at 281.15 K and 101 kPa only",
        mode=mode,
        status=status,
        target_MTC=strings(X),
        coefficients_J_mol=strings(coeff),
        liquid_domain="closed MTC simplex",
        solid_domains={k: [strings(x) for x in v[:-1]] for k, v in cards.items()},
        minima_J_mol={k: str(g) for k, (_, g) in minima.items()},
        minimum_locations={k: strings(x) for k, (x, _) in minima.items()},
        solid_coefficients_J_mol={k: strings(v[-1]) if len(v) == 3 else [str(v[-1])] for k, v in cards.items()},
        missing=missing,
        ties=contacts,
        budget=budget,
        visited=visited,
        pending=len(pending),
        limiting_cell=[strings(x) for x in limiting] if limiting else None,
        included_gap_J_mol=strings((lower, upper)),
        witness=witness,
        finite_hull_upper_J_mol=str(oracle),
        stop=DomainError("missing phase" if missing else "unresolved support", FIX if missing else REFINE).detail
        if unresolved
        else None,
    )


def controls():
    return report(
        scope="model checks only",
        physical=phases.register(),
        controls={
            m: search(m, 1 if m == "cutoff" else 256)
            for m in ("stable", "remote", "mixed", "tie", "unknown", "cutoff", "solution")
        },
    )


if __name__ == "__main__":
    def main():
        check(len(sys.argv) == 1, "expected no arguments", FIX)
        return controls()

    phases.crystal.trial.run(main)

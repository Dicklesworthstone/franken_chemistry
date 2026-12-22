"""Conditional diacid heat and phase tests. All compositions, including the ALT alternatives, are exposed."""

import argparse
import json
import subprocess
import sys
import warnings
from fractions import Fraction
from functools import lru_cache
from itertools import combinations, product
from math import log, prod
from pathlib import Path

import numpy as np
from scipy.optimize import OptimizeWarning, linprog

sys.path.insert(0, str(Path(__file__).resolve().parent))
import branches
import closure
import endpoint
import excess
import phase
import pure
import records
from phase import check

PAIRS = tuple(map("".join, combinations("ALNT", 2)))
TRIPLES = tuple(map("".join, combinations("ALNT", 3)))
R = phase.R / 1000  # kJ / (mol K)
TOL = 1e-7
FIX = "Check phases, input coordinates and numerical conditioning before comparing models."


@lru_cache(maxsize=8)
def competitors(n):
    """Same tenth-grid binary and ternary liquid alternatives as the original inverse problem."""
    check(n in (3, 4), "invalid liquid grid", FIX)
    return tuple(
        tuple(v / 10 for v in y)
        for y in product(range(11), repeat=n)
        if sum(y) == 10 and 2 <= sum(v > 0 for v in y) <= 3
    )


def fields(key, x, t, solids, anchors):
    """Affine partial molar energies and heats in kJ/mol. Each first column is a fixed contribution.

    Zero components are permitted only to compute a total at a boundary. Their chemical potentials
    are undefined. The zero placeholder for their log term drops out of the weighted sum.
    """
    check(
        "".join(sorted(set(key))) == key
        and set(key) <= set("ALNT")
        and 2 <= len(key) == len(x)
        and min(x) >= 0
        and abs(sum(x) - 1) <= 1e-10
        and 150 < t < 600,
        "invalid coexistence state",
        FIX,
    )
    n = len(key)
    mu, heat = np.zeros((2, n, 21))
    for i, k in enumerate(key):
        mu[i, 0] = R * t * ((log(x[i]) if x[i] else 0) - solids[k].log_sat(t))
        heat[i, 0] = closure.fusion(solids[k], t) / 1000

    # For a degree-d monomial f(x), d(n*f)/dn_i = df/dx_i + (1-d)*f.
    for i, j in combinations(range(n), 2):
        pair = key[i] + key[j]
        p = 1 + PAIRS.index(pair)
        tb, a, b = anchors[pair]
        u, v = x[i], x[j]
        heat[:, p] = -u * v
        heat[i, p] += v
        heat[j, p] += u
        heat[:, p + 6] = -2 * u * v * (u - v)
        heat[i, p + 6] += v * (2 * u - v)
        heat[j, p + 6] += u * (u - 2 * v)
        mu[:, 0] += R * t * (a * heat[:, p] + b * heat[:, p + 6])
        mu[:, p] = (1 - t / tb) * heat[:, p]
        mu[:, p + 6] = (1 - t / tb) * heat[:, p + 6]
    for group in combinations(range(n), 3):
        p = 13 + TRIPLES.index("".join(key[i] for i in group))
        heat[:, p + 4] = -2 * prod(x[i] for i in group)
        for i in group:
            heat[i, p + 4] += prod(x[j] for j in group if j != i)
        mu[:, p] = (t / 350) * heat[:, p + 4]
        mu[:, p + 4] = (1 - t / 350) * heat[:, p + 4]
    return mu, heat


def system(solids, pairs, observations):
    anchors = {
        k: (d["C"] + 273.15, *excess.interaction(k, solids, d["C"] + 273.15, d["x"]))
        for k, d in pairs.items()
    }
    eq, errors, support, signs, unknown = [], [], [], [], []
    for k, d in (pairs | observations).items():
        x, t = d["x"], d["C"] + 273.15
        check(min(x) > 0, "absent constituent at claimed coexistence", FIX)
        mu, partial = fields(k, x, t, solids, anchors)
        signs.extend(partial)
        if len(k) == 2:
            check(np.max(np.abs(mu)) <= 1e-10, "binary anchor drift", FIX)
            continue
        eq.extend(mu)
        mass = sum(records.molar_mass(a) * z for a, z in zip(k, x, strict=True))
        total = 1000 * (x @ partial) / mass
        if k in ("LNT", "ANT"):
            h, u = d["heat"]
            check(u > 0, "missing heat interval", FIX)
            total[0] -= h
            errors.append(total / u)
        if k in ("ALT", "ALNT"):
            unknown.append(total)
        for y in competitors(len(k)):
            trial, _ = fields(k, y, t, solids, anchors)
            support.append(y @ trial)
    return tuple(np.array(a) for a in (eq, errors, support, signs, unknown))


def rank(a):
    singular = np.linalg.svd(a, compute_uv=False)
    return int(sum(singular > singular[0] * 1e-10))


def structure(eq, errors, unknown):
    augmented = np.vstack((eq, errors))
    m = augmented[:, 1:]
    solution = np.linalg.lstsq(m, -augmented[:, 0], rcond=1e-10)[0]
    residual = np.max(abs(m @ solution + augmented[:, 0]))
    check(residual <= TOL, "heat center equalities failed", FIX)
    extended = np.vstack((m, unknown[:, 1:]))
    return {
        "rank_mu": rank(eq[:, 1:]),
        "rank_with_heats": rank(m),
        "free_heat_directions": rank(extended) - rank(m),
        "equality_residual": float(residual),
    }


def exact_lower(e, d, a, b, cost, active):
    """Certify a lower bound for the supplied float rows, treating each as an exact rational.

    Stack all equality normals and the proposed active inequality normals. Express the objective
    as their linear combination. Only a nonpositive weight may multiply an upper bound.
    """
    normals = np.vstack((e, a[active]))
    rhs = np.r_[d, b[active]]
    count = len(rhs)
    check(count <= len(cost), "too many candidate multipliers", FIX)
    system = [list(map(Fraction.from_float, map(float, row))) for row in np.column_stack((normals.T, cost))]
    for i in range(count):
        pivot = next((j for j in range(i, len(system)) if system[j][i]), None)
        check(pivot is not None, "dependent certificate rows", FIX)
        system[pivot], system[i] = system[i], system[pivot]
        factor = system[i][i]
        system[i] = [v / factor for v in system[i]]
        for j, row in enumerate(system):
            if j != i and row[i]:
                system[j] = [v - row[i] * q for v, q in zip(row, system[i], strict=True)]
    check(all(not any(row) for row in system[count:]), "objective outside certificate span", FIX)
    coefficients = [row[-1] for row in system[:count]]
    check(all(v <= 0 for v in coefficients[len(e) :]), "incompatible dual signs", FIX)
    return sum(v * Fraction.from_float(float(r)) for v, r in zip(coefficients, rhs, strict=True))


def certify(e, d, a, b, cost, active, target):
    # Without ALT the heat ambiguity can leave a one-dimensional family of primal optima.
    # A zero multiplier at solver precision need not be zero for the rounded equations.
    missing = len(cost) - len(e) - len(active)
    check(missing in (0, 1), "unexpected constraint degeneracy", FIX)
    basis = np.vstack((e, a[active]))
    candidates = (
        [active]
        if not missing
        else [
            np.append(active, i)
            for i in range(len(a))
            if i not in active and rank(np.vstack((basis, a[i]))) == len(cost)
        ]
    )
    for chosen in candidates:
        try:
            bound = exact_lower(e, d, a, b, cost, chosen)
        except endpoint.audit.DomainError:
            continue
        if abs(float(bound) - target) <= TOL:
            return chosen, bound
    raise endpoint.audit.DomainError("could not reproduce numerical optimum", FIX)


def minimize(eq, constraints, weights, labels=()):
    """Rows are affine energy margins, relaxed by weights * radius. Check the dual lower bound."""
    a = np.column_stack((-constraints[:, 1:], -weights))
    b = constraints[:, 0]
    e, d = np.column_stack((eq[:, 1:], np.zeros(len(eq)))), -eq[:, 0]
    cost = np.eye(21)[-1]
    with warnings.catch_warnings():
        # SciPy forwards this HiGHS option. Only silence that exact compatibility warning.
        warnings.filterwarnings(
            "ignore", message=r"Unrecognized options detected: .*'threads': 1.*", category=OptimizeWarning
        )
        out = linprog(
            cost,
            A_ub=a,
            b_ub=b,
            A_eq=e,
            b_eq=d,
            method="highs-ds",
            bounds=[(None, None)] * 20 + [(0, None)],
            options={
                "threads": 1,
                "primal_feasibility_tolerance": 1e-9,
                "dual_feasibility_tolerance": 1e-9,
            },
        )
    check(out.success, "linear program could not establish a bound", FIX)
    dual, multiplier = out.ineqlin.marginals, out.eqlin.marginals
    gradient = cost - a.T @ dual - e.T @ multiplier
    gap = abs(out.fun - b @ dual - d @ multiplier)
    residual = max(
        max(abs(e @ out.x - d)),
        max(a @ out.x - b),
        -out.x[-1],
        max(dual),
        -gradient[-1],
        max(abs(gradient[:-1])),
        gap,
    )
    check(np.isfinite(residual) and residual <= TOL, "inconsistent primal or dual residual", FIX)
    witness = {}
    if labels:
        check(len(labels) == len(a), "missing constraint name", FIX)
        selected, bound = certify(e, d, a, b, cost, np.where(dual < -1e-10)[0], out.fun)
        witness = {
            "certificate_rows": [labels[i] for i in selected],
            "lower_millionths": int(bound * 1000000 // 1),
        }
    return float(out.fun), float(residual), witness


def screen(eq, errors, restrictions, labels=()):
    # Always check feasibility without heat targets. A finite common relaxation gives a numerical
    # margin even if NO choice of the two measured heats can make these constraints consistent.
    margin, residual, _ = minimize(eq, restrictions, np.ones(len(restrictions)))
    if margin > TOL:
        return {"minimum_relaxation_kJ_mol": margin, "residual": residual, "minimum_heat_radii": None}
    rows = np.vstack((restrictions, errors, -errors))
    radius, error, witness = minimize(
        eq, rows, np.r_[np.zeros(len(restrictions)), np.ones(2 * len(errors))], labels
    )
    return {
        "minimum_relaxation_kJ_mol": margin,
        "minimum_heat_radii": radius,
        "residual": max(residual, error),
        **witness,
    }


def ant_lower(eq, signs, names, composition):
    """Direct bound on ANT heat. Uses no heat observations, tolerances, support samples or solver."""
    x = np.array(composition)
    mass = sum(records.molar_mass(k) * z for k, z in zip("ANT", x, strict=True))
    total = (x @ signs[[names.index("ANT/" + k) for k in "ANT"]]) * 1000 / mass
    outputs = {}
    for fourth in ("LNT/T", "ALNT/T"):
        subset = ["AN/A", "NT/T", "ALT/A", fourth]
        picked = signs[[names.index(n) for n in subset]]
        try:
            lower = exact_lower(eq[:, 1:], -eq[:, 0], -picked[:, 1:], picked[:, 0], total[1:], np.arange(4))
        except endpoint.audit.DomainError as error:
            outputs[fourth] = error.detail
            continue
        # Round DOWN at the final step only. Use integers to preserve the lower bound in JSON.
        outputs[fourth] = {"floor_mJ_g": int((lower + Fraction(float(total[0]))) * 1000 // 1)}
    return outputs


def evaluate(solids, pairs, observations):
    eq, errors, support, signs, unknown = system(solids, pairs, observations)
    names = [k + "/" + a for k in (pairs | observations) for a in k]
    names += [
        k + "/" + side for side in ("heat_low", "heat_high") for k in observations if k in ("ANT", "LNT")
    ]
    direct = ant_lower(eq, signs, names, observations["ANT"]["x"]) if "ALT" in observations else {}
    return dict(
        structure(eq, errors, unknown),
        supports=len(support),
        partial_heats=len(signs),
        ANT_lower=direct,
        support_only=screen(eq, errors, support),
        signs_only=screen(eq, errors, signs, names),
        joint=screen(eq, errors, np.vstack((support, signs))),
    )


def sources(work, supplement):
    _, old, alternate, _ = endpoint.old_sources(work, supplement)
    table, curve, *_ = endpoint.appendix_data(supplement)
    q = work / "quarantine"
    name = records.LINEAR
    solids = excess.path({**pure.project(q, name), **pure.project(q, "je400686f")}, records.transitions(q))
    diagrams = records.read(q, name).diagrams
    data = branches.abstracts(branches.pinned_json(q / (name + ".json"), records.PINS[name]), diagrams)
    variants = {}
    for key in ("AN", "AT", "NT"):
        temp, x = data[key]
        variants[key] = [old[key], {"C": temp - 273.15, "x": [x, 1 - x]}]
    variants["AN"].append(alternate)
    choices = {}
    for tag in product(*(range(len(items)) for items in variants.values())):
        use = {k: v[i] for (k, v), i in zip(variants.items(), tag, strict=True)}
        choices["".join(map(str, tag))] = {k: use.get(k, old[k]) for k in PAIRS}
    higher = {k: old[k] for k in ("ANT", "LNT", "ALN", "ALNT")}
    return solids, choices, higher, {"A1.12": table["ALT"], "B2.8": curve}


def run(work, supplement):
    solids, choices, higher, readings = sources(work, supplement)
    trials = {}
    for tag, pairs in choices.items():
        case = {"baseline": evaluate(solids, pairs, higher)}
        for name, d in readings.items():
            for stress in (False, True):
                points = dict(higher, ALT=d)
                if stress:
                    points["LNT"] = dict(points["LNT"], C=points["LNT"]["C"] - 0.04)
                case[name + ("_LNT_minus_0.04K" if stress else "")] = evaluate(solids, pairs, points)
        trials[tag] = case
    return phase.report(
        exposed=True,
        independent_custody=False,
        trials=trials,
        model="20 coefficients at fixed coordinates, pure solid references, finite support grid",
        unscored_heats=["ALT", "ALNT"],
    )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("work", type=Path)
    parser.add_argument("supplement", type=Path)
    args = parser.parse_args()
    try:
        print(json.dumps(run(args.work, args.supplement), allow_nan=False, sort_keys=True, indent=2))
    except endpoint.audit.DomainError as error:
        print(json.dumps(error.detail), file=sys.stderr)
        return 2
    except (
        OSError,
        LookupError,
        ValueError,
        ArithmeticError,
        np.linalg.LinAlgError,
        subprocess.SubprocessError,
    ):
        print(
            json.dumps(
                phase.report(
                    refusal="FCHEM-RUNG-OUT-OF-DOMAIN", cause="incomplete phase or heat replay", fix=FIX
                )
            ),
            file=sys.stderr,
        )
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())

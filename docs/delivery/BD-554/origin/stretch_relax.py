"""Estimate pair-induced bond relaxation in the same quadrature basis as the independent average."""

import json
import sys
from pathlib import Path

import numpy as np
from scipy.interpolate import CubicSpline
from scipy.linalg import eigh_tridiagonal

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import score
import stretch_bond as bond
import stretch_check as cp
import stretch_lock as plan
from study import check, refusal, report


def radial_grid(lock, energies):
    radii = np.asarray(lock["bond_A"])
    steps = lock["steps"][-1]
    u = (np.asarray(energies) - min(energies)) * lock["hartree_K"]
    state, x, p = bond.solve(radii, u, lock["kinetic_K_A2"], steps)
    kinetic = lock["kinetic_K_A2"] / ((radii[-1] - radii[0]) / steps) ** 2
    return state, x, p, CubicSpline(radii, u)(x), kinetic


def band(lock, x, u, t, props):
    """J-dependent stretch ground levels. Use the same J=0 zero in both free sums."""
    j = np.arange(13)
    spin = j * (j + 1)
    levels = np.empty(len(spin))
    probabilities = np.empty((len(spin), len(x)))
    for k, s in enumerate(spin):
        e, v = eigh_tridiagonal(
            u + 2 * t + lock["kinetic_K_A2"] * s / x**2,
            np.full(len(x) - 1, -t),
            select="i",
            select_range=(0, 0),
        )
        levels[k] = e[0]
        probabilities[k] = v[:, 0] ** 2
    levels -= levels[0]
    rigid = spin * lock["kinetic_K_A2"] / props["effective_A"] ** 2
    rows = []
    for temp in plan.T:
        for parity in (0, 1):

            def partition(energy, stop=12, temp=temp, parity=parity):
                return float(((2 * j + 1) * np.exp(-energy / temp))[parity : stop + 1 : 2].sum())

            direct = partition(levels)
            approx = partition(rigid)
            check(direct > 0 and approx > 0, "empty rotational partition")
            truncation = 1 - partition(levels, 10) / direct
            error = approx / direct - 1
            rows.append(
                {
                    "T_K": temp,
                    "parity": parity,
                    "radial": direct,
                    "rigid": approx,
                    "relative_error": error,
                    "truncation": truncation,
                    "within": abs(error) <= 0.05 and abs(truncation) <= 1e-6,
                }
            )
    return {
        "ground_band_K": levels.tolist(),
        "rigid_K": rigid.tolist(),
        "partitions": rows,
        "within": all(row["within"] for row in rows),
    }, probabilities


def basis(x, p, t, rule):
    """Return the projected free stretch in the orthonormal basis of Gaussian nodes.

    Write each trial function as u0 f. For a tridiagonal radial kinetic operator
    with off-diagonal -t, the ground-state equation cancels all on-site terms.
    The bilinear form of H-E0 is sum t u0_i u0_(i+1) Δf_i Δg_i.
    """
    y, w = np.asarray(rule["length_A"]), np.asarray(rule["weight"])
    n = len(y)
    check(
        2 <= n <= 4
        and w.shape == (n,)
        and np.all(w > 0)
        and abs(sum(w) - 1) < 1e-12
        and np.all(np.diff(y) > 0)
        and x.shape == p.shape
        and np.all(p >= 0)
        and t > 0,
        "invalid radial projection",
    )
    # At the quadrature nodes, sqrt(w_i) f_j(y_i) is the identity.
    f = np.ones((len(x), n))
    for i in range(n):
        for j in range(n):
            if i != j:
                f[:, i] *= (x - y[j]) / (y[i] - y[j])
        f[:, i] /= np.sqrt(w[i])
    check(np.max(abs((f.T * p) @ f - np.eye(n))) < 1e-10, "nonorthogonal stretch trial functions")
    g = np.diff(f, axis=0)
    h = (g.T * (t * np.sqrt(p[:-1] * p[1:]))) @ g
    check(np.max(abs(h @ np.sqrt(w))) < 1e-8, "lost free vibrational ground state")
    return h


def relaxed(h, interaction):
    """Relative pair energy in the product basis. An additive potential stays separable."""
    n = len(h)
    check(
        h.shape == interaction.shape == (n, n)
        and np.isfinite(interaction).all()
        and np.max(abs(h - h.T)) < 1e-9,
        "invalid product Hamiltonian",
    )
    eye = np.eye(n)
    return float(np.linalg.eigvalsh(np.kron(h, eye) + np.kron(eye, h) + np.diag(interaction.ravel()))[0])


def field(data, lock, i, r, n):
    a, b, *_ = lock["coarse"][i]

    def value(j, k):
        if j > k and a == b:
            j, k = k, j
        return data["coarse", i, r, n, j, k][3]

    return np.asarray([[value(j, k) for k in range(n)] for j in range(n)])


def thermal_weights(x, p, rule):
    """Integrate the cardinal polynomials on Gaussian nodes against a different radial law."""
    y = np.asarray(rule["length_A"])
    n = len(y)
    check(
        x.shape == p.shape
        and np.all(p >= 0)
        and abs(p.sum() - 1) < 1e-11
        and np.all(np.diff(y) > 0)
        and 2 <= n <= 4,
        "invalid rotating bond distribution",
    )
    weights = np.empty(n)
    for i in range(n):
        others = y[np.arange(n) != i]
        weights[i] = p @ np.prod((x[:, None] - others) / (y[i] - others), axis=1)
    check(
        np.all(weights > 0) and all(abs(weights @ (y**j) - p @ (x**j)) < 1e-10 for j in range(n)),
        "unsupported thermal projection",
    )
    return weights


def rotating(lock, state, x, probabilities, data, free, tests):
    """Keep the rotor paths fixed. Change just the marginal law used to average the two bonds."""
    j = np.arange(13)
    rules = state["rules"]
    for n in plan.ORDERS:
        rule = rules[str(n)]
        check(
            np.max(abs(thermal_weights(x, probabilities[0], rule) - rule["weight"])) < 1e-10,
            "failed J=0 recovery",
        )
    records = []
    for temp in plan.T:
        levels = (2 * j + 1) * np.exp(-np.array(free["ground_band_K"]) / temp)
        fractions = np.empty_like(levels)
        for parity, share in enumerate((1 - lock["odd_fraction"], lock["odd_fraction"])):
            part = levels[parity::2]
            check(part.sum() > 0, "unresolved thermal weights")
            fractions[parity::2] = share * part / part.sum()
        p = fractions @ probabilities
        weights = {n: thermal_weights(x, p, rules[str(n)]) for n in plan.ORDERS}

        def shift(i, r, n, weights=weights):
            v = field(data, lock, i, r, n)
            w = np.asarray(rules[str(n)]["weight"])
            q = weights[n]
            return float(q @ v @ q - w @ v @ w)

        grid = [[shift(i, r, 2) for r in plan.R] for i in range(9)]
        comparisons = []
        for row in tests:
            i, r, n = row["i"], row["r_A"], row["lower_order"]
            lo, hi = shift(i, r, n), shift(i, r, n + 1)
            limit = max(0.03, 0.10 * abs(hi))
            comparisons.append(
                {
                    "i": i,
                    "r_A": r,
                    "lower_order": n,
                    "lower_K": lo,
                    "higher_K": hi,
                    "limit_K": limit,
                    "within": abs(lo - hi) <= limit,
                }
            )
        delta = float(p @ x - state["properties"]["mean_A"])
        records.append(
            {
                "T_K": temp,
                "fractions": fractions.tolist(),
                "mean_shift_A": delta,
                "weights": {str(n): v.tolist() for n, v in weights.items()},
                "shift_K": grid,
                "quadrature": comparisons,
            }
        )
    return {
        "rows": records,
        "mean_within": all(0 < z["mean_shift_A"] < 0.01 for z in records),
        "integrate": all(c["within"] for z in records for c in z["quadrature"]),
    }


def evaluate():
    lock = bond.protocol()
    raw = score.load_diagnostic("H2.stretch.json")
    proof = score.load_diagnostic("H2.stretch-score.json")
    check(
        proof["integrate"] is True
        and proof == cp.evaluate((HERE / "diagnostics/H2.stretch.json").read_bytes()),
        "unsupported vibrational response",
        "Check the independent-stretch calculation first.",
    )
    state, data = cp.records(raw, lock)
    props, x, p, u, t = radial_grid(lock, [row["hartree"][0] for row in raw["isolated"]])
    free, probabilities = band(lock, x, u, t, props)
    hs = {n: basis(x, p, t, state["rules"][str(n)]) for n in plan.ORDERS}

    def shift(i, r, n):
        avg = cp.average(data, lock, state["rules"], "coarse", i, r, n)[3]
        delta = relaxed(hs[n], field(data, lock, i, r, n)) - avg
        check(delta <= 1e-8, "positive relaxation in the trial space")
        return float(delta)

    change = np.array([[shift(i, r, 2) for r in plan.R] for i in range(9)])
    tests = []
    for row in proof["quadrature"]:
        i, r, n = row["i"], row["r_A"], row["lower_order"]
        lo, hi = shift(i, r, n), shift(i, r, n + 1)
        limit = max(0.02, 0.10 * abs(hi))
        tests.append(
            {
                "i": i,
                "r_A": r,
                "lower_order": n,
                "lower_K": lo,
                "higher_K": hi,
                "limit_K": limit,
                "within": abs(lo - hi) <= limit,
            }
        )
    return report(
        schema="fchem.h2.stretch-relax.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        source=score.DIAGNOSTICS["H2.stretch-score.json"],
        band=free,
        rotation=rotating(lock, state, x, probabilities, data, free, tests),
        relaxation_K=change.tolist(),
        quadrature=tests,
        integrate=all(x["within"] for x in tests),
    )


if __name__ == "__main__":
    try:
        print(json.dumps(evaluate(), indent=2, allow_nan=False))
    except (ValueError, KeyError, TypeError, OSError, ArithmeticError, IndexError) as exc:
        refusal(
            exc, "invalid stretch relaxation", "Check the monomer grid and independent displacement tensor."
        )

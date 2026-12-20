"""Smoothly join the inner H₂ pair curve to a tested asymptote. Integrate over the entire exterior."""

import json
import math
import sys
import time
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import angular
import asymptote as plan
import coupled
import dissociation_check as test
import long_range
import long_range_check as shell
import nuclear
import rotor_paths
import score
import triangle
from study import check, number, refusal, report

STARTS = plan.TRAIN[:-1]
EDGE = plan.EDGE


def coefficients(record):
    """The numerical gate only authorizes this estimated diagnostic, no scientific grant."""
    check(
        record["usable"] is True
        and record["energy"]["supported"] is True
        and len(record["rows"]) == 6
        and all(r["within"] is True for r in record["rows"])
        and record["admitted"] is False
        and record["grants"] == []
        and record["writes_to_chemdb"] is False,
        "unresolved outer interaction",
        "Resolve the dissociation, held-out and integral tests before joining.",
    )
    coeff = record["coefficients_K"]
    check(
        isinstance(coeff, list)
        and len(coeff) == 9
        and all(isinstance(row, list) and len(row) == 4 and all(map(number, row)) for row in coeff),
        "invalid angular expansion",
    )
    return np.asarray(coeff)


def inputs():
    path = Path(__file__).resolve().parent / "diagnostics/H2.direct.json"
    record = score.load_diagnostic("H2.asymptote-score.json")
    check(
        record["input_sha256"] == score.DIAGNOSTICS["H2.direct.json"]
        and test.evaluate(path.read_bytes()) == record,
        "mismatched conventional evidence",
    )
    coeff = coefficients(record)
    lock, w, values = long_range.parent()
    parent = score.load_diagnostic("H2.5z-score.json")
    check(
        parent["input_sha256"] == score.DIAGNOSTICS["H2.5z.json"]
        and parent["slices"] == [16, 32, 64]
        and [r["T_K"] for r in parent["rows"]] == lock["T_K"]
        and np.max(abs(w @ coeff[:, ::2])) < 1e-12,
        "incompatible inner or outer interaction",
    )
    return lock, angular.Surface(lock["r_A"], values, 2, 3), coeff, parent


def blend(r, start):
    check(start in STARTS, "unsupported inner matching point")
    u = np.clip((r - start) / (EDGE - start), 0.0, 1.0)
    return u * u * (3 - 2 * u)


def outer(coeff, r, cells):
    """Only the training overlap and the extrapolated exterior are defined."""
    check(np.all(r >= STARTS[0]), "separation inside matching domain")
    x = EDGE / r
    a, b, c, d = coeff[cells].T
    return x**5 * (a + x * (b + x * (c + d * x)))


def classical_delta(inner, coeff, t, start):
    """Integrate the change, retaining the original radial spline below the switch."""
    nodes, w = np.polynomial.legendre.leggauss(24)
    knots = inner.r[inner.r >= start]
    check(knots[-1] == EDGE and knots[0] == start, "wrong inner knots")
    step = np.diff(knots)[:, None] / 2
    r = (knots[:-1, None] + step * (nodes + 1)).ravel()
    weights = (step * w).ravel()
    before = inner.spline(r)
    tail = np.array([outer(coeff, r, i) for i in range(9)])
    change = blend(r, start) * (tail - before)
    terms = inner.w @ (-np.exp(-before / t) * np.expm1(-change / t))
    join = float(shell.FACTOR * (terms * r * r) @ weights)
    return {
        "join": join,
        "to_40": test.exterior(coeff, inner.w, t, high=40.0),
        "past_40": test.exterior(coeff, inner.w, t, low=40.0),
    }


def anchors(rng, count):
    """Stratified quadrature in r, then 40/r. The weights include 2πr² and the Jacobian."""
    check(type(count) is int and count >= 16 and count % 16 == 0, "invalid radial batch")
    points = []
    weights = []
    for a, b, k in [(0.0, 8.0, 1), (8.0, EDGE, 9), (EDGE, 40.0, 4), (40.0, math.inf, 2)]:
        n = k * count // 16
        u = (np.arange(n) + rng.random(n)) / n
        if math.isinf(b):
            r = a / (1 - u)
            jac = a / (1 - u) ** 2
        else:
            r = a + (b - a) * u
            jac = b - a
        points.append(r)
        weights.append(shell.FACTOR * r * r * jac / n)
    return np.concatenate(points), np.concatenate(weights)


def batch(rng, inner, coeff, t, sigma, bridge):
    r, axis, w = coupled.bridge_positions(rng, sigma, *anchors(rng, coupled.BATCH))
    u, sa = bridge.draw(coupled.BATCH, rng)
    v, sb = bridge.draw(coupled.BATCH, rng)
    axis = axis.reshape(u.shape)
    # Unaffected paths contribute exactly zero. Interior slices on crossing paths
    # must still enter their full Boltzmann factors.
    use = (r >= STARTS[0]).any(axis=1)
    weight = (w * bridge.weight(sa, 0.75) * bridge.weight(sb, 0.75))[use]
    r, u, v, axis = r[use], u[use], v[use], axis[use]
    base = np.zeros_like(r)
    inside = r < EDGE
    if inside.any():
        base[inside] = inner.energy(r[inside], u[inside], v[inside], axis[inside]) / t
    affected = r >= STARTS[0]
    cells = triangle.cells(u[affected], v[affected], axis[affected], *inner.bins)
    change = np.zeros_like(r)
    change[affected] = outer(coeff, r[affected], cells) / t - base[affected]
    return np.stack([weight @ shell.gap_delta(base, change * blend(r, start)) for start in STARTS])


def summarize(t, prior, parts, traces, seeds):
    check(
        traces.shape == (8, 3, 3)
        and np.isfinite(traces).all()
        and len(set(seeds)) == 8
        and prior["T_K"] == t
        and not set(seeds).intersection(prior["seeds"]),
        "unpaired or reused blocks",
    )
    baseline = prior["quantum"]["five"]
    classical = np.array([math.fsum(row.values()) for row in parts])
    shifts = traces + classical[None, :, None]
    change = shifts[:, 0, -1]
    stats = coupled.summary(change)
    bias = coupled.summary(traces[:, 0, -1])
    sensitivity = [coupled.summary(d - change) for d in shifts[:, 1:, -1].T]
    estimate = baseline["mean"] + stats["mean"]
    prediction = estimate > 0 and (t != 100 or -0.25 <= stats["mean"] <= -0.10)
    return {
        "T_K": t,
        "seeds": seeds,
        "classical_terms": parts,
        "quantum_minus_classical": traces.tolist(),
        "inner": baseline,
        "classical": float(prior["classical"]["five"] + classical[0]),
        "change": stats,
        "quantum": {"mean": estimate, "SE": math.hypot(baseline["SE"], stats["SE"])},
        "quantum_correction": bias,
        "switch_changes": sensitivity,
        "slice_change": coupled.summary(shifts[:, 0, -1] - shifts[:, 0, -2]),
        "size_within": prediction,
        "quantum_within": abs(bias["mean"]) + 3 * bias["SE"] < 0.001,
        "switch_within": all(abs(v["mean"]) + 3 * v["SE"] < 0.05 for v in sensitivity),
    }


def integrate(inner, coeff, prior, seeds, sigma, bridge, deadline):
    """Reuse identical draws when changing the inner potential, including paths across the join."""
    t = prior["T_K"]
    parts = [classical_delta(inner, coeff, t, r) for r in STARTS]
    blocks = []
    for seed in seeds:
        check(time.monotonic() < deadline, "matched integration time budget")
        rng = np.random.default_rng(seed)
        blocks.append(
            np.mean(
                [batch(rng, inner, coeff, t, sigma, bridge) for _ in range(coupled.SAMPLES // coupled.BATCH)],
                axis=0,
            )
        )
    return summarize(t, prior, parts, np.asarray(blocks), seeds)


def evaluate():
    start = time.monotonic()
    lock, inner, coeff, parent = inputs()
    control = score.load_diagnostic("rotors.json")
    check(
        (coupled.SAMPLES, coupled.SLICES, coupled.BLOCKS) == (8192, 64, 8)
        and control["odd_fraction"] == 0.75
        and control["parent_sha256"] == score.FROZEN["H2"],
        "changed spin or path schedule",
    )
    rows = []
    for i, prior in enumerate(parent["rows"]):
        t = lock["T_K"][i]
        sigma = nuclear.scale(control["mass_g_mol"], t)
        bridge = rotor_paths.Bridge((sigma / lock["bond_A"]) ** 2, coupled.SLICES)
        seeds = [7123000 + 100 * i + j for j in range(8)]
        check(t == prior["T_K"], "different matching temperature")
        rows.append(integrate(inner, coeff, prior, seeds, sigma, bridge, start + 550))
        print(f"H2 matched {t} K in {time.monotonic() - start:.1f}s", file=sys.stderr, flush=True)
    return report(
        schema="fchem.h2.matched-tail.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        source=score.DIAGNOSTICS["H2.asymptote-score.json"],
        inner_sha256=score.DIAGNOSTICS["H2.5z-score.json"],
        B2_unit="cm3/mol",
        starts_A=list(STARTS),
        edge_A=EDGE,
        slices=[16, 32, 64],
        samples=8192,
        odd_fraction=0.75,
        rows=rows,
        within=all(r["size_within"] and r["quantum_within"] and r["switch_within"] for r in rows),
    )


if __name__ == "__main__":
    try:
        print(json.dumps(evaluate(), allow_nan=False, indent=2))
    except (OSError, KeyError, ValueError, TypeError, IndexError, ArithmeticError, RuntimeError) as exc:
        refusal(
            exc,
            "unresolved matching calculation",
            "Inspect the direct comparison and crossover sensitivities.",
        )

"""Replay the existing H₂ paths with the basis increment switched on over a finite range only."""

import argparse
import os
import sys
import time
from pathlib import Path

import numpy as np
from scipy.special import logsumexp

sys.path.insert(0, str(Path(__file__).resolve().parent))
import basis_limit
import coupled
import exterior
import exterior_gas as gas
import gas_support
import nuclear
import rotor_paths
import score
import stretch_angles
import stretch_lock
import stretch_paths
import tilt
import triangle
import triple
from study import check, refusal, report

LOCK = "H2.window-lock.json"
RAW = "H2.window-blocks.json"
SCORE = "H2.window-score.json"
SOURCES = (basis_limit.LOCK, "H2.excitation-gas.json", exterior.SCORE, gas.ARCHIVE)
MODELS = {"native": "ci", "transfer": "post"}
EDGES = np.array([2.40, 2.70, 4.55, 5.10, 6.70])
BANDS = ("inner", "window", "near", "far")
SCENARIOS = ("low", "signed", "high")
THREAD_CAPS = (
    "OPENBLAS_NUM_THREADS",
    "MKL_NUM_THREADS",
    "OMP_NUM_THREADS",
    "BLIS_NUM_THREADS",
    "VECLIB_MAXIMUM_THREADS",
)


def design():
    schedule = score.load_diagnostic(basis_limit.LOCK)
    base = score.load_diagnostic("H2.excitation-gas.json")
    classical = score.load_diagnostic(gas.ARCHIVE)
    check(
        schedule == basis_limit.design(stretch_angles.inputs())
        and [r["T_K"] for r in classical["rows"]] == schedule["T_K"] == [100, 150, 200, 250, 300, 400]
        and [r["seeds"] for r in base["rows"]] == schedule["inner"]
        and schedule["slices"] == [16, 32, coupled.SLICES] == [16, 32, 64]
        and schedule["cutoff_A"] == coupled.R[-1] == stretch_lock.R[-1] == 19.0
        and schedule["samples"] == coupled.SAMPLES == 8192
        and (coupled.BLOCKS, coupled.BATCH) == (8, 512)
        and MODELS == {k: v[1] for k, v in gas_support.MODELS.items()}
        and list(gas.BANDS) == list(BANDS)
        and np.array_equal(list(gas.BANDS.values()), np.column_stack((EDGES[:-1], EDGES[1:])))
        and classical["radii_A"] == gas.R.tolist()
        and classical["pose_forecast_passed"] is False
        and gas.METHODS == ("scaled", "linear"),
        "changed reference, exposure, distance bands or sampling schedule",
        "Restore the original paired gas grids, failed exterior forecast and normal hydrogen paths.",
    )
    return report(
        schema="fchem.h2.window-lock.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        registration="fc-bd-001-gycjk #2127",
        sources={k: score.DIAGNOSTICS[k] for k in SOURCES},
        **{
            k: schedule[k]
            for k in (
                "T_K",
                "slices",
                "samples",
                "effective_A",
                "molecular_g_mol",
                "odd_fraction",
                "cutoff_A",
            )
        },
        blocks=coupled.BLOCKS,
        batch=coupled.BATCH,
        seed_source="inner in H2.basis-limit-lock.json",
        models=MODELS,
        methods=list(gas.METHODS),
        scenarios=list(SCENARIOS),
        bands=list(BANDS),
        edges_A=EDGES.tolist(),
        unit="cm3/mol",
        limits={"baseline": 1e-10, "closure": 1e-11, "slices": 0.001, "weakening": 0.001, "SE": 3},
        max_s=900,
        cumulative_s=3600,
        max_MiB=2048,
        workers=1,
        blas_threads=1,
        rules=[
            "All D, classical bands, prior quantum DZ blocks and earlier misses exposed. No fluid score.",
            "Keep U throughout. Switch D on each slice in [2.40,6.70) A only. No extrapolation.",
            "Use one common coupling for all bands. Add the classical reference to the paired gap change.",
            "Null is classical. Score central inputs at 64 slices. Require strict three paired SE margins.",
            "Require |mean(64-32)| + 3 SE <= 0.001 on each tested quantity. Score each screen separately.",
            "All 24 totals negative. At 100 K both scaled quantum totals minus classical exceed +0.001.",
            "At 100 and 400 K inner and outer negative for both references and rules. Outer = near + far.",
            "Outer more negative at 100 K and inner more negative at 400 K. No fitted crossover.",
            "Report common node shifts, direct path sums and anchor assignment as diagnostics only.",
        ],
    )


def protocol():
    lock = score.load_diagnostic(LOCK)
    check(tilt.encode(lock) == tilt.encode(design()), "changed quantum window protocol")
    return lock


def perturbations(r, cells, grid, noise, method):
    """Sample only the visited angular cell. Outside the four half-open bands, add exactly zero."""
    check(
        r.ndim == 2
        and cells.shape == r.shape
        and np.issubdtype(cells.dtype, np.integer)
        and np.all((cells >= 0) & (cells < 9))
        and np.isfinite(r).all()
        and np.all(r >= 0)
        and grid.shape == noise.shape == (9, 8)
        and np.isfinite([grid, noise]).all()
        and (noise >= 0).all()
        and method in gas.METHODS,
        "invalid hydrogen slice or correction grid",
    )
    band = np.searchsorted(EDGES, r, side="right") - 1
    hit = (band >= 0) & (band < len(BANDS))
    band[~hit] = len(BANDS)
    x = r[hit]
    i = cells[hit]
    j = np.searchsorted(gas.R, x, side="right") - 1
    left, right = gas.R[j], gas.R[j + 1]
    if method == "scaled":
        w = (1 / left - 1 / x) / (1 / left - 1 / right)
        a, b = (1 - w) * (left / x) ** 6, w * (right / x) ** 6
    else:
        b = (x - left) / (right - left)
        a = 1 - b
    center = a * grid[i, j] + b * grid[i, j + 1]
    shift = a * noise[i, j] + b * noise[i, j + 1]
    values = np.zeros((3, *r.shape))
    values[:, hit] = np.stack((center - shift, center, center + shift))
    return band, values


def switch_average(x):
    """Integral from zero to one of exp(-lambda x), including exact cancellation at x=0."""
    return np.divide(-np.expm1(-x), x, out=np.ones_like(x, dtype=float), where=x != 0)


def split(action, delta, band, weights):
    """Return the paired gap change plus an independent raw path and anchor diagnostic.

    action and delta are U/T and D/T. For each path integrate the derivative along the
    same simultaneous switch for every band. The denominator is always the full path
    length. A hard-core slice kills the path term but leaves other single slices alive.
    """
    check(
        action.ndim == 2
        and action.shape == band.shape
        and action.shape[1] > 0
        and delta.shape == (3, *band.shape)
        and weights.shape == (len(action),)
        and np.isfinite(weights).all()
        and (np.isfinite(action) | np.isposinf(action)).all()
        and np.isfinite(delta).all()
        and np.issubdtype(band.dtype, np.integer)
        and np.all((0 <= band) & (band <= len(BANDS)))
        and np.all(delta[:, band == len(BANDS)] == 0),
        "invalid action, band, signed weight or out-of-range perturbation",
    )
    m = delta.mean(axis=2)
    factor = np.exp(-action.mean(axis=1)) * switch_average(m)
    single = np.exp(-action) * np.expm1(-delta)
    paired, direct = [], []
    for j in range(len(BANDS)):
        mask = band == j
        path = factor * (delta * mask).mean(axis=2)
        paired.append((path + (single * mask).mean(axis=2)) @ weights)
        direct.append(path[1] @ weights)
    # Deliberately allocate the whole raw response to the anchor for comparison.
    anchor = np.bincount(band[:, 0], weights * factor[1] * m[1], minlength=len(BANDS) + 1)
    return np.stack(paired, axis=1), np.array(direct), anchor


def measure(action, delta, band, weights, limit):
    """Use nested paths, with an independent difference of the original unpartitioned gap."""
    paired = []
    for step in (4, 2, 1):
        parts, direct, anchor = split(action[:, ::step], delta[:, :, ::step], band[:, ::step], weights)
        paired.append(parts)
    parts = np.stack(paired, axis=1)
    base = coupled.gap(action)
    whole = np.stack([weights @ (coupled.gap(action + x) - base) for x in delta])
    error = max(float(np.abs(parts.sum(axis=2) - whole).max()), abs(direct.sum() - anchor.sum()))
    check(
        np.isfinite(parts).all() and np.isfinite([*direct, *anchor]).all() and error <= limit,
        "partitioned response disagrees with the direct switch",
        "Recheck the single-slice subtraction, hard core and common coupling for every path.",
    )
    return {"parts": parts, "whole": whole, "direct": direct, "anchor": anchor}, float(error)


def draw(rng, sigma, bridge, odd, pot, t, grid, central):
    """Follow stretch_paths.batch at the effective bond length, including its central control."""
    r, direction, weight = coupled.separation(rng, coupled.BATCH, sigma)
    seeds = rng.integers(0, 2**63, size=(2, 1 + len(bridge.levels)), dtype=np.uint64)
    a, sa = stretch_paths.streams(bridge, seeds[0])
    b, sb = stretch_paths.streams(bridge, seeds[1])
    signed = weight * (bridge.weight(sa, odd) * bridge.weight(sb, odd))
    cells = triangle.cells(a.reshape(-1, 3), b.reshape(-1, 3), direction, *pot.bins).reshape(r.shape)
    u = pot.evaluate(r, pot.intervals(r), a, b, direction.reshape(*r.shape, 3))
    actions = {model: u[..., i] / t for i, model in enumerate(MODELS)}
    iso = coupled.gap(np.interp(r, grid, central, left=np.inf, right=0.0))
    base = {k: signed @ (coupled.gap(v) - iso) + weight @ iso for k, v in actions.items()}
    return r, cells, signed, actions, base


def guard(deadline, plan):
    check(
        time.monotonic() < deadline and triple.peak() < plan["max_MiB"],
        "quantum window time or memory budget",
        "Keep the failure and charge all attempts against the original budget. Do not resume a partial block.",
    )


def average(batches):
    return {key: np.mean([row[key] for row in batches], axis=0) for key in batches[0]}


def ensemble(plan, t, fields, deadline):
    """Use one schedule and stream order for all audits of the finite-range response."""
    sigma = nuclear.scale(plan["molecular_g_mol"], t)
    bridge = rotor_paths.Bridge((sigma / plan["effective_A"]) ** 2, coupled.SLICES)
    pot = stretch_paths.Potentials({k: fields[k] for k in (*MODELS.values(), "rigid")})
    surface = pot.surfaces["rigid"]
    x = np.linspace(stretch_lock.R[0], stretch_lock.R[-1], 8193)
    central = -logsumexp(-surface.spline(x) / t, b=surface.w[:, None], axis=0)

    def samples(seed):
        rng = np.random.default_rng(seed)
        for _ in range(plan["samples"] // plan["batch"]):
            guard(deadline, plan)
            yield draw(rng, sigma, bridge, plan["odd_fraction"], pot, t, x, central)

    return pot, samples


def replay_temperature(plan, previous, fields, grid, noise, deadline):
    t = previous["T_K"]
    pot, samples = ensemble(plan, t, fields, deadline)
    classical = {k: pot.surfaces[v].classical(t) for k, v in MODELS.items()}
    limits = plan["limits"]
    check(
        all(abs(classical[k] - previous["classical"][v]) < limits["baseline"] for k, v in MODELS.items()),
        "changed classical baseline",
    )
    terms = {k: {method: [] for method in gas.METHODS} for k in MODELS}
    controls = {k: [] for k in MODELS}
    worst = 0.0
    for index, seed in enumerate(previous["seeds"]):
        bases = []
        batches = {(k, method): [] for k in MODELS for method in gas.METHODS}
        for r, cells, weight, actions, base in samples(seed):
            bases.append(base)
            for method in gas.METHODS:
                band, values = perturbations(r, cells, grid, noise, method)
                delta = values / t
                for k, action in actions.items():
                    result, error = measure(action, delta, band, weight, limits["closure"])
                    batches[k, method].append(result)
                    worst = max(error, worst)
        for k, control in average(bases).items():
            value = control + classical[k]
            check(
                np.max(abs(value - previous["blocks"][MODELS[k]][index])) < limits["baseline"],
                "quantum reference block did not replay",
                "Restore the seed order, two rotor streams, effective inertia, spin weights and reference spline.",
            )
            controls[k].append(value.tolist())
        for (k, method), rows in batches.items():
            terms[k][method].append({q: v.tolist() for q, v in average(rows).items()})
    return {"T_K": t, "controls": controls, "max_batch_error": float(worst), "blocks": terms}


def budget(plan, spent):
    check(
        type(spent) is int
        and 0 <= spent < plan["cumulative_s"]
        and all(os.environ.get(k) == "1" for k in THREAD_CAPS),
        "invalid prior time or thread cap",
        "Set all BLAS and OpenMP thread counts to one and include elapsed time on any retry.",
    )
    return min(plan["max_s"], plan["cumulative_s"] - spent)


def replay(spent=0):
    start = time.monotonic()
    plan = protocol()
    deadline = start + budget(plan, spent)
    cfg, data, previous = score.hydrogen_excitation()
    classical = score.load_diagnostic(gas.ARCHIVE)
    check(
        previous is not None
        and tilt.encode(classical) == tilt.encode(gas.evaluate())
        and cfg["r_A"] == list(stretch_lock.R),
        "the classical grid or archived quantum references do not replay",
        "Check all eight distances and the unshifted 26-knot potentials before switching the increment.",
    )
    grid, noise = (np.asarray(classical[k]) for k in ("D_K", "noise_K"))
    rows = []
    for (t, fields), prior in zip(gas.references(cfg, data), previous["rows"], strict=True):
        check(prior["T_K"] == t, "unpaired temperatures")
        rows.append(replay_temperature(plan, prior, fields, grid, noise, deadline))
        guard(deadline, plan)
        print(f"{t} K, {time.monotonic() - start:.2f} s, peak {triple.peak():.2f} MiB", file=sys.stderr)
    return report(
        schema="fchem.h2.window-blocks.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        lock=score.DIAGNOSTICS[LOCK],
        unit=plan["unit"],
        rows=rows,
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, help="replay to a fresh file (default prints the lock only)")
    parser.add_argument(
        "--spent-s", type=int, default=0, help="total wall seconds used by earlier attempts"
    )
    args = parser.parse_args()
    try:
        if args.output is None:
            check(args.spent_s == 0, "prior time only applies to a replay")
            sys.stdout.buffer.write(tilt.encode(design()))
        else:
            check(
                args.output.parent.is_dir() and not os.path.lexists(args.output), "use a fresh output path"
            )
            raw = tilt.encode(replay(args.spent_s))
            with args.output.open("xb") as out:
                out.write(raw)
    except (ValueError, RuntimeError, TypeError, KeyError, IndexError, ArithmeticError, OSError) as exc:
        refusal(exc, "quantum window replay failed", "Check the pinned gas controls, caps and fresh path.")

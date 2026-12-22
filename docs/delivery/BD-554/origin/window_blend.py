"""Can switching interpolation on only part of the H₂ grid overturn the distance ordering? (#2141)"""

import sys
import time
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import exterior_gas as gas
import score
import tilt
import triple
import window_check as scoring
import window_noise as noise
import window_panels as panels
import window_paths as paths
from study import check, number, refusal, report

ARCHIVE = "H2.window-blend.json"
SOURCES = (paths.LOCK, paths.RAW, paths.SCORE, gas.ARCHIVE, noise.ARCHIVE)
QUADRATURE = 1e-8
LAMBDA, WEIGHT = np.polynomial.legendre.leggauss(8)


def probes(r, cells, t, grid, err):
    """Reconstruct each test slice via the original formulas, outside the vertex algorithm."""
    mixed = []
    bands = None
    for i, blend in enumerate(panels.PROBES):
        values = grid if i < 3 else grid + err * panels.CORNER
        per_rule = []
        for k in gas.METHODS:
            bands, delta = paths.perturbations(r, cells, values, np.zeros_like(err), k)
            per_rule.append(delta[1] / t)
        idx = np.searchsorted(gas.R, r, side="right").clip(1, 7) - 1
        mixed.append((1 - blend[idx]) * per_rule[0] + blend[idx] * per_rule[1])
    return np.stack(mixed), np.array([-1, 0, 1, 1, 0])[bands]


def independent(action, weight, points):
    """Check the four direct changes by integrating the common coupling numerically."""
    x, c = points
    m = x.mean(axis=2)
    f = np.exp(-m[..., None] * (LAMBDA + 1) / 2) @ WEIGHT / 2
    raw = np.exp(-action.mean(axis=1)) * f * (x * c).mean(axis=2)
    ctrl = ((np.exp(-action) - np.exp(-action - x)) * c).mean(axis=2)
    return (raw - ctrl) @ weight


def classical(cfg, t, field, grid, err):
    weights = np.asarray(cfg["orientations"])[:, 3]
    rules = []
    for order in (32, 64):
        x, factor = gas.kernel(np.asarray(cfg["r_A"]), field, weights, t, order)
        r = np.broadcast_to(x, factor.shape)
        cells = np.broadcast_to(np.arange(9)[:, None, None], r.shape)
        p = panels.Panels(r, cells, t, grid, err)
        trace = panels.single(p, -factor)
        trace.verify()
        rules.append(trace)
    diff = max(float(abs(getattr(rules[0], k) - getattr(rules[1], k)).max()) for k in ("values", "probes"))
    check(diff <= QUADRATURE, "mixed interpolation classical quadrature failed")
    # Direct evaluation by the original gas interpolator at the control order.
    x, factor = gas.kernel(np.asarray(cfg["r_A"]), field, weights, t, 32)
    c = np.where(x < 2.70, -1, np.where(x >= 4.55, 1, 0))
    idx = np.searchsorted(gas.R, x, side="right") - 1
    checks = []
    for i, blend in enumerate(panels.PROBES):
        target = grid if i < 3 else grid + err * panels.CORNER
        a, b = [gas.interpolate(target, x, k) for k in gas.METHODS]
        check_x = ((1 - blend[idx]) * a + blend[idx] * b) / t
        checks.append(np.sum(c * factor * np.expm1(-check_x)))
    check_error = float(np.max(abs(rules[0].probes - checks)))
    check(check_error <= noise.TOL, "inconsistent direct classical perturbation")
    return rules[0], diff, check_error


def sample(plan, t, fields, seeds, grid, err, deadline):
    _, samples = paths.ensemble(plan, t, fields, deadline)
    records = {k: [] for k in paths.MODELS}
    error = 0.0
    for seed in seeds:
        pieces = {k: [[], [], []] for k in paths.MODELS}
        for r, cells, weight, actions, _ in samples(seed):
            points = probes(r, cells, t, grid, err)
            for j, step in enumerate((4, 2, 1)):
                p = panels.Panels(r[:, ::step], cells[:, ::step], t, grid, err)
                for model, action in actions.items():
                    trace = panels.path(p, action[:, ::step], weight)
                    pieces[model][j].append(trace)
                    if step == 1:
                        direct = independent(action, weight, points)
                        error = max(error, float(abs(trace.probes - direct).max()))
                        check(error <= noise.TOL, "failed independent radial probe")
        for k in paths.MODELS:
            records[k].append([panels.average(v) for v in pieces[k]])
    return records, error


def allowance(rem):
    """Cost of absolute per-block changes in mean and three sampling errors."""
    return float(rem.mean() + 3 * np.linalg.norm(rem) / np.sqrt(56))


def node_cost(gradient, rem):
    """One coherent node vector shared across all eight seeds, for every vertex."""
    g = panels.COEFFICIENTS @ gradient
    mean = g.mean(axis=0)
    charge = abs(mean).sum(axis=1) + 3 * np.linalg.norm(g - mean, axis=0).sum(axis=1) / np.sqrt(56)
    return charge + allowance(rem)


def bounds(blocks, chord, gradient, rem, limits):
    """Bound the continuous cube using convexity of SE and the tensor chord error.

    On each vertex, subtract the possible loss due to the 72 nodes first. Their
    first-order basis at the midpoint is affine in the fractions. The interpolation
    loss bounds the central response between vertices. All sums are paired by seed.
    """
    check(
        blocks.shape == (8, 3, 128)
        and chord.shape == rem.shape == (8, 2)
        and gradient.shape == (8, 2, 8, 72)
        and np.isfinite(blocks).all()
        and np.isfinite(gradient).all()
        and np.isfinite([chord, rem]).all()
        and np.all(chord >= 0)
        and np.all(rem >= 0),
        "incomplete radial sensitivity",
    )
    z = blocks[:, 2]
    last = z - blocks[:, 1]
    m = z.mean(axis=0)
    se = z.std(axis=0, ddof=1) / np.sqrt(8)
    cost = allowance(chord[:, 1]) + noise.PAD
    step = abs(last.mean(axis=0)) + 3 * last.std(axis=0, ddof=1) / np.sqrt(8)
    step_cost = allowance(chord.sum(axis=1)) + noise.PAD
    loss = node_cost(gradient[:, 1], rem[:, 1])
    loss_step = node_cost(gradient[:, 1] - gradient[:, 0], rem.sum(axis=1))
    result = {
        "mean": m.tolist(),
        "SE": se.tolist(),
        "step": step.tolist(),
        "node_cost": loss.tolist(),
        "node_step_cost": loss_step.tolist(),
        "chord_cost": cost,
        "chord_step_cost": step_cost,
    }
    for name, e, es in (("fixed", 0.0, 0.0), ("joint", loss, loss_step)):
        lower = m - 3 * se - e
        upper = m + 3 * se + e
        step_limit = float(np.max(step + es) + step_cost)
        within = step_limit <= limits["slices"]
        lo, hi = float(lower.min() - cost), float(upper.max() + cost)
        pos = np.flatnonzero((lower > noise.PAD) & (step + es + noise.PAD <= limits["slices"]))
        neg = np.flatnonzero((upper < -noise.PAD) & (step + es + noise.PAD <= limits["slices"]))
        status = "unresolved"
        if within and (lo > 0 or hi < 0):
            status = "inner" if lo > 0 else "tail"
        elif len(pos) and len(neg):
            status = "opposite_vertices"
        result[name] = {
            "lower": lo,
            "upper": hi,
            "lower_vertex": int(lower.argmin()),
            "upper_vertex": int(upper.argmax()),
            "step": step_limit,
            "status": status,
            "inner": len(pos),
            "tail": len(neg),
            "unresolved": 128 - len(pos) - len(neg),
        }
    return result


def tests(t, model, blocks, summary, limits):
    def negative(x):
        s = scoring.statistics(x, limits)
        return {**scoring.screen(s, -1, 0.0, limits), "stat": s}

    results = {}
    if t in (100, 150, 200, 400) or (t == 300 and model == "native"):
        results["uniform"] = summary["fixed"]["status"] == ("inner" if t == 400 else "tail")
    if t == 300 and model == "transfer":
        results["last_gap"] = negative(blocks[:, :, 64])
    back = blocks[:, :, 64] - blocks[:, :, 0]
    rivals = []
    for j in range(6):
        other = blocks[:, :, 1 << j] - blocks[:, :, 0]
        a, b = negative(back + other), negative(back - other)
        rivals.append({"plus": a, "minus": b, "passed": a["passed"] and b["passed"]})
    results["dominates"] = rivals
    return results


def controls(blocks, old, base, model):
    err = 0.0
    for vertex, key in ((0, "scaled"), (127, "linear")):
        known = base[model][key]["bands"]
        classic = known["outer"]["signed"] - known["inner"]["signed"]
        parts = np.array([item["parts"][1] for item in old["blocks"][model][key]])
        expected = classic + parts[..., 2] + parts[..., 3] - parts[..., 0]
        err = max(err, float(abs(blocks[..., vertex] - expected).max()))
    check(err <= noise.TOL, "uniform interpolation failed to recover original blocks")
    return err


def summarize(t, model, record, limits, old, base):
    z = scoring.array(record["blocks"], (8, 3, 128))
    chord = scoring.array(record["chord"], (8, 2))
    g = scoring.array(record["gradient"], (8, 2, 8, 72))
    rem = scoring.array(record["remainder"], (8, 2))
    checks = scoring.array(record["probes"], (8, 2, 4))
    errors = []
    for i, j in np.ndindex(8, 2):
        trace = panels.Trace(z[i, j + 1], chord[i, j], g[i, j], rem[i, j], checks[i, j])
        errors.append(trace.verify())
    check(
        number(record["quadrature_error"])
        and 0 <= record["quadrature_error"] <= QUADRATURE
        and number(record["probe_error"])
        and 0 <= record["probe_error"] <= noise.TOL,
        "invalid radial trace controls",
    )
    summary = bounds(z, chord, g, rem, limits)
    return {
        "raw": record,
        "endpoint_error": controls(z, old, base, model),
        "max_interior_residual": float(np.max(errors, axis=0)[0]),
        "max_node_residual": float(np.max(errors, axis=0)[1]),
        "shifts": [scoring.statistics(z[:, :, 1 << i] - z[:, :, 0], limits) for i in range(7)],
        "envelope": summary,
        "tests": tests(t, model, z, summary, limits),
    }


def collect(plan, raw):
    previous = score.load_diagnostic(paths.RAW)
    known = score.load_diagnostic(gas.ARCHIVE)
    check(
        [r["T_K"] for r in raw] == plan["T_K"] and known["pose_forecast_passed"] is False,
        "different exposure history or temperatures",
    )
    counts = {k: {"tested": 0, "passed": 0} for k in ("uniform", "last_gap", "dominates")}
    rows = []
    for entry, old, base in zip(raw, previous["rows"], known["rows"], strict=True):
        t = entry["T_K"]
        check(t == old["T_K"] == base["T_K"] and type(t) is int, "unmatched original streams")
        row = {"T_K": t}
        for model in paths.MODELS:
            row[model] = summarize(t, model, entry[model], plan["limits"], old, base)
            for k, v in row[model]["tests"].items():
                hits = (
                    [s["passed"] for s in v] if k == "dominates" else [v if k == "uniform" else v["passed"]]
                )
                counts[k]["tested"] += len(hits)
                counts[k]["passed"] += sum(hits)
        rows.append(row)
    check([v["tested"] for v in counts.values()] == [9, 1, 72], "incomplete radial decision set")
    return report(
        schema="fchem.h2.window-blend.v1",
        registration="fc-bd-001-fa4ul #2141",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        sources={k: score.DIAGNOSTICS[k] for k in SOURCES},
        unit=plan["unit"],
        limits={**plan["limits"], "quadrature": QUADRATURE, "pad": noise.PAD},
        knots_A=gas.R.tolist(),
        bit_one="linear in r",
        bit_zero="r6 D in inverse r",
        block_axes=["seed", "slice count", "interpolation mask"],
        slices=plan["slices"],
        sensitivity_slices=plan["slices"][1:],
        probes=panels.PROBES.tolist(),
        last_probe_shifts=panels.CORNER.tolist(),
        tests=counts,
        passed=all(v["tested"] == v["passed"] for v in counts.values()),
        rows=rows,
    )


def evaluate(spent):
    start = time.monotonic()
    plan = paths.protocol()
    deadline = start + paths.budget(plan, spent)
    cfg, data, previous = score.hydrogen_excitation()
    base = score.load_diagnostic(gas.ARCHIVE)
    check(
        previous is not None
        and scoring.archived()["pose_forecast_passed"] is False
        and noise.archived()["sources"][gas.ARCHIVE] == score.DIAGNOSTICS[gas.ARCHIVE],
        "missing paired reference or sensitivity",
    )
    grid, err = [np.asarray(base[k]) for k in ("D_K", "noise_K")]
    raw = []
    for (t, fields), prior in zip(gas.references(cfg, data), previous["rows"], strict=True):
        check(prior["T_K"] == t, "changed radial temperature order")
        records, probe_error = sample(plan, t, fields, prior["seeds"], grid, err, deadline)
        row = {"T_K": t}
        for model, key in paths.MODELS.items():
            ref, quad_error, single_error = classical(cfg, t, fields[key], grid, err)
            combined = [[ref + v for v in seed] for seed in records[model]]
            info = {
                "blocks": [[v.values.tolist() for v in seed] for seed in combined],
                "quadrature_error": quad_error,
                "probe_error": probe_error + single_error,
            }
            for k in ("chord", "gradient", "remainder", "probes"):
                info[k] = np.asarray([[getattr(v, k) for v in seed[1:]] for seed in combined]).tolist()
            row[model] = info
        raw.append(row)
        paths.guard(deadline, plan)
        print(
            f"{t} K, {time.monotonic() - start:.2f} s, peak {triple.peak():.2f} MiB",
            file=sys.stderr,
            flush=True,
        )
    record = collect(plan, raw)
    paths.guard(deadline, plan)
    return record


def verify(record):
    raw = [{"T_K": r["T_K"], **{m: r[m]["raw"] for m in paths.MODELS}} for r in record["rows"]]
    check(
        tilt.encode(collect(paths.protocol(), raw)) == tilt.encode(record),
        "radial sensitivity changed",
        "Repeat the paired interval contrasts and preserve all misses and unresolved rows.",
    )
    return record


def archived():
    return verify(score.load_diagnostic(ARCHIVE))


if __name__ == "__main__":
    try:
        check(
            len(sys.argv) == 3 and sys.argv[1] == "--spent-s" and sys.argv[2].isdigit(),
            "provide cumulative prior wall seconds with --spent-s",
        )
        sys.stdout.buffer.write(tilt.encode(evaluate(int(sys.argv[2]))))
    except (ValueError, RuntimeError, TypeError, KeyError, IndexError, ArithmeticError, OSError) as exc:
        refusal(
            exc, "unresolved interval blend", "Check the archived radial nodes, pairing, bounds and budget."
        )

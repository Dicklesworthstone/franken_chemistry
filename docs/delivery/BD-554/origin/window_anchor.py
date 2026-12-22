"""Audit raw hydrogen band assignments and substitute the two #2131 input perturbations directly."""

import sys
import time
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import coupled
import exterior_gas as gas
import score
import tilt
import triple
import window_noise as noise
import window_paths as paths
from study import check, refusal, report

ARCHIVE = "H2.window-anchor.json"
EDGES = np.array([2.4, 2.7, 4.55, 6.7])
LABEL = np.array([0, -1, 0, 1, 0])
WITNESSES = {(300, "transfer", "scaled"): "anchor", (300, "transfer", "linear"): "direct"}


def actions(r, cells, t, grid, method):
    """Evaluate the original interpolator at every supported slice, then select its pose."""
    groups = np.searchsorted(EDGES, r, side="right")
    hit = (groups > 0) & (groups < 4)
    values = np.zeros_like(r, dtype=float)
    table = gas.interpolate(grid, r[hit], method)
    values[hit] = table[cells[hit], np.arange(hit.sum())] / t
    return groups, values


def matrices(groups, x, u, weight):
    """Rows give the distance of the chosen origin and columns the actual perturbing slices."""
    check(
        groups.shape == x.shape == u.shape
        and groups.ndim == 2
        and weight.shape == (len(x),)
        and np.issubdtype(groups.dtype, np.integer)
        and np.all((groups >= 0) & (groups <= 4))
        and np.isfinite(weight).all()
        and np.isfinite(x).all()
        and (np.isfinite(u) | np.isposinf(u)).all()
        and np.all(x[(groups == 0) | (groups == 4)] == 0),
        "invalid radial assignment",
    )
    m = x.mean(axis=1)
    factor = weight * np.exp(-u.mean(axis=1)) * paths.switch_average(m)
    parts = factor[:, None] * np.column_stack([(x * (groups == j)).mean(axis=1) for j in (1, 2, 3)])
    first = np.array([(groups[:, 0] == i) @ parts for i in range(5)])
    cyclic = np.array([(groups == i).mean(axis=1) @ parts for i in range(5)])
    c = LABEL[groups]
    cov = ((c - c.mean(axis=1, keepdims=True)) * (x - m[:, None])).mean(axis=1)
    return first, cyclic, float(-factor @ cov)


def contrast(table):
    return table.sum(axis=-2) @ LABEL[1:4], table.sum(axis=-1) @ LABEL


def verify(first, cyclic, covariance, block):
    direct, anchor = block["direct"], block["anchor"]
    expected = [direct[0], direct[1], direct[2] + direct[3]]
    assigned = [anchor[0], anchor[1], anchor[2] + anchor[3], anchor[4]]
    sums = first.sum(axis=1)
    x, y = contrast(cyclic)
    err = max(
        np.max(abs(first.sum(axis=0) - expected)),
        np.max(abs(cyclic.sum(axis=0) - expected)),
        np.max(abs(np.array([sums[1], sums[2], sums[3], sums[0] + sums[4]]) - assigned)),
        abs(y - x - covariance),
    )
    check(np.isfinite(err) and err < noise.TOL, "origin sum, perturbation sum or covariance disagrees")
    return float(err)


def substitute(stats, values):
    corner = stats["corner"]
    check(stats["status"] == "lost_margin" and corner is not None, "missing registered perturbation")
    result = coupled.summary(values)
    direction = stats["direction"]
    actual = noise.margin(values, direction)
    trial = np.asarray(corner["linear_blocks"])
    error = abs(actual - noise.margin(trial, direction))
    check(
        error <= stats["nonlinear_loss"] + noise.PAD and actual <= corner["upper_margin"],
        "direct substitution exceeded the nonlinear allowance",
        "Check the pose and radius indices, sign of each node change and the paired standard error.",
    )
    return {
        **result,
        "margin": actual,
        "error": error,
        "blocks": values.tolist(),
        "same_sign": bool(direction * result["mean"] > 0),
        "lost": bool(actual <= 0),
    }


def summarize(t, model, method, blocks, reference, shifted):
    first, cyclic, covariance = map(np.asarray, zip(*blocks, strict=True))
    raw, anchor = contrast(first)
    _, rotated = contrast(cyclic)
    step = coupled.summary(rotated - raw)
    # Sum the signed origin-versus-slice mismatch by region, with both directions of each exchange.
    effect = cyclic * (LABEL[:, None] - LABEL[None, 1:4])
    flows = {}
    for name, indices in {
        "below": [(0, 0), (0, 2)],
        "inner_window": [(1, 1), (2, 0)],
        "inner_tail": [(1, 2), (3, 0)],
        "window_tail": [(2, 2), (3, 1)],
        "above": [(4, 0), (4, 2)],
    }.items():
        flows[name] = coupled.summary(sum(effect[:, i, j] for i, j in indices))
    check(
        abs(sum(v["mean"] for v in flows.values()) - step["mean"]) < noise.TOL
        and np.max(abs(rotated - raw - covariance)) < noise.TOL,
        "incomplete origin exchange",
    )
    out = {
        "direct": coupled.summary(raw),
        "first": coupled.summary(anchor),
        "cyclic": coupled.summary(rotated),
        "cyclic_minus_direct": step,
        "cyclic_minus_first": coupled.summary(rotated - anchor),
        "first_matrix": first.mean(axis=0).tolist(),
        "cyclic_matrix": cyclic.mean(axis=0).tolist(),
        "flows": flows,
    }
    key = WITNESSES.get((t, model, method))
    if key:
        out["substitution"] = {"target": key, **substitute(reference[key], np.array(shifted))}
    return out


def temperature(plan, prior, blocks, ref, fields, grid, delta, deadline):
    t = prior["T_K"]
    check(blocks["T_K"] == ref["T_K"] == t, "different quantum anchor temperatures")
    _, samples = paths.ensemble(plan, t, fields, deadline)
    results = {(m, k): [] for m in paths.MODELS for k in gas.METHODS}
    alterations = {}
    for (temp, model, method), label in WITNESSES.items():
        if temp == t:
            corner = ref[model][method][label]["corner"]
            steps = np.asarray(corner["unit_shifts"])
            check(steps.shape == (9, 8) and np.max(abs(steps)) <= 1, "out-of-range input witness")
            alterations[model, method] = (label, grid + delta * steps)
    changed = {case: [] for case in results}
    error = 0.0
    for j, seed in enumerate(prior["seeds"]):
        rows = {case: [] for case in results}
        adjusted = {case: [] for case in alterations}
        for r, cells, w, u, _ in samples(seed):
            for method in gas.METHODS:
                groups, x = actions(r, cells, t, grid, method)
                for model, energy in u.items():
                    rows[model, method].append(matrices(groups, x, energy, w))
            for (model, method), (label, other) in alterations.items():
                band, dx = actions(r, cells, t, other, method)
                table = matrices(band, dx, u[model], w)[0]
                adjusted[model, method].append(contrast(table)[int(label == "anchor")])
        for (model, method), batch in rows.items():
            means = tuple(np.mean(a, axis=0) for a in zip(*batch, strict=True))
            error = max(error, verify(*means, blocks["blocks"][model][method][j]))
            results[model, method].append(means)
        for case, values in adjusted.items():
            changed[case].append(np.mean(values))
    row = {"T_K": t, "max_error": error}
    for (model, method), entries in results.items():
        row.setdefault(model, {})[method] = summarize(
            t, model, method, entries, ref[model][method], changed[model, method]
        )
    return row


def tests(rows):
    check([r["T_K"] for r in rows] == [100, 150, 200, 250, 300, 400], "changed anchor temperatures")

    def positive(x, direction):
        return direction * x["mean"] > 3 * x["SE"]

    cases = [r[m][k] for r in rows for m in paths.MODELS for k in gas.METHODS]
    checks = [v["substitution"] for v in cases if "substitution" in v]
    warm = rows[-1]["native"]["linear"]
    check(len(checks) == 2, "missing direct corner test")
    return {
        "witnesses": all(v["same_sign"] and v["lost"] for v in checks),
        "negative_shift": all(positive(g["cyclic_minus_direct"], -1) for g in cases),
        "warm_reversal": positive(warm["direct"], 1) and positive(warm["cyclic"], -1),
    }


def evaluate(spent):
    start = time.monotonic()
    plan = paths.protocol()
    deadline = start + paths.budget(plan, spent)
    raw = score.load_diagnostic(paths.RAW)
    ref = noise.archived()
    ctl = score.load_diagnostic(gas.ARCHIVE)
    grid, delta = (np.asarray(ctl[k]) for k in ("D_K", "noise_K"))
    cfg, data, base = score.hydrogen_excitation()
    rows = []
    for (t, fields), prior, old, result in zip(
        gas.references(cfg, data), base["rows"], raw["rows"], ref["rows"], strict=True
    ):
        check(t == prior["T_K"], "unmatched gas grid")
        rows.append(temperature(plan, prior, old, result, fields, grid, delta, deadline))
        paths.guard(deadline, plan)
        print(f"{t} K, {time.monotonic() - start:.2f} s, peak {triple.peak():.2f} MiB", file=sys.stderr)
    checks = tests(rows)
    return report(
        schema="fchem.h2.window-anchor.v1",
        registration="fc-bd-001-ewjc3 #2132",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        sources={k: score.DIAGNOSTICS[k] for k in (paths.LOCK, paths.RAW, noise.ARCHIVE, gas.ARCHIVE)},
        unit=plan["unit"],
        scope="Raw signed paths at 64 slices. Every cyclic choice uses the same path.",
        edges_A=EDGES.tolist(),
        origins=["below", "inner", "window", "tail", "above"],
        slices=["inner", "window", "tail"],
        tests=checks,
        passed=all(checks.values()),
        rows=rows,
    )


if __name__ == "__main__":
    try:
        check(
            len(sys.argv) == 3 and sys.argv[1] == "--spent-s" and sys.argv[2].isdigit(),
            "provide cumulative prior wall seconds with --spent-s",
        )
        sys.stdout.buffer.write(tilt.encode(evaluate(int(sys.argv[2]))))
    except (ValueError, RuntimeError, TypeError, KeyError, IndexError, ArithmeticError, OSError) as exc:
        refusal(
            exc,
            "unresolved anchor check",
            "Verify the input corners, reference matrices and paired blocks.",
        )

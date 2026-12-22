"""Test angular representation of a finite hydrogen correction on the original nuclear paths (#2136)."""

import sys
import time
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import coupled
import exterior_gas as gas
import nuclear
import rotor_paths
import score
import stretch_paths
import tilt
import triple
import window_check as scoring
import window_mesh as mesh
import window_paths as paths
from study import check, refusal, report

ARCHIVE = "H2.window-orient.json"
PRIMARY = ("CI", "IC", "II")
SHIFT_LIMIT = 0.00025


def evaluate_slices(r, mats, t, knots, splines, grid):
    """U extends to the original cutoff. D is identically zero outside the specified window."""
    check(
        r.ndim == 2
        and r.size > 0
        and np.isfinite(r).all()
        and r.min() >= 0
        and np.isfinite(t)
        and t > 0
        and set(mats) == {"C", "I", "P"}
        and all(m.shape == (r.size, 9) and np.isfinite(m).all() for m in mats.values()),
        "misaligned slices, temperature or angular maps",
    )
    x = r.ravel()
    inside = (x >= knots[0]) & (x < knots[-1])
    band = np.searchsorted(paths.EDGES, x, side="right") - 1
    band[band < 0] = len(paths.BANDS)
    hit = band < len(paths.BANDS)

    def trace(values, samples, core):
        result = {}
        for name, mat in mats.items():
            energy = np.zeros(x.shape)
            energy[samples] = np.einsum("ij,ji->i", mat[samples], values)
            if core:
                energy[x < knots[0]] = np.inf
            result[name] = energy.reshape(r.shape) / t
        return result

    actions = {model: trace(spline(x[inside]), inside, True) for model, spline in splines.items()}
    delta = {method: trace(gas.interpolate(grid, x[hit], method), hit, False) for method in gas.METHODS}
    return band.reshape(r.shape), actions, delta


def measure(action, delta, band, weight):
    """Return the raw response and raw minus single-slice control, for each nested resolution."""
    check(
        action.ndim == 2
        and action.shape == delta.shape == band.shape
        and action.shape[1] == 64
        and weight.shape == (len(action),)
        and np.isfinite(weight).all()
        and np.isfinite(delta).all()
        and np.all(action >= -100)
        and np.all(action + delta >= -100)
        and np.issubdtype(band.dtype, np.integer)
        and np.all((band >= 0) & (band <= 4))
        and np.all(delta[band == 4] == 0),
        "invalid action, signed path weight, window or unresolved angular well",
    )
    baseline = np.exp(-action)
    single = -baseline * np.expm1(-delta)
    raw = []
    gap = []
    error = 0.0
    for step in (4, 2, 1):
        u, d = action[:, ::step], delta[:, ::step]
        size = u.shape[1]
        change = d.mean(axis=1)
        path = np.exp(-u.mean(axis=1))
        # Each local contribution uses the same switch for the whole moving pair.
        scaled = weight * path * paths.switch_average(change)
        labels = band[:, ::step].ravel()
        direct = np.bincount(labels, (scaled[:, None] * d).ravel(), minlength=5)[:4] / size
        control = np.bincount(labels, (weight[:, None] * single[:, ::step]).ravel(), minlength=5)[:4] / size
        raw.append(direct)
        gap.append(direct - control)
        # Independent, unpartitioned Boltzmann factors use no small-increment formula.
        total = weight @ (path - np.exp(-(u + d).mean(axis=1)))
        reference = weight @ (baseline[:, ::step] - np.exp(-(u + d))).mean(axis=1)
        error = max(error, abs(direct.sum() - total), abs(gap[-1].sum() - total + reference))
    values = np.stack((raw, gap))
    check(np.isfinite(values).all() and np.isfinite(error), "nonfinite angular response")
    return values, float(error)


def sample(plan, mapping, t, seeds, knots, splines, grid, deadline):
    sigma = nuclear.scale(plan["molecular_g_mol"], t)
    bridge = rotor_paths.Bridge((sigma / plan["effective_A"]) ** 2, coupled.SLICES)
    keys = [(m, k, p) for m in paths.MODELS for k in gas.METHODS for p in mesh.COMBINATIONS]
    blocks = {k: [] for k in keys}
    peak_error = 0.0
    for seed in seeds:
        batches = {k: [] for k in keys}
        rng = np.random.default_rng(seed)
        for _ in range(plan["samples"] // plan["batch"]):
            paths.guard(deadline, plan)
            r, direction, weight = coupled.separation(rng, coupled.BATCH, sigma)
            rs = rng.integers(0, 2**63, (2, 1 + len(bridge.levels)), dtype=np.uint64)
            a, sa = stretch_paths.streams(bridge, rs[0])
            b, sb = stretch_paths.streams(bridge, rs[1])
            odd = plan["odd_fraction"]
            signed = weight * (bridge.weight(sa, odd) * bridge.weight(sb, odd))
            mats = mapping.weights(a.reshape(-1, 3), b.reshape(-1, 3), direction)
            band, actions, shifts = evaluate_slices(r, mats, t, knots, splines, grid)
            for model, method, pair in keys:
                values, error = measure(actions[model][pair[0]], shifts[method][pair[1]], band, signed)
                check(error <= plan["limits"]["closure"], "inconsistent angular path sum")
                peak_error = max(error, peak_error)
                batches[model, method, pair].append(values)
        for key, batch in batches.items():
            blocks[key].append(np.mean(batch, axis=0))
    return {key: np.stack(value) for key, value in blocks.items()}, peak_error


def compare_cells(blocks, previous, tolerance):
    raw, gap = blocks[:, 0], blocks[:, 1]
    old, direct, _, _ = scoring.inspect_blocks(previous, {"closure": 1e-11})
    error = max(np.max(abs(gap - old[:, 1])), np.max(abs(raw[:, -1] - direct)))
    check(error <= tolerance, "angular replay changed the nine-cell paths")
    return float(error)


def contrasts(bands, limits):
    values = scoring.bands(bands)
    return {key: scoring.statistics(values[key], limits) for key in ("total", "outer_minus_inner")}


def screens(t, model, pair, stats, shift, limits):
    if pair not in PRIMARY:
        return {}
    checks = {"negative_total": scoring.screen(stats["total"], -1, 0, limits)["passed"]}
    if t in (100, 300, 400):
        sign = -1 if t == 100 or (t == 300 and model == "native") else 1
        checks["ordering"] = scoring.screen(stats["outer_minus_inner"], sign, 0, limits)["passed"]
    if pair == "II":
        test = shift["outer_minus_inner"]
        checks["small_shift"] = abs(test["mean"]) + limits["SE"] * test["SE"] <= SHIFT_LIMIT
    return checks


def summarize(t, model, blocks, classical, previous, limits):
    error = compare_cells(blocks["CC"], previous, limits["baseline"])
    values = {}
    for pair in mesh.COMBINATIONS:
        x = blocks[pair]
        check(x.shape == (8, 2, 3, 4) and np.isfinite(x).all(), "missing paired blocks")
        values[pair] = x[:, 1] + np.asarray(classical[pair]["bands"])
    variants = {}
    for pair, changed in values.items():
        stats = contrasts(changed, limits)
        delta = changed - values["CC"]
        # Keep the identical CC control on both sides of the raw paired difference.
        raw_shift = blocks[pair][:, 0] - blocks["CC"][:, 0]
        shifts = contrasts(delta, limits)
        difference = contrasts(delta - raw_shift, limits)
        variants[pair] = {
            "classical": classical[pair],
            "blocks": blocks[pair].tolist(),
            "band_means": changed[:, -1].mean(axis=0).tolist(),
            "estimate": stats,
            "shift": shifts,
            "common_control": contrasts(values["CC"] + raw_shift, limits),
            "difference": difference,
            "discrepancies": [k for k, v in difference.items() if abs(v["mean"]) > limits["SE"] * v["SE"]],
            "tests": screens(t, model, pair, stats, shifts, limits),
        }
    interaction = (values["II"] - values["IC"]) - (values["CI"] - values["CC"])
    return {"control_error": error, "variants": variants, "interaction": contrasts(interaction, limits)}


def temperature(t, plan, mapping, rules, cfg, fields, grid, old, base, seeds, deadline):
    knots, splines = mesh.splines(cfg, fields)
    classical = {}
    for model in paths.MODELS:
        paths.guard(deadline, plan)
        classical[model] = mesh.compare_trace(knots, splines[model], grid, t, rules, base[model])
    blocks, error = sample(plan, mapping, t, seeds, knots, splines, grid, deadline)
    row = {"T_K": t, "max_closure": error}
    for model in paths.MODELS:
        row[model] = {}
        for method in gas.METHODS:
            inputs = {pair: blocks[model, method, pair] for pair in mesh.COMBINATIONS}
            row[model][method] = summarize(
                t, model, inputs, classical[model][method], old["blocks"][model][method], plan["limits"]
            )
    return row


def totals(rows):
    counts = {name: {"passed": 0, "tested": 0} for name in ("negative_total", "ordering", "small_shift")}
    for row in rows:
        for m in paths.MODELS:
            for method in gas.METHODS:
                for v in row[m][method]["variants"].values():
                    for key, ok in v["tests"].items():
                        counts[key]["tested"] += 1
                        counts[key]["passed"] += int(ok)
    check([n["tested"] for n in counts.values()] == [72, 36, 24], "missing angular tests")
    return counts


def failure_counts(rows):
    return {
        pair: sum(
            not row[m][k]["variants"][pair]["classical"]["cosine_passed"]
            for row in rows
            for m in paths.MODELS
            for k in gas.METHODS
        )
        for pair in mesh.COMBINATIONS
    }


def evaluate(spent, *, polar=False):
    start = time.monotonic()
    plan = paths.protocol()
    deadline = start + paths.budget(plan, spent)
    reference = scoring.archived()
    previous = score.load_diagnostic(paths.RAW)
    classical = score.load_diagnostic(gas.ARCHIVE)
    cfg, data, prior = score.hydrogen_excitation()
    check(reference["pose_forecast_passed"] is False and prior is not None, "changed exposure history")
    mapping = mesh.Map(cfg["orientations"])
    rules = {"cosine": {n: mesh.quadrature(mapping, n) for n in (8, 12)}}
    if polar:
        rules["polar"] = {n: mesh.quadrature(mapping, n, polar=True) for n in (8, 12)}
        rules["polar"][16] = mesh.independent_rule(mapping)
    grid = np.asarray(classical["D_K"])
    rows = []
    for (t, fields), old, base, streams in zip(
        gas.references(cfg, data), previous["rows"], classical["rows"], prior["rows"], strict=True
    ):
        check(t == old["T_K"] == base["T_K"] == streams["T_K"], "changed angular schedule")
        rows.append(
            temperature(t, plan, mapping, rules, cfg, fields, grid, old, base, streams["seeds"], deadline)
        )
        paths.guard(deadline, plan)
        print(f"{t} K, {time.monotonic() - start:.2f} s, peak {triple.peak():.2f} MiB", file=sys.stderr)
    counts = totals(rows)
    cosine_failures = failure_counts(rows)
    original_ok = not any(cosine_failures.values())
    screened = all(v["tested"] == v["passed"] for v in counts.values())
    return report(
        schema="fchem.h2.window-orient.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        registration="fc-bd-001-knamg #2136",
        retry="fc-bd-001-knamg #2137" if polar else None,
        quadrature="polar" if polar else "cosine",
        cosine_failures=cosine_failures,
        original_quadrature_passed=original_ok,
        predicted_failure_pattern=all((n > 0) == (k in ("IC", "CI")) for k, n in cosine_failures.items()),
        sources={k: score.DIAGNOSTICS[k] for k in (paths.LOCK, paths.RAW, paths.SCORE, gas.ARCHIVE)},
        unit=plan["unit"],
        axes=["U", "D"],
        block_axes=["seed", "direct or gap", "slice count", "band"],
        bands=list(paths.BANDS),
        slices=plan["slices"],
        exact=list(mesh.EXACT),
        reduced=list(mesh.REDUCED),
        condition=mapping.condition,
        node_error=mapping.residual,
        projected_D_max_error_K=float(np.max(abs(mapping.projected @ grid - grid))),
        limits={**plan["limits"], "quadrature": mesh.TOLERANCE, "shift": SHIFT_LIMIT},
        scope="Two interpolants and a lower-order approximation. No guarantee between poses or outside support.",
        tests=counts,
        screens_passed=screened,
        passed=original_ok and screened,
        rows=rows,
    )


def verify(record, prior):
    """Rebuild the displayed statistics from all eight blocks. Preserve both integration verdicts."""
    plan = paths.protocol()
    rows = record["rows"]
    check(
        record["schema"] == "fchem.h2.window-orient.v1"
        and record["colour"] == "Estimated"
        and record["post_reveal"] is record["numerical_only"] is True
        and record["admitted"] is record["writes_to_chemdb"] is False
        and record["grants"] == []
        and record["sources"]
        == {k: score.DIAGNOSTICS[k] for k in (paths.LOCK, paths.RAW, paths.SCORE, gas.ARCHIVE)}
        and record["bands"] == list(paths.BANDS)
        and record["exact"] == list(mesh.EXACT)
        and record["reduced"] == list(mesh.REDUCED)
        and record["slices"] == plan["slices"]
        and record["limits"] == {**plan["limits"], "quadrature": mesh.TOLERANCE, "shift": SHIFT_LIMIT}
        and record["unit"] == plan["unit"]
        and record["quadrature"] == "polar"
        and record["registration"] == "fc-bd-001-knamg #2136"
        and record["retry"] == "fc-bd-001-knamg #2137"
        and record["original_quadrature_passed"] is record["passed"] is False
        and [r["T_K"] for r in rows] == plan["T_K"],
        "changed angular scope or claim",
    )
    for row, old in zip(rows, prior["rows"], strict=True):
        t = row["T_K"]
        check(t == old["T_K"] and 0 <= row["max_closure"] <= plan["limits"]["closure"], "lost paths")
        for model in paths.MODELS:
            for method in gas.METHODS:
                case = row[model][method]
                variants = case["variants"]
                check(list(variants) == list(mesh.COMBINATIONS), "incomplete angular variants")
                blocks = {k: scoring.array(v["blocks"], (8, 2, 3, 4)) for k, v in variants.items()}
                traces = {k: v["classical"] for k, v in variants.items()}
                for k, trace in traces.items():
                    for prefix in ("cosine_", ""):
                        fields = [prefix + "angle_step"]
                        if k == "II":
                            fields.append(prefix + "radial_step")
                        if not prefix:
                            fields.append("independent_step")
                        ok = all(
                            np.max(abs(scoring.array(trace[name], (4,)))) <= mesh.TOLERANCE
                            for name in fields
                        )
                        expected = trace["cosine_passed"] if prefix else True
                        check(ok is expected, "changed angular quadrature outcome")
                expected = summarize(t, model, blocks, traces, old["blocks"][model][method], plan["limits"])
                check(tilt.encode(case) == tilt.encode(expected), "angular block statistics disagree")
    counts = totals(rows)
    failures = failure_counts(rows)
    check(
        record["tests"] == counts
        and record["screens_passed"] is all(v["tested"] == v["passed"] for v in counts.values())
        and record["cosine_failures"] == failures
        and any(failures.values())
        and record["predicted_failure_pattern"]
        is all((n > 0) == (k in ("IC", "CI")) for k, n in failures.items()),
        "changed angular scores or initial failures",
    )
    return record


if __name__ == "__main__":
    try:
        check(
            len(sys.argv) in (3, 4)
            and sys.argv[1] == "--spent-s"
            and sys.argv[2].isdigit()
            and sys.argv[3:] in ([], ["--polar"]),
            "provide cumulative prior wall seconds with --spent-s",
        )
        sys.stdout.buffer.write(tilt.encode(evaluate(int(sys.argv[2]), polar=len(sys.argv) == 4)))
    except (ValueError, RuntimeError, TypeError, KeyError, IndexError, ArithmeticError, OSError) as exc:
        refusal(
            exc, "unresolved angular response", "Check both angular grids, the reference paths and caps."
        )

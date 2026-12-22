"""Replay all 32 reference substitutions on the same finite-range H₂ paths (#2139)."""

import sys
import time
from pathlib import Path

import numpy as np
from scipy.interpolate import PchipInterpolator

sys.path.insert(0, str(Path(__file__).resolve().parent))
import exterior_gas as gas
import score
import stretch_angles
import stretch_basis_check
import tilt
import triple
import window_check as scoring
import window_paths as paths
import window_share as share
from study import check, number, refusal, report

ARCHIVE = "H2.window-drivers.json"
SOURCES = (
    paths.LOCK,
    paths.RAW,
    paths.SCORE,
    gas.ARCHIVE,
    "H2.excitation-score.json",
    "H2.six-score.json",
    "H2.well.json",
    "H2.stretch-basis.json",
    "H2.stretch-relax.json",
)
QUADRATURE = 1e-8


def components(cfg, data, context):
    """Start at conventional DZ full CI. Hold its full CI minus CCSD(T) remainder in every mixed field."""
    lock, six, _ = score.hydrogen_six()
    check(
        cfg["r_A"] == lock["r_A"] == context.design["r_A"]
        and cfg["T_K"] == lock["T_K"] == context.design["T_K"]
        and cfg["bond_A"] == lock["bond_A"] == context.design["rigid_A"]
        and cfg["orientations"] == lock["orientations"] == context.design["orientations"]
        and data["integrate"] is six["integrate"] is True
        and data["order"]
        == ["DF-RHF", "DF-MP2", "DF-CCSD", "DF-CCSD(T)", "RHF", "MP2", "CCSD", "CCSD(T)", "FCI"]
        and six["terms"] == ["RHF", "MP2 correlation", "MP2"],
        "unmatched geometry, temperature or electronic columns",
    )
    dz = scoring.array(data["interaction_K"], (9, 26, 9))
    high = scoring.array(six["interaction_K"], (9, 26, 3))
    _, qz, _, _ = stretch_basis_check.inputs(context.design)
    # Use the counterpoise correlation component directly. Its sum with RHF need
    # not equal the separately rounded total energy after fragment cancellation.
    rhf = high[..., 0] - dz[..., 4]
    mp2 = high[..., 1] - (dz[..., 5] - dz[..., 4])
    increment = (qz[..., 3] - qz[..., 1]) - (dz[..., 7] - dz[..., 5])
    bond = context.composite[..., 2]
    check(
        bond.shape == (9, 26, 7)
        and np.isfinite(bond).all()
        and np.max(abs(high[..., 0] + high[..., 1] - high[..., 2])) < 1e-6,
        "unresolved bond motion or electronic energy sum",
    )
    return dz[..., 8], np.stack([rhf, mp2, increment, bond[..., 0]]), bond[..., 1:]


def substitute(parts, index, fields, limit):
    base, fixed, rotation = parts
    check(
        base.shape == (9, 26)
        and fixed.shape == (4, 9, 26)
        and rotation.shape == (9, 26, 6)
        and type(index) is int
        and 0 <= index < 6,
        "unmatched replacement fields or temperature index",
    )
    grids = np.broadcast_to(base[..., None], (*base.shape, share.SIZE)).copy()
    for bit, delta in zip(share.BITS, (*fixed, rotation[..., index]), strict=True):
        grids[..., (np.arange(share.SIZE) & bit) != 0] += delta[..., None]
    check(np.isfinite(grids).all(), "nonfinite replacement grid")
    error = max(float(abs(grids[..., i] - fields[k]).max()) for i, k in ((0, "ci"), (31, "post")))
    check(
        error <= limit,
        "substitutions changed the endpoint grids",
        "Check the order of RHF, MP2 correlation, the coupled-cluster increment and the two bond terms.",
    )
    return grids, error


def classical(knots, grids, weights, t, grid, method):
    """Recompute the control for each mixture at two radial orders, before sampling."""

    def responses(order):
        result = []
        for field in np.moveaxis(grids, -1, 0):
            v = gas.integrate(knots, field, weights, t, grid, np.zeros_like(grid), method, order)
            result.append([v[k][1] for k in paths.BANDS])
        return np.asarray(result)

    coarse = responses(32)
    step = coarse - responses(64)
    diff = share.pack(step.sum(axis=2))
    error = max(float(abs(x).max()) for x in (step, step.sum(axis=2), diff, share.ranking(diff)))
    check(np.isfinite(coarse).all() and error <= QUADRATURE, "unresolved reference quadrature")
    return share.pack(coarse.sum(axis=2)), error


def actions(spline, r, cells, t):
    """Use cubic coefficients of each *combined* knot grid. Reusing old slopes would change the test."""
    knots = spline.x
    check(
        r.ndim == 2
        and cells.shape == r.shape
        and np.isfinite(r).all()
        and (r >= 0).all()
        and np.issubdtype(cells.dtype, np.integer)
        and np.all((cells >= 0) & (cells < 9))
        and number(t)
        and t > 0,
        "invalid radial points, angular cells or temperature",
    )
    inside = (r >= knots[0]) & (r < knots[-1])
    x = r[inside]
    idx = np.searchsorted(knots, x, side="right") - 1
    dr = (x - knots[idx])[:, None]
    a, b, c, d = spline.c[:, idx, cells[inside]]
    out = np.zeros((*r.shape, spline.c.shape[-1]))
    out[inside] = (((a * dr + b) * dr + c) * dr + d) / t
    check(np.isfinite(out).all() and np.all(out >= -100), "nonfinite or unbounded reference potential")
    out[r < knots[0]] = np.inf
    return out


def measure(action, delta, band, weights):
    """Compute all controlled changes per batch, with an independent unsplit Boltzmann check."""
    check(
        action.ndim == 3
        and action.shape[:2] == delta.shape == band.shape
        and delta.shape[1] == 64
        and action.shape[2] > 0
        and weights.shape == (len(action),)
        and np.isfinite(weights).all()
        and np.isfinite(delta).all()
        and np.issubdtype(band.dtype, np.integer)
        and np.all((band >= 0) & (band <= 4))
        and (delta[band == 4] == 0).all()
        and np.all(action >= -100),
        "incomplete or invalid reference batch",
    )
    shifted = action + delta[..., None]
    check(np.all(shifted >= -100), "unresolved perturbed attraction")
    baseline = np.exp(-action)
    single = baseline * np.expm1(-delta[..., None])
    direct_single = np.exp(-shifted) - baseline
    steps, error = [], 0.0
    for step in (4, 2, 1):
        d = delta[:, ::step]
        labels = band[:, ::step]
        mean = d.mean(axis=1)
        path = np.exp(-action[:, ::step].mean(axis=1))
        switch = path * (weights * paths.switch_average(mean))[:, None]
        # One common lambda integral. Each single-slice control enters exactly one band.
        masks = np.arange(4)[:, None, None] == labels
        direct = (masks * d).mean(axis=2) @ switch
        factors = (masks * weights[:, None] / d.shape[1]).reshape(4, -1)
        control = factors @ single[:, ::step].reshape(-1, action.shape[-1])
        parts = (direct + control).T
        steps.append(share.pack(parts))
        whole = weights @ (
            path - np.exp(-shifted[:, ::step].mean(axis=1)) + direct_single[:, ::step].mean(axis=1)
        )
        error = max(error, float(abs(whole - parts.sum(axis=1)).max()))
    result = np.stack(steps, axis=1)
    check(np.isfinite(result).all() and np.isfinite(error), "nonfinite paired response")
    return result, error


def sample(plan, t, fields, seeds, knots, grids, grid, deadline):
    _, samples = paths.ensemble(plan, t, fields, deadline)
    spline = PchipInterpolator(knots, grids, axis=1, extrapolate=False)
    blocks = {k: [] for k in gas.METHODS}
    error = 0.0
    for seed in seeds:
        batches = {k: [] for k in gas.METHODS}
        for r, cells, weight, controls, _ in samples(seed):
            action = actions(spline, r, cells, t)
            for i, key in ((0, "native"), (-1, "transfer")):
                check(
                    np.allclose(action[..., i], controls[key], atol=1e-10 / t, rtol=0),
                    "changed endpoint path",
                )
            for method in gas.METHODS:
                band, values = paths.perturbations(r, cells, grid, np.zeros_like(grid), method)
                terms, closure = measure(action, values[1] / t, band, weight)
                error = max(error, closure)
                check(error <= plan["limits"]["closure"], "batch lost part of the simultaneous switch")
                batches[method].append(terms)
        for method in gas.METHODS:
            blocks[method].append(np.mean(batches[method], axis=0))
    return {k: np.stack(v, axis=1) for k, v in blocks.items()}, error


def summarize(t, method, values, classic, old, original, limits):
    """Pair both endpoints with all archived blocks and reevaluate the contrast from all subsets."""
    check(
        values.shape == (32, 8, 3, 3) and classic.shape == (32, 3) and np.isfinite(classic).all(),
        "incomplete finite-window archive",
    )
    error = 0.0
    for mask, model in ((0, "native"), (31, "transfer")):
        parts, _, _, _ = scoring.inspect_blocks(old["blocks"][model][method], limits)
        terms = original[model][method]["bands"]
        control = share.pack(np.array([terms[key]["signed"] for key in paths.BANDS]))
        gap = share.pack(parts[:, 1])
        error = max(
            error, float(abs(classic[mask] - control).max()), float(abs(values[mask] - control - gap).max())
        )
    check(
        error <= limits["baseline"],
        "failed to reproduce paired endpoints",
        "Restore all initial seeds, normal spin fractions, classical controls and paired responses.",
    )
    return {
        "classical": classic.tolist(),
        "blocks": values.tolist(),
        "endpoint_error": error,
        **share.assess(t, values, limits),
    }


def header(plan):
    return report(
        schema="fchem.h2.window-drivers.v1",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        registration="fc-bd-001-tbfzi #2139",
        sources={k: score.DIAGNOSTICS[k] for k in SOURCES},
        unit=plan["unit"],
        terms=dict(zip(share.TERMS, share.BITS, strict=True)),
        orders=120,
        block_axes=["subset", "seed", "slice count", "band"],
        bands=list(share.BANDS),
        slices=plan["slices"],
        limits={**plan["limits"], "quadrature": QUADRATURE},
    )


def finish(plan, rows):
    counts = share.totals(rows, gas.METHODS)
    return {
        **header(plan),
        "tests": counts,
        "passed": all(v["tested"] == v["passed"] for v in counts.values()),
        "rows": rows,
    }


def evaluate(spent):
    start = time.monotonic()
    plan = paths.protocol()
    deadline = start + paths.budget(plan, spent)
    previous = score.load_diagnostic(paths.RAW)
    known = score.load_diagnostic(gas.ARCHIVE)
    cfg, data, prior = score.hydrogen_excitation()
    check(
        scoring.archived()["pose_forecast_passed"] is False and prior is not None,
        "changed exposure history or missing controls",
    )
    grid = np.asarray(known["D_K"])
    weights = np.asarray(cfg["orientations"])[:, 3]
    knots = np.asarray(cfg["r_A"])
    components_K = components(cfg, data, stretch_angles.inputs())
    rows = []
    for i, ((t, fields), old, original, ref) in enumerate(
        zip(gas.references(cfg, data), previous["rows"], known["rows"], prior["rows"], strict=True)
    ):
        check(
            t == old["T_K"] == original["T_K"] == ref["T_K"] == plan["T_K"][i],
            "incorrect pairing of temperature blocks",
        )
        grids, grid_error = substitute(components_K, i, fields, plan["limits"]["baseline"])
        controls = {k: classical(knots, grids, weights, t, grid, k) for k in gas.METHODS}
        gaps, error = sample(plan, t, fields, ref["seeds"], knots, grids, grid, deadline)
        row = {
            "T_K": t,
            "grid_error_K": grid_error,
            "max_closure": error,
            "quadrature_error": max(x[1] for x in controls.values()),
        }
        for method in gas.METHODS:
            classic = controls[method][0]
            values = gaps[method] + classic[:, None, None, :]
            row[method] = summarize(t, method, values, classic, old, original, plan["limits"])
        rows.append(row)
        paths.guard(deadline, plan)
        print(
            f"{t} K, {time.monotonic() - start:.2f} s, peak {triple.peak():.2f} MiB",
            file=sys.stderr,
            flush=True,
        )
    return finish(plan, rows)


def verify(record, plan, previous, known):
    """Rescore every retained block without drawing paths or revisiting the electronic solver."""
    limits = plan["limits"]
    check([r["T_K"] for r in record["rows"]] == plan["T_K"], "missing reference temperatures")
    rows = []
    for row, old, original in zip(record["rows"], previous["rows"], known["rows"], strict=True):
        t = row["T_K"]
        check(t == old["T_K"] == original["T_K"], "changed reference pairing")
        checked = {"T_K": t}
        for key, cap in (
            ("grid_error_K", limits["baseline"]),
            ("max_closure", limits["closure"]),
            ("quadrature_error", QUADRATURE),
        ):
            check(number(row[key]) and 0 <= row[key] <= cap, "unresolved reference control")
            checked[key] = row[key]
        for method in gas.METHODS:
            item = row[method]
            values = scoring.array(item["blocks"], (32, 8, 3, 3))
            classic = scoring.array(item["classical"], (32, 3))
            checked[method] = summarize(t, method, values, classic, old, original, limits)
        rows.append(checked)
    check(
        tilt.encode(record) == tilt.encode(finish(plan, rows)),
        "changed reference attribution or decisions",
        "Regenerate all signed tests from the original paired blocks and preserve failed screens.",
    )
    return record


def archived():
    return verify(
        score.load_diagnostic(ARCHIVE),
        paths.protocol(),
        score.load_diagnostic(paths.RAW),
        score.load_diagnostic(gas.ARCHIVE),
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
            "unresolved reference sensitivity",
            "Recheck the five replacement grids, all eight paired blocks and caps.",
        )

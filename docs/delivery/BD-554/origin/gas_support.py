"""Classical support of rigid H2 corrections, with paired quantum controls from earlier work."""

import hashlib
import math
import sys
import time
from itertools import pairwise
from pathlib import Path

import numpy as np
from scipy.interpolate import PchipInterpolator

sys.path.insert(0, str(Path(__file__).resolve().parent))
import basis_limit
import excitation_gas
import score
import six_gas
import stretch_angles
import stretch_basis_paths
import tilt
import tilt_check
import triple_check
from study import check, read_json, refusal, report

ARCHIVE = "H2.support.json"
RADII = (2.70, 2.95, 3.32, 3.96, 4.55)
PIVOTS = (1, 4, 7)
FACTOR = 2 * math.pi * 0.602214076
MODELS = {"native": ("conventional", "ci"), "transfer": ("full", "post")}


def infer(points, kept=RADII, *, nearest=False, linear=False):
    """Only use retained distances. Fill missing endpoint twists before interpolating."""
    check(
        len(kept) >= 3
        and tuple(sorted(set(kept))) == tuple(kept)
        and set(kept) <= set(RADII)
        and kept[0] == RADII[0]
        and kept[-1] == RADII[-1],
        "missing radial support",
    )
    complete = kept[1:-1]
    grid = np.empty((9, len(kept)))
    for j, r in enumerate(kept):
        # Use 3.32 if available, otherwise the nearest remaining complete shell.
        mid = min(complete, key=lambda x: abs(x - (r if nearest else 3.32)))
        for i in range(9):
            anchor = 3 * (i // 3) + 1
            if r in complete or i == anchor:
                grid[i, j] = points[i, r]
            else:
                contrast = points[i, mid] - points[anchor, mid]
                grid[i, j] = points[anchor, r] + (mid / r) ** 6 * contrast
    check(np.isfinite(grid).all(), "incomplete angular observations")
    nodes = np.asarray(kept)

    def at(x):
        x = np.asarray(x)
        check(np.all((x >= nodes[0]) & (x <= nodes[-1])), "refusing exterior interpolation")
        if linear:
            return np.asarray([np.interp(x, nodes, row) for row in grid])
        return np.asarray([np.interp(-1 / x, -1 / nodes, row * nodes**6) / x**6 for row in grid])

    return at


def variants(points):
    out = {
        "five": infer(points),
        "three": infer(points, RADII[::2]),
        "nearest": infer(points, nearest=True),
        "linear": infer(points, linear=True),
    }
    omitted = []
    for r in RADII[1:-1]:
        key = f"omit_{r:.2f}"
        predict = infer(points, [x for x in RADII if x != r])
        error = predict(r) - [points[i, r] for i in range(9)]
        omitted.append({"r_A": r, "errors_K": error.tolist(), "mae_K": float(np.mean(abs(error)))})
        out[key] = predict
    return out, omitted


def outer_limits(knots, grid, weights, t, core, c6):
    """Conditional absolute bounds. PCHIP never goes below both endpoints of one segment."""
    check(
        knots[0] == 1.8
        and knots[-1] == 19
        and np.all(np.diff(knots) > 0)
        and RADII[0] in knots
        and RADII[-1] in knots
        and grid.shape == (len(weights), len(knots))
        and np.isfinite(grid).all()
        and np.all(weights >= 0)
        and abs(sum(weights) - 1) < 1e-12
        and t > 0
        and min(core, c6) >= 0
        and math.isfinite(core + c6),
        "invalid boundary assumptions",
    )
    low, high = RADII[0], RADII[-1]
    a, b = knots[:-1], knots[1:]
    boltz = weights @ np.exp(-np.minimum(grid[:, :-1], grid[:, 1:]) / t)
    inner = np.where(b <= low, (b**3 - a**3) / 3, 0)
    outer = np.where(a >= high, (a**-3 - b**-3) / 3, 0)
    # Convexity gives expm1(z*x) <= x*expm1(z) for x=(high/r)^6 in [0,1].
    # At distances beyond 19 A the reference potential is identically zero.
    gain = FACTOR * high**6 * math.expm1(c6 / (t * high**6))
    return {
        "core": float(FACTOR * math.expm1(core / t) * (boltz @ inner)),
        "tail_to_19": float(gain * (boltz @ outer)),
        "tail_beyond_19": float(gain / (3 * knots[-1] ** 3)),
    }


def quadrature(knots, order):
    u, w = np.polynomial.legendre.leggauss(order)
    half = np.diff(knots)[:, None] / 2
    r = knots[:-1, None] + half * (u + 1)
    return r, FACTOR * half * w * r**2


def measure(knots, weights, before, after, t, models, caps, order=32):
    """Integrate differences on identical nodes. Never continue the fitted function past its endpoints."""
    check(
        {*RADII, 2.4, 5.5, 7.7} <= set(knots)
        and math.isfinite(t)
        and t > 0
        and before.shape == after.shape
        and all(source in ("before", "after") for source, _ in models.values()),
        "inconsistent integration boundaries or gas reference",
    )
    r, volume = quadrature(knots, order)
    u, v = (PchipInterpolator(knots, field, axis=1, extrapolate=False)(r) for field in (before, after))
    kernel = weights[:, None, None] * volume
    difference = -kernel * np.exp(-u / t) * np.expm1(-(v - u) / t)
    middle = (knots[:-1] >= RADII[0]) & (knots[1:] <= RADII[-1])
    bands = {}
    for name, mask in [
        ("core", knots[1:] <= RADII[0]),
        ("window", middle),
        ("tail", knots[:-1] >= RADII[-1]),
    ]:
        part = difference[:, mask]
        bands[name] = {"signed": float(part.sum()), "absolute": float(abs(part).sum())}
    exterior = []
    for a, b in ((1.8, 2.4), (2.4, 2.7), (4.55, 5.5), (5.5, 7.7), (7.7, 19.0)):
        part = difference[:, (knots[:-1] >= a) & (knots[1:] <= b)]
        exterior.append(
            {"range_A": [a, b], "signed": float(part.sum()), "absolute": float(abs(part).sum())}
        )
    terms = {}
    x = r[middle]
    for name, (baseline, family) in models.items():
        factor = -kernel[:, middle] * np.exp(-(u if baseline == "before" else v)[:, middle] / t)
        shifts = {key: factor * np.expm1(-fn(x) / t) for key, fn in family.items()}
        estimates = {key: float(value.sum()) for key, value in shifts.items()}
        inner = (x >= RADII[1]) & (x <= RADII[-2])
        terms[name] = {
            "window": estimates,
            "inner_window": float(shifts["five"][:, inner].sum()),
            "pieces": [float(shifts["five"][:, (x >= a) & (x <= b)].sum()) for a, b in pairwise(RADII)],
        }
        if name == "known":
            err = shifts["five"] - difference[:, middle]
            terms[name].update(error=float(err.sum()), absolute_error=float(abs(err).sum()))
    return {
        "bands": bands,
        "exterior": exterior,
        "total": float(difference.sum()),
        **terms,
        "conditional": {
            str(k): outer_limits(knots, after, weights, t, k * caps[0], k * caps[1]) for k in (1, 2)
        },
    }


def paired(row, name):
    old, new = MODELS[name]
    contrast = row["contrasts"][name + "_post"]
    shift = np.subtract(row["blocks"][new], row["blocks"][old])
    stats = stretch_basis_paths.statistics(shift)
    check(
        stats == contrast["quantum"]
        and len(row["seeds"]) == len(set(row["seeds"])) == 8
        and all(
            stretch_basis_paths.statistics(np.asarray(row["blocks"][m])) == row["quantum"][m]
            for m in (old, new)
        ),
        "changed paired block results",
    )
    return {
        "before": row["quantum"][old]["mean"],
        "after": row["quantum"][new]["mean"],
        "shift": stats["mean"],
        "SE": stats["SE"],
        "differences": shift[:, 2].tolist(),
    }


def observations(cfg, data):
    original = triple_check.archived()
    new = tilt_check.archived()
    check(original["usable"] and new["passed"] and new["radial_passed"], "unresolved basis controls")
    dz = data["errors"]["excitation"]["actual_K"]
    samples = list(original["comparison"]["rows"])
    for shell in new["radii"]:
        samples.extend(shell["rows"])
    points = {(v["pose"] - 1, v["r_A"]): v["actual_K"] for v in samples}
    required = {(i, r) for r in RADII for i in (PIVOTS if r in (RADII[0], RADII[-1]) else range(9))}
    check(set(points) == required and len(samples) == 33, "wrong electronic support")
    smaller = {(i, r): dz[i][cfg["r_A"].index(r)] for i, r in sorted(required)}
    return smaller, {k: points[k] - smaller[k] for k in smaller}


def prior_curves():
    curves = {}
    for name, digest in score.FROZEN.items():
        raw = (Path(__file__).resolve().parent / "frozen" / name / "forecast.json").read_bytes()
        check(hashlib.sha256(raw).hexdigest() == digest, "changed original forecast")
        curves[name] = read_json(raw)["predictions"]["primary"]["B2_cm3_mol"]
    return curves


def scales(points):
    return max(map(abs, points.values())), max(abs(v) * r**6 for (_, r), v in points.items())


def exterior_test(knots, dz, small):
    """Check the envelope recipe at omitted DZ grid nodes, without using them to set its scales."""
    core, c6 = scales(small)
    out = {}
    for name, mask in (("core", knots < RADII[0]), ("tail", knots > RADII[-1])):
        x = knots[mask]
        ratio = np.abs(dz[:, mask]) / (core if name == "core" else c6 / x**6)
        i, j = np.unravel_index(ratio.argmax(), ratio.shape)
        out[name] = {
            "max_ratio": float(ratio[i, j]),
            "pose": int(i + 1),
            "r_A": float(x[j]),
            "outside": [int((ratio > k).sum()) for k in (1, 2)],
            "count": int(ratio.size),
        }
    return out


def evaluate():
    started = time.monotonic()
    cfg, data, gas = score.hydrogen_excitation()
    lock, energies, _ = score.hydrogen_six()
    ctx = stretch_angles.inputs()
    check(
        gas is not None
        and gas["checks"]["passed"]
        and gas["B2_unit"] == "cm3/mol"
        and cfg["orientations"] == ctx.design["orientations"]
        and cfg["r_A"] == ctx.design["r_A"]
        and cfg["bond_A"] == ctx.design["rigid_A"]
        and cfg["T_K"] == [100, 150, 200, 250, 300, 400],
        "incompatible support inputs",
    )
    step = basis_limit.steps(ctx)[0]
    weights = np.array(cfg["orientations"])[:, 3]
    knots = np.asarray(cfg["r_A"])
    small, extra = observations(cfg, data)
    control, small_errors = variants(small)
    estimates, errors = variants(extra)
    caps = scales(extra)
    known = np.asarray(data["errors"]["excitation"]["actual_K"])
    rows = []
    for i, row in enumerate(gas["rows"]):
        base = six_gas.grids(ctx, lock, energies, i, step)
        fields = excitation_gas.grids(base, data)
        t = row["T_K"]
        models = {}
        for key, (old, new) in MODELS.items():
            families = {"additional": ("after", estimates)}
            if key == "native":
                families["known"] = ("before", control)
            values = measure(knots, weights, fields[old], fields[new], t, families, caps)
            ref = row["classical"]
            total = ref[new] - ref[old]
            check(
                abs(total - values["total"]) < 1e-8
                and abs(total - row["contrasts"][key + "_post"]["classical"]) < 1e-8
                and abs(total - sum(v["signed"] for v in values["bands"].values())) < 1e-8,
                "changed classical gas comparison",
            )
            models[key] = {**values, "before": ref[old], "after": ref[new], "quantum": paired(row, key)}
        rows.append({"T_K": t, **models})
        check(time.monotonic() - started < 120, "support analysis time limit")
    return report(
        schema="fchem.h2.support.v1",
        numerical_only=True,
        post_reveal=True,
        writes_to_chemdb=False,
        forecast_sha256=score.FROZEN,
        original_primary=prior_curves(),
        sources={
            name: score.DIAGNOSTICS[name]
            for name in (
                "H2.excitation-lock.json",
                "H2.excitation-score.json",
                "H2.excitation-gas.json",
                "H2.six-lock.json",
                "H2.six-score.json",
                "H2.triple-score.json",
                "H2.tilt-score.json",
            )
        },
        scope="Conditional classical changes only. Quantum shifts refer solely to the earlier DZ correction.",
        B2_unit="cm3/mol",
        bond_A=cfg["bond_A"],
        radii_A=RADII,
        models=MODELS,
        core_scale_K=caps[0],
        tail_scale_K_A6=caps[1],
        dz_test=exterior_test(knots, known, small),
        omitted={"known": small_errors, "additional": errors},
        rows=rows,
    )


if __name__ == "__main__":
    try:
        sys.stdout.buffer.write(tilt.encode(evaluate()))
    except (ValueError, RuntimeError, TypeError, KeyError, IndexError, ArithmeticError, OSError) as exc:
        refusal(
            exc, "unresolved gas support", "Check all five distances, matched paths and archived surfaces."
        )

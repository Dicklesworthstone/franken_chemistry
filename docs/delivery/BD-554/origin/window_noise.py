"""Independent node perturbations of the sampled H₂ outer-minus-inner contrast (#2130)."""

import sys
import time
from dataclasses import dataclass
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import coupled
import exterior_gas as gas
import score
import tilt
import triple
import window_check
import window_paths as paths
from study import check, refusal, report

ARCHIVE = "H2.window-noise.json"
PAD = 1e-12
TOL = 1e-10
NODES = 72
TARGETS = ("controlled", "direct", "anchor", "anchor_minus_direct")


class Inputs:
    """Two nonnegative coefficients per slice, indexed by pose then radius. Keep shared nodes shared."""

    def __init__(self, r, cells, t, method, grid, noise):
        check(
            np.isfinite(r).all()
            and np.all(r >= 0)
            and r.shape == cells.shape
            and np.issubdtype(cells.dtype, np.integer)
            and np.all((0 <= cells) & (cells < 9))
            and grid.shape == noise.shape == (9, 8)
            and np.isfinite([grid, noise]).all()
            and np.all(noise >= 0)
            and method in gas.METHODS
            and t > 0
            and np.isfinite(t),
            "invalid quantum sensitivity grid",
        )
        knots = gas.R
        inside = (r >= knots[0]) & (r < knots[-1])
        self.c = np.where(inside, np.where(r < 2.70, -1, np.where(r >= 4.55, 1, 0)), 0)
        x = np.clip(r, knots[0], knots[-1])
        j = np.minimum(np.searchsorted(knots, x, side="right") - 1, len(knots) - 2)
        lo, hi = knots[j], knots[j + 1]
        # In scaled mode (1/lo-1/x)/(1/lo-1/hi) = (x-lo) hi / ((hi-lo) x).
        power = 7 if method == "scaled" else 0
        scale = inside / (t * (hi - lo))
        self.left = (hi - x) * (lo / x) ** power * scale
        self.right = (x - lo) * (hi / x) ** power * scale
        self.idx = 8 * cells + j
        self.noise = noise.ravel()
        self.x = self.interpolate(grid.ravel())
        self.e = self.interpolate(self.noise)

    def interpolate(self, field):
        return self.left * field[self.idx] + self.right * field[self.idx + 1]

    def gradient(self, dx):
        """Differentiate with respect to the 72 unit perturbations, each scaled by its own noise."""

        def collect(index, values):
            return np.bincount(index.ravel(), values.ravel(), minlength=NODES)

        return self.noise * (collect(self.idx, self.left * dx) + collect(self.idx + 1, self.right * dx))


@dataclass
class Response:
    values: np.ndarray  # common low shift, center, common high shift
    gradient: np.ndarray  # one signed coefficient per shared input at the center
    remainder: float  # bound on all terms beyond first order in the specified input box

    def __add__(self, other):
        return Response(
            self.values + other.values, self.gradient + other.gradient, self.remainder + other.remainder
        )

    def __sub__(self, other):
        return Response(
            self.values - other.values, self.gradient - other.gradient, self.remainder + other.remainder
        )


def single(inputs, weight):
    """Weighted 1-exp(-x). Use positive quadrature weights or the signed, subtracted slice control."""
    x, e = inputs.x, inputs.e
    w = inputs.c * weight
    values = np.array([-np.sum(w * np.expm1(-y)) for y in (x - e, x, x + e)])
    gradient = inputs.gradient(w * np.exp(-x))
    remainder = np.sum(abs(w) * np.exp(-x + e) * e**2) / 2
    return Response(values, gradient, float(remainder))


def derivative(m):
    """Derivative of the common coupling integral. Integrate the exponential series near zero."""
    small = abs(m) < 0.1
    result = np.empty_like(m, dtype=float)
    x = m[~small]
    result[~small] = (np.exp(-x) - paths.switch_average(x)) / x
    x = m[small]
    term = np.ones_like(x)
    total = term / 2
    for n in range(1, 12):
        term *= -x / n
        total += term / (n + 2)
    result[small] = -total
    return result


def path_terms(inputs, action, weight):
    """Differentiate B f(M) and the anchor alternative c0 (1-exp(-M))."""
    x, e, c = inputs.x, inputs.e, inputs.c
    check(
        x.shape == action.shape
        and x.ndim == 2
        and weight.shape == (len(x),)
        and (np.isfinite(action) | np.isposinf(action)).all()
        and np.isfinite(weight).all(),
        "invalid path action or signed weights",
    )
    m, b = x.mean(axis=1), (c * x).mean(axis=1)
    em, eb = e.mean(axis=1), (abs(c) * e).mean(axis=1)
    w = weight * np.exp(-action.mean(axis=1))
    direct, anchor = [], []
    for v in (x - e, x, x + e):
        avg = v.mean(axis=1)
        direct.append(w @ ((c * v).mean(axis=1) * paths.switch_average(avg)))
        anchor.append(-(w * c[:, 0]) @ np.expm1(-avg))
    n = x.shape[1]
    dx = (w / n)[:, None] * (c * paths.switch_average(m)[:, None] + (b * derivative(m))[:, None])
    da = (w * c[:, 0] * np.exp(-m) / n)[:, None]
    # |f'| <= L/2, |f''| <= L/3 along any segment in the input box, L = exp(max(0,-M+em)).
    rem = (abs(w) * np.exp(np.maximum(0, -m + em))) @ (abs(b) * em**2 / 6 + eb * em / 2)
    rem_anchor = abs(w * c[:, 0]) @ (np.exp(-m + em) * em**2 / 2)
    return (
        Response(np.array(direct), inputs.gradient(dx), float(rem)),
        Response(np.array(anchor), inputs.gradient(da), float(rem_anchor)),
        single(inputs, -weight[:, None] * np.exp(-action) / n),
    )


def mean_response(entries):
    return Response(
        np.mean([x.values for x in entries], axis=0),
        np.mean([x.gradient for x in entries], axis=0),
        float(np.mean([x.remainder for x in entries])),
    )


def margin(values, direction):
    stats = coupled.summary(values)
    return direction * stats["mean"] - 3 * stats["SE"]


def assess(blocks):
    """Keep noise coherent across the eight blocks and allow the sampling SE itself to move."""
    check(len(blocks) == 8, "incomplete quantum sensitivity blocks")
    y = np.stack([b.values for b in blocks])
    g = np.stack([b.gradient for b in blocks])
    r = np.asarray([b.remainder for b in blocks])
    check(
        y.shape == (8, 3)
        and g.shape == (8, NODES)
        and r.shape == (8,)
        and np.isfinite(y).all()
        and np.isfinite(g).all()
        and np.isfinite(r).all()
        and np.all(r >= 0),
        "invalid gradient, response or remainder",
    )
    z = y[:, 1]
    check(
        np.all(
            abs(y[:, (0, 2)] - z[:, None] - g.sum(axis=1)[:, None] * np.array([-1, 1])) <= r[:, None] + PAD
        ),
        "common input shift exceeds nonlinear allowance",
    )
    # SE(z) = ||z - mean(z)|| / sqrt(n(n-1)). Centering is an orthogonal projection.
    n = len(z)
    scale = np.sqrt(n * (n - 1))
    center = z - z.mean()
    dg = g - g.mean(axis=0)
    direction = int(np.sign(z.mean()))
    mean_loss = float(abs(g.mean(axis=0)).sum())
    se_loss = float(np.linalg.norm(dg, axis=0).sum() / scale)
    nonlinear = float(r.mean() + 3 * np.linalg.norm(r) / scale)
    nominal = margin(z, direction)
    lower = nominal - mean_loss - 3 * se_loss - nonlinear - PAD
    status = "retained" if lower > 0 else "inconclusive"
    witness = None
    if nominal <= 0:
        status = "unresolved_at_center"
    elif lower <= 0:
        # A single point suffices to refute uniform separation. Failure to find one proves nothing.
        slope = direction * g.mean(axis=0)
        if np.linalg.norm(center) > 0:
            slope -= 3 * (center @ dg) / (scale * np.linalg.norm(center))
        corner = -np.sign(slope)
        trial = z + g @ corner
        upper = margin(trial, direction) + nonlinear + PAD
        if upper <= 0:
            status = "lost_margin"
        witness = {
            "unit_shifts": corner.astype(int).reshape(9, 8).tolist(),
            "linear_blocks": trial.tolist(),
            "upper_margin": float(upper),
        }
    return {
        **coupled.summary(z),
        "direction": direction,
        "margin": float(nominal),
        "mean_loss": mean_loss,
        "SE_loss": se_loss,
        "nonlinear_loss": nonlinear,
        "lower_margin": float(lower),
        "status": status,
        "corner": witness,
        "mean_coefficients": g.mean(axis=0).reshape(9, 8).tolist(),
    }


def classical_terms(cfg, fields, t, grid, noise):
    weights = np.array(cfg["orientations"])[:, 3]
    result = {}
    for model, field in paths.MODELS.items():
        x, kernel = gas.kernel(np.asarray(cfg["r_A"]), fields[field], weights, t, 32)
        r = np.broadcast_to(x, kernel.shape)
        cells = np.broadcast_to(np.arange(9)[:, None, None], r.shape)
        for method in gas.METHODS:
            result[model, method] = single(Inputs(r, cells, t, method, grid, noise), -kernel)
    return result


def verify(block, terms, reference):
    """Recover each stored 64-slice contrast without using its interpolation or attribution code."""

    def contrast(a):
        return a[..., 2] + a[..., 3] - a[..., 0]

    center = np.array([contrast(np.asarray(block[k])) for k in ("direct", "anchor")])
    classical = np.array([reference["outer"][case] - reference["inner"][case] for case in paths.SCENARIOS])
    previous = contrast(np.asarray(block["parts"])[:, 2]) + classical
    errors = [
        abs(terms["direct"].values[1] - center[0]),
        abs(terms["anchor"].values[1] - center[1]),
        *abs(terms["controlled"].values - previous),
    ]
    check(max(errors) < TOL, "changed central or shifted quantum contrast")
    return float(max(errors))


def temperature(plan, prior, ref, fields, cfg, grid, noise, deadline):
    t = prior["T_K"]
    check(ref["T_K"] == t, "mismatched quantum noise temperature")
    _, samples = paths.ensemble(plan, t, fields, deadline)
    classical = classical_terms(cfg, fields, t, grid, noise)
    by_case = {case: [] for case in classical}
    error = 0.0
    for index, seed in enumerate(prior["seeds"]):
        batches = {case: [] for case in classical}
        for r, cells, w, actions, _ in samples(seed):
            for method in gas.METHODS:
                inputs = Inputs(r, cells, t, method, grid, noise)
                for model, action in actions.items():
                    batches[model, method].append(path_terms(inputs, action, w))
        for (model, method), rows in batches.items():
            direct, anchor, control = (mean_response(entries) for entries in zip(*rows, strict=True))
            terms = {
                "controlled": direct + control + classical[model, method],
                "direct": direct,
                "anchor": anchor,
                "anchor_minus_direct": anchor - direct,
            }
            stored = prior["blocks"][model][method][index]
            error = max(error, verify(stored, terms, ref[model][method]["bands"]))
            by_case[model, method].append(terms)
    result = {"T_K": t, "max_error": error}
    for (model, method), blocks in by_case.items():
        result.setdefault(model, {})[method] = {key: assess([b[key] for b in blocks]) for key in TARGETS}
    return result


def tests(rows):
    cases = {
        (r["T_K"], model, method): r[model][method]
        for r in rows
        for model in paths.MODELS
        for method in gas.METHODS
    }
    check(len(cases) == 24, "incomplete response grid")

    def holds(stat, sign):
        return stat["direction"] == sign and stat["status"] == "retained"

    flipped = {
        key: g for key, g in cases.items() if g["direct"]["direction"] * g["anchor"]["direction"] < 0
    }
    check(
        set(flipped)
        == {(300, "transfer", "scaled"), (300, "transfer", "linear"), (400, "native", "linear")},
        "different exposed anchor reversals",
    )
    warm = flipped[400, "native", "linear"]
    return {
        "endpoints": all(
            holds(g["controlled"], -1 if t == 100 else 1)
            for (t, _, _), g in cases.items()
            if t in (100, 400)
        ),
        "reference_split_300": all(
            holds(g["controlled"], -1 if model == "native" else 1)
            for (t, model, _), g in cases.items()
            if t == 300
        ),
        "anchor_shift": all(holds(g["anchor_minus_direct"], -1) for g in cases.values()),
        "lost_reversal_margin": any(
            g[q]["status"] == "lost_margin" for g in flipped.values() for q in ("direct", "anchor")
        ),
        "native_linear_400": holds(warm["direct"], 1) and holds(warm["anchor"], -1),
    }


def evaluate(spent):
    start = time.monotonic()
    plan = paths.protocol()
    deadline = start + paths.budget(plan, spent)
    result = window_check.archived()
    raw = score.load_diagnostic(paths.RAW)
    classical = score.load_diagnostic(gas.ARCHIVE)
    grid, noise = (np.asarray(classical[k]) for k in ("D_K", "noise_K"))
    check(
        np.count_nonzero(noise == 0.001) == 33
        and np.count_nonzero(noise == 0.00002) == 39
        and result["control_values"] == 288
        and result["pose_forecast_passed"] is False,
        "changed node scales or exposure history",
    )
    cfg, data, base = score.hydrogen_excitation()
    rows = []
    for (t, fields), old, ref, paired in zip(
        gas.references(cfg, data), raw["rows"], classical["rows"], base["rows"], strict=True
    ):
        check(t == old["T_K"] == paired["T_K"], "changed temperature order")
        prior = {**old, "seeds": paired["seeds"]}
        rows.append(temperature(plan, prior, ref, fields, cfg, grid, noise, deadline))
        paths.guard(deadline, plan)
        print(f"{t} K, {time.monotonic() - start:.2f} s, peak {triple.peak():.2f} MiB", file=sys.stderr)
    scores = tests(rows)
    return report(
        schema="fchem.h2.window-noise.v1",
        registration="fc-bd-001-ewjc3 #2130",
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        sources={k: score.DIAGNOSTICS[k] for k in (paths.LOCK, paths.RAW, paths.SCORE, gas.ARCHIVE)},
        scope="Outer minus inner at fixed 64 slices and 32-node classical quadrature. Floating point estimates only.",
        unit=plan["unit"],
        pad=PAD,
        tolerance=TOL,
        radii_A=gas.R.tolist(),
        noise_K=noise.tolist(),
        rows=rows,
        tests=scores,
        passed=all(scores.values()),
    )


def archived():
    record = score.load_diagnostic(ARCHIVE)
    check(
        record["tests"] == tests(record["rows"])
        and record["passed"] is all(record["tests"].values())
        and record["sources"]
        == {k: score.DIAGNOSTICS[k] for k in (paths.LOCK, paths.RAW, paths.SCORE, gas.ARCHIVE)}
        and record["colour"] == "Estimated"
        and record["grants"] == []
        and record["admitted"] is record["writes_to_chemdb"] is False
        and record["numerical_only"] is record["post_reveal"] is True,
        "changed quantum sensitivity controls",
    )
    return record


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
            "unresolved input noise",
            "Check the pinned paired streams, numerical scales and resource caps.",
        )

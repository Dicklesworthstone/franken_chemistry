"""Estimate the integrated gas response to two observed mean errors, holding every angular contrast fixed."""

import argparse
import json
import math
import sys
import time
from pathlib import Path

import numpy as np
from scipy.integrate import quad

sys.path.insert(0, str(Path(__file__).resolve().parent))
import fluid
import score
import sparse_mean
import stretch_angles
import stretch_basis
import stretch_basis_paths
import stretch_paths
from study import check, refusal, report

LOCK = "H2.radial-mean-lock.json"
ARCHIVE = "H2.radial-mean.json"
TEMPERATURES = [100, 150, 200, 250, 300, 400]
SHELLS = [[2.70, 3.15, 3.32], [3.32, 3.48, 4.12]]
SOURCES = (
    stretch_basis.LOCK,
    stretch_basis.PATHS,
    sparse_mean.ARCHIVE,
    "H2.polar-radius-lock.json",
    "H2.polar-radius-score.json",
    "H2.sparse-trial-lock.json",
    "H2.sparse-trial.prediction.json",
    "H2.sparse-trial-score.json",
)


def offsets(context):
    """At each new radius use direct minus original, with the original experiment's rigid reference."""
    inner, polar = score.hydrogen_polar_radius()
    outer, prediction, trial = score.hydrogen_sparse_trial()
    archive = score.load_diagnostic(sparse_mean.ARCHIVE)
    grid = context.design["orientations"]
    check(
        polar["passed"]
        and trial["passed"]
        and archive["mean_target"]
        and archive["local_target"]
        and inner["orientations"][12:] == grid == outer["orientations"]
        and context.weights.tolist() == inner["weights"] == outer["weights"]
        and context.design["T_K"] == inner["T_K"] == outer["T_K"] == TEMPERATURES
        and all(score.DIAGNOSTICS[k] == v for k, v in archive["sources"].items())
        and archive["rule"] == outer["sparse"] == sparse_mean.quadrature(grid),
        "unmatched mean experiments",
    )
    rule = archive["rule"]
    w = np.array(grid)[:, 3]
    saved = archive["rows"][-1]
    check(saved["r_A"] == inner["r_A"] == 3.15 and outer["r_A"] == 3.48, "changed radial data")
    values = {"full": [], "sparse": []}
    for radius, original, direct, old_error, recorded in (
        (
            3.15,
            inner["coarse_K"],
            polar["direct_coarse_K"],
            saved["original_error_K"],
            saved["sparse_offset_K"],
        ),
        (
            3.48,
            outer["original_K"],
            trial["direct_K"],
            trial["errors"]["original_error_K"],
            prediction["offset_K"],
        ),
    ):
        base = context.composite[:, context.design["r_A"].index(radius)]
        observed = np.asarray(direct)
        full = np.einsum("i,itc->tc", w, observed - base)
        sparse = sparse_mean.correction(rule, base, observed[rule["indices"]])
        check(
            np.max(abs(base - original)) < 1e-11
            and np.max(abs(full + old_error)) < 1e-11
            and np.max(abs(sparse - recorded)) < 1e-11,
            "changed mean sign or displacement baseline",
        )
        for name, field in (("full", full), ("sparse", sparse)):
            values[name].append(field[:, 2].tolist())
    return values


def design(context):
    prior = context.baseline
    check(
        [row["T_K"] for row in prior["rows"]] == TEMPERATURES
        and all(x in context.design["r_A"] for shell in SHELLS for x in shell)
        and all(x in context.design["training_A"] for left, _, right in SHELLS for x in (left, right))
        and prior["samples"] == 8192
        and prior["slices"] == [16, 32, 64]
        and prior["effective_A"] == context.lengths[2]
        and prior["odd_fraction"] == 0.75,
        "different radial controls",
    )
    return report(
        schema="fchem.h2.radial-mean-lock.v1",
        retrospective=True,
        post_reveal=True,
        numerical_only=True,
        writes_to_chemdb=False,
        sources={k: score.DIAGNOSTICS[k] for k in SOURCES},
        T_K=TEMPERATURES,
        shells_A=SHELLS,
        offsets_K=offsets(context),
        # Each variant specifies the estimator, fraction of interval, and active peaks.
        variants={
            "full": ["full", 1, [1, 1]],
            "sparse": ["sparse", 1, [1, 1]],
            "narrow": ["full", 0.5, [1, 1]],
            "narrow_sparse": ["sparse", 0.5, [1, 1]],
            "inner": ["full", 1, [1, 0]],
            "outer": ["full", 1, [0, 1]],
        },
        seeds=[r["seeds"] for r in prior["rows"]],
        **{
            k: prior[k]
            for k in ("molecular_g_mol", "effective_A", "samples", "cutoff_A", "slices", "odd_fraction")
        },
        time_limit_s=480,
        limits={"B2": 0.005, "rotation": 0.0002, "sparse_B2": 0.00025, "sparse_rotation": 0.00002},
        controls={"replay": 1e-10, "quadrature": 1e-9, "slices": 0.05},
        rules=[
            "Both new means and old experimental errors exposed. No new physical evidence.",
            "Add scalar cubic smoothstep corrections to the original potential after interpolation.",
            "Match both old classical values and every seed and slice. Independently integrate classical changes.",
            "All six variants at all temperatures must stay inside both change limits, including three paired SE.",
            "Compare sparse minus full at each width within the tighter limits. Also test classical magnitudes.",
            "Every rotating B2 at 100 K stays positive and every 400 K rotation effect negative by three SE.",
            "Require final quantum slice changes within 0.05 including three SE. No extrapolation or model promotion.",
        ],
    )


def protocol(context):
    saved = score.load_diagnostic(LOCK)
    check(saved == design(context), "changed radial study")
    return saved


def profile(r, shell, fraction):
    """Piecewise cubic in distance, with zero slope at the peak and both ends."""
    left, center, right = shell
    check(0 < left < center < right and 0 < fraction <= 1, "invalid support")
    distance = np.asarray(r) - center
    width = np.where(distance < 0, center - left, right - center) * fraction
    t = np.maximum(1 - np.abs(distance) / width, 0)
    return t * t * (3 - 2 * t)


class Shifted:
    """The same angular cells and original radial cubics, plus a scalar function of r."""

    def __init__(self, base, peaks, fraction):
        self.base = base
        self.peaks = np.asarray(peaks)
        self.fraction = fraction
        check(
            self.peaks.shape == (2,)
            and np.isfinite(self.peaks).all()
            and base.projection is None
            and len(base.w) == 9
            and base.r[0] < SHELLS[0][0] < SHELLS[-1][-1] < base.r[-1],
            "invalid radial offset",
        )
        edges = [c + (edge - c) * fraction for a, c, b in SHELLS for edge in (a, c, b)]
        self.knots = np.unique(np.r_[base.r, edges])

    def delta(self, r):
        return sum(x * profile(r, shell, self.fraction) for shell, x in zip(SHELLS, self.peaks, strict=True))

    def classical(self, t):
        x, w = np.polynomial.legendre.leggauss(16)
        half = np.diff(self.knots)[:, None] / 2
        r = self.knots[:-1, None] + half * (1 + x)
        energies = self.base.spline(r.ravel()) + self.delta(r.ravel())
        integrand = self.base.w @ (-np.expm1(-energies / t))
        volume = self.knots[0] ** 3 / 3 + np.sum(half * w * r**2 * integrand.reshape(r.shape))
        return float(2 * math.pi * volume / fluid.MOLAR)

    def independent_delta(self, t):
        # Integrate just the change by factoring the Boltzmann weight. No core subtraction.
        def integrand(r):
            partition = self.base.w @ np.exp(-self.base.spline(r) / t)
            return -(r**2) * partition * math.expm1(-self.delta(r) / t)

        lo, hi = SHELLS[0][0], SHELLS[-1][-1]
        points = self.knots[(self.knots > lo) & (self.knots < hi)]
        result, error = quad(integrand, lo, hi, points=points, epsabs=1e-12, epsrel=1e-10)
        check(error < 1e-10, "unresolved radial quadrature")
        return 2 * math.pi * result / fluid.MOLAR


class Paired:
    def __init__(self, context, lock, index):
        ground = context.surfaces["high_rigid"] + context.composite[:, :, 0, 2]
        rotating = ground + context.composite[:, :, index + 1, 2]
        self.base = stretch_paths.Potentials(
            {"rigid": context.surfaces["rigid"], "corrected": ground, "rotating": rotating}
        )
        self.surfaces = self.base.surfaces.copy()
        self.groups = {}
        for name, (method, fraction, mask) in lock["variants"].items():
            fields = np.array(lock["offsets_K"][method]) * np.array(mask)[:, None]
            for mode, source, shift in (
                ("ground", "corrected", fields[:, 0]),
                ("rotating", "rotating", fields[:, 0] + fields[:, index + 1]),
            ):
                self.surfaces[name + "_" + mode] = Shifted(self.base.surfaces[source], shift, fraction)
                column = list(self.base.surfaces).index(source)
                self.groups.setdefault(fraction, []).append((len(self.surfaces) - 1, column, shift))

    def intervals(self, r):
        return self.base.intervals(r)

    def evaluate(self, r, intervals, u, v, direction):
        base = self.base.evaluate(r, intervals, u, v, direction)
        result = np.empty((*r.shape, len(self.surfaces)))
        result[..., :3] = base
        for fraction, columns in self.groups.items():
            inner, outer = [profile(r, shell, fraction) for shell in SHELLS]
            for i, column, (a, b) in columns:
                result[..., i] = base[..., column] + (inner * a + outer * b)
        return result


def contrasts(variants, values):
    """Form every paired difference before computing block statistics."""
    rotation = values["rotating"] - values["corrected"]
    effects = {}
    for key in variants:
        rotating = values[key + "_rotating"]
        motion = rotating - values[key + "_ground"]
        effects[key] = {
            "B2": rotating - values["rotating"],
            "rotation": motion - rotation,
            "effect": motion,
        }
    for key, a, b in (
        ("sparse_error", "sparse", "full"),
        ("narrow_error", "narrow_sparse", "narrow"),
        ("width", "narrow", "full"),
        ("cross", "full", "inner"),
    ):
        effects[key] = {metric: effects[a][metric] - effects[b][metric] for metric in ("B2", "rotation")}
    for key in effects["cross"]:
        effects["cross"][key] -= effects["outer"][key]
    return effects


def summarize(lock, prior, pot, classical, blocks):
    check(
        set(classical) == set(blocks) == set(pot.surfaces)
        and all(z.shape == (8, 3) and np.isfinite(z).all() for z in blocks.values()),
        "incomplete paired gas samples",
    )
    for k in ("corrected", "rotating"):
        check(
            abs(classical[k] - prior["classical"][k]) <= lock["controls"]["replay"]
            and np.max(abs(blocks[k] - prior["blocks"][k])) <= lock["controls"]["replay"],
            "different original gas paths",
        )
    errors = {}
    for name, field in pot.surfaces.items():
        if isinstance(field, Shifted):
            base = "rotating" if name.endswith("_rotating") else "corrected"
            errors[name] = classical[name] - classical[base] - field.independent_delta(prior["T_K"])
    check(
        len(errors) == 2 * len(lock["variants"])
        and max(map(abs, errors.values())) <= lock["controls"]["quadrature"],
        "disagreement in classical radial trace",
    )
    statistics = stretch_basis_paths.statistics
    return {
        "T_K": prior["T_K"],
        "seeds": prior["seeds"],
        "classical": classical,
        "classical_changes": contrasts(lock["variants"], classical),
        "quadrature_errors": errors,
        "quantum": {k: statistics(z) for k, z in blocks.items()},
        "changes": {
            name: {k: statistics(z) for k, z in changes.items()}
            for name, changes in contrasts(lock["variants"], blocks).items()
        },
        "blocks": {k: z.tolist() for k, z in blocks.items()},
    }


def assess(lock, rows):
    check(
        [row["T_K"] for row in rows] == lock["T_K"] == TEMPERATURES
        and [row["seeds"] for row in rows] == lock["seeds"],
        "changed gas comparison schedule",
    )

    def within(row, key, metric, limit):
        item = row["changes"][key][metric]
        return (
            abs(row["classical_changes"][key][metric]) < limit and abs(item["mean"]) + 3 * item["SE"] < limit
        )

    tests = {}
    for key in [*lock["variants"], "sparse_error", "narrow_error"]:
        prefix = "sparse_" if key.endswith("_error") else ""
        tests[key] = {}
        for metric in ("B2", "rotation"):
            limit = lock["limits"][prefix + metric]

            tests[key][metric] = [within(row, key, metric, limit) for row in rows]
    positive, negative = {}, {}
    for key in lock["variants"]:
        start = rows[0]["quantum"][key + "_rotating"]
        end = rows[-1]["changes"][key]["effect"]
        positive[key] = start["mean"] > 3 * start["SE"]
        negative[key] = end["mean"] < -3 * end["SE"]
    slices = all(
        abs(step["mean"]) + 3 * step["SE"] <= lock["controls"]["slices"]
        for row in rows
        for item in row["quantum"].values()
        for step in [item["last_step"]]
    )
    hits = sum(sum(flags) for entry in tests.values() for flags in entry.values())
    return {
        "limits": tests,
        "hits": hits,
        "positive_100": positive,
        "negative_400": negative,
        "slices": slices,
        "passed": hits == 96 and all(positive.values()) and all(negative.values()) and slices,
    }


def evaluate(context):
    start = time.monotonic()
    lock = protocol(context)
    rows = []
    for j, prior in enumerate(context.baseline["rows"]):
        pot = Paired(context, lock, j)
        classical, blocks = stretch_paths.simulate(
            context.bond,
            context.lengths,
            pot,
            prior["T_K"],
            prior["seeds"],
            start + lock["time_limit_s"],
            effective_only=True,
        )
        rows.append(summarize(lock, prior, pot, classical, {k: z[:, 0, :] for k, z in blocks.items()}))
        print(
            f"Paired radial study at {prior['T_K']} K in {time.monotonic() - start:.1f}s",
            file=sys.stderr,
            flush=True,
        )
    check(time.monotonic() - start < lock["time_limit_s"], "radial time budget exceeded")
    return report(
        schema="fchem.h2.radial-mean.v1",
        post_reveal=True,
        retrospective=True,
        numerical_only=True,
        writes_to_chemdb=False,
        lock=score.DIAGNOSTICS[LOCK],
        B2_unit="cm3/mol",
        rows=rows,
        checks=assess(lock, rows),
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--design", action="store_true")
    args = parser.parse_args()
    try:
        ctx = stretch_angles.inputs()
        result = design(ctx) if args.design else evaluate(ctx)
        print(json.dumps(result, indent=2, allow_nan=False))
    except (ValueError, TypeError, IndexError, KeyError, ArithmeticError, OSError, RuntimeError) as exc:
        refusal(
            exc,
            "unsupported radial mean study",
            "Check electronic controls, seed order and integration limits.",
        )

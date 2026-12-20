"""A counterfactual angular response that the nine displaced orientations cannot measure."""

import json
import math
import sys
import time
from itertools import pairwise
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import coupled
import fluid
import score
import stretch_angles as angles
import stretch_basis_paths as gas
import stretch_mesh as mesh
import stretch_paths
from study import check, refusal, report

AMPS = (-8, -4, -2, 0, 2, 4, 8)
SUPPORT = (2.4, 5.5)


def shell(r):
    t = np.clip((r - SUPPORT[0]) / (SUPPORT[1] - SUPPORT[0]), 0, 1)
    return (4 * t * (1 - t)) ** 3


def polar(x):
    """Squared P4. The two positive Gauss nodes for four points are its zeros."""
    y = x * x
    return ((35 * y * y - 30 * y + 3) / 8) ** 2


def mode(r, a, b):
    return shell(r) * (polar(a) + polar(b)) / 2


def bond_factors(lock, weights):
    lengths = np.array(lock["rule"]["length_A"])
    fixed = lock["rigid_A"]
    nodes = (lengths - fixed) / (lengths[1] - fixed)
    check(nodes[1] == 1 and -1 <= nodes[0] < 0, "unbounded normalized displacements")
    return weights @ nodes


class Changed:
    """A continuous polar correction evaluated inside each angular cell."""

    def __init__(self, base, coefficient):
        self.base = base
        self.coefficient = coefficient

    def classical(self, t, order=20):
        # The extra factor in the Boltzmann weight separates across the two polar axes.
        # Integrate in each |cos(theta)| bin, conditional on that bin, before summing the cells.
        nodes, w = np.polynomial.legendre.leggauss(order)
        knots = self.base.r
        step = np.diff(knots)[:, None] / 2
        r = knots[:-1, None] + step * (nodes + 1)
        x = r.ravel()
        bounds = np.r_[0.0, self.base.bins[0], 1.0]
        check(
            len(bounds) == 3 and self.base.projection is None and len(self.base.w) == 9,
            "expected the original nine cells",
        )
        polar_mean = []
        for left, right in pairwise(bounds):
            p = polar(left + (right - left) * (1 + nodes) / 2)
            polar_mean.append(np.exp((-self.coefficient / (2 * t)) * np.outer(shell(x), p)) @ (w / 2))
        lo, hi = polar_mean
        factor = np.repeat([lo * lo, lo * hi, hi * hi], 3, axis=0)
        gap = self.base.w @ (1 - np.exp(-self.base.spline(x) / t) * factor)
        volume = knots[0] ** 3 / 3 + np.sum(step * w * r * r * gap.reshape(r.shape))
        return float(2 * math.pi * volume / fluid.MOLAR)


class Witness:
    """One lookup per base potential for every amplitude, including the zero control."""

    def __init__(self, original, average, rotating, factors):
        self.base = stretch_paths.Potentials({"rigid": original, "average": average, "rotating": rotating})
        self.surfaces = {"rigid": self.base.surfaces["rigid"]}
        for amp in AMPS:
            for key, factor in zip(("average", "rotating"), factors, strict=True):
                self.surfaces[key + str(amp)] = Changed(self.base.surfaces[key], amp * factor)
        self.coef = np.array([s.coefficient for k, s in self.surfaces.items() if k != "rigid"])

    def intervals(self, r):
        return self.base.intervals(r)

    def evaluate(self, r, intervals, u, v, direction):
        values = self.base.evaluate(r, intervals, u, v, direction)
        delta = mode(r, np.sum(u * direction, axis=-1), np.sum(v * direction, axis=-1))
        result = delta[..., None] * self.coef
        result[..., 0::2] += values[..., 1:2]
        result[..., 1::2] += values[..., 2:3]
        return np.concatenate((values[..., :1], result), axis=-1)


def sign(z):
    if z["mean"] > 3 * z["SE"]:
        return 1
    if z["mean"] < -3 * z["SE"]:
        return -1
    return 0


def summarize(saved, pot, values, blocks):
    for k, prior in (("average0", "coarse"), ("rotating0", "coarse_rotating")):
        check(
            np.max(abs(blocks[k] - saved["blocks"][prior])) < 1e-10
            and abs(values[k] - saved["classical"][prior]) < 1e-10,
            "unmatched zero-amplitude control",
        )
    baseline = blocks["rotating0"] - blocks["average0"]
    rows = []
    for a in AMPS:
        lo, hi = "average" + str(a), "rotating" + str(a)
        effect = blocks[hi] - blocks[lo]
        z = gas.statistics(effect)
        rows.append(
            {
                "amplitude_K": a,
                "classical": values[hi] - values[lo],
                "classical_errors": [pot.surfaces[k].classical(400, 12) - values[k] for k in (lo, hi)],
                "rotation": z,
                "paired_change": gas.statistics(effect - baseline),
                "signs": [sign(coupled.summary(b)) for b in effect.T],
            }
        )
    return rows


def checks(rows):
    check([r["amplitude_K"] for r in rows] == list(AMPS), "different angular perturbations")
    return {
        "negative_endpoint": rows[0]["signs"] == [-1] * 3,
        "positive_endpoint": rows[-1]["signs"] == [1] * 3,
        "quadrature": all(abs(x) < 1e-8 for r in rows for x in r["classical_errors"]),
        "slices": all(
            abs(v["mean"]) + 3 * v["SE"] < 0.0002 for r in rows for v in [r["rotation"]["last_step"]]
        ),
    }


def evaluate():
    start = time.monotonic()
    context = angles.inputs()
    lock, old, lengths = context.design, context.bond, context.lengths
    original, main, weights = context.surfaces, context.composite, context.weights
    control = score.load_diagnostic(angles.SCORE)
    mesh.permitted(control)
    saved = score.load_diagnostic(angles.PATHS)
    check(
        angles.assess(context) == control and saved["source"] == score.DIAGNOSTICS[angles.SCORE],
        "different mesh comparison",
    )
    last = saved["rows"][-1]
    check(last["T_K"] == 400 and last["seeds"] == old["seeds"][-1], "different rotational comparison")
    a, b, _, _ = np.array(lock["orientations"]).T
    peak = sum(SUPPORT) / 2
    check(
        np.max(mode(peak, a, b)) < 1e-26 and mode(peak, 1.0, 1.0) == 1, "incorrect angular zeros or maximum"
    )
    factors = bond_factors(lock, weights[[0, -1]])
    average = original["high_rigid"] + main[:, :, 0, 2]
    rotating = average + main[:, :, -1, 2]
    pot = Witness(original["rigid"], average, rotating, factors)
    values, blocks = stretch_paths.simulate(
        old, lengths, pot, 400, last["seeds"], start + 180, effective_only=True
    )
    paired = {k: v[:, 0] for k, v in blocks.items() if k != "rigid"}
    rows = summarize(last, pot, values, paired)
    return report(
        schema="fchem.h2.stretch-witness.v1",
        post_reveal=True,
        numerical_only=True,
        counterfactual=True,
        writes_to_chemdb=False,
        source=score.DIAGNOSTICS[angles.PATHS],
        T_K=400,
        seeds=last["seeds"],
        B2_unit="cm3/mol",
        support_A=list(SUPPORT),
        peak_A=peak,
        peak_bond_A=lock["rule"]["length_A"][-1],
        factors=factors.tolist(),
        rows=rows,
        checks=checks(rows),
        blocks={k: v.tolist() for k, v in paired.items()},
    )


if __name__ == "__main__":
    try:
        print(json.dumps(evaluate(), indent=2, allow_nan=False))
    except (ValueError, ArithmeticError, IndexError, KeyError, TypeError, OSError, RuntimeError) as exc:
        refusal(
            exc,
            "unresolved angular counterfactual",
            "Check the nine original directions, zero controls and paired paths.",
        )

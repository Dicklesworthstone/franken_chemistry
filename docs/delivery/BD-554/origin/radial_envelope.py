"""Conditional sensitivity of the hydrogen estimator to any bounded change in a radial shell."""

import argparse
import json
import math
import sys
from pathlib import Path

import numpy as np
from scipy.optimize import brentq

sys.path.insert(0, str(Path(__file__).resolve().parent))
import fluid
import nuclear
import radial_mean
import rotor_paths
import score
import stretch_angles
from study import check, number, refusal, report

ARCHIVE = "H2.radial-envelope.json"


def hull(surface):
    """Convert every cubic from powers of local distance into four Bernstein control values."""
    step = np.diff(surface.r)[:, None]
    a, b, c, d = surface.coeff
    check(
        surface.projection is None and np.all(np.isfinite(surface.coeff)) and np.all(step > 0),
        "expected finite cell cubics",
    )
    linear, quadratic, cubic = c * step, b * step**2, a * step**3
    return np.stack((d, d + linear / 3, d + (2 * linear + quadratic) / 3, d + linear + quadratic + cubic))


def variation(mean_sign, odd):
    """Total variation of one signed rotor factor under its actual two-point sampling law."""
    check(
        number(mean_sign) and 0 < mean_sign <= 1 and number(odd) and 0 <= odd <= 1,
        "invalid rotor normalization",
    )
    return sum((1 + s * mean_sign) / 2 * abs(1 - odd + s * odd / mean_sign) for s in (-1, 1))


def coefficients(t, shell, floor, difference, mass):
    """Shell occupation after integrating over all anchoring positions, in cm³/mol."""
    a, b = shell
    check(
        all(map(number, (t, a, b, floor, difference, mass)))
        and 0 < a < b
        and t > 0
        and floor <= 0
        and difference >= 0
        and mass >= 1 - 1e-12,
        "invalid gas envelope",
    )
    volume = (2 * math.pi / fluid.MOLAR) * (b**3 - a**3) / 3
    classical = volume * math.exp(-floor / t)
    return {
        "classical": classical,
        "path": classical * mass**2,
        # The estimator adds a classical term to a difference of two signed path terms.
        "estimator": classical * (1 + 2 * mass**2),
        "contrast": -math.expm1(-difference / t),
    }


def bounds(t, factors, ground, thermal):
    """Ground correction is shared between the two laws. Allow unrelated signs on every slice."""
    check(
        all(number(x) and x >= 0 for x in (ground, thermal))
        and number(t)
        and t > 0
        and 0 <= factors["contrast"] <= 1,
        "invalid energy envelope",
    )
    total = math.expm1((ground + thermal) / t)
    rotation = factors["contrast"] * math.expm1(ground / t) + math.exp(ground / t) * math.expm1(thermal / t)
    return {
        method: {"B2": factors[method] * total, "rotation": factors[method] * rotation}
        for method in ("classical", "path", "estimator")
    }


def threshold(t, factors, ground, thermal, metric, margin):
    """Scale both energy caps together until the sufficient inequality stops deciding the sign."""
    check(metric in ("B2", "rotation") and number(margin), "invalid sensitivity target")
    if margin <= 0:
        return 0.0
    if ground + thermal == 0 or (metric == "rotation" and thermal == factors["contrast"] == 0):
        return None

    def residual(scale):
        return bounds(t, factors, scale * ground, scale * thermal)["estimator"][metric] - margin

    high = 1.0
    while residual(high) < 0:
        high *= 2
        check(high <= 1e12, "unresolved sign threshold")
    return brentq(residual, 0, high)


def evaluate():
    ctx = stretch_angles.inputs()
    lock = radial_mean.protocol(ctx)
    result = score.load_diagnostic(radial_mean.ARCHIVE)
    check(
        result["lock"] == score.DIAGNOSTICS[radial_mean.LOCK]
        and result["checks"] == radial_mean.assess(lock, result["rows"]),
        "unmatched radial comparison",
    )
    shell = [lock["shells_A"][0][0], lock["shells_A"][-1][-1]]
    amplitudes = np.max(np.abs(list(lock["offsets_K"].values())), axis=(0, 1))
    check(amplitudes.shape == (7,) and np.isfinite(amplitudes).all(), "unmatched peak amplitudes")
    rows = []
    for j, prior in enumerate(ctx.baseline["rows"]):
        t = prior["T_K"]
        base = radial_mean.Paired(ctx, lock, j).base.surfaces
        old, new = hull(base["corrected"]), hull(base["rotating"])
        # Include zero outside the grid. Inside the common hard core the Boltzmann factors vanish.
        floor = math.floor(min(old.min(), new.min(), 0))
        difference = math.ceil(abs(new - old).max())
        tau = (nuclear.scale(lock["molecular_g_mol"], t) / lock["effective_A"]) ** 2
        bridge = rotor_paths.Bridge(tau, lock["slices"][-1])
        mass = variation(bridge.mean_sign, lock["odd_fraction"])
        factors = coefficients(t, shell, floor, difference, mass)
        g, h = map(float, amplitudes[[0, j + 1]])
        envelope = bounds(t, factors, g, h)
        margins = {
            "B2": prior["quantum"]["rotating"]["mean"] - 3 * prior["quantum"]["rotating"]["SE"],
            "rotation": -prior["changes"]["centrifugal"]["mean"] - 3 * prior["changes"]["centrifugal"]["SE"],
        }
        comparison = result["rows"][j]
        observed = {}
        for metric in margins:
            samples = [comparison["changes"][k][metric] for k in lock["variants"]]
            observed[metric] = max(abs(s["mean"]) + 3 * s["SE"] for s in samples)
        rows.append(
            {
                "T_K": t,
                "floor_K": floor,
                "max_rotation_K": difference,
                "ground_cap_K": g,
                "thermal_cap_K": h,
                "mean_sign": bridge.mean_sign,
                "variation": mass,
                "factors": factors,
                "bounds": envelope,
                "margins": margins,
                "scale_to_margin": {k: threshold(t, factors, g, h, k, m) for k, m in margins.items()},
                "observed_plus_3SE": observed,
            }
        )
    return report(
        schema="fchem.h2.radial-envelope.v1",
        post_reveal=True,
        retrospective=True,
        numerical_only=True,
        writes_to_chemdb=False,
        source=score.DIAGNOSTICS[radial_mean.ARCHIVE],
        lock=result["lock"],
        shell_A=shell,
        B2_unit="cm3/mol",
        rows=rows,
        checks={
            "positive_100": rows[0]["bounds"]["estimator"]["B2"] < rows[0]["margins"]["B2"],
            "negative_400": rows[-1]["bounds"]["estimator"]["rotation"] < rows[-1]["margins"]["rotation"],
            "small_100": rows[0]["bounds"]["estimator"]["B2"] < 0.05,
            "comparison": all(
                row["observed_plus_3SE"][k] < row["bounds"]["estimator"][k]
                for row in rows
                for k in ("B2", "rotation")
            ),
        },
    )


def pointwise():
    """Challenge the mean caps on the same 18 individual poses, with no change of angular grid."""
    base = score.load_diagnostic(ARCHIVE)
    check(base == evaluate(), "unmatched mean envelope")
    inner, polar = score.hydrogen_polar_radius()
    outer, _, trial = score.hydrogen_sparse_trial()
    errors = np.concatenate(
        [
            np.subtract(polar["direct_coarse_K"], inner["coarse_K"])[:, :, 2],
            np.subtract(trial["direct_K"], outer["original_K"])[:, :, 2],
        ]
    )
    check(errors.shape == (18, 7) and np.isfinite(errors).all(), "incomplete pose comparison")
    peaks = np.max(abs(errors), axis=0)
    caps = [base["rows"][0]["ground_cap_K"], *(r["thermal_cap_K"] for r in base["rows"])]
    violations = (abs(errors) > caps).sum(axis=0).tolist()
    rows = []
    for prior, amplitude in zip(base["rows"], peaks[1:], strict=True):
        t, factors = prior["T_K"], prior["factors"]
        g, h = float(peaks[0]), float(amplitude)
        rows.append(
            {
                "T_K": t,
                "ground_cap_K": g,
                "thermal_cap_K": h,
                "bounds": bounds(t, factors, g, h),
                "scale_to_margin": {
                    k: threshold(t, factors, g, h, k, m) for k, m in prior["margins"].items()
                },
            }
        )
    return report(
        schema="fchem.h2.radial-points.v1",
        post_reveal=True,
        retrospective=True,
        numerical_only=True,
        writes_to_chemdb=False,
        source=score.DIAGNOSTICS[ARCHIVE],
        B2_unit="cm3/mol",
        poses=len(errors),
        violations=violations,
        rows=rows,
        checks={
            "positive_100": rows[0]["bounds"]["estimator"]["B2"] < base["rows"][0]["margins"]["B2"],
            "negative_400": rows[-1]["bounds"]["estimator"]["rotation"]
            < base["rows"][-1]["margins"]["rotation"],
            "small_100": rows[0]["bounds"]["estimator"]["B2"] < 0.05,
        },
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--pointwise", action="store_true")
    args = parser.parse_args()
    try:
        print(json.dumps(pointwise() if args.pointwise else evaluate(), indent=2, allow_nan=False))
    except (ValueError, TypeError, IndexError, KeyError, ArithmeticError, OSError, RuntimeError) as exc:
        refusal(
            exc,
            "unsupported local shell estimate",
            "Check the radial means, potentials and signed rotor weights.",
        )

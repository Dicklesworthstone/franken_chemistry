"""Check pointwise cancellations, radial interpolation and conditional limits independently."""

import math
import sys
import unittest
from pathlib import Path

import numpy as np
from scipy.interpolate import PchipInterpolator
from scipy.special import roots_legendre

sys.path.insert(0, str(Path(__file__).resolve().parent))
import exterior_gas as gas
import exterior_grid as trial
import gas_support as old
import score
from study import DomainError


def direct_nodes(knots, lo, hi, panels, order=24):
    """Uniform subdivisions with independent weights, unaware of any response zeros."""
    edges = np.array([x for x in knots if lo <= x <= hi])
    widths = np.diff(edges) / panels
    q, w = roots_legendre(order)
    radii = edges[:-1, None, None] + widths[:, None, None] * (np.arange(panels)[:, None] + (1 + q) / 2)
    return radii.ravel(), np.broadcast_to(widths[:, None, None] * w / 2, radii.shape).ravel()


def direct_values(x, anchors, y, scaled):
    """Construct barycentric weights explicitly instead of calling either interpolation routine."""
    index = np.searchsorted(anchors, x)
    a, b = anchors[index - 1], anchors[index]
    wa, wb = (b - x) / (b - a), (x - a) / (b - a)
    if scaled:
        wa *= (a / x) ** 7
        wb *= (b / x) ** 7
    return y[:, index - 1] * wa + y[:, index] * wb


def direct_shifts(x, volume, knots, before, weights, t, after=None, delta=None):
    """Integrate a difference of Boltzmann factors, without using expm1 or the shared kernel."""
    u = PchipInterpolator(knots, before, axis=1)(x)
    v = PchipInterpolator(knots, after, axis=1)(x) if after is not None else u + delta
    return (
        2
        * math.pi
        * 6.02214076e23
        * 1e-24
        * weights[:, None]
        * volume
        * x**2
        * (np.exp(-u / t) - np.exp(-v / t))
    )


class AbsoluteErrors(unittest.TestCase):
    def test_signed_cancellation(self):
        ref = np.array([[3, 2], [1, 0]])
        got = trial.summarize(ref, np.array([[2, 3], [3, -2]]))
        self.assertEqual(got, {"reference": 6, "estimate": 6, "signed_error": 0, "absolute_error": 6})

    def test_find_interior_roots(self):
        polynomial = np.polynomial.polynomial.polyfromroots([0.1, 0.4, 0.8])
        for scaled in (False, True):
            roots = trial.crossings(2.4, 2.7, polynomial, 0, 0, scaled)
            np.testing.assert_allclose(sorted(roots), [2.43, 2.52, 2.64], rtol=1e-10)
            self.assertEqual(trial.crossings(2.4, 2.7, np.zeros(4), 0, 0, scaled), [])
        roots = trial.crossings(2, 3, np.array([1.0, 0, 0, 0]), (2.5 / 2) ** 7, (2.5 / 3) ** 7, True)
        np.testing.assert_allclose(roots, [2.5], rtol=1e-12)

    def test_equality_and_unresolved_limits(self):
        for sign in (-1, 1):
            self.assertEqual(trial.exceeds(sign * 1.25, 0.25, 1), "unresolved")
            self.assertEqual(trial.exceeds(sign * 1.251, 0.25, 1), "outside")
            self.assertEqual(trial.exceeds(sign * 0.75, 0.25, 1), "inside")
            self.assertEqual(trial.exceeds(sign, 0, 1), "inside")
        for v in (-1, float("inf"), float("nan"), True):
            self.assertRaises(DomainError, trial.exceeds, 1, v, 1)
            self.assertRaises(DomainError, trial.exceeds, 1, 0, v)

    def test_missing_or_duplicated_values(self):
        points = [
            {"r_A": r, "new": True, "pose": i + 1, "D_K": -2.1, "noise_K": 0.25}
            for r in (2.4, 5.1, 6.7)
            for i in range(9)
        ]
        probe = trial.limits(points, 1, 5.1**6)
        for name, count in (("core", 9), ("tail", 18)):
            self.assertEqual(probe[name]["counts"]["1"]["outside"], count)
            self.assertEqual(probe[name]["counts"]["2"]["unresolved"], 9)
        for bad in (points[:-1], points + points[:1], points[:-1] + points[:1]):
            self.assertRaises(DomainError, trial.limits, bad, 1, 1)
        points[0]["new"] = False
        self.assertRaises(DomainError, trial.limits, points, 1, 1)

    def test_dense_control_independent(self):
        plan, data, _ = score.hydrogen_excitation()
        knots = np.asarray(plan["r_A"])
        weights = np.asarray(plan["orientations"])[:, 3]
        sparse, _ = old.observations(plan, data)
        all_rows = trial.control()
        x, dr = direct_nodes(knots, 2.4, 6.7, 96)
        inside = (2.7 < x) & (x < 4.55)
        for (t, fields), result in zip(gas.references(plan, data), all_rows, strict=True):
            self.assertEqual(t, result["T_K"])
            for model, (a, b) in old.MODELS.items():
                base, corrected = fields[a], fields[b]
                ref = direct_shifts(x, dr, knots, base, weights, t, after=corrected)
                for method in ("scaled", "linear", "sparse"):
                    if method == "sparse":
                        anchors = np.asarray(old.RADII)
                        mesh = np.array(
                            [
                                [
                                    sparse[i, r]
                                    if (i, r) in sparse
                                    else sparse[k, r]
                                    + (3.32 / r) ** 6 * (sparse[i, 3.32] - sparse[k, 3.32])
                                    for r in anchors
                                ]
                                for i in range(9)
                                for k in [1 + 3 * (i // 3)]
                            ]
                        )
                        xx, ww, expected = x[inside], dr[inside], ref[:, inside]
                    else:
                        anchors = gas.R
                        mesh = (corrected - base)[:, np.searchsorted(knots, anchors)]
                        xx, ww, expected = x, dr, ref
                    delta = direct_values(xx, anchors, mesh, method != "linear")
                    approx = direct_shifts(xx, ww, knots, base, weights, t, delta=delta)
                    for band, row in result[model][method].items():
                        lo, hi = (2.4, 6.7) if band == "covered" else gas.BANDS[band]
                        mask = (xx > lo) & (xx < hi)
                        difference = (approx - expected)[:, mask]
                        self.assertAlmostEqual(row["estimate"], float(approx[:, mask].sum()), delta=1e-10)
                        self.assertAlmostEqual(
                            row["reference"], float(expected[:, mask].sum()), delta=1e-10
                        )
                        self.assertAlmostEqual(row["signed_error"], float(difference.sum()), delta=1e-10)
                        self.assertAlmostEqual(
                            row["absolute_error"], float(abs(difference).sum()), delta=1e-8
                        )
                        self.assertGreaterEqual(row["absolute_error"] + 1e-12, abs(row["signed_error"]))


if __name__ == "__main__":
    unittest.main()

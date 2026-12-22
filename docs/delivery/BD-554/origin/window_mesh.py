"""Angular interpolation of both hydrogen fields without changing the computed range of separations."""

import math
import sys
from pathlib import Path

import numpy as np
from scipy.interpolate import PchipInterpolator
from scipy.special import roots_legendre

sys.path.insert(0, str(Path(__file__).resolve().parent))
import angular
import exterior_gas as gas
import stretch_lock
import surface
import triangle
import well_predict
import window_paths as paths
from study import check

# First letter selects the base interaction U. Second letter selects the increment D.
COMBINATIONS = ("CC", "CI", "IC", "II", "PP")
EXACT = (0, 1, 3, 6, 7, 8, 9, 10, 11)
REDUCED = (0, 1, 3, 6, 9)
TOLERANCE = 1e-8


class Map:
    """Change the angular representation after radial interpolation, separately for U and D."""

    def __init__(self, poses):
        check(poses == [list(x) for x in surface.orientations(2, 3)], "changed nine-pose rule")
        u, v, axis, self.w = well_predict.directions(poses)
        self.bins = triangle.angular_bins(2, 3)
        design = self.design(u, v, axis)
        # The three tilt pairs span three functions for each of the three azimuthal orders.
        # The derivative factors in features enforce the head-tail and polar limits.
        self.transforms = {}
        for name, columns in (("I", EXACT), ("P", REDUCED)):
            a = design[:, columns]
            root = np.sqrt(self.w)
            transform, _, rank, _ = np.linalg.lstsq(a * root[:, None], np.diag(root), rcond=None)
            check(rank == len(columns), "singular angular rule")
            self.transforms[name] = np.zeros((design.shape[1], 9))
            self.transforms[name][list(columns)] = transform
        self.condition = float(np.linalg.cond(design[:, EXACT]))
        at_nodes = self.weights(u, v, axis)
        self.residual = float(np.max(abs(at_nodes["I"] - np.eye(9))))
        self.projected = at_nodes["P"]
        check(
            self.residual < 1e-12
            and np.array_equal(at_nodes["C"], np.eye(9))
            and np.max(abs(self.w @ self.projected - self.w)) < 1e-12,
            "failed angular node or mean recovery",
        )

    @staticmethod
    def design(u, v, axis):
        check(
            u.ndim == 2
            and len(u) > 0
            and u.shape == v.shape == axis.shape
            and u.shape[1] == 3
            and all(
                np.isfinite(a).all() and np.max(abs(triangle.dot(a, a) - 1)) < 1e-9 for a in (u, v, axis)
            ),
            "invalid molecular or pair directions",
        )
        return angular.features(triangle.dot(u, axis), triangle.dot(v, axis), triangle.dot(u, v))

    def weights(self, u, v, axis):
        design = self.design(u, v, axis)
        cell = triangle.cells(u, v, axis, *self.bins)
        return {"C": np.eye(9)[cell], **{k: design @ transform for k, transform in self.transforms.items()}}


def split_rule(edges, order):
    """Normalized Gauss weights on each piece of a uniform coordinate."""
    nodes, w = np.polynomial.legendre.leggauss(order)
    edges = np.asarray(edges)
    half = np.diff(edges)[:, None] / 2
    return (edges[:-1, None] + half * (nodes + 1)).ravel(), (half * w / (edges[-1] - edges[0])).ravel()


def quadrature(mapping, order, *, polar=False):
    """Integrate the folded tilts and twist. Split at every jump of the cell model."""
    check(order in (8, 12), "unknown angular quadrature order")
    if polar:
        # The m=1 term contains sqrt(1-a²). With one discontinuous field the
        # twist average need not cancel it. In theta both factors are smooth.
        theta, weights = split_rule((0, math.acos(mapping.bins[0][0]), math.pi / 2), order)
        a, w = np.cos(theta), weights * (math.pi / 2) * np.sin(theta)
    else:
        a, w = split_rule((0, *mapping.bins[0], 1), order)
    phi, q = split_rule(np.linspace(0, math.pi, 4), order)
    i, j = np.triu_indices(len(a))
    pairs = w[i] * w[j] * np.where(i == j, 1, 2)
    x, y = np.repeat(a[i], len(phi)), np.repeat(a[j], len(phi))
    poses = np.column_stack((x, y, np.tile(phi, len(i)), np.outer(pairs, q).ravel()))
    return checked_rule(mapping, poses)


def independent_rule(mapping):
    """Full Cartesian product, in both tilt orders, with independently generated Gauss nodes."""
    nodes, weights = roots_legendre(16)

    def panel(left, right):
        half = (right - left) / 2
        return (right + left) / 2 + half * nodes, half * weights

    edge = math.asin(mapping.bins[0][0])
    # Latitude measured from the equator. Jacobian cos(latitude) is positive.
    lower, upper = panel(0, edge), panel(edge, math.pi / 2)
    angle = np.concatenate((lower[0], upper[0]))
    w = np.concatenate((lower[1], upper[1])) * np.cos(angle)
    a = np.sin(angle)
    phi, q = panel(0, math.pi / 3)
    phi = np.concatenate((phi, phi + math.pi / 3, phi + 2 * math.pi / 3))
    q = np.tile(q / math.pi, 3)
    xyz = np.meshgrid(a, a, phi, indexing="ij")
    volume = np.einsum("i,j,k->ijk", w, w, q)
    return checked_rule(mapping, np.column_stack([x.ravel() for x in (*xyz, volume)]))


def checked_rule(mapping, poses):
    u, v, axis, volume = well_predict.directions(poses)
    mats = mapping.weights(u, v, axis)
    check(
        np.all(volume > 0)
        and abs(volume.sum() - 1) < 1e-12
        and all(np.max(abs(volume @ m - mapping.w)) < 1e-12 for m in mats.values()),
        "angular quadrature lost an orientation mean",
    )
    return mats, volume


def classical(knots, spline, grid, t, rule, order, pairs=COMBINATIONS):
    """B₂ change for each band. Integrate the Boltzmann factors, not the angle-averaged energies."""
    mats, weights = rule
    r, volume = gas.nodes(knots, order)
    nodes = r.ravel()
    base = spline(nodes)
    corrections = {k: gas.interpolate(grid, nodes, k) for k in gas.METHODS}
    result = {k: {pair: np.zeros(len(paths.BANDS)) for pair in pairs} for k in gas.METHODS}
    bands = np.searchsorted(paths.EDGES, nodes, side="right") - 1
    check(np.array_equal(np.unique(bands), np.arange(4)), "incomplete classical window")
    # Bound the largest temporary even for the finer angle and radial rules.
    for first in range(0, len(weights), 512):
        part = slice(first, first + 512)
        kernels = {}
        for name in dict.fromkeys(pair[0] for pair in pairs):
            action = (mats[name][part] @ base) / t
            check(
                np.isfinite(action).all() and action.min() >= -100, "unresolved interpolated angular well"
            )
            kernels[name] = weights[part, None] * np.exp(-action)
        for method, delta in corrections.items():
            response = {
                name: -np.expm1(-(mats[name][part] @ delta) / t)
                for name in dict.fromkeys(pair[1] for pair in pairs)
            }
            for pair in pairs:
                values = np.einsum("ij,ij->j", kernels[pair[0]], response[pair[1]])
                result[method][pair] += np.bincount(bands, values * volume.ravel(), minlength=4)
    return result


def compare_trace(knots, spline, grid, t, rules, prior):
    """Always retain the initial #2136 results. The polar replay has its own gates (#2137)."""
    original = {n: classical(knots, spline, grid, t, rules["cosine"][n], 32) for n in (8, 12)}
    old_radius = classical(knots, spline, grid, t, rules["cosine"][12], 64, ("II",))
    if "polar" in rules:
        updated = {n: classical(knots, spline, grid, t, rules["polar"][n], 32) for n in (8, 12, 16)}
        refined = classical(knots, spline, grid, t, rules["polar"][12], 64, ("II",))
    else:
        updated, refined = original, old_radius
    results = {}
    for method in gas.METHODS:
        cells = np.array([prior[method]["bands"][k]["signed"] for k in paths.BANDS])
        for trace in (original, updated):
            check(
                np.max(abs(trace[12][method]["CC"] - cells)) <= 1e-10, "classical cells differ from archive"
            )
        results[method] = {}
        for pair, values in updated[12][method].items():
            old = original[12][method][pair]
            before = original[8][method][pair] - old
            step = old_radius[method][pair] - old if pair == "II" else None
            angle = updated[8][method][pair] - values
            radius = refined[method][pair] - values if pair == "II" else None
            independent = updated[16][method][pair] - values if 16 in updated else None
            check(
                all(np.max(abs(x)) <= TOLERANCE for x in (angle, radius, independent) if x is not None),
                "insufficient classical angular or radial quadrature",
                "Report the failure and test the split integration independently before scoring.",
            )
            results[method][pair] = {
                "bands": values.tolist(),
                "cosine_bands": old.tolist(),
                "cosine_angle_step": before.tolist(),
                "cosine_radial_step": None if step is None else step.tolist(),
                "cosine_passed": all(
                    bool(np.max(abs(x)) <= TOLERANCE) for x in (before, step) if x is not None
                ),
                "angle_step": angle.tolist(),
                "radial_step": None if radius is None else radius.tolist(),
                "independent_step": None if independent is None else independent.tolist(),
            }
    return results


def splines(cfg, fields):
    knots = np.asarray(cfg["r_A"])
    check(np.array_equal(knots, stretch_lock.R), "unexpected radial support")
    return knots, {
        k: PchipInterpolator(knots, fields[name], axis=1, extrapolate=False)
        for k, name in paths.MODELS.items()
    }

"""Pair energies on homonuclear rotor paths. Distances in Å and energies divided by kB in K."""

import math
import sys
from pathlib import Path

import numpy as np
from scipy.interpolate import PchipInterpolator

sys.path.insert(0, str(Path(__file__).resolve().parent))
import fluid
import surface
import triangle
from study import check


def features(a, b, c):
    """Exchange-symmetric real angular products to degree four on each axis.

    a,b are projections on the instantaneous intermolecular axis, c is the
    molecular dot product. Use polynomial contractions at the poles. Four
    midpoint azimuths cannot observe cos(4 phi), so that term is absent.
    """
    x, y = a * a, b * b
    d = c - a * b
    q = (1 - x) * (1 - y)
    # Real part of (sin θ1 sin θ2 exp(iφ))^m for m=0,1,2,3.
    harmonics = (np.ones_like(d), d, 2 * d * d - q, d * (4 * d * d - 3 * q))

    def factors(u, v):
        # Derivatives of P_l(u) up to independent, column-wise constants.
        return (
            (np.ones_like(u), 3 * v - 1, 35 * v * v - 30 * v + 3),
            (u, u * (7 * v - 3)),
            (np.ones_like(u), 7 * v - 1),
            (u,),
        )

    out = []
    for h, left, right in zip(harmonics, factors(a, x), factors(b, y), strict=True):
        for i in range(len(left)):
            for j in range(i, len(left)):
                out.append(h * (left[i] * right[j] + left[j] * right[i]) / 2)
    return np.stack(out, axis=-1)


def rule(n, m):
    a, b, phi, w = np.array(list(surface.orientations(n, m))).T
    c = a * b + np.sqrt((1 - a * a) * (1 - b * b)) * np.cos(phi)
    return features(a, b, c), w


class Surface:
    def __init__(self, radii, u, n, m, *, smooth=False):
        design, self.w = rule(n, m)
        fluid.PairFluid(radii, u, self.w)  # require a closed grid and finite energies
        self.r = np.asarray(radii)
        self.bins = triangle.angular_bins(n, m)
        self.spline = PchipInterpolator(self.r, u, axis=1)
        self.projection = None
        if smooth:
            root = np.sqrt(self.w)
            transform, _, rank, _ = np.linalg.lstsq(design * root[:, None], np.diag(root), rcond=None)
            check(rank == design.shape[1], "angular projection underdetermined")
            self.projection = transform
            # Project the original cubics, preserving their radial definition.
            self.coeff = self.spline.c @ transform.T
        else:
            self.coeff = self.spline.c

    def energy(self, r, u, v, axis):
        """One shared orientation per molecule at each slice. All vectors are unit vectors."""
        index = np.clip(np.searchsorted(self.r, r, side="right") - 1, 0, len(self.r) - 2)
        dr = r - self.r[index]
        if self.projection is None:
            cells = triangle.cells(u, v, axis, *self.bins)
            a, b, c, d = self.coeff[:, index, cells]
            values = ((a * dr + b) * dr + c) * dr + d
        else:
            design = features(triangle.dot(u, axis), triangle.dot(v, axis), triangle.dot(u, v))
            a, b, c, d = self.coeff[:, index]
            delta = dr[:, None]
            values = np.einsum("ij,ij->i", ((a * delta + b) * delta + c) * delta + d, design)
        return np.where(r < self.r[0], np.inf, np.where(r >= self.r[-1], 0.0, values))

    def classical(self, t, order=6):
        """Independently integrate the classical trace on the chosen angular surface."""
        x, w = np.polynomial.legendre.leggauss(16)
        step = np.diff(self.r)[:, None] / 2
        r = self.r[:-1, None] + step * (1 + x)
        trace = self.spline(r.ravel())
        weights = self.w
        if self.projection is not None:
            a, weights = rule(order, 2 * order)
            trace = a @ (self.projection @ trace)
        check(trace.min() > -100 * t, "unresolved angular well")
        integrand = weights @ (-np.expm1(-trace / t))
        integral = (step * w * r**2 * integrand.reshape(r.shape)).sum()
        return float(2 * math.pi * (self.r[0] ** 3 / 3 + integral) / fluid.MOLAR)

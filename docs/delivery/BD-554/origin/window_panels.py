"""Interpolation on the seven measured H₂ panels and sampled bounds between its vertices."""

import math
import sys
from dataclasses import dataclass
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import exterior_gas as gas
import window_noise as noise
import window_paths as paths
from study import check

N = 7
VERTICES = ((np.arange(128)[:, None] >> np.arange(N)) & 1).astype(float)
COEFFICIENTS = np.column_stack((np.ones(128), VERTICES))
C = np.array([-1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0])
INTERIOR = np.arange(1.0, 8.0) / 8
PROBES = np.stack((VERTICES[1], VERTICES[64], INTERIOR, INTERIOR))
CORNER = (-1.0) ** np.indices((9, 8)).sum(axis=0)


def weights(blend):
    """Barycentric weights on the 128 vertex responses."""
    check(blend.shape == (N,) and np.all((blend >= 0) & (blend <= 1)), "invalid interpolation fractions")
    return np.prod(np.where(VERTICES == 1, blend, 1 - blend), axis=1)


@dataclass
class Trace:
    values: np.ndarray  # 128 responses on central inputs
    chord: float  # interpolation error for any seven fractions
    gradient: np.ndarray  # derivative at the central midpoints applied to the moving node basis
    remainder: float  # additional loss for the joint node perturbation
    probes: np.ndarray  # two binary masks, one interior choice, then the same with a signed node shift

    def __add__(self, other):
        return Trace(
            self.values + other.values,
            self.chord + other.chord,
            self.gradient + other.gradient,
            self.remainder + other.remainder,
            self.probes + other.probes,
        )

    def verify(self):
        check(
            self.values.shape == (128,)
            and self.gradient.shape == (8, 72)
            and self.probes.shape == (4,)
            and np.isfinite(self.values).all()
            and np.isfinite(self.gradient).all()
            and np.isfinite(self.probes).all()
            and math.isfinite(self.chord)
            and self.chord >= 0
            and math.isfinite(self.remainder)
            and self.remainder >= 0,
            "invalid vertex or response enclosure",
        )
        residual = self.probes[:3] - np.stack([weights(x) for x in PROBES[:3]]) @ self.values
        gradient = np.r_[1.0, INTERIOR] @ self.gradient
        node_error = self.probes[3] - self.probes[2] - gradient @ CORNER.ravel()
        check(
            np.max(abs(residual[:2])) <= noise.PAD
            and abs(residual[2]) <= self.chord + noise.PAD
            and abs(node_error) <= self.remainder + noise.PAD,
            "interior check escaped its numerical allowance",
            "Check the tensor chord, node indices, shared perturbations and signed path factors.",
        )
        return abs(float(residual[2])), abs(float(node_error))


def average(entries):
    check(len(entries) > 0, "missing radial batches")
    return Trace(*(np.mean([getattr(x, k) for x in entries], axis=0) for k in Trace.__dataclass_fields__))


class Panels:
    def __init__(self, r, cells, t, grid, err):
        a, b = [noise.Inputs(r, cells, t, k, grid, err) for k in gas.METHODS]
        self.a, self.b = a, b
        self.index = a.idx % 8
        self.c = a.c
        self.mid = (a.x + b.x) / 2
        self.dx = b.x - a.x
        self.radius = np.abs(self.dx) / 2
        self.error = np.maximum(a.e, b.e)
        check(
            np.array_equal(a.idx, b.idx)
            and np.array_equal(a.c, b.c)
            and np.all((a.c == C[self.index]) | (a.x == 0))
            and np.all(self.mid - self.radius - self.error >= -1),
            "unmatched interval labels or excessive perturbation",
        )

    def gradient(self, derivative):
        """Coefficients of the same 72 errors for arbitrary fractions on each panel.

        Row zero is the scaled rule. Each later row adds the change to the *two*
        endpoint weights on a single panel. Shared knots use the same error.
        """
        a, b = self.a, self.b

        def collect(index, value):
            key = 72 * (1 + self.index) + index
            return np.bincount(key.ravel(), value.ravel(), minlength=8 * 72).reshape(8, 72)

        g = collect(a.idx, (b.left - a.left) * derivative) + collect(
            a.idx + 1, (b.right - a.right) * derivative
        )
        g *= a.noise
        g[0] = a.gradient(derivative)
        return g

    def probe(self, j):
        blend = PROBES[j][self.index]
        if j < 3:
            return self.a.x + blend * self.dx
        shift = self.a.noise * CORNER.ravel()
        return self.probe(2) + (1 - blend) * self.a.interpolate(shift) + blend * self.b.interpolate(shift)


def single(p, weight):
    """Classical quadrature or a signed one-slice subtraction."""
    w = weight * p.c
    scaled = -np.expm1(-p.a.x)
    delta = -np.expm1(-p.b.x) - scaled
    slope = np.bincount(p.index.ravel(), (w * delta).ravel(), minlength=N)
    vertices = np.sum(w * scaled) + VERTICES @ slope
    # Absolute second derivative on the entire segment. Linear chord remainder <= sup |f''|/8.
    scale = np.abs(w) * np.exp(-p.mid + p.radius)
    chord = float(np.sum(scale * p.dx**2) / 8)
    remainder = float(np.sum(scale * np.exp(p.error) * (p.radius + p.error / 2) * p.error))
    probes = np.array([-np.sum(w * np.expm1(-p.probe(j))) for j in range(4)])
    return Trace(vertices, chord, p.gradient(w * np.exp(-p.mid)), remainder, probes)


def path(p, action, weight):
    """Path and signed slice subtraction. The shared switch M is across *all* panels."""
    check(
        action.ndim == 2
        and action.shape == p.mid.shape
        and action.shape[1] > 0
        and len(action) > 0
        and np.all(action >= -100)
        and np.isfinite(weight).all()
        and weight.shape == (len(action),),
        "invalid radial actions or weights",
    )
    n = action.shape[1]
    w = weight * np.exp(-action.mean(axis=1))
    # Panel-wise changes of M and B. Cost scales with the number of paths, not paths times slices.
    ix = p.index + N * np.arange(len(action))[:, None]
    dm = np.bincount(ix.ravel(), p.dx.ravel(), minlength=N * len(action)).reshape(-1, N) / n
    m = p.a.x.mean(axis=1)[:, None] + dm @ VERTICES.T
    b = (p.c * p.a.x).mean(axis=1)[:, None] + (dm * C) @ VERTICES.T
    vertices = w @ (b * paths.switch_average(m))
    # For B f(M), f = integral_0^1 exp(-lambda M) d lambda. The same
    # positive exponential bound L gives |f'| <= L/2 and |f''| <= L/3.
    mm = p.mid.mean(axis=1)
    bb = (p.mid * p.c).mean(axis=1)
    hm = np.abs(dm).sum(axis=1) / 2
    hb = np.abs(dm * C).sum(axis=1) / 2
    em = p.error.mean(axis=1)
    eb = (p.error * abs(p.c)).mean(axis=1)
    scale = abs(w) * np.exp(np.maximum(0, -mm + hm))
    bmax = abs(bb) + hb
    curvature = dm**2 * (abs(C) + bmax[:, None] / 3)
    chord = float(scale @ curvature.sum(axis=1) / 8)
    # Integrate the mixed second derivative between the midpoint and the
    # noisy path. h bounds radial variation and e bounds node variation.
    rem = ((hm + em / 2) * eb + (hb + eb / 2) * em) / 2 + (bmax + eb) * (hm + em / 2) * em / 3
    remainder = float((abs(w) * np.exp(np.maximum(0, -mm + hm + em))) @ rem)
    dx = (w / n)[:, None] * (p.c * paths.switch_average(mm)[:, None] + (bb * noise.derivative(mm))[:, None])
    probes = []
    for j in range(4):
        d = p.probe(j)
        probes.append(w @ ((d * p.c).mean(axis=1) * paths.switch_average(d.mean(axis=1))))
    raw = Trace(vertices, chord, p.gradient(dx), remainder, np.array(probes))
    return raw + single(p, -weight[:, None] * np.exp(-action) / n)

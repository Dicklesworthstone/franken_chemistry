"""Free rigid-rotor bridges on the sphere, including signed parity projection.

Imaginary time is in units of hbar**2 / (2 I kT). The sphere has unit total measure.
Axis reversal commutes with a homonuclear molecule's interaction.
"""

import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import triangle
from study import check, number


def spectrum(time):
    """Coefficients of the directed heat kernel in P_j(cos theta)."""
    check(number(time) and 0.001 <= time <= 1.0, "rotational time outside sampled range")
    j = np.arange(1 + math.ceil(math.sqrt(48 / time)))
    return (2 * j + 1) * np.exp(-time * j * (j + 1))


class Midpoint:
    """Sample K_t(a·u) K_t(b·u) by rejection from exp(k (a+b)·u).

    Tabulate the bounded residual rather than the narrow peak. A uniform mesh in
    (1-cos(theta))/(2t) resolves both the broad and the shortest-time propagator.
    """

    def __init__(self, time, bins=8192):
        check(type(bins) is int and 1024 <= bins <= 65536, "bad kernel grid")
        c = spectrum(time)
        self.top = float(c.sum())
        end = min(1 / time, 32.0)
        y = np.linspace(0, end, bins + 1)
        values = np.polynomial.legendre.legval(1 - 2 * time * y, c) / self.top
        check(values.min() > -1e-12 and values.max() < 1 + 1e-12, "unresolved rotor kernel")
        values = np.maximum(values, 0)
        self.decay = 0.98 * float(np.min(-np.log(np.maximum(values[1:], 1e-18)) / y[1:]))
        residual = values * np.exp(self.decay * y)
        check(0.6 < self.decay < 1 and np.max(residual) < 1 + 1e-12, "invalid angular rejection envelope")
        self.envelope = self.decay / (2 * time)
        self.grid = 2 * time * y
        self.values = np.minimum(1, residual)

    def residual(self, dot):
        return np.interp(1 - np.clip(dot, -1, 1), self.grid, self.values, right=0.0)

    def density(self, dot):
        return self.top * np.exp(-self.envelope * (1 - dot)) * self.residual(dot)

    def sample(self, a, b, rng):
        output = np.empty_like(a)
        # Each rejected proposal leaves only its own bridge midpoint to retry.
        pending = np.arange(len(a))
        for _ in range(512):
            left, right = a[pending], b[pending]
            axis = left + right
            length = np.sqrt(triangle.dot(axis, axis))
            pole = length < 1e-14
            axis[pole] = [0, 0, 1]
            axis[~pole] /= length[~pole, None]
            k = self.envelope * length
            r = rng.random(len(pending))
            z = 2 * r - 1
            # Invert the exact truncated exponential in the axial projection.
            nz = ~pole
            z[nz] = 1 + np.log1p(r[nz] * np.expm1(-2 * k[nz])) / k[nz]
            x = np.empty_like(axis)
            use = np.abs(axis[:, 2]) < 0.8
            x[use] = [0, 0, 1]
            x[~use] = [1, 0, 0]
            x = np.cross(axis, x)
            x /= np.sqrt(triangle.dot(x, x))[:, None]
            phi = rng.uniform(0, 2 * math.pi, len(pending))
            tangent = np.cos(phi)[:, None] * x + np.sin(phi)[:, None] * np.cross(axis, x)
            u = z[:, None] * axis + np.sqrt(np.maximum(1 - z * z, 0))[:, None] * tangent
            accept = self.residual(triangle.dot(left, u)) * self.residual(triangle.dot(right, u))
            ok = rng.random(len(pending)) < accept
            output[pending[ok]] = u[ok]
            pending = pending[~ok]
            if len(pending) == 0:
                return output
        check(False, "slow rotor bridge rejection", "Review the angular time steps and kernel resolution.")


class Bridge:
    def __init__(self, time, slices=64, bins=8192):
        check(
            type(slices) is int and 4 <= slices <= 128 and slices & (slices - 1) == 0,
            "use a dyadic rotor path",
        )
        c = spectrum(time)
        self.slices = slices
        even, odd = c[::2].sum(), c[1::2].sum()
        self.mean_sign = float(odd / even)
        check(0.35 < self.mean_sign <= 1 + 1e-12, "unresolved odd-sector normalization")
        self.flip = max(0.0, (1 - self.mean_sign) / 2)
        self.levels = [Midpoint(time / (2**j), bins) for j in range(1, slices.bit_length())]

    def draw(self, count, rng, *, level_seeds=None):
        """Optional level streams keep paired proposals aligned after a rejection at a coarser level."""
        check(type(count) is int and 0 < count <= 8192, "invalid rotor batch")
        check(level_seeds is None or len(level_seeds) == len(self.levels), "wrong number of rotor streams")
        result = np.empty((count, self.slices + 1, 3))
        result[:, 0] = triangle.unit_vectors(rng.random((count, 2)))
        sign = np.where(rng.random(count) < self.flip, -1.0, 1.0)
        result[:, -1] = sign[:, None] * result[:, 0]
        width = self.slices
        for level, kernel in enumerate(self.levels):
            a = result[:, :-1:width].reshape(-1, 3)
            b = result[:, width::width].reshape(-1, 3)
            stream = rng if level_seeds is None else np.random.default_rng(level_seeds[level])
            mid = kernel.sample(a, b, stream)
            result[:, width // 2 :: width] = mid.reshape(count, -1, 3)
            width //= 2
        # The final image belongs to the next period. Count the anchor once.
        return result[:, :-1], sign

    def weight(self, sign, fraction_odd):
        check(number(fraction_odd) and 0 <= fraction_odd <= 1, "bad rotational fraction")
        return 1 - fraction_odd + fraction_odd * sign / self.mean_sign

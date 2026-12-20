"""Post-reveal test of the third virial implied by the frozen fluid approximation."""

import argparse
import json
import math
import sys
from pathlib import Path

import numpy as np
from scipy.interpolate import PchipInterpolator
from scipy.stats import qmc

sys.path.insert(0, str(Path(__file__).resolve().parent))
import fluid
import forecast
import surface
from study import check, read_json, refusal, report

FACTOR = -8 * math.pi**2 / 3


def radial(mean, dr):
    """Triangle integral for three independently averaged edges, in angstrom^6.

    On a midpoint grid the third side k+1/2 lies between |i-j| and i+j+1.
    A prefix sum avoids a cubic amount of work.
    """
    size = len(mean)
    j = np.arange(size)
    edge = mean * (j + 0.5) * dr**2
    prefix = np.r_[0.0, edge.cumsum()]
    total = 0.0
    for start in range(0, size, 128):
        i = j[start : start + 128, None]
        inner = prefix[np.minimum(i + j + 1, size)] - prefix[abs(i - j)]
        total += edge[i[:, 0]] @ (inner @ edge)
    return FACTOR * total


def unit_vectors(points):
    z = 2 * points[:, 0] - 1
    a = 2 * math.pi * points[:, 1]
    s = np.sqrt(1 - z * z)
    return np.column_stack((s * np.cos(a), s * np.sin(a), z))


def dot(u, v):
    return np.sum(u * v, axis=1)


def cells(u, v, direction, boundaries, index):
    """Fold head and tail, then place each pose in a cell with the original angular weight."""
    a, b = dot(u, direction), dot(v, direction)
    proj = np.sqrt(np.maximum((1 - a * a) * (1 - b * b), 1.0e-30))
    cos_phi = (dot(u, v) - a * b) * np.where(a * b < 0, -1.0, 1.0) / proj
    phi = np.arccos(np.clip(cos_phi, -1.0, 1.0))
    m = index.shape[2]
    i, j = np.searchsorted(boundaries, abs(a)), np.searchsorted(boundaries, abs(b))
    return index[i, j, np.minimum((m * phi / math.pi).astype(int), m - 1)]


def angular_bins(n, m):
    boundaries = np.polynomial.legendre.leggauss(2 * n)[1][n:].cumsum()[:-1]
    index = np.empty((n, n, m), dtype=int)
    k = 0
    for i in range(n):
        for j in range(i, n):
            index[i, j] = index[j, i] = np.arange(k, k + m)
            k += m
    return boundaries, index


def correction(points, f, mean, dr, bins, cdf, weights):
    """Randomized integration of the shared-orientation correction to the radial result.

    Sample radii in proportion to r <|f|>. Use a single rotor per vertex. Conditional
    on the sides each edge's deviation from its angular mean has expectation zero,
    so only products of two or three deviations need to be sampled.
    """
    sides = np.searchsorted(cdf, points[:, :3])
    xyz = (sides + 0.5) * dr
    valid = 2 * xyz.max(axis=1) < xyz.sum(axis=1)
    i, j, k = sides[valid].T
    r, s, t = xyz[valid].T
    cos = np.clip((r * r + s * s - t * t) / (2 * r * s), -1.0, 1.0)
    ab = np.array([0.0, 0.0, 1.0])
    ac = np.column_stack((np.sqrt(1 - cos * cos), np.zeros_like(cos), cos))
    bc = (s[:, None] * ac - r[:, None] * ab) / t[:, None]
    a, b, c = (unit_vectors(points[valid, p : p + 2]) for p in (3, 5, 7))
    x = f[cells(a, b, ab, *bins), i] - mean[i]
    y = f[cells(a, c, ac, *bins), j] - mean[j]
    z = f[cells(b, c, bc, *bins), k] - mean[k]
    difference = x * y * mean[k] + x * z * mean[j] + y * z * mean[i] + x * y * z
    return FACTOR * np.sum(difference * weights[i] * weights[j] * weights[k]) / len(points)


def integrate(raw, temperature, count, replicates=8, power=16):
    check(
        type(count) is int
        and 2 <= count <= 5600
        and type(power) is int
        and 1 <= power <= 18
        and type(replicates) is int
        and 2 <= replicates <= 32,
        "invalid integration size",
        "Use 1400 or 2800 radial cells, 8 scrambles and power 16.",
    )
    pair = forecast.model(raw)
    state = pair.state(temperature)
    _, n, m = surface.GRIDS[raw["grid"]]
    bins = angular_bins(n, m)
    u = np.array([row["energies_K"] for row in raw["curves"]])[:, :, 1]
    w = np.array([row["orientation"][-1] for row in raw["curves"]])
    knots = raw["r_A"]
    dr = knots[-1] / count
    r = (np.arange(count) + 0.5) * dr
    f = -np.ones((len(w), count))
    mask = r >= knots[0]
    f[:, mask] = np.expm1(-PchipInterpolator(knots, u, axis=1)(r[mask]) / temperature)
    mean = w @ f
    b2 = -2 * math.pi * dr * mean @ (r * r)
    base = radial(mean, dr)
    prob = r * (w @ abs(f) + 1.0e-12)
    prob /= prob.sum()
    cdf = prob.cumsum()
    cdf[-1] = 1.0
    weights = r * dr / prob
    samples = []
    for seed in range(replicates):
        points = qmc.Sobol(9, seed=7103 + seed).random_base2(power)
        samples.append(correction(points, f, mean, dr, bins, cdf, weights))
    convert = 1 / fluid.MOLAR**2
    shift = np.mean(samples)
    # Z_CS = 1 + 4 eta + 10 eta^2 + ... . Attraction in this closure changes B2 only.
    return {
        "T_K": temperature,
        "radial_points": count,
        "replicate_count": replicates,
        "samples_per_rep": 2**power,
        "B2_drift_cm3_mol": (b2 - state.b2) / fluid.MOLAR,
        "closure": 10 * state.volume**2 * convert,
        "independent_edges": base * convert,
        "shared_rotors": (base + shift) * convert,
        "rotation_correction": shift * convert,
        "scramble_SE": np.std(samples, ddof=1) * convert / math.sqrt(replicates),
    }


def diagnose(path):
    raw = read_json(path.read_bytes())
    atom = surface.species(raw["molecule"])
    prediction = forecast.solve(forecast.model(raw), floor=8 if atom == "H" else 30)
    check(prediction["normal"] is not None, "no normal crossing", "Supply a resolved subcritical surface.")
    rows = [
        integrate(raw, temp, size)
        for temp in (prediction["normal"]["T_K"], prediction["critical"]["T_K"], 300.0)
        for size in (1400, 2800)
    ]
    return report(
        schema="fchem.pair.triangle.v1",
        species=atom + "2",
        grid=raw["grid"],
        B3_unit="cm6/mol2",
        rows=rows,
        writes_to_chemdb=False,
        post_reveal=True,
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("surface", type=Path)
    args = parser.parse_args()
    try:
        print(json.dumps(diagnose(args.surface), allow_nan=False, indent=2))
    except (ValueError, KeyError, TypeError, IndexError, OSError, ArithmeticError, RuntimeError) as exc:
        refusal(exc, "invalid triangle input", "Regenerate a supported quantum surface.")

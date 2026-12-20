"""Boltzmann relative translation for a central potential, via free closed paths.

A diagnostic of nuclear motion, not a quantum rotor or exchange calculation.
All distances are in angstroms. Dimensionless action is U/(kT).
"""

import math

import fluid
import numpy as np
from scipy.constants import Avogadro, Boltzmann, hbar
from scipy.interpolate import PchipInterpolator
from scipy.special import logsumexp
from study import check, number


def scale(molar_mass, temperature):
    """Relative-coordinate free path scale for two identical molecules, molar mass in g/mol."""
    check(
        number(molar_mass) and molar_mass > 0 and number(temperature) and temperature > 0,
        "invalid mass or temperature",
        "Use positive g/mol and kelvin.",
    )
    reduced = molar_mass / (2000 * Avogadro)
    return 1e10 * hbar / math.sqrt(reduced * Boltzmann * temperature)


def paths(action, sigma, limit, seed, *, samples=8192, slices=64):
    """Return the quantum minus classical B2 integral (A^3), at three nested slice counts.

    Use a uniform stratified radius for the first bead and condition Gaussian
    increments on closing the path. Integrating over all anchor positions makes
    the mean of individual Boltzmann factors an unbiased classical control.
    """
    check(
        type(samples) is int
        and 1 <= samples <= 65536
        and type(slices) is int
        and 4 <= slices <= 256
        and slices % 4 == 0
        and 0 < sigma < limit,
        "invalid quantum quadrature",
        "Use a resolved radial domain and 64 slices.",
    )
    rng = np.random.default_rng(seed)
    sums = np.zeros(3)
    for start in range(0, samples, 1024):
        stop = min(start + 1024, samples)
        anchor = limit * (np.arange(start, stop) + rng.random(stop - start)) / samples
        steps = rng.standard_normal((len(anchor), slices, 3))
        steps -= steps.mean(axis=1, keepdims=True)
        # Last point is the anchor. Subsample backward to preserve it in each rule.
        path = steps.cumsum(axis=1)[:, ::-1] * (sigma / math.sqrt(slices))
        path[:, 0, :] = 0.0
        path[:, :, 2] += anchor[:, None]
        u = action(np.sqrt(np.sum(path**2, axis=-1)))
        for j, stride in enumerate((4, 2, 1)):
            x = u[:, ::stride]
            diff = np.exp(-x).mean(axis=1) - np.exp(-x.mean(axis=1))
            sums[j] += (anchor**2) @ diff
    return sums * (2 * math.pi * limit / samples)


def translation(radii, energies, weights, molar_mass, temperature, *, samples=8192, slices=64, replicates=8):
    """Use the potential defined by the angular mean of the Boltzmann factor at fixed T.

    This isotropic control preserves the classical B2. It cannot recover rotational
    correlations along a quantum path. No interaction outside the electronic mesh.
    """
    check(type(replicates) is int and 2 <= replicates <= 32, "invalid replicate count")
    sigma = scale(molar_mass, temperature)
    pair = fluid.PairFluid(radii, energies, weights)
    classical = pair.state(temperature).b2 / fluid.MOLAR
    grid = np.linspace(radii[0], radii[-1], 8193)
    energy = PchipInterpolator(radii, energies, axis=1)(grid)
    reduced = -logsumexp(-energy / temperature, b=np.asarray(weights)[:, None], axis=0)

    def action(r):
        return np.interp(r, grid, reduced, left=np.inf, right=0.0)

    # Every bridge coordinate has standard deviation at most sigma/2.
    limit = radii[-1] + 4 * sigma
    corrections = (
        np.array(
            [paths(action, sigma, limit, 3041 + i, samples=samples, slices=slices) for i in range(replicates)]
        )
        / fluid.MOLAR
    )
    check(
        np.isfinite(corrections).all() and corrections.min() >= -1.0e-10,
        "invalid translation integral",
        "Inspect the kernel, core and radial cutoff.",
    )
    means = corrections.mean(axis=0)
    change = corrections[:, -1] - corrections[:, -2]
    return {
        "T_K": temperature,
        "mass_g_mol": molar_mass,
        "sigma_A": sigma,
        "classical": classical,
        "slices": [slices // 4, slices // 2, slices],
        "samples": samples,
        "replicates": replicates,
        "delta": means.tolist(),
        "SE": (corrections.std(axis=0, ddof=1) / math.sqrt(replicates)).tolist(),
        "last_change_SE": change.std(ddof=1) / math.sqrt(replicates),
        "translation_only": classical + means[-1],
    }

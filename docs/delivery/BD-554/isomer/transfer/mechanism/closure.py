"""Gibbs–Helmholtz consistency tests at observed compositions. Never supply fitted heats as measurements."""

import sys
from itertools import combinations, pairwise, product
from math import fsum, log
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import audit
import excess
import records
from phase import R, bounded, check


def mass_percent(key, x):
    z = [a * records.molar_mass(k) for k, a in zip(key, x, strict=True)]
    return [100 * a / fsum(z) for a in z]


def vertices(w, radius):
    """Vertices of a positive mass-percent box intersected with sum(w) = 100."""
    check(
        bounded(radius, 0, 10) and 2 <= len(w) <= 4 and min(w) > radius and abs(fsum(w) - 100) < 1e-8,
        "invalid mass box",
        "Resolve units, precision and nonzero components first.",
    )
    # All but one coordinate must be at a bound. Calculate the final offset by mass balance.
    for i in range(len(w)):
        for s in product((-1, 1), repeat=len(w) - 1):
            if abs(sum(s)) <= 1:
                offsets = (*s[:i], -sum(s), *s[i:])
                yield [a + b * radius for a, b in zip(w, offsets, strict=True)]


def limits(key, obs, acid, radius):
    w = mass_percent(key, obs["x"])
    # A ratio of two affine forms with positive denominator reaches its extrema at vertices.
    xs = [audit.reference(key, obs["C"], z)["x"][key.index(acid)] for z in vertices(w, radius)]
    return min(xs), max(xs)


def reversal(cold, warm, acid, obs):
    def upper(dp):
        return limits(warm, obs[warm], acid, dp)[1] / limits(cold, obs[cold], acid, dp)[0]

    dt = obs[warm]["C"] - obs[cold]["C"]
    check(dt > 0 and upper(0) < 1, "no nominal reversal")
    lo, hi = 0.0, min(9.0, *(min(mass_percent(k, obs[k]["x"])) / 2 for k in (cold, warm)))
    check(upper(hi) >= 1, "composition threshold outside search")
    for _ in range(48):
        m = (lo + hi) / 2
        if upper(m) < 1:
            lo = m
        else:
            hi = m
    return {
        "cold": cold,
        "warm": warm,
        "acid": acid,
        "half_gap_K": dt / 2,
        "mass_radius_pp": hi,
        "upper_ratio": {str(dp): upper(dp) for dp in (0.0, 0.05, 0.5, 1.0, 1.5)},
    }


def order(obs):
    findings = []
    for a, b in combinations(sorted(obs), 2):
        cold, warm = sorted([a, b], key=lambda k: obs[k]["C"])
        for acid in sorted(set(cold) & set(warm)):
            if (
                obs[cold]["C"] < obs[warm]["C"]
                and obs[cold]["x"][cold.index(acid)] > obs[warm]["x"][warm.index(acid)]
            ):
                findings.append(reversal(cold, warm, acid, obs))
    return findings


def fusion(p, t):
    check(
        all(t != u for u, _ in p.steps),
        "heat at a solid transition",
        "Separate latent heats and identify the reference crystal.",
    )
    return p.pure.fusion(t)[1] + fsum(h for u, h in p.steps if t < u)


def inverse(phases, binaries, key, obs, radius_K=3.0):
    """One additional symmetric enthalpy per pair. Use three chemical potentials, never the heat.

    With F = sum x_i x_j d_ij, r_i = sum_{j != i} x_j d_ij - F,
    F = x.r and x_i x_j d_ij = F - x_k(r_k + F) for the omitted k.
    """
    t, x = obs["C"] + 273.15, obs["x"]
    check(
        len(key) == len(set(key)) == len(x) == 3
        and min(x) > 0
        and abs(fsum(x) - 1) < 1e-10
        and bounded(radius_K, 0, 10)
        and t - radius_K > 150,
        "invalid ternary",
    )
    terms, tb = {}, {}
    for i, j in combinations(range(3), 2):
        pair = key[i] + key[j]
        row = binaries[pair]
        tb[i, j] = row["C"] + 273.15
        check(
            tb[i, j] - t - radius_K > 1e-8,
            "unidentified pair slope",
            "Obtain separate temperatures with a resolved inverse-temperature difference.",
        )
        terms[i, j] = excess.interaction(pair, phases, tb[i, j], row["x"])
    activity = excess.potential(x, terms)[1]

    def residual(temp):
        return [phases[k].log_sat(temp) - log(z) - lg for k, z, lg in zip(key, x, activity, strict=True)]

    r = residual(t)
    g = fsum(a * b for a, b in zip(x, r, strict=True))
    # Each residual increases through the whole temperature box. Bound positive and
    # negative contributions separately. Binary anchors, pure paths and x stay fixed.
    grid = [t + radius_K * (i / 128 - 1) for i in range(257)]
    bounds = [(temp, residual(temp)) for temp in grid]
    shifted, omega, ranges = {}, {}, {}
    for (i, j), (a, b) in terms.items():
        pair, k = key[i] + key[j], 3 - i - j
        c = x[i] * x[j]
        delta = (g - x[k] * (r[k] + g)) / c
        shifted[i, j] = a + delta, b
        omega[pair] = R * delta / (1 / t - 1 / tb[i, j])

        def edge(u, v, i=i, j=j, k=k, c=c):
            return ((1 - x[k]) * (x[i] * u[i] + x[j] * u[j]) - x[k] ** 2 * v[k]) / c

        values = [
            R * d / (1 / temp - 1 / tb[i, j])
            for (lo, low), (hi, high) in pairwise(bounds)
            for d in (edge(low, high), edge(high, low))
            for temp in (lo, hi)
        ]
        ranges[pair] = [min(values), max(values)]
    recovered = excess.potential(x, shifted)[1]
    closure = max(abs(u - v - d) for u, v, d in zip(recovered, activity, r, strict=True))
    check(closure < 1e-10, "ternary inversion error")
    cells = excess.stability(3, shifted)
    pure_heat = fsum(z * fusion(phases[k], t) for k, z in zip(key, x, strict=True))
    mass = fsum(z * records.molar_mass(k) for k, z in zip(key, x, strict=True))
    extra = fsum(x[i] * x[j] * omega[key[i] + key[j]] for i, j in terms)
    heat = (pure_heat + extra) / mass
    result = {
        "omega_J_mol": omega,
        "omega_box_J_mol": ranges,
        "temperature_radius_K": radius_K,
        "closure": closure,
        "cells": cells,
        "pure_J_g": pure_heat / mass,
        "implied_J_g": heat,
    }
    if "heat" in obs:
        value, tol = obs["heat"]
        result.update(
            heat_error_J_g=heat - value,
            within_quoted_heat=abs(heat - value) <= tol,
            required_excess_J_mol=value * mass - pure_heat,
        )
    return result


def consistency(phases, binaries, observations):
    fitted = {k: inverse(phases, binaries, k, observations[k]) for k in ("ALN", "ANT", "LNT")}
    contradictions = {}
    for p, q in combinations(fitted, 2):
        pair = "".join(sorted(set(p) & set(q)))
        a, b = (fitted[k]["omega_box_J_mol"][pair] for k in (p, q))
        gap = max(a[0], b[0]) - min(a[1], b[1])
        contradictions[pair] = {"systems": [p, q], "disjoint": gap > 0, "separation_J_mol": max(0.0, gap)}
    return {"fits": fitted, "shared": contradictions}

"""Joint perturbation of the two ternaries, holding binary anchors and pure paths fixed."""

import sys
from itertools import combinations
from math import log
from pathlib import Path
from typing import NamedTuple

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import excess
import records
from phase import R, check


class Box(NamedTuple):
    lo: float
    hi: float

    def __add__(self, v):
        if isinstance(v, Box):
            return Box(self.lo + v.lo, self.hi + v.hi)
        return Box(self.lo + v, self.hi + v)

    __radd__ = __add__

    def __neg__(self):
        return Box(-self.hi, -self.lo)

    def __sub__(self, v):
        return self + (-v)

    def __mul__(self, v):
        if isinstance(v, Box):
            vals = (self.lo * v.lo, self.hi * v.hi, self.lo * v.hi, self.hi * v.lo)
        else:
            vals = (self.lo * v, self.hi * v)
        return Box(min(vals), max(vals))

    __rmul__ = __mul__

    def inv(self):
        check(self.lo > 0, "nonpositive denominator", "Check units, compositions and binary temperatures.")
        return Box(1 / self.hi, 1 / self.lo)


def nt_box(key, phases, terms, tn, temp, x):
    """Necessary pair slope. Index 0 is the third acid. This box overestimates correlated errors."""
    z = [
        Box(phases[k].log_sat(temp.lo) - log(v.hi), phases[k].log_sat(temp.hi) - log(v.lo))
        for k, v in zip(key, x, strict=True)
    ]
    g = sum(a * b for a, b in zip(x, z, strict=True))
    r = z[0]
    for (i, j), (a, b) in terms.items():
        u, v = x[i], x[j]
        # Remove the anchored excess g and its partial molar value for component 0.
        g -= u * v * (a + b * (u - v))
        r += u * v * (a + 2 * b * (u - v))
        if i == 0:
            r -= v * (a + b * (2 * u - v))
    weight = (x[1] + x[2]) * g - x[0] * r
    return R * weight * (x[1] * x[2] * (temp.inv() - 1 / tn)).inv()


def screen(phases, binaries, key, obs, threshold, above, radius_pp=0.5, radius_K=3.0):
    """Cover a mass-balanced ternary box by subdivision. Unresolved cells never count as separated."""
    check(key in ("ANT", "LNT") and 0 < radius_pp <= 2 and 0 < radius_K <= 3, "unsupported stress box")
    terms = {}
    for i, j in combinations(range(3), 2):
        ab = key[i] + key[j]
        row = binaries[ab]
        terms[i, j] = excess.interaction(ab, phases, row["C"] + 273.15, row["x"])
    tn = binaries["NT"]["C"] + 273.15
    t = obs["C"] + 273.15
    m = [records.molar_mass(k) for k in key]
    w = [v * z for v, z in zip(m, obs["x"], strict=True)]
    w = [100 * a / sum(w) for a in w]
    check(min(w) > radius_pp, "composition crosses zero")
    stack = [([Box(t - radius_K, t + radius_K), *(Box(v - radius_pp, v + radius_pp) for v in w)], 0)]
    cells, margin = 0, float("inf")
    while stack:
        box, depth = stack.pop()
        cells += 1
        weights = box[1:]
        # Intersect each coordinate with the mass balance. Other coordinates remain enclosed.
        amounts = []
        for i, mass in enumerate(weights):
            rest = sum(weights[:i] + weights[i + 1 :])
            limits = Box(max(mass.lo, 100 - rest.hi), min(mass.hi, 100 - rest.lo))
            if limits.lo > limits.hi + 1e-10:
                break
            amounts.append(Box(limits.lo, max(limits.lo, limits.hi)) * (1 / m[i]))
        if len(amounts) < 3:
            continue
        x = []
        for i, n in enumerate(amounts):
            rest = sum(amounts[:i] + amounts[i + 1 :])
            x.append(Box(n.lo / (n.lo + rest.hi), n.hi / (n.hi + rest.lo)))
        bounds = nt_box(key, phases, terms, tn, box[0], x)
        distance = bounds.lo - threshold if above else threshold - bounds.hi
        if distance > 1e-5:
            margin = min(margin, distance)
            continue
        check(
            cells < 50000 and depth < 32,
            "joint perturbations unresolved",
            "Resolve ternary composition, endpoint temperature and phase identity more precisely.",
        )
        idx = max(range(4), key=lambda i: (box[i].hi - box[i].lo) / (radius_K if i == 0 else radius_pp))
        lo, hi = box[idx]
        mid = (lo + hi) / 2
        for sub in (Box(lo, mid), Box(mid, hi)):
            stack.append(([*box[:idx], sub, *box[idx + 1 :]], depth + 1))
    check(margin < float("inf"), "empty perturbation box")
    return {
        "cells": cells,
        "side": "above" if above else "below",
        "margin_J_mol": margin,
        "threshold_J_mol": threshold,
        "radius_pp": radius_pp,
        "radius_K": radius_K,
    }

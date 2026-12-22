"""Apportion a paired response among five changes of the hydrogen reference at fixed D (#2139)."""

import itertools
import math
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import window_check as scoring
from study import check

TERMS = ("RHF", "MP2_correlation", "CCSD_T_minus_MP2", "ground_bond", "centrifugal")
BITS = (1, 2, 4, 8, 16)
SIZE = 32
BANDS = ("inner", "outer", "total")
FAMILIES = {"sign": 16, "electronic": 12, "correlation": 10, "rotation": 12}


def pack(values):
    """Retain both flanks and the complete change. Last axis is inner, window, near and far."""
    check(values.shape[-1] == 4 and np.isfinite(values).all(), "incomplete finite-window contributions")
    return np.stack((values[..., 0], values[..., 2] + values[..., 3], values.sum(axis=-1)), axis=-1)


def contexts(bit):
    """All sets of replacements that do not yet include this term."""
    return [i for i in range(SIZE) if not bit & i]


def apportion(values, limit):
    """Average the five marginal changes over all 120 paths from mask 0 to 31.

    Keep each seed, slice count and distance band separate until *after* differencing.
    Subset weights provide a second calculation independent of order enumeration.
    """
    check(values.shape[0] == SIZE and np.isfinite(values).all(), "need every replacement subset")
    total = np.zeros((5, *values.shape[1:]))
    for order in itertools.permutations(range(5)):
        mask = 0
        for j in order:
            after = mask | BITS[j]
            total[j] += values[after] - values[mask]
            mask = after
    share = total / math.factorial(5)
    error = np.abs(share.sum(axis=0) - (values[-1] - values[0])).max()
    for j, bit in enumerate(BITS):
        other = sum(
            (values[m + bit] - values[m]) / (5 * math.comb(4, m.bit_count())) for m in contexts(bit)
        )
        error = max(error, np.abs(share[j] - other).max())
    check(
        np.isfinite(error) and error <= limit,
        "inconsistent permutation attribution",
        "Reproduce every paired contrast and all five subset averages before interpreting a term.",
    )
    return share, float(error)


def ranking(bands):
    return bands[..., 1] - bands[..., 0]


def tests(t, y, contributions, limits):
    """Use linear contrasts throughout, including the two sides of the absolute-value test."""
    out = {}

    def positive(family, key, x):
        result = scoring.statistics(x, limits)
        test = scoring.screen(result, 1, 0.0, limits)
        group = out.setdefault(family, {})
        group[key] = {**test, "contrast": result}

    change = y[-1] - y[0]
    positive("electronic", "over_three_quarters", contributions[:3].sum(axis=0) - 0.75 * change)
    for side in (1, -1):
        positive("rotation", "upper" if side == 1 else "lower", 0.10 * change - side * contributions[4])
    if t == 300:
        for mask in (0, 8, 16, 24):
            positive("sign", str(mask), -y[mask])
            positive("sign", str(mask + 7), y[mask + 7])
        positive("correlation", "positive", contributions[1])
        for j in (0, 2, 3, 4):
            positive("correlation", TERMS[j], contributions[1] - contributions[j])
    return out


def decisions(tests):
    """Both one-sided checks are required for one rotation decision."""
    return {
        family: (
            [all(item["passed"] for item in group.values())]
            if family == "rotation"
            else [item["passed"] for item in group.values()]
        )
        for family, group in tests.items()
    }


def totals(rows, methods):
    counts = {family: {"tested": 0, "passed": 0} for family in FAMILIES}
    for row in rows:
        for method in methods:
            for family, passed in decisions(row[method]["tests"]).items():
                counts[family]["tested"] += len(passed)
                counts[family]["passed"] += sum(passed)
    check({f: v["tested"] for f, v in counts.items()} == FAMILIES, "incomplete reference screens")
    return counts


def details(blocks, limits):
    return {
        **{key: scoring.statistics(blocks[..., i], limits) for i, key in enumerate(BANDS)},
        "outer_minus_inner": scoring.statistics(ranking(blocks), limits),
    }


def assess(t, values, limits):
    """Signed contributions and how they vary when other substitutions precede them."""
    check(values.shape == (SIZE, 8, 3, 3), "missing reference, seed, slice count or band")
    share, error = apportion(values, limits["closure"])
    y = ranking(values)
    terms = {}
    for j, (name, bit) in enumerate(zip(TERMS, BITS, strict=True)):
        marginal = {str(m): scoring.statistics(y[m + bit] - y[m], limits) for m in contexts(bit)}
        terms[name] = {"contribution": details(share[j], limits), "marginals": marginal}
    # A separate grouped comparison moves all three electronic terms as one switch.
    interaction = (values[31] - values[24]) - (values[7] - values[0])
    return {
        "terms": terms,
        "max_attribution_error": error,
        "change": details(values[-1] - values[0], limits),
        "electronic": details(share[:3].sum(axis=0), limits),
        "group_interaction": details(interaction, limits),
        "orderings": [scoring.statistics(a, limits) for a in y],
        "tests": tests(t, y, ranking(share), limits),
    }

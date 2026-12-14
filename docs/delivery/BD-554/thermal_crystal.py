"""Conditional pure melting estimates for even, linear primary alcohols and acids."""
from math import fsum
import re

from thermal_estimates import bounded, check, report

# Broadhurst's n-alkane limit and offset, transferred here as hypotheses.
# See docs/lab-notebook/thermal-memory/extension/CRYSTAL.md for falsification tests.
LIMIT_K = 414.3
OFFSET = 5.0


def chain(smiles):
    # Broader than the fragment-card domain. Do not extrapolate the heat model here.
    match = isinstance(smiles, str) and re.fullmatch(r"(C{6,24})(O|\(=O\)O)", smiles)
    check(match and len(match[1]) % 2 == 0, "unsupported crystal series",
          "Use even C6–C24 straight primary alcohols or acids, or measure the exact solid form.")
    return len(match[1]), match[2]


def melting(smiles, references_K):
    """Use one fixed offset or interpolate the reciprocal temperature gap with two anchors."""
    n, family = chain(smiles)
    fix = "Supply one or two different nearby members of the same series, with comparable melting points in K."
    check(isinstance(references_K, dict) and 1 <= len(references_K) <= 2 and smiles not in references_K,
          "expected one or two homologs excluding the target", fix)
    values = {}
    for key, t in references_K.items():
        count, group = chain(key)
        check(group == family and bounded(t, 150, 400), "reference family or temperature mismatch", fix)
        values[count] = t
    counts = sorted(values)
    distances = [abs(n - i) for i in counts]
    check(min(distances) <= 6 and max(distances) <= 8 and counts[-1] - counts[0] <= 4,
          "references too remote", fix)
    if len(counts) == 1:
        scale = (counts[0] + OFFSET) / (n + OFFSET)

        def predict(delta):
            return LIMIT_K - (LIMIT_K - values[counts[0]] - delta) * scale
    else:
        i, j = counts
        check(values[j] - values[i] > 1, "melting trend unresolved under ±0.5 K perturbations", fix)
        weights = ((j - n) / (j - i), (n - i) / (j - i))

        def predict(delta):
            # T grows with the reciprocal gap. For extrapolation the two
            # weights have opposite signs, so the extreme corners are mixed.
            gap = fsum(w / (LIMIT_K - values[k] - (delta if w > 0 else -delta))
                       for k, w in zip(counts, weights))
            check(gap > 0, "reciprocal-gap extrapolation crosses a pole", fix)
            return LIMIT_K - 1 / gap

    low, tm, high = (predict(d) for d in (-.5, 0, .5))
    check(150 <= low <= tm <= high <= 400, "unsupported melting range under input perturbations", fix)
    return report(tm_K=tm, reference_carbons=counts, carbon=n, limit_K=LIMIT_K,
                  extrapolated=not counts[0] < n < counts[-1],
                  method="fixed offset 5" if len(counts) == 1 else "local reciprocal gap",
                  reference_stress_K=[low, high],
                  warning="±0.5 K reference sensitivity only. Model error and crystal form require independent DSC.")

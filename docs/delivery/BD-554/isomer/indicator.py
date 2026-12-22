"""Conditional clearing temperatures for the fixed 4akxr fills, including weighing error."""

import argparse
import json
import sys
from fractions import Fraction as F
from functools import lru_cache
from itertools import product
from math import exp
from pathlib import Path
from subprocess import SubprocessError

sys.path.insert(0, str(Path(__file__).resolve().parent))
import candidate
import sensitivity
import thermal_activity as activity
from thermal_equilibrium import outward
from thermal_estimates import DomainError, R, check, report, solid

ACIDS = ("C8", "C14", "C12", "C18")
CARBONS = (8, 14, 12, 18)
A, B = F(64, 300), F(88, 100)
MASS = {"pool": F(".35"), "equal": F(".5"), "mirror": F(".65"), "B": F(0), "A": F(1)}
TOL = F(".005")
ICE = F("273.15")
FIX = "Check the pure cards and compositions of both independently assayed stocks and all three weighed pools."
GAPS = {
    "equal-pool": ("equal", "pool"),
    "mirror-pool": ("mirror", "pool"),
    "B-pool": ("B", "pool"),
    "A-B": ("A", "B"),
}


def extremes(center, width):
    return (center - width, center + width) if width else (center,)


def corners(fill, matched=False):
    """For matched stocks, the same mole offset preserves equality of the two means."""
    w = MASS[fill]
    for da, db, f in product((-TOL, TOL), (-TOL, TOL), extremes(w, TOL if 0 < w < 1 else 0)):
        if not matched or da == db:
            yield A + da, B + db, f


@lru_cache(maxsize=512)
def ln(x):
    return activity._ln_bound(x, False), activity._ln_bound(x, True)


def branch(card, x, upper):
    # Exact rational operations on the decoded model inputs apart from the directed log.
    return 1 / (1 / F(card.tm_K) - F(R) * ln(x)[upper] / F(card.fusion_J_mol)) - ICE


def drive(card, x, upper):
    """Log supersaturation against a pure crystal at 35 C with unit activity coefficient."""
    return ln(x)[upper] + F(card.fusion_J_mol) / F(R) * (1 / (35 + ICE) - 1 / F(card.tm_K))


def envelope(cards, recipes):
    """Enclose the entire rectangular input set via monotone component branches.

    Each x_i is a ratio of multiaffine functions of a, b, f with strictly positive
    denominator. Holding the other inputs fixed gives a monotone or constant function.
    Thus *each component* attains its extrema at corners. On the matched diagonal
    the two masses cancel and each fraction is bilinear. Taking the minimum of
    corner liquidus temperatures, by contrast, can miss an interior eutectic.
    """
    compositions = [candidate.weighed(a, b, w)[0] for a, b, w in recipes]
    check(compositions and len(cards) == 4, "missing composition or pure component", FIX)
    temperatures, log_drives = {}, {}
    for name, card, column in zip(ACIDS, cards, zip(*compositions, strict=True), strict=True):
        solid(card)
        low, high = min(column), max(column)
        if not high:
            continue
        check(0 < low <= high <= 1, "a component reaches zero inside its box", FIX)
        temperatures[name] = branch(card, low, False), branch(card, high, True)
        log_drives[name] = drive(card, low, False), drive(card, high, True)
    bounds = tuple(map(max, zip(*temperatures.values(), strict=True)))
    active = [name for name, t in temperatures.items() if t[1] >= bounds[0]]
    hi_drive = max(v[1] for v in log_drives.values())
    lo_drive = max(v[0] for v in log_drives.values())
    # Failure of the clear condition requires at least one ln(gamma) >= -hi_drive.
    # To lose the retained crystal, some ln(gamma) must be <= -lo_drive.
    return bounds, {
        "clearing_C": activity._out(bounds),
        "possible_last": active,
        "branch_C": {name: activity._out(v) for name, v in temperatures.items()},
        "max_log_supersaturation_35_C": activity._out((lo_drive, hi_drive)),
        "log_gamma_allowance": outward(max(0, -hi_drive, lo_drive), True),
        "state_35_C": "clear" if hi_drive < 0 else "solid" if lo_drive > 0 else "unresolved",
    }


def box(cards, matched):
    fills, limits = {}, {}
    for name in MASS:
        limits[name], fills[name] = envelope(cards, corners(name, matched))
    # Even different independently prepared stocks must respect these differences.
    gaps = {key: activity._out(activity._difference(limits[i], limits[j])) for key, (i, j) in GAPS.items()}
    return {"fills": fills, "gap_K": gaps}


def compare(cards):
    differences = []
    for a, b, w in corners("pool"):
        prior = candidate.clear(cards, candidate.commands(a, b, w)[0])
        corrected = candidate.clear(cards, candidate.weighed(a, b, w)[0])
        differences.append((abs(corrected - prior), float(a), float(b), float(w), prior, corrected))
    size, a, b, w, old, new = max(differences)
    nominal = {}
    for name, f in MASS.items():
        x = candidate.weighed(A, B, f)[0]
        nominal[name] = candidate.clear(cards, x)
    return {
        "nominal_C": nominal,
        "matched": box(cards, True),
        "independent": box(cards, False),
        "old_pool_corners": {
            "n": len(differences),
            "largest_abs_K": size,
            "a_b_mass_A": [a, b, w],
            "old_C": old,
            "corrected_C": new,
        },
    }


def common_stocks(cards, fills):
    """Bound the donor equal-pool gap when both pools draw from the very same A and B."""
    check(
        fills["equal"]["possible_last"] == ["C14"] and fills["pool"]["possible_last"] == ["C18"],
        "the donor last-crystal reduction is inapplicable",
        FIX,
    )

    # C14 decreases with a,b and increases with w. C18 decreases with all three.
    # The smallest gap therefore takes both A mass shares at their *lower* ends.
    @lru_cache(maxsize=4096)
    def t(a, b, component, upper):
        name = "equal" if component == 1 else "pool"
        x = candidate.weighed(a, b, MASS[name] - TOL)[0][component]
        return branch(cards[component], x, upper)

    def witness(a, b, c, d):
        return activity._out([t(a, b, 1, k) - t(c, d, 3, 1 - k) for k in (0, 1)])

    aa, bb = extremes(A, TOL), extremes(B, TOL)
    # Each pool separately has matching stock means, but those means can differ.
    separate = witness(aa[1], bb[1], aa[0], bb[0])
    grid = 32
    step = 2 * TOL / grid
    lower = min(
        t(aa[0] + step * (i + 1), bb[0] + step * (j + 1), 1, False)
        - t(aa[0] + step * i, bb[0] + step * j, 3, True)
        for i, j in product(range(grid), repeat=2)
    )
    same = witness(aa[1], bb[0], aa[1], bb[0])
    check(lower <= same[1], "stock error interval failed to enclose a common preparation", FIX)
    return {
        "separate_matched_pairs_gap_K": separate,
        "common_stock_boxes": grid * grid,
        "common_minimum_gap_K": [outward(lower, True), same[1]],
        "common_witness_gap_K": same,
    }


def analyze(q):
    cards = sensitivity.variants(q)
    check(
        set(cards) == {"neighbor", "affine", "donor", "paper_T", "paper_T_donor_H"},
        "missing pure input set",
        FIX,
    )
    for values in cards.values():
        check(
            all(abs(v.g_mol - (14.027 * n + 31.998)) < 1e-8 for n, v in zip(CARBONS, values, strict=True)),
            "wrong molecular mass or component order",
            FIX,
        )
    sets = {name: compare(v) for name, v in cards.items()}
    correction = max(abs(sum(candidate.weighed(a, b, w)[0][:2]) - w) for a, b, w in corners("pool"))
    allowance = min(row["independent"]["fills"]["pool"]["log_gamma_allowance"] for row in sets.values())
    return report(
        post_reveal=True,
        stock_a_x8=float(A),
        stock_b_x12=float(B),
        tolerance=float(TOL),
        nominal_mass_A={k: float(v) for k, v in MASS.items()},
        max_observed_corner_mole_share_correction=float(correction),
        pool_gamma_scale_35_C=exp(allowance),
        donor_stock_comparison=common_stocks(cards["donor"], sets["donor"]["independent"]["fills"]),
        sets=sets,
        basis="Fixed recipe, ideal liquid and separate pure crystals. Five exposed pure sets. "
        "No observations, uncertainty probabilities, optical or cycling claims.",
    )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--sources", type=Path, required=True)
    args = parser.parse_args()
    try:
        print(json.dumps(analyze(args.sources), sort_keys=True, allow_nan=False, indent=2))
        return 0
    except DomainError as exc:
        print(json.dumps(exc.detail), file=sys.stderr)
    except (OSError, ValueError, LookupError, ArithmeticError, SubprocessError):
        print(json.dumps(DomainError("missing or changed indicator source", FIX).detail), file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main())

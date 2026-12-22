"""Can one parity-balanced experiment detect initial-state dependence? Design only."""

import hashlib
import json
import math
import sys
from itertools import combinations, product
from pathlib import Path

import numpy as np
from scipy.integrate import quad
from scipy.optimize import brentq
from scipy.special import ndtr

sys.path.insert(0, str(Path(__file__).resolve().parent))
import crossing_check as exchange
import drift
import grand_check as gc
import score
import shape
from study import check, read_json, refusal, report

# Independent OS draws, recorded before computing power. Each seed uses 31
# random high bits. The final draw is uniform on the 400 possible allocations.
SEEDS = (
    985502300,
    2288093437,
    1410335396,
    720984683,
    2628753292,
    947117705,
    2667859688,
    465776199,
    390174398,
    2252762869,
    2551844990,
    2376870309,
)
DRAW = 332
FIELDS = ("log_odds", "midpoint_J_mol", "width_J_mol")
MARGINS = (0.30, 2.0, 0.10)
ALPHA = 0.05 / 6

# Seed-bearing inputs in 59ab783d32a315dcb17f308f17ebaf42d21eb7c3, excluding the design itself.
# Bind names and file bytes as well as the count. Several files repeat exactly the same draws.
ORIGINAL = frozenset(
    (
        "N2.bridge.json",
        "N2.crossing.json",
        "N2.dense.json",
        "N2.drift.json",
        "N2.grand-repeat.json",
        "N2.grand.json",
        "N2.isobar.windows.json",
        "N2.neighbors.json",
        "N2.pair.windows.json",
        "N2.size.windows.json",
        "N2.vapor.json",
        "N2.windows.json",
        "bridge-lock.json",
        "bridge-score.json",
        "crossing.json",
        "dilute.json",
        "drift-lock.json",
        "drift-score.json",
        "energy.json",
        "pressure.json",
        "vapor-lock.json",
    )
)
ORIGINAL_SHA256 = "646f679b55521638a06962392685d80e3bc22fcfd0c6128176fe498d5b1e388a"


def allocations(seeds):
    """All balanced assignments of three out of six in each parity stratum."""
    groups = [[i for i, seed in enumerate(seeds) if seed % 2 == k] for k in (0, 1)]
    check(len(set(seeds)) == 12 and all(len(g) == 6 for g in groups), "invalid seed strata")
    cases = product(*(combinations(g, 3) for g in groups))
    return np.array([[1 if i in a + b else -1 for i in range(12)] for a, b in cases])


def archived_seeds(name, blob):
    """macOS stores AppleDouble v2 metadata beside JSON files on exFAT."""
    if name.startswith("._") and blob.startswith(b"\x00\x05\x16\x07\x00\x02\x00\x00"):
        return set()

    def visit(x):
        if isinstance(x, dict):
            for key, item in x.items():
                if key == "seed":
                    check(type(item) is int, "invalid archived seed")
                    yield item
                else:
                    yield from visit(item)
        elif isinstance(x, list):
            for item in x:
                yield from visit(item)

    return set(visit(read_json(blob)))


def exposure_sets(records):
    """Reproduce the draw-time inventory and check later diagnostics for collisions too."""
    original, current, manifest = set(), set(), {}
    for name, blob in records:
        if name == "allocation.json":
            # Only this exact output may contain the twelve proposed seeds.
            check(hashlib.sha256(blob).hexdigest() == score.DIAGNOSTICS[name], "changed allocation")
            continue
        values = archived_seeds(name, blob)
        check(values.isdisjoint(SEEDS), "reused allocation seed", "Keep the original design unsampled.")
        current.update(values)
        if name in ORIGINAL:
            check(name not in manifest, "duplicate historical source")
            manifest[name] = hashlib.sha256(blob).hexdigest()
            original.update(values)
    encoded = json.dumps(manifest, sort_keys=True, separators=(",", ":")).encode()
    check(
        manifest.keys() == ORIGINAL
        and hashlib.sha256(encoded).hexdigest() == ORIGINAL_SHA256
        and len(original) == 4119,
        "missing or changed allocation history",
        "Restore the 21 seed-bearing records from the original nitrogen design.",
    )
    return original, current


def scan_exposures():
    folder = Path(__file__).resolve().parent / "diagnostics"
    return exposure_sets((path.name, path.read_bytes()) for path in folder.glob("*.json"))


def exposed():
    """All seed fields outside the pinned design, including later diagnostic records."""
    return scan_exposures()[1]


def measures(hist, split, temperature):
    """One row per seed. The interaction uses each stream's own late minus early change."""
    check(
        hist.shape[:2] == (12, 28) and hist.ndim == 3 and np.isfinite(hist).all() and np.all(hist >= 0),
        "invalid balanced sample",
    )

    def row(h):
        _, mid, _, width = shape.endpoints(h, split, temperature)
        return np.array([exchange.log_ratio(h, split), mid, width])

    out = []
    for blocks in hist:
        early, late = blocks[:14].sum(axis=0), blocks[14:].sum(axis=0)
        out.append([*row(early + late), *(row(late) - row(early))])
    return np.array(out)


def contrast(values, assignment=DRAW):
    """Two-sided Fisher test under the sharp null. Preserve ties and both parity strata."""
    check(
        values.shape == (12, 6)
        and np.isfinite(values).all()
        and type(assignment) is int
        and 0 <= assignment < 400,
        "invalid balanced contrasts",
    )
    labels = allocations(SEEDS)
    observed = labels[assignment]
    differences = labels @ values / 6
    effect = differences[assignment]
    # Equal weight to parity-specific differences. Four independent cell means
    # each have variance s²/3, and each enters with a coefficient of ±1/2.
    variances = [
        values[(observed == sign) & (np.array(SEEDS) % 2 == k)].var(axis=0, ddof=1)
        for sign in (-1, 1)
        for k in (0, 1)
    ]
    se = np.sqrt(sum(variances) / 12)
    counts = (abs(differences) >= abs(effect) - 1e-12).sum(axis=0)
    return [
        {
            "effect": float(e),
            "se": float(s),
            "as_extreme": int(n),
            "assignments": len(labels),
            "outcome": "inconclusive"
            if not 0 < s <= m / 3
            else "shift"
            if n / len(labels) <= ALPHA
            else "undetected",
        }
        for e, s, n, m in zip(effect, se, counts, MARGINS * 2, strict=True)
    ]


def power_bound(shift_sd):
    """Gaussian planning scenario before any precision veto. At most 3/400
    assignments qualify, but complementary assignments always tie, so only
    the unique extreme pair can reject. This requires complete separation
    within each parity stratum, in the same direction in both strata.
    """
    check(math.isfinite(shift_sd) and shift_sd >= 0, "invalid planning effect")

    def separated(d):
        # Integrate over the maximum of three standard normal vapor streams.
        def density(t):
            return 3 * math.exp(-0.5 * t * t) / math.sqrt(2 * math.pi) * ndtr(t) ** 2 * ndtr(d - t) ** 3

        return quad(density, -12, 12, epsabs=1e-13)[0]

    return separated(shift_sd) ** 2 + separated(-shift_sd) ** 2


def design():
    header, _, lock = drift.protocol()
    past, _ = scan_exposures()
    labels = allocations(SEEDS)[DRAW]
    base = header["jobs"][0]
    jobs = [
        dict(base, initial=140 if sign == 1 else 10, seed=seed)
        for seed, sign in zip(SEEDS, labels, strict=True)
    ]
    rows = gc.rows(score.load_diagnostic("N2.drift.json"), header)
    hist = np.stack(
        [
            exchange.validate_stream(r, j, lock["crossing"], lock["split_after"], (10, 140))[0][:, 0]
            for r, j in zip(rows, header["jobs"], strict=True)
        ]
    )
    # Only the longer-warmup pilot informs the noise scenario. Include all
    # streams, without subtracting any fitted mean difference between starts.
    sd = measures(hist, lock["split_after"], base["temperature"]).std(axis=0, ddof=1)
    check(np.all(sd > 0), "degenerate pilot")
    forecasts = []
    required = brentq(lambda shift: power_bound(shift) - 0.8, 0, 10)
    for i, (sigma, margin) in enumerate(zip(sd, MARGINS * 2, strict=True)):
        forecasts.append(
            {
                "endpoint": FIELDS[i % 3],
                "contrast": "full" if i < 3 else "late_minus_early",
                "forecast": 0,
                "margin": margin,
                "se_limit": margin / 3,
                "pilot_sd": float(sigma),
                "expected_se_scale": float(sigma / math.sqrt(3)),
                "power_before_precision": power_bound(margin / sigma),
                "sd_ceiling_before_precision": margin / required,
            }
        )
    return report(
        schema="fchem.n2.allocation.v1",
        post_reveal=True,
        numerical_only=True,
        finite_boxes_only=True,
        writes_to_chemdb=False,
        design_only=True,
        source={name: score.DIAGNOSTICS[name] for name in ("drift-lock.json", "N2.drift.json")},
        unchanged="Use drift-lock interaction, bias, activity, support, split, coverage and budget.",
        budget=lock["budget"],
        jobs=jobs,
        prior_seeds=len(past),
        assignment=DRAW,
        assignments=400,
        alpha_per_test=ALPHA,
        target_power=0.80,
        forecasts=forecasts,
        rule=[
            "Retain all streams and rejections. Require original coverage and both phases in every half.",
            "Compare liquid minus vapor starts, equal weight for odd and even strata, no pilot pooling.",
            "For each of six outcomes require 0 < within-cell SE <= margin/3.",
            "Flag only for a two-sided exact randomization p <= 0.05/6. Non-rejection does not bound a shift.",
            "No new sampling on insufficient power. No extensions, retries, or chained campaigns.",
        ],
        insufficient_power=any(f["power_before_precision"] < 0.80 for f in forecasts),
        sampling_authorized=False,
    )


if __name__ == "__main__":
    try:
        print(json.dumps(design(), allow_nan=False, indent=2))
    except (OSError, ArithmeticError, TypeError, KeyError, IndexError, ValueError, RuntimeError) as exc:
        refusal(exc, "invalid balanced experiment", "Check exposures, assignment and longer-warmup pilot.")

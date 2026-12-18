"""Necessary conditions for one crystal in multiple solvents. Exposed archive only."""

import sys
from collections import Counter, defaultdict
from fractions import Fraction as F
from hashlib import sha256
from itertools import pairwise, permutations, product
from math import log
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_exchange as exchange
import thermal_activity as activity
from thermal_estimates import DomainError, check, report

score = exchange.score
FIX = "Check equilibrium, solute crystal and liquid identities, composition, method and pressure on both limiting branches."
SOURCE = "Restore the pinned clearing study and the original projection, fusion and forecast files."
# Post-reveal addition only. C8H16O, ring CH + five ring CH2 + two side-chain CH2 + OH.
COUNTS = {**score.trial.GROUPS, 5: {"CH": 1, "CH2": 7, "OH": 1}}
COVERAGE = {1: {3: 15, 4: 20, 5: 16, 6: 23}, 2: {3: 20, 4: 21, 5: 16, 6: 24}, 3: {1: 10, 2: 10}, 4: {1: 8, 2: 7}}
STRESS = ("0.001", "0.01")


def records(groups):
    """Identify the crystal first, then express liquid composition in that component."""
    panels = defaultdict(list)
    for (a, b, fraction), group, point in score.rows(groups):
        phases = group["PhaseID"]
        crystals = [p["RegNum"]["nOrgNum"] for p in phases if p["ePhase"] == "Crystal"]
        check(
            len(phases) == 2
            and sum(p["ePhase"] == "Liquid" for p in phases) == 1
            and crystals in ([a], [b])
            and group["Variable"][0]["VariableID"]["RegNum"]["nOrgNum"] == a,
            "unresolved crystal or composition axis",
            FIX,
        )
        x = F(point["VariableValue"][0]["nVarValue"])
        (prop,) = point["PropertyValue"]
        t = F(prop["nPropValue"])
        u = F(prop["CombinedUncertainty"]["nCombExpandUncertValue"])
        check(
            float(x) == fraction and float(t) == score.value(group, point) and 0 < x < 1 and t > u >= 0,
            "inconsistent measurement",
            FIX,
        )
        (i,) = crystals
        j = b if i == a else a
        panels[i].append((j, x if i == a else 1 - x, t, u, group["nPureOrMixtureDataNumber"]))
    check(
        {i: Counter(row[0] for row in data) for i, data in panels.items()} == COVERAGE,
        "branch coverage changed",
        SOURCE,
    )
    for data in panels.values():
        data.sort()
        for (j, x, t, _, g), (k, y, v, _, h) in pairwise(data):
            check(j != k or (g == h and x < y and t < v), "ambiguous or non-rising branch", FIX)
    return panels


def models(i, j, params):
    pair = [score.KEYS[k - 1] for k in (i, j)]
    counts = [COUNTS[i], COUNTS[j]]
    forward, _ = activity.group_models(pair, dict(zip(pair, counts, strict=True)), params)
    reverse = score.trial.liquidus.Groups(counts=counts[::-1], **params)
    pure = activity._group_totals(counts, params["subgroups"])
    matrix = [list(map(F, row)) for row in forward.a]
    return forward, reverse, pure, matrix


def split(low, high, n):
    return [low + (high - low) * k / n for k in range(n + 1)]


def enclosure(binary, x, t, u, dx):
    """No monotonicity assumption. Include x=1 as the continuous pure-liquid limit."""
    _, reverse, pure, matrix = binary
    xs = split(x - dx, min(F(1), x + dx), 8)
    ts = split(t - u, t + u, 2)
    check(0 < xs[0] < xs[-1] <= 1 and ts[0] > 0 and u >= 0, "invalid activity box", FIX)
    intervals = [
        activity._solute_box(pure, matrix, times, fractions)
        for times, fractions in product(pairwise(ts), pairwise(xs))
    ]
    lo, hi = activity._out((min(v[0] for v in intervals), max(v[1] for v in intervals)))
    for z, temp in product(map(float, xs), map(float, ts)):
        a = log(z) + reverse.log_gamma([1 - z, z], temp)[1]
        check(lo - 1e-10 <= a <= hi + 1e-10, "reversed binary outside activity bound", FIX)
    return F(lo), F(hi)


def certify(times, bands, chains):
    """Check a disjoint cover and its equal-size antichain, independently of the matching algorithm."""
    n = len(times)
    check(
        n == len(bands) and sorted(i for c in chains for i in c) == list(range(n)) and all(chains),
        "missing or repeated row",
        FIX,
    )
    edges = [{j for j in range(n) if times[i][1] < times[j][0] and bands[i][0] > bands[j][1]} for i in range(n)]
    mate = {}
    for chain in chains:
        for i, j in pairwise(chain):
            check(j in edges[i], "invalid chain link", FIX)
            mate[j] = i
    # Alternating reachability from unmatched left copies. The left-only indices
    # form a dual witness for the width of this conflict order.
    left = set(range(n)) - set(mate.values())
    right = set()
    queue = list(left)
    while queue:
        i = queue.pop()
        for j in edges[i] - right:
            check(j in mate, "nonminimal chain cover", FIX)
            right.add(j)
            if mate[j] not in left:
                left.add(mate[j])
                queue.append(mate[j])
    witness = left - right
    check(
        len(witness) == len(chains) and all(witness.isdisjoint(edges[i]) for i in witness),
        "incorrect order width",
        FIX,
    )
    return sorted(witness)


def bias_cycle(solvents, times, bands):
    """For each definitely earlier i, b[j]-b[i] must exceed low[i]-high[j]."""
    best = {}
    for i, j in permutations(range(len(times)), 2):
        if times[i][1] < times[j][0]:
            key = solvents[i], solvents[j]
            edge = bands[i][0] - bands[j][1], i, j
            best[key] = max(edge, best.get(key, edge))
    names = sorted(set(solvents))
    check(len(names) <= 4, "too many solvents for cycle enumeration", FIX)
    winner = None
    for length in range(1, len(names) + 1):
        for path in permutations(names, length):
            if path[0] != min(path):
                continue
            links = list(pairwise(path + (path[0],)))
            if all(k in best for k in links):
                edges = [best[k] for k in links]
                total = sum(e[0] for e in edges)
                if total > 0 and (winner is None or total / length > winner[0]):
                    winner = total / length, path, edges
    if winner is None:
        return None
    mean, path, edges = winner
    return {
        "solvents": list(path),
        "earlier_later_indices": [[i, j] for _, i, j in edges],
        "lower_log_differences": [activity.eq.outward(v, True) for v, _, _ in edges],
        "sum_floor": activity.eq.outward(mean * len(path), True),
        "additional_log_radius_floor": activity.eq.outward(mean / 2, True),
    }


def consistency(solvents, times, bands):
    check(
        len(solvents) == len(times) == len(bands) > 0 and all(a <= b for a, b in [*times, *bands]),
        "invalid order panel",
        FIX,
    )
    chains = activity._conflict_chains(times, bands)
    witness = certify(times, bands, chains)
    return {
        "rows": len(times),
        "minimum_misses": len(times) - len(chains),
        "chains": [c for c in chains if len(c) > 1],
        "antichain": witness,
        "constant_bias_conflict": bias_cycle(solvents, times, bands),
    }


def fixed_energy(bounds_by_bath):
    """The same e_b - e_a must belong to [L_a - U_b, U_a - L_b] at every bath."""
    constraints = defaultdict(list)
    for t, bands in bounds_by_bath:
        for a, b in permutations(sorted(bands), 2):
            if a < b:
                lo, hi = bands[a]
                x, y = bands[b]
                constraints[a, b].append((lo - y, hi - x, t))
    conflicts = []
    for pair, rows in constraints.items():
        low, _, low_bath = max(rows, key=lambda v: v[0])
        _, high, high_bath = min(rows, key=lambda v: v[1])
        if low > high + 1e-8:
            conflicts.append(
                {
                    "solvents": list(pair),
                    "required_min_J_mol": low,
                    "at_min_K": str(low_bath),
                    "required_max_J_mol": high,
                    "at_max_K": str(high_bath),
                    "gap_J_mol": low - high,
                }
            )
    return conflicts


def sweep(data, binaries, dx):
    """Visit every temperature support change and one midpoint between adjacent changes."""
    knots = sorted({v for _, _, t, u, _ in data for v in (t - u, t + u)})
    summary = {}
    supported = []
    curves = {j: [(x, t, u) for k, x, t, u, _ in data if k == j] for j in binaries}
    for kind, grid in (("boundary", knots), ("midpoint", [(a + b) / 2 for a, b in pairwise(knots)])):
        coverage = Counter()
        missing = Counter()
        conflicts = []
        for t in grid:
            bounds = {}
            for j, rows in curves.items():
                below = [x for x, y, u in rows if y + u < t]
                above = [x for x, y, u in rows if y - u > t]
                if not below or not above:
                    missing["no_two_sided_support"] += 1
                    continue
                interval = max(below) - dx, min(above) + dx
                if not 0 < interval[0] < interval[1] < 1:
                    missing["outside_open_binary"] += 1
                    continue
                forward, reverse, _, _ = binaries[j]
                band, _, _ = exchange.activity_band(forward, interval, t)
                for z, endpoint in zip(map(float, interval), band, strict=True):
                    reversed_energy = (
                        float(t) * score.mw.R * (log(z) + reverse.log_gamma([1 - z, z], float(t))[1])
                    )
                    check(abs(reversed_energy - endpoint) < 1e-8, "swapped activity differs", FIX)
                bounds[j] = band
            coverage[len(bounds)] += 1
            if len(bounds) >= 2:
                supported.append((t, bounds))
                result = exchange.separation(bounds)
                if result["gap_J_mol"] > 0:
                    conflicts.append(dict(result, bath_K=str(t)))
        summary[kind] = {
            "temperatures": len(grid),
            "by_branches": {str(k): v for k, v in sorted(coverage.items())},
            "unavailable_windows": dict(missing),
            "compared": sum(v for k, v in coverage.items() if k >= 2),
            "conflicts": len(conflicts),
            "largest": max(conflicts, key=lambda item: item["gap_J_mol"], default=None),
        }
    return summary, fixed_energy(supported)


def experiment(i, data, params, dx):
    solvents = [v[0] for v in data]
    binaries = {j: models(i, j, params) for j in sorted(set(solvents))}
    intervals = [(t - u, t + u) for _, _, t, u, _ in data]
    bands = [enclosure(binaries[j], x, t, u, dx) for j, x, t, u, _ in data]
    ideal = [
        (activity._ln_bound(x - dx, False), activity._ln_bound(min(F(1), x + dx), True)) for _, x, _, _, _ in data
    ]
    original = [k for k, j in enumerate(solvents) if j != 5]
    # Check how much depends on the extra, post-reveal assignment of component 5.
    restricted = consistency(*[[column[k] for k in original] for column in (solvents, intervals, bands)])
    coverage, conflicts = sweep(data, binaries, dx)
    return {
        "crystal": i,
        "rows": len(data),
        "groups_in_index_order": [row[4] for row in data],
        "ln_activity": [activity._out(v) for v in bands],
        "includes_pure_limit": sum(x + dx >= 1 for _, x, _, _, _ in data),
        "ideal": consistency(solvents, intervals, ideal),
        "groups": consistency(solvents, intervals, bands),
        "without_5": restricted,
        "sweep": coverage,
        "fixed_energy_conflicts": conflicts,
    }


def exposed():
    original = score.replay()
    groups = score.study()
    parameters = score.locked(score.project(score.masked(groups)), score.INPUT)["parameters"]
    panels = records(groups)
    check(
        sum(map(len, panels.values())) == original["panel"]["n"] + original["floor_only"] == 190,
        "incomplete archive",
        SOURCE,
    )
    return report(
        scope="exposed binary order and fixed-bath diagnostics, no fit",
        assumptions="Common equilibrium pure crystal per component at 101 kPa. Increasing saturation activity for order. Rising composition branches for bath comparisons.",
        source_sha256=score.SOURCE,
        forecast_sha256=score.FORECAST,
        input_sha256=score.INPUT,
        subgroup_counts_sha256=sha256(score.encode(COUNTS)).hexdigest(),
        code_sha256={
            Path(p).name: sha256(Path(p).read_bytes()).hexdigest()
            for p in (
                __file__,
                activity.__file__,
                activity.eq.__file__,
                exchange.__file__,
                exchange.crystal.__file__,
                score.__file__,
                score.trial.__file__,
                score.trial.liquidus.__file__,
            )
        },
        temperature_slices=2,
        composition_slices=8,
        full=original["panel"]["n"],
        floor_only=original["floor_only"],
        original_pass=original["panel_pass"],
        by_dx={d: [experiment(i, panels[i], parameters, F(d)) for i in sorted(panels)] for d in STRESS},
        index="Zero-based within crystal, sorted by solvent number then increasing crystal-component x. without_5 is reindexed after dropping solvent 5.",
        physical=DomainError("no independent phase or activity test", FIX).detail,
    )


def main():
    check(sys.argv[1:] == ["--exposed"], "expected --exposed", SOURCE)
    try:
        return exposed()
    except OSError as exc:
        raise DomainError("inaccessible archive", SOURCE) from exc


if __name__ == "__main__":
    score.trial.run(main)

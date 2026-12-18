"""Test simultaneous solvent offsets on the exposed clearing branches, never fit a predictor."""

import sys
from collections import Counter, defaultdict
from fractions import Fraction as F
from hashlib import sha256
from itertools import combinations, pairwise
from math import ceil, floor, lcm
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_order as order
from thermal_estimates import DomainError, check, report

score = order.score
SCALE = 10**6  # integer microjoules per mole
KINDS = ("energy", "log_activity", "affine")
FIX = "Recheck the temperature brackets, liquid activities and identity of every crystal on the controlling comparisons."
SOLVE = "Check the signed constraints and the exact primal and dual witnesses before using a bound."


def brackets(i, data, params, stresses=order.STRESS):
    """Keep all boundary and interior temperatures, even those with no matched comparison."""
    binaries = {j: order.models(i, j, params)[0] for j in sorted({r[0] for r in data})}
    branches = {j: [(x, t, u) for k, x, t, u, _ in data if j == k] for j in binaries}
    knots = sorted({v for _, _, t, u, _ in data for v in (t - u, t + u)})
    baths = sorted(knots + [(a + b) / 2 for a, b in pairwise(knots)])
    for stress in stresses:
        dx = F(stress)
        windows = {}
        unavailable = Counter()
        for t in baths:
            tick = 1000 * t
            check(tick.denominator == 1, "nonintegral millikelvin grid", FIX)
            bounds = {}
            for j, curve in branches.items():
                low = max((x - dx for x, y, u in curve if y + u < t), default=None)
                high = min((x + dx for x, y, u in curve if y - u > t), default=None)
                if low is None or high is None:
                    unavailable["no_two_sided_support"] += 1
                    continue
                if not 0 < low < high < 1:
                    unavailable["outside_open_binary"] += 1
                    continue
                (a, b), _, _ = order.exchange.activity_band(binaries[j], (low, high), t)
                bounds[j] = floor(F(a) * SCALE), ceil(F(b) * SCALE), low, high
            windows[int(tick)] = bounds
        yield stress, windows, dict(unavailable)


def grid(i, data, params, stresses=order.STRESS):
    for dx, windows, missing in brackets(i, data, params, stresses):
        energies = {t: {j: band[:2] for j, band in bands.items()} for t, bands in windows.items()}
        yield dx, energies, missing


def constraints(windows):
    """e_a - e_b + L_a - U_b <= 2*r. Both orientations share one radius."""
    rows = []
    for t, intervals in sorted(windows.items()):
        check(
            type(t) is int
            and t > 0
            and all(
                type(j) is int and type(lo) is int and type(hi) is int and lo <= hi
                for j, (lo, hi) in intervals.items()
            ),
            "invalid temperature or energy limits",
            FIX,
        )
        for a, b in combinations(sorted(intervals), 2):
            for j, k in ((a, b), (b, a)):
                rows.append((t, j, k, intervals[j][0] - intervals[k][1]))
    check(rows, "no common solvent support", FIX)
    return rows


def matrix(rows, kind):
    check(kind in KINDS, "unknown correction family", FIX)
    names = sorted({j for _, j, _, _ in rows})
    check(2 <= len(names) <= 4 and 2 <= len(rows) <= 5000, "unsupported branch or comparison count", FIX)
    columns = []
    for t, a, b, _ in rows:
        # A common addition at any bath cancels. Fix the first solvent as reference.
        energy = [int(a == j) - int(b == j) for j in names[1:]]
        linear = [t * v for v in energy]
        columns.append(
            [1] + (energy if kind == "energy" else linear if kind == "log_activity" else energy + linear)
        )
    return columns


def solve(square, rhs):
    """Gauss-Jordan elimination on the small active basis."""
    n = len(rhs)
    m = [list(map(F, row)) + [F(value)] for row, value in zip(square, rhs, strict=True)]
    for k in range(n):
        pivot = next((j for j in range(k, n) if m[j][k]), None)
        check(pivot is not None, "singular solvent basis", SOLVE)
        m[k], m[pivot] = m[pivot], m[k]
        m[k] = [z / m[k][k] for z in m[k]]
        for j in range(n):
            if j != k and m[j][k]:
                m[j] = [a - m[j][k] * b for a, b in zip(m[j], m[k], strict=True)]
    return [row[-1] for row in m]


def independent(columns):
    # Start with a feasible dual (an opposing pair or a zero row), then
    # extend to a basis, omitting unidentifiable directions.
    pivots = {}
    basis = []
    for index, column in enumerate(columns):
        v = list(map(F, column))
        for p, row in pivots.items():
            if v[p]:
                v = [x - v[p] * y for x, y in zip(v, row, strict=True)]
        k = next((i for i, z in enumerate(v) if z), None)
        if k is not None:
            pivots[k] = [x / v[k] for x in v]
            basis.append(index)
        if len(basis) == len(column):
            break
    check(basis and next(iter(pivots)) == 0, "missing constant axis", SOLVE)
    return basis, list(pivots)


def optimum(rows, kind):
    """Maximize the weighted gap over nonnegative weights summing to one that cancel every offset."""
    return minimax(matrix(rows, kind), [row[3] for row in rows])


def minimax(columns, gaps):
    """Minimize the maximum affine gap. An initial 0 marks a hard constraint (no widening).

    Start with a dual-feasible opposing pair or a zero row with leading 1.
    """
    check(
        0 < len(columns) == len(gaps) <= 10000
        and 1 <= len(columns[0]) <= 17
        and columns[0][0] == 1
        and all(len(c) == len(columns[0]) and all(type(x) is int for x in c) and c[0] in (0, 1) for c in columns)
        and all(type(x) is int for x in gaps),
        "invalid solvent system",
        SOLVE,
    )
    basis, axes = independent(columns)
    target = [1] + [0] * (len(basis) - 1)
    reduced = [[row[k] for k in axes] for row in columns]
    # Most constraints involve just two binary liquids.
    sparse = [[(k, v) for k, v in enumerate(row) if v] for row in reduced]
    visited = set()
    bland = False
    for step in range(512):
        state = tuple(sorted(basis))
        if state in visited:
            bland = True
        visited.add(state)
        b = [reduced[i] for i in basis]
        transposed = list(zip(*b, strict=True))
        weights = solve(transposed, target)
        check(min(weights) >= 0, "negative cancellation weight", SOLVE)
        # b y = c on the active rows. y[0] is the common bound, y[1:] the
        # negatives of the offset coefficients. Price all rows using integers.
        y = solve(b, [gaps[i] for i in basis])
        unit = lcm(*(x.denominator for x in y))
        scaled = [int(unit * x) for x in y]
        best = 0
        entering = None
        for i, row in enumerate(sparse):
            excess = unit * gaps[i] - sum(scaled[k] * v for k, v in row)
            if excess > best:
                best, entering = excess, i
                if bland:
                    break
        if entering is None:
            offsets = [F(0)] * (len(columns[0]) - 1)
            for axis, v in zip(axes[1:], y[1:], strict=True):
                offsets[axis - 1] = -v
            support = sorted((i, w) for i, w in zip(basis, weights, strict=True) if w)
            # A direction omitted as dependent can still invalidate an
            # initial basis lacking a true cancellation (unbounded primal).
            check(
                all(
                    sum(w * columns[i][k] for i, w in support) == 0
                    for k in range(1, len(columns[0]))
                    if k not in axes
                ),
                "uncancelled solvent axis",
                SOLVE,
            )
            return y[0], offsets, support, step
        direction = solve(transposed, reduced[entering])
        choices = [(weights[k] / v, basis[k], k) for k, v in enumerate(direction) if v > 0]
        check(choices, "incompatible hard constraints", SOLVE)
        _, _, leave = min(choices)
        basis[leave] = entering
    raise DomainError("solvent pivot budget exhausted", SOLVE)


def verify(rows, kind, bound, offsets, support):
    """Re-evaluate each solvent directly. Independently sum the sparse cancellation proof."""
    names = sorted({j for _, j, _, _ in rows})
    n = len(names) - 1
    check(kind in KINDS and len(offsets) == n * (2 if kind == "affine" else 1), "wrong offset dimension", SOLVE)
    constant = dict.fromkeys(names, F(0))
    slope = constant.copy()
    if kind != "log_activity":
        constant.update(zip(names[1:], offsets[:n], strict=True))
    if kind != "energy":
        slope.update(zip(names[1:], offsets[-n:], strict=True))
    for t, a, b, c in rows:
        check(
            c + constant[a] - constant[b] + t * (slope[a] - slope[b]) <= bound,
            "invalid simultaneous witness",
            SOLVE,
        )
    total = value = F(0)
    balance = defaultdict(F)
    moment = defaultdict(F)
    for idx, w in support:
        check(0 <= idx < len(rows) and w > 0, "invalid proof term", SOLVE)
        t, a, b, c = rows[idx]
        total += w
        value += w * c
        balance[a] += w
        balance[b] -= w
        moment[a] += w * t
        moment[b] -= w * t
    check(
        total == 1
        and value == bound
        and (kind == "log_activity" or not any(balance.values()))
        and (kind == "energy" or not any(moment.values())),
        "offsets do not cancel",
        SOLVE,
    )


def evaluate(rows, kind):
    gap, offsets, proof, steps = optimum(rows, kind)
    verify(rows, kind, gap, offsets, proof)
    radius = gap / (2 * SCALE)
    return {
        "signed_radius_J_mol": str(radius),
        "radius_J_mol": float(max(F(0), radius)),
        "status": "excluded" if gap > 0 else "contact" if gap == 0 else "overlap",
        "offset_witness": list(map(str, offsets)),
        "cancellation": [
            {
                "mK": rows[k][0],
                "lower": rows[k][1],
                "upper": rows[k][2],
                "difference_microJ_mol": rows[k][3],
                "weight": str(w),
            }
            for k, w in proof
        ],
        "pivots": steps,
    }


def compare(windows):
    rows = constraints(windows)
    joint = {kind: evaluate(rows, kind) for kind in KINDS}
    pairs = defaultdict(list)
    for row in rows:
        pairs[tuple(sorted(row[1:3]))].append(row)
    separate = {}
    for pair, entries in sorted(pairs.items()):
        separate["/".join(map(str, pair))] = {
            kind: evaluate(entries, kind)["signed_radius_J_mol"] for kind in KINDS
        }
    signed = {k: F(v["signed_radius_J_mol"]) for k, v in joint.items()}
    check(
        signed["affine"] <= min(signed.values())
        and all(signed[k] >= F(v[k]) for v in separate.values() for k in KINDS),
        "inconsistent nested solvent comparisons",
        SOLVE,
    )
    return {
        "solvents": sorted({row[1] for row in rows}),
        "matched_baths": sum(len(b) >= 2 for b in windows.values()),
        "inequalities": len(rows),
        "constraints_sha256": sha256(score.encode(rows)).hexdigest(),
        "joint": joint,
        "separate_signed_radius_J_mol": separate,
    }


def transition(i, data, params, summaries):
    """Find the first radius giving simultaneous contact, when the two primary stresses straddle it."""
    scale = 10**7
    a, b = summaries
    if a["joint"]["affine"]["status"] != "excluded" or b["joint"]["affine"]["status"] == "excluded":
        return None

    # Fixed support matters. Losing a comparison cannot be counted as resolving it.
    def solve_at(tick):
        dx = F(tick, scale)
        _, windows, _ = next(grid(i, data, params, [dx]))
        rows = constraints(windows)
        value = evaluate(rows, "affine")
        return [(m, j, k) for m, j, k, _ in rows], {"dx": str(dx), "affine": value}

    lo, hi = [int(F(d) * scale) for d in order.STRESS]
    domain, left = solve_at(lo)
    other, right = solve_at(hi)
    check(domain == other, "support changes over composition scan", FIX)
    while hi - lo > 1:
        mid = (lo + hi) // 2
        rows, trial = solve_at(mid)
        check(
            rows == domain
            and F(left["affine"]["signed_radius_J_mol"])
            >= F(trial["affine"]["signed_radius_J_mol"])
            >= F(right["affine"]["signed_radius_J_mol"]),
            "non-nested stress scan",
            SOLVE,
        )
        if trial["affine"]["status"] == "excluded":
            lo, left = mid, trial
        else:
            hi, right = mid, trial
    return {"last_excluded": left, "first_not_excluded": right, "inequalities": len(domain)}


def exposed():
    groups = score.study()
    params = score.locked(score.project(score.masked(groups)), score.INPUT)["parameters"]
    data = order.records(groups)
    results = []
    transitions = {}
    for i in sorted(data):
        summaries = []
        for dx, windows, missing in grid(i, data[i], params):
            complete = compare(windows)
            summaries.append(complete)
            if any(5 in v for v in windows.values()):
                subset = compare({t: {j: b for j, b in bands.items() if j != 5} for t, bands in windows.items()})
                check(
                    all(
                        F(subset["joint"][k]["signed_radius_J_mol"])
                        <= F(complete["joint"][k]["signed_radius_J_mol"])
                        for k in KINDS
                    ),
                    "non-nested solvent subset",
                    SOLVE,
                )
            else:
                subset = None
            results.append(
                {
                    "crystal": i,
                    "dx": dx,
                    "baths": len(windows),
                    "missing": missing,
                    "complete": complete,
                    "without_5_on_same_grid": subset,
                }
            )
        transitions[str(i)] = transition(i, data[i], params, summaries)
    return report(
        scope="Exposed finite-bath consistency only. No predictor revised.",
        source_sha256=score.SOURCE,
        input_sha256=score.INPUT,
        basis="Ordered by solvent, first fixed at zero. Intercepts in microJ/mol then slopes in microJ/mol/mK. Energy uses intercepts alone, log activity uses slopes alone.",
        conditions="Common pure crystal at each bath, increasing saturation branches, archived group parameters. Floating-point energy endpoints rounded outward to integer microJ/mol.",
        panels=results,
        affine_contact=transitions,
        physical=DomainError("independent activity test needed", FIX).detail,
    )


def main():
    check(sys.argv[1:] == ["--exposed"], "expected --exposed", order.SOURCE)
    try:
        return exposed()
    except OSError as exc:
        raise DomainError("inaccessible clearing study", order.SOURCE) from exc


if __name__ == "__main__":
    score.trial.run(main)

"""Off-graph BD-554 reference calculation. See README.md for assumptions and units."""
import argparse
from dataclasses import dataclass
from fractions import Fraction
from io import StringIO
from itertools import product
import json
from math import exp, fsum, isfinite, log, prod
from pathlib import Path
import runpy
import sys

R = 8.31446261815324


def require(condition, message):
    if not condition:
        raise ValueError(message)


@dataclass(frozen=True)
class Solid:
    g_mol: float
    tm_K: float
    fusion_J_mol: float
    delta_cp_J_mol_K: float = 0

    def __post_init__(self):
        positive = (self.g_mol, self.tm_K, self.fusion_J_mol)
        for value in (*positive, self.delta_cp_J_mol_K):
            require(type(value) in (int, float) and isfinite(value), "non-numeric pure property")
        require(min(positive) > 0, "nonpositive pure property")

    def fusion(self, t):
        # Integrate d ln(x_sat)/dT = delta_h(T)/(R T^2) back from the melting point.
        dh = self.fusion_J_mol + self.delta_cp_J_mol_K * (t - self.tm_K)
        require(dh > 0 and isfinite(dh), "fusion heat crosses zero on the model interval")
        log_x = (self.fusion_J_mol * (1 / self.tm_K - 1 / t)
                 + self.delta_cp_J_mol_K * (log(t / self.tm_K) + self.tm_K / t - 1)) / R
        require(isfinite(log_x) and log_x > -700, "saturation outside numeric range")
        return log_x, dh

    def at(self, t):
        log_x, dh = self.fusion(t)
        return exp(min(1., log_x)), dh  # Any saturation above unity is inactive.


def equilibrium(solids, grams, t):
    """Solve L = sum(min(n_i, s_i L)) on the stable branch, per compartment."""
    require(isfinite(t) and t > 0, "expected a positive kelvin temperature")
    require(len(grams) == len(solids) > 0 and all(g > 0 and isfinite(g) for g in grams),
            "expected strictly positive component masses")
    n = [g / p.g_mol for g, p in zip(grams, solids)]
    require(all(x > 0 and isfinite(x) for x in n), "unresolved component mole amount")
    s, h = zip(*(p.at(t) for p in solids))
    require(abs(fsum(s) - 1) > 1e-10, "coexistence at endpoint needs a phase fraction or shifted temperature")
    liquid = [0.] * len(n)
    if fsum(s) > 1:
        # Removing supersaturated species can only reduce L. At least one remains exhausted.
        available = set(range(len(n)))
        for _ in n:
            free = fsum(n[i] for i in available)
            denom = fsum([1., *(-x for i, x in enumerate(s) if i not in available)])
            require(denom > 0 and free > 0, "ill-conditioned liquid fraction")
            total = free / denom
            require(isfinite(total), "unresolved liquid mole total")
            excess = {i for i in available if n[i] > total * s[i]}
            if not excess:
                liquid = [min(amount, total * x) for amount, x in zip(n, s)]
                require(abs(fsum(liquid) - total) <= 1e-10 * total, "liquid mole balance failed")
                break
            available -= excess
        else:
            raise ValueError(f"unresolved liquid partition after {len(n)} active-set passes")
    return fsum(m * d for m, d in zip(liquid, h)), fsum(m * p.g_mol for m, p in zip(liquid, solids))


def state(cells, weights, t):
    totals = [equilibrium([p for p, _ in cell],
                          [fsum(weights[j] for j in indices) for _, indices in cell], t)
              for cell in cells]
    total = fsum(weights)
    fraction = fsum(m for _, m in totals) / total
    require(0 <= fraction <= 1 + 1e-12, "invalid liquid mass balance")
    return dict(K=t, excess_J_g=fsum(h for h, _ in totals) / total,
                liquid_mass_fraction=min(1., fraction))


def dot(x, y):
    return sum((a * b for a, b in zip(x, y, strict=True) if a and b), Fraction(0))


def scaled(a, row):
    return tuple(a * x for x in row)


def combine(rows):
    return tuple(map(sum, zip(*rows, strict=True)))


def difference(x, y):
    return tuple(a - b for a, b in zip(x, y, strict=True))


def check_certificate(A, b, multipliers, objective=None, point=None):
    """Check against the input inequalities, independently of any tableau or pivot decisions."""
    require(len(multipliers) == len(b) and min(multipliers) >= 0, "invalid inequality multipliers")
    lhs = tuple(dot(multipliers, col) for col in zip(*A, strict=True))
    rhs = dot(multipliers, b)
    if point is None:
        # x >= 0 cannot satisfy 0 <= (lambda A)x <= lambda b < 0.
        require(min(lhs) >= 0 and rhs < 0, "unresolved phase exclusion")
    else:
        require(min(point) >= 0 and all(dot(row, point) <= bound for row, bound in zip(A, b, strict=True))
                and min(difference(lhs, objective)) >= 0 and rhs == dot(objective, point),
                "unresolved phase optimum")


def region_extrema(A, b, cost, budget):
    """Min and max witnesses for Ax <= b, x >= 0. Only a checked contradiction returns None."""
    points = region_projections(A, b, [cost], budget)
    return None if points is None else points[0]


def region_projections(A, b, costs, budget):
    """Reuse one feasible basis and pivot allowance. Certify each endpoint against the original rows."""
    n, m = len(costs[0]), len(A)
    # Slack columns start as I and track the multipliers on the original rows.
    rows = [list(map(Fraction, row)) + [Fraction(i == k) for k in range(m)] + [Fraction(bound)]
            for i, (row, bound) in enumerate(zip(A, b, strict=True))]
    basis = list(range(n, n + m))

    def pivot(i, j):
        require(next(budget, None) is not None, "phase pivot limit exhausted")
        rows[i] = [a / rows[i][j] for a in rows[i]]
        for k, row in enumerate(rows):
            if k != i and row[j]:
                rows[k] = [a - row[j] * v if v else a for a, v in zip(row, rows[i], strict=True)]
        basis[i] = j

    # Dual simplex with zero cost. Break ties by variable index (Bland's rule).
    while True:
        i = min((k for k, row in enumerate(rows) if row[-1] < 0), key=basis.__getitem__, default=None)
        if i is None:
            break
        j = next((k for k, a in enumerate(rows[i][:-1]) if a < 0), None)
        if j is None:
            check_certificate(A, b, rows[i][n:-1])
            return None
        pivot(i, j)

    def maximize(objective):
        while True:
            # Reduced costs of the slacks give the dual multipliers.
            reduced = [-x for x in objective] + [Fraction(0)] * m
            for basic, row in zip(basis, rows, strict=True):
                if basic < n and objective[basic]:
                    for k, a in enumerate(row[:-1]):
                        if a:
                            reduced[k] += objective[basic] * a
            j = next((k for k, a in enumerate(reduced) if a < 0), None)
            if j is None:
                point = [Fraction(0)] * n
                for basic, row in zip(basis, rows, strict=True):
                    if basic < n:
                        point[basic] = row[-1]
                check_certificate(A, b, reduced[n:], objective, point)
                return point
            leaving = [(row[-1] / row[j], basis[i], i) for i, row in enumerate(rows) if row[j] > 0]
            require(leaving, "unresolved unbounded phase objective")
            pivot(min(leaving)[2], j)

    return [(maximize(scaled(-1, cost)), maximize(cost)) for cost in costs]


def branches(cell, t, moles):
    """Linear phase constraints for the binary64 saturation values, held fixed."""
    s, h = [tuple(map(Fraction, values)) for values in zip(*(p.at(t) for p, _ in cell))]
    require(abs(fsum(s) - 1) > 1e-10, "ambiguous phase fraction")
    if sum(s) < 1:
        yield frozenset(range(len(cell))), [], scaled(0, moles[0])
        return
    for flags in product(*[(False, True) if x < 1 else (False,) for x in s]):
        active = frozenset(i for i, flag in enumerate(flags) if flag)
        denom = Fraction(1) - sum(s[i] for i in active)
        # L * denom equals the positive free inventory. All-active would require sum(s) = 1.
        if denom <= 0:
            continue
        free = combine(row for i, row in enumerate(moles) if i not in active)
        liquid = scaled(1 / denom, free)
        sat = [scaled(x, liquid) for x in s]
        residuals = [difference(sat[i], row) if i in active else difference(row, sat[i])
                     for i, row in enumerate(moles)]
        yield active, residuals, combine(scaled(h[i], sat[i] if i in active else row)
                                         for i, row in enumerate(moles))


def window(cells, masses, cold, hot):
    a, b = [state(cells, masses, t) for t in (cold, hot)]
    heat = b["excess_J_g"] - a["excess_J_g"]
    require(isfinite(heat), "nonfinite enthalpy")
    return dict(cold=a, hot=b, window_J_g=heat)


def optimize(cells, names, support, cold, hot, *, pivot_limit=50000):
    """Optimize both temperatures on the same balance, including interior phase boundaries."""
    require(isfinite(cold) and isfinite(hot) and 0 < cold < hot, "expected increasing kelvin endpoints")
    readings, scale, offset = support
    groups = [indices for cell in cells for _, indices in cell]
    require(0 < len(groups) <= 10 and all(cells), "expected one to ten components for phase enumeration")
    require(len(names) == len(readings) == len(set(names)) and all(groups)
            and sorted(j for group in groups for j in group) == list(range(len(names))),
            "phase groups must partition the feed slots")
    require(0 < scale[0] <= scale[1] and offset[0] <= offset[1], "invalid calibration")
    ratios = [Fraction(d) / Fraction(a) for d, a in product(offset, scale)]
    u_lo, u_hi = min(ratios), max(ratios)
    require(all(0 <= lo <= hi and lo + u_lo > 0 for lo, hi in readings), "invalid weighing box")
    # Normalize by M = sum(reading_i + u), u = offset/scale. Nonnegative variables
    # are the group mass fractions, w = 1/M and v = (u - u_lo)/M. One common
    # interpolation within each group's intervals attains every intermediate sum.
    size = len(groups) + 2
    unit = [tuple(Fraction(i == j) for j in range(size)) for i in range(size)]
    w, v = unit[-2:]
    total = combine(unit[:-2])
    limits = [total, scaled(-1, total), difference(v, scaled(u_hi - u_lo, w))]
    bounds = [1, -1, 0]
    mass_box = []
    for row, group in zip(unit[:-2], groups, strict=True):
        adjusted = difference(row, scaled(len(group), v))
        low, high = [sum(readings[i][k] + u_lo for i in group) for k in (0, 1)]
        mass_box.append((low, high + len(group) * (u_hi - u_lo)))
        limits.extend([difference(scaled(low, w), adjusted), difference(adjusted, scaled(high, w))])
        bounds.extend([0, 0])

    def contradicts_box(row):
        # Divide by positive w. Even letting every group choose its own offset,
        # this phase inequality must be <= 0 somewhere. Equality stays in play.
        return sum(c * (lo if c > 0 else hi)
                   for c, (lo, hi) in zip(row[:-2], mass_box, strict=True) if c) > 0

    options = []
    fractions = iter(unit[:-2])
    for cell in cells:
        moles = [scaled(1 / Fraction(p.g_mol), next(fractions)) for p, _ in cell]
        low, high = [list(branches(cell, t, moles)) for t in (cold, hot)]
        pairs = []
        cap = 4096 // prod(map(len, options))
        for start, a, x in low:
            for end, b, y in high:
                # Positive fusion heats imply nondecreasing saturations and liquid inventory.
                if end <= start:
                    require(len(pairs) < cap, "phase enumeration exceeds 4096 regions")
                    pairs.append((a + b, difference(y, x)))
        require(pairs, "unresolved phase enumeration")
        options.append(pairs)

    regions = prod(map(len, options))
    budget = iter(range(pivot_limit))
    best = {}
    feasible = 0
    for index, branch in enumerate(product(*options), 1):
        phase = [row for rows, _ in branch for row in rows]
        if any(contradicts_box(row) for row in phase):
            continue
        cost = combine(h for _, h in branch)
        try:
            points = region_extrema(limits + phase, bounds + [0] * len(phase), cost, budget)
        except (ArithmeticError, ValueError) as err:
            raise ValueError(f"unresolved phase region {index}/{regions} after {feasible} feasible "
                             f"solutions, withholding partial extrema ({err})") from err
        if points is None:
            continue
        feasible += 1
        for label, sign, point in zip(("min", "max"), (1, -1), points, strict=True):
            value = dot(cost, point)
            if label not in best or sign * value < sign * best[label][0]:
                best[label] = value, point
    require(feasible, "unresolved partition of a positive weighing box")
    result = dict(regions=regions, feasible=feasible, excluded=regions - feasible)
    for label, (value, point) in best.items():
        answer = witness(point, groups, support, names, u_lo)
        replay = window(cells, list(answer["mass_g"].values()), cold, hot)["window_J_g"]
        require(isfinite(float(value)) and abs(replay - float(value)) <= 2e-6 * max(1, abs(replay)),
                "phase solution disagrees with direct mass balance")
        result[label] = dict(window_J_g=float(value), replay_J_g=replay, **answer)
    return result


def witness(point, groups, support, names, u_lo):
    readings, scale, offset = support
    w, v = point[-2:]
    require(w > 0, "nonpositive normalization")
    u = u_lo + v / w
    a = Fraction(scale[0])
    if u:
        a = max(a, min(d / u for d in offset))
    require(a <= scale[1] and offset[0] <= a * u <= offset[1], "unresolved shared calibration")

    def select(value, bounds):
        # Keep support endpoints exact. Shorten interior readings to a relative
        # decimal grid for recipe arguments, even for sub-nanogram supports.
        lo, hi = bounds
        require(lo <= value <= hi, "witness outside support")
        if value in bounds or not value:
            return Fraction(value)
        digits = len(str(value.denominator)) - len(str(abs(value.numerator)))
        factor = 10 ** max(0, 12 + digits)
        return min(hi, max(lo, Fraction(round(value * factor), factor)))

    d = select(a * u, offset)
    a = select(a, scale)
    indicated = [None] * len(names)
    for fraction, group in zip(point[:-2], groups, strict=True):
        low = sum(readings[i][0] + u for i in group)
        width = sum(readings[i][1] - readings[i][0] for i in group)
        excess = fraction / w - low
        require(0 <= excess <= width, "unresolved group indication")
        position = excess / width if width else Fraction(0)
        for i in group:
            lo, hi = readings[i]
            indicated[i] = select(lo + position * (hi - lo), readings[i])
    args = ["--balance-point", str(a), str(d), "modeled-window-extreme"]
    masses = [g * a + d for g in indicated]
    total = sum(masses)
    require(min(masses) > 0 and all(abs(sum(masses[i] for i in group) / total - x) < Fraction(1, 10**7)
                                    for x, group in zip(point[:-2], groups, strict=True)),
            "could not replay the weighing witness")
    for name, g in zip(names, indicated, strict=True):
        args.extend(["--feed-reading", name, str(g)])
    return dict(scale=str(a), offset_g=str(d), indicated_g=dict(zip(names, map(str, indicated))),
                mass_g=dict(zip(names, map(float, masses))), recipe_args=args)


def unique(pairs):
    out = {}
    for k, v in pairs:
        require(k not in out, f"duplicate field or slot {k}")
        out[k] = v
    return out


def document(source):
    def number(token):
        value = float(token)
        require(isfinite(value), "expected finite JSON numbers")
        return value

    data = json.load(source, object_pairs_hook=unique, parse_float=number, parse_constant=number)
    require(isinstance(data, dict), "expected a JSON object for each supplied input")
    return data


def read(path):
    with Path(path).open(encoding="utf8") as source:
        return document(source)


def read_optional(path):
    # Only an omitted option can select the default model or programmed recipe.
    return None if path is None else read(path)


def read_observations(path):
    """Only the mutually exclusive weighing options can consume the pipe."""
    if path != "-":
        return read_optional(path)
    limit = 16 * 1024 * 1024
    data = sys.stdin.buffer.read(limit + 1)
    require(len(data) <= limit, "observation stream exceeds 16 MiB. Supply a JSON file instead")
    return document(StringIO(data.decode("utf8")))


def rational(x):
    require(isinstance(x, str) and len(x) <= 100 and "e" not in x.lower(), "expected rational string")
    return Fraction(x)


def interval(row, unit):
    lo, hi = rational(row["lo"]), rational(row["hi"])
    require(row["unit"] == unit and lo <= hi, "invalid interval or unit")
    return lo, hi


def digest(value):
    return (isinstance(value, str) and len(value) == 64
            and all(c in "0123456789abcdef" for c in value))


def check_normalization(record, weighing, slots, support):
    """Recompute the optional Rust normalization and projections from raw balance support."""
    readings, scales, offsets = support
    ratios = [d / a for a, d in product(scales, offsets)]
    u = min(ratios), max(ratios)
    norm = weighing["normalization"]
    lower = sum(lo + u[0] for lo, _ in readings.values())
    require(norm["class"] == "AffineOverPositiveAffine"
            and interval(norm["offset_over_scale"], "g") == u and lower > 0
            and rational(norm["total_over_scale_min_g"]) == lower
            and weighing["method"] == "exact-monotone-ratio-extrema"
            and rational(weighing["residual_gap"]) == 0, "inconsistent normalization proof")

    def project(members):
        # Opposing indication corners, then the two endpoints of the common offset/scale.
        # A ratio of affine functions with positive denominator is monotone or constant.
        def ratio(side, v):
            inside = sum(r[side] + v for k, r in readings.items() if k in members)
            outside = sum(r[1-side] + v for k, r in readings.items() if k not in members)
            return inside / (inside + outside)

        return min(ratio(0, v) for v in u), max(ratio(1, v) for v in u)

    for k, slot in slots.items():
        require(interval(slot["fraction_projection"], "1") == project({k}),
                "inconsistent slot projection")
    require(isinstance(record["basis_steps"], list) and isinstance(norm["groups"], list)
            and all(isinstance(s["members"], list) for s in record["basis_steps"]),
            "expected lists of normalization groups and member slots")
    steps = unique((s["basis"], s["members"]) for s in record["basis_steps"])
    groups = unique((g["group"], g) for g in norm["groups"])
    require(steps.keys() == groups.keys() | {"feed"} and "feed" not in groups
            and len(steps["feed"]) == len(slots) and set(steps["feed"]) == slots.keys(),
            "inconsistent feed groups")
    for k, g in groups.items():
        require(isinstance(g["members"], list), "expected a group member list")
        members = set(g["members"])
        require(members and members <= slots.keys() and members == set(steps[k])
                and len(g["members"]) == len(steps[k]) == len(members)
                and rational(g["residual_gap"]) == 0
                and interval(g["feed_fraction"], "1") == project(members),
                "inconsistent group projection")


def check_article(weighing, readings, scales, offsets):
    """Replay the whole-article box and selected checkpoint on the feed balance."""
    article = weighing["article"]
    cal = weighing["calibration"]

    def sourced(s):
        return isinstance(s, str) and s.strip() and s.isprintable() and len(s.encode()) <= 4096

    require(article["basis"] == "whole-finished-article" and article["admitted"] is False
            and article["method"] == "shared-calibration-loss-and-retention-extrema"
            and rational(article["residual_gap"]) == 0 and sourced(article["source"])
            and sourced(article["feed_source"]) and article["feed_source"] == weighing["source"]
            and sourced(article["calibration_source"]) and article["calibration_source"] == cal["source"],
            "different article checkpoint, feed or calibration")
    indicated = interval(article["indicated"], "g")
    mass = tuple(indicated[i]*scales[i] + offsets[i] for i in (0, 1))
    require(indicated[0] >= 0 and mass[0] > 0 and interval(article["corrected_mass"], "g") == mass,
            "inconsistent or nonpositive article mass support")
    require(isinstance(article["retained"], list), "expected retained article slots")
    retained = unique((r["slot"], r) for r in article["retained"])
    require(retained.keys() <= readings.keys() and all(sourced(r["retention_source"]) for r in retained.values()),
            "unknown retained slot or missing retention source")
    partial = {}
    fields = {"retained_input_fraction", "conditional", "retained_mass_projection", "outgoing_mass_projection"}
    for name, row in retained.items():
        if not fields.intersection(row):
            continue
        require(fields <= row.keys() and row["conditional"] is True, "incomplete partial retention declaration")
        q = rational(row["retained_input_fraction"])
        require(0 <= q <= 1, "invalid partial retention fraction")
        partial[name] = q
        original = tuple(readings[name][i]*scales[i] + offsets[i] for i in (0, 1))
        require(interval(row["retained_mass_projection"], "g") == tuple(q*x for x in original)
                and interval(row["outgoing_mass_projection"], "g") == tuple((1-q)*x for x in original),
                "inconsistent partial retention mass projections")

    def loss(weights):
        # Compute feed minus article on the same balance, subtracting assigned
        # outgoing mass before projection. The offset coefficient may be negative.
        coefficient = sum(weights.values()) - 1
        def bound(i, choose):
            delta = sum(q*readings[k][i] for k, q in weights.items()) - indicated[1-i]
            return choose(a*delta + coefficient*d for a, d in product(scales, offsets))
        return bound(0, min), bound(1, max)

    require(("net_loss" in article) == bool(partial), "missing or unexpected partial retention net loss")
    if partial:
        require(interval(article["net_loss"], "g") == loss(dict.fromkeys(readings, 1)),
                "inconsistent total net loss")
    losses = loss({k: partial.get(k, 1) for k in readings})
    require(losses[0] >= 0 and interval(article["unassigned_net_loss"], "g") == losses,
            "inconsistent net loss or possible mass gain")

    def projection(names):
        # At fixed readings this ratio is monotone or constant in offset/scale.
        weight = sum(partial.get(k, 1) for k in names)
        def bound(i, choose):
            raw = sum(partial.get(k, 1)*readings[k][i] for k in names)
            return choose((a*raw + weight*d)/(a*indicated[1-i] + d)
                          for a, d in product(scales, offsets))
        return bound(0, min), bound(1, max)

    for name, row in retained.items():
        require(interval(row["fraction_projection"], "1") == projection([name]),
                "inconsistent retained fraction projection")
    lo, hi = projection(retained)
    require(hi <= 1 and interval(article["remainder_fraction_projection"], "1") == (1-hi, 1-lo),
            "inconsistent or negative remainder support")


def check_article_point(article, point):
    """Call only after replaying every feed reading and the article support."""
    selected = point["article"]
    keys = {"indicated_g", "corrected_g", "unassigned_net_loss_g", "retained", "remainder_fraction"}
    fields = {"slot", "fraction"}
    if "net_loss" in article:
        keys.add("net_loss_g")
        fields.update(("retained_mass_g", "outgoing_mass_g"))
    require(isinstance(selected, dict) and selected.keys() == keys,
            "expected only final readings and whole-article fractions")
    raw = rational(selected["indicated_g"])
    lo, hi = interval(article["indicated"], "g")
    mass = raw*rational(point["scale"]) + rational(point["offset_g"])
    feed = {s["slot"]: rational(s["corrected_g"]) for s in point["slots"]}
    net_loss = sum(feed.values()) - mass
    require(lo <= raw <= hi and mass == rational(selected["corrected_g"])
            and ("net_loss" not in article or net_loss == rational(selected["net_loss_g"])),
            "inconsistent article reading, corrected mass or net loss")
    require(isinstance(selected["retained"], list) and all(
        isinstance(s, dict) and s.keys() == fields for s in selected["retained"]), "expected selected retained slots")
    rows = unique((r["slot"], r) for r in selected["retained"])
    require(rows.keys() == {r["slot"] for r in article["retained"]}, "different retained slots")
    total = outgoing = Fraction(0)
    for declaration in article["retained"]:
        name = declaration["slot"]
        row = rows[name]
        kept = feed[name] * rational(declaration.get("retained_input_fraction", "1"))
        lost = feed[name] - kept
        if "net_loss" in article:
            require(kept == rational(row["retained_mass_g"]) and lost == rational(row["outgoing_mass_g"]),
                    "inconsistent selected retained or outgoing mass")
        require(kept / mass == rational(row["fraction"]), "inconsistent retained fraction")
        total += kept
        outgoing += lost
    require(net_loss - outgoing == rational(selected["unassigned_net_loss_g"]) >= 0
            and 1 - total / mass == rational(selected["remainder_fraction"]) >= 0,
            "inconsistent unassigned loss or article remainder")


def bind(record, weighing, amounts):
    require(weighing["schema"] == "fchem.weighed-feed.v1" and weighing["ok"] is True
            and weighing["admitted"] is False and weighing["basis"] == "dispensed-feed"
            and weighing["support"] == "one shared scale and offset; box of net indications",
            "expected a shared balance feed report")
    require(isinstance(record["formulation_id"], str) and record["formulation_id"].strip()
            and digest(weighing["recipe_blake3"]) and weighing["formulation_id"] == record["formulation_id"]
            and weighing["recipe_blake3"] == record["input"]["document_blake3"], "different recipe")
    require(weighing.get("origin") in ("illustrative", "batch_record")
            and digest(weighing.get("weighing_record_blake3")), "invalid weighing origin or digest")
    slots = unique((s["slot"], s) for s in weighing["slots"])
    require(slots.keys() == amounts.keys(), "weighing slot mismatch")
    cal = weighing["calibration"]
    scale, offset = interval(cal["scale"], "1"), interval(cal["offset"], "g")
    require(scale[0] > 0, "nonpositive scale")
    readings = []
    for name, amount in amounts.items():
        slot = slots[name]
        require(rational(slot["programmed_g"]) == amount, "different programmed mass")
        bounds = interval(slot["indicated"], "g")
        require(bounds[0] >= 0 and bounds[0] * scale[0] + offset[0] > 0,
                "each slot must remain present on the entire support")
        readings.append(bounds)
    require(interval(weighing["corrected_total"], "g") == tuple(
        sum(r[i] * scale[i] + offset[i] for r in readings) for i in (0, 1)), "inconsistent total")
    if ("basis_steps" in record or "normalization" in weighing or "method" in weighing
            or "residual_gap" in weighing or any("fraction_projection" in s for s in slots.values())):
        require("normalization" in weighing, "missing normalization for balance groups and projections")
        check_normalization(record, weighing, slots, (dict(zip(amounts, readings)), scale, offset))
    if "article" in weighing:
        check_article(weighing, dict(zip(amounts, readings)), scale, offset)
    return readings, scale, offset


def ratio_witnesses(names, support, numerator, denominator):
    """Two attainable mass-ratio endpoints. Neither bounds a nonlinear response."""
    readings, scales, offsets = support
    limits = dict(zip(names, readings, strict=True))
    require(len(limits) == len(readings) and numerator != denominator
            and {numerator, denominator} <= limits.keys(),
            "choose two distinct feed slots")
    require(0 < scales[0] <= scales[1] and offsets[0] <= offsets[1]
            and all(0 <= lo <= hi and lo*scales[0]+offsets[0] > 0 for lo, hi in readings),
            "need positive corrected mass over the full balance support")
    for side, choose in enumerate((min, max)):
        selected = {k: (lo+hi)/2 for k, (lo, hi) in limits.items()}
        selected[numerator] = limits[numerator][side]
        selected[denominator] = limits[denominator][1-side]

        def ratio(calibration):
            a, d = calibration
            return (a*selected[numerator]+d) / (a*selected[denominator]+d)

        # For fixed readings the ratio is monotone in d/a. All four corners are admissible.
        a, d = choose(product(scales, offsets), key=ratio)
        yield dict(scale=str(a), offset_g=str(d), indicated_g={k: str(g) for k, g in selected.items()},
                   mass_ratio=str(ratio((a, d))), mass_g={k: float(a*g+d) for k, g in selected.items()})


def selected_masses(point, names, support, *, groups=None):
    readings, scale, offset = support
    a, d = rational(point["scale"]), rational(point["offset_g"])
    require(scale[0] <= a <= scale[1] and offset[0] <= d <= offset[1], "unsupported calibration point")
    slots = unique((s["slot"], s) for s in point["slots"])
    require(slots.keys() == set(names), "balance point slot mismatch")
    masses = []
    for name, (lo, hi) in zip(names, readings, strict=True):
        row = slots[name]
        g = rational(row["indicated_g"])
        m = g * a + d
        require(lo <= g <= hi and m == rational(row["corrected_g"]), "inconsistent balance reading")
        masses.append(m)
    total = sum(masses)
    require(total == rational(point["corrected_total_g"]) and all(
        rational(slots[k]["fraction"]) == m / total for k, m in zip(names, masses)
    ), "balance point does not close")
    if groups is not None:
        # Check the actual corrected masses before rounding them to floats.
        # Projected group endpoints need not belong to this selection.
        require(isinstance(point.get("groups"), list), "missing selected balance groups")
        selected = unique((g["group"], g) for g in point["groups"])
        require(selected.keys() == groups.keys(), "selected balance groups differ from the support")
        grams = dict(zip(names, masses, strict=True))
        for key, row in selected.items():
            mass = sum(grams[name] for name in groups[key])
            require(mass == rational(row["corrected_g"]) and mass / total == rational(row["feed_fraction"]),
                    "inconsistent selected group mass or feed fraction")
    return list(map(float, masses))


def selected_feed(record, weighing, amounts):
    """Bind one conditional point for windows, exposures and joint samples."""
    support = bind(record, weighing, amounts)
    point = weighing.get("balance_point")
    require(isinstance(point, dict) and point.get("conditional") is True and point.get("admitted") is False
            and isinstance(point.get("source"), str) and point["source"].strip(),
            "expected an identified conditional balance point")
    groups = None
    if "normalization" in weighing or "groups" in point or "basis_steps" in record:
        require("normalization" in weighing, "missing normalization for selected balance groups")
        groups = {g["group"]: g["members"] for g in weighing["normalization"]["groups"]}
    masses = selected_masses(point, list(amounts), support, groups=groups)
    require(("article" in weighing) == ("article" in point), "missing article support or final reading")
    if "article" in weighing:
        check_article_point(weighing["article"], point)
    return masses


def compartments(slots, route):
    # A missing route is a hypothetical homogeneous mix. No implicit package semantics.
    names = list(slots)
    if route is None:
        require(all(s["package"] is None for s in slots.values()), "package needs an explicit premix")
        return [names]
    ops = route["operations"]
    require(isinstance(ops, list) and ops and type(route["operation_count"]) is int
            and route["operation_count"] == len(ops) and route["input_binding"] is None
            and route["final_streams"] is None, "expected ordered, unbound mix operations")
    packages = {}
    for name, s in slots.items():
        packages.setdefault(s["package"], []).append(name)
    used = set()
    for i, op in enumerate(ops):
        inputs = op["inputs"]
        require(op["kind"] == "mix" and isinstance(inputs, list) and inputs
                and len(set(inputs)) == len(inputs), "expected unique mix inputs")
        if op["label"] == "premix":
            key = slots[inputs[0]]["package"]
            require(isinstance(key, str) and key.strip() and key not in used and key not in slots
                    and set(inputs) == set(packages[key]),
                    "premix does not match one complete, unused package")
            used.add(key)
        else:
            direct = set(packages) == {None} and i == 0 and set(inputs) == set(names)
            merge = packages.keys() == used == set(inputs)
            require(op["label"] == "mix" and i == len(ops) - 1 and (direct or merge),
                    "unbound or incomplete final mix")
            return [names]
    require(packages.keys() == used, "unused package")
    return list(packages.values())


def transitions(cells, weights, species, activity):
    """An independent last-solid calculation. Nonideal heat requires a separate model."""
    forecast = runpy.run_path(str(Path(__file__).with_name("liquidus.py")))["forecast"]
    out = []
    for cell in cells:
        pure = [p for p, _ in cell]
        require(not any(p.delta_cp_J_mol_K for p in pure),
                "last-solid comparison requires constant fusion heats")
        keys = [species[indices[0]] for _, indices in cell]
        n = [fsum(weights[j] for j in indices) / p.g_mol for p, indices in cell]
        x = [v / fsum(n) for v in n]
        parameters = dict(counts=[activity["counts"][key] for key in keys],
                          subgroups=activity["subgroups"], interaction_K=activity["interaction_K"])
        result = forecast(x, [p.tm_K for p in pure], [p.fusion_J_mol for p in pure],
                          activity["bracket_K"], parameters)
        out.append(dict(ingredients=keys, mole_fractions=x, **result))
    return out


def check_command_bases(record, slots, amounts):
    """Rebuild the gram simplices before the route can combine any premixes."""
    bases = record["bases"]
    expected = {"feed": amounts}
    for name, slot in slots.items():
        package = slot["package"]
        if package is not None:
            require(isinstance(package, str) and package.strip(), "expected a named package")
            expected.setdefault("package-" + package, {})[name] = amounts[name]

    # A compact feed can give just the feed simplex and optional weighing groups.
    # An issued recipe records every basis, even when the last operation pools them.
    issued = "schema" in record["input"] or "authority" in record
    require(not issued or record["input"].get("schema") == "fchem.recipe.v1", "expected a recipe v1 input")
    if issued or "amount_unit" in record["entry_basis"]:
        require(record["entry_basis"].get("amount_unit") == "g", "expected gram recipe input")
    steps = None
    if issued or bases.keys() != {"feed"} or (len(expected) > 1 and "basis_steps" in record):
        require(isinstance(record.get("basis_steps"), list), "missing commanded basis steps")
        steps = unique((step["basis"], step) for step in record["basis_steps"])
        require(steps.keys() == bases.keys() == expected.keys(), "inconsistent commanded package bases")
    for key, basis in bases.items():
        members = expected[key]
        total = sum(members.values())
        require(basis["amount_unit"] == "g" and rational(basis["total"]) == total
                and {k: rational(x) for k, x in basis["fractions"].items()}
                == {k: mass / total for k, mass in members.items()},
                f"inconsistent gram basis {key}. Regenerate the report from the original recipe")
        if steps is not None:
            step = steps[key]
            require(isinstance(step["members"], list) and len(step["members"]) == len(members)
                    and set(step["members"]) == members.keys() and rational(step["total"]) == total,
                    f"inconsistent commanded basis step {key}")


def mass_feed(record):
    """Return the exact command and isolated premixes before attaching any property model."""
    require(isinstance(record["formulation_id"], str) and record["formulation_id"].strip()
            and digest(record["input"]["document_blake3"]), "missing recipe identity or digest")
    require(record["schema"] == "fchem.recipe.report.v1" and record["ok"] is True
            and record["admitted"] is False and record["entry_basis"]["kind"] == "mass_g",
            "expected a successful mass_g recipe report")
    slots = unique((s["name"], s) for s in record["slots"])
    require(0 < len(slots) <= 64, "expected 1 to 64 slots")
    amounts = {}
    for name, s in slots.items():
        amount = s["commanded_amount"]
        require(s["ingredient"]["kind"] == "molecule" and s["volatile"] is False
                and s["stage"] is None and s["capsule_core_fraction"] is None
                and amount["unit"] == "g" and amount["mode"] == "exact_command",
                "expected intact neat components and exact gram commands")
        amounts[name] = rational(amount["value"])
    require(min(amounts.values()) > 0, "expected positive gram commands")
    check_command_bases(record, slots, amounts)
    groups = compartments(slots, record["route"])
    return amounts, groups, slots


def prepare(record, cards, *, active_slots=None):
    amounts, groups, slots = mass_feed(record)
    names = list(slots)
    if active_slots is not None:
        require(active_slots and active_slots <= slots.keys(), "unknown or missing active feed slots")
        groups = [[k for k in group if k in active_slots] for group in groups]
        groups = [group for group in groups if group]
    cells = []
    for group in groups:
        by_species = {}
        for name in group:
            key = slots[name]["ingredient"]["id"]
            by_species.setdefault(key, []).append(names.index(name))
        cells.append([(Solid(**cards[key]), indices) for key, indices in by_species.items()])
    species = [slots[name]["ingredient"]["id"] for name in names]
    return amounts, groups, cells, species


def simulate(record, cards, cold, hot, weighing=None, activity=None):
    require(isfinite(cold) and isfinite(hot) and 0 < cold < hot, "expected increasing kelvin endpoints")
    amounts, groups, cells, species = prepare(record, cards)
    names = list(amounts)

    def evaluate(weights):
        report = window(cells, weights, cold, hot)
        if activity is not None:
            report["last_solid"] = transitions(cells, weights, species, activity)
        return report

    result = dict(colour="Estimated", admitted=False, grants=[], formulation_id=record["formulation_id"],
                  heat_model="ideal liquid, pure crystals, relative to all solids",
                  recipe_blake3=record["input"]["document_blake3"], compartments=groups,
                  command=evaluate(list(map(float, amounts.values()))))
    if weighing is not None:
        result["weighing_record_blake3"] = weighing.get("weighing_record_blake3")
        if "balance_point" in weighing:
            result["selected"] = evaluate(selected_feed(record, weighing, amounts))
        else:
            support = bind(record, weighing, amounts)
            result["weighed"] = optimize(cells, names, support, cold, hot)
            if "article" in weighing:
                # check_article already verified every joint combination. Heat is
                # per gram of feed, so any supported final indication is a witness.
                # Use the lower endpoint exactly and let the balance apply its offset once.
                raw, _ = interval(weighing["article"]["indicated"], "g")
                for label in ("min", "max"):
                    result["weighed"][label]["recipe_args"].extend(["--article-reading", str(raw)])
    return result


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("recipe_report")
    cli.add_argument("pure_cards")
    cli.add_argument("cold_K", type=float)
    cli.add_argument("hot_K", type=float)
    cli.add_argument("--weighed", help="JSON from recipe weighed, or - for stdin")
    cli.add_argument("--activity", help="Optional original UNIFAC input for a separate last-solid comparison")
    args = cli.parse_args()
    try:
        report = simulate(read(args.recipe_report), read(args.pure_cards), args.cold_K, args.hot_K,
                          read_observations(args.weighed), read_optional(args.activity))
        print(json.dumps(report, allow_nan=False))
    except (OSError, ArithmeticError, KeyError, TypeError, AttributeError, ValueError, ImportError, RuntimeError) as err:
        print(json.dumps(dict(refusal="FCHEM-DATA-COMPOSITION-ENCLOSURE", admitted=False,
                              grants=[], reason=str(err),
                              repair="Check the matching gram recipe, balance support and pure DSC cards. "
                                     "Measure the melt fraction at ambiguous endpoints or use a direct blend scan.")))
        return 2
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

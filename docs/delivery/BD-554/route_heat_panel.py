"""Small heat panels implied by exposed clearing inequalities. No experimental scoring."""

import json
import sys
from collections import defaultdict
from fractions import Fraction as F
from hashlib import sha256
from itertools import combinations, pairwise
from math import lcm
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import route_reciprocity as r
from thermal_estimates import DomainError, check, report

MODES = ("absolute", "common_zero", "sign")
FIX = "Match the chosen liquids, pressure, bath and single-phase references. Supply independent composition and heat uncertainties."
PROOF = "Rebuild the common clearing constraints and independently check the signed heat contrast."


def verify(rows, original, subset, mode, terms, zero, distance, weights, proof):
    """Primal feasibility and the matching lower bound in J/mol, without solver scaling."""
    r.verify(rows, "both", False, terms, 0, {})
    check(
        mode in MODES
        and all(map(r.exact, (zero, distance)))
        and distance >= 0
        and (mode != "absolute" or zero == 0),
        "invalid heat radius or zero",
        PROOF,
    )
    check(
        set(weights) <= set(subset)
        and all(r.exact(w) and w for w in weights.values())
        and sum(map(abs, weights.values())) == int(distance > 0)
        and (mode == "absolute" or not sum(weights.values())),
        "invalid heat normalization",
        PROOF,
    )
    check(
        set(proof).issubset(rows)
        and all(r.valid_row(q) and r.exact(w) and w > 0 for q, w in proof.items())
        and bool(proof) == bool(distance),
        "invalid clearing cancellation",
        PROOF,
    )
    balance = defaultdict(F)
    moment = defaultdict(F)
    lower = F(0)
    for q, w in proof.items():
        lower += w * F(q.gap, r.UNIT)
        for j, x, sign in ((q.a, q.low, 1), (q.b, q.high, -1)):
            p = r.key(q.crystal, j, False)
            value = sign * w * (1 - F(x, r.X_SCALE)) ** 2
            balance[p] += value
            moment[p] += value * F(q.tick, 1000)
    for p in subset:
        base = original[p] if mode == "sign" else F(0)
        check(abs(base + F(terms[p][0]) / 4 - zero) <= distance, "invalid heat witness", PROOF)
        w = weights.get(p, F(0))
        balance[p] += F(w) / 4
        lower += w * base
    check(
        lower == distance and not any(balance.values()) and not any(moment.values()),
        "heat terms did not cancel",
        PROOF,
    )


def solve(rows, original, subset, mode):
    """Distance to the original, to the original plus a common zero, or to a constant heat."""
    pairs = sorted(original)
    n = len(pairs)
    check(
        mode in MODES
        and 0 < n <= 4
        and subset
        and len(subset) == len(set(subset))
        and set(subset) <= original.keys()
        and all(map(r.exact, original.values())),
        "invalid heat panel",
        FIX,
    )
    index = {p: k for k, p in enumerate(pairs)}
    check(
        rows
        and all(map(r.valid_row, rows))
        and len(set(rows)) == len(rows)
        and {r.key(q.crystal, j, False) for q in rows for j in (q.a, q.b)} == set(pairs),
        "unmatched clearing and heat panels",
        FIX,
    )
    # Multiply all energies by a common denominator. Preserve the original
    # model's unrounded binary floats as rationals in the sign calculation.
    shared = mode != "absolute"
    unit = lcm(*(v.denominator for v in original.values())) if mode == "sign" else 1
    scale = r.UNIT * unit
    columns = [[1] + [0] * (2 * n + int(shared))]
    gaps = [0]
    for q in rows:
        h, s = r.clearing_terms(q, index)
        columns.append([0] + h + s + ([0] if shared else []))
        gaps.append(unit * q.gap)
    soft = {}
    for p in subset:
        for sign in (-1, 1):
            row = [1] + [0] * (2 * n)
            row[1 + index[p]] = sign * (r.X_SCALE**2 // 4)
            soft[len(columns)] = (p, sign)
            columns.append(row + ([-sign] if shared else []))
            gaps.append(sign * int(original[p] * scale) if mode == "sign" else 0)
    bound, v, support, _ = r.offsets.minimax(columns, gaps)
    terms = {p: (v[i] * r.X_SCALE**2 / scale, v[i + n] * 1000 * r.X_SCALE**2 / scale) for p, i in index.items()}
    zero = v[-1] / scale if shared else F(0)
    distance = bound / scale
    proof = {}
    weights = defaultdict(F)
    for i, w in support:
        if not bound:
            break
        if i in soft:
            p, sign = soft[i]
            weights[p] += sign * w
        elif i:
            proof[rows[i - 1]] = w
    verify(rows, original, subset, mode, terms, zero, distance, weights, proof)
    out = {
        "distance_J_mol": str(distance),
        "common_shift_J_mol": str(zero),
        "witness": {r.label(p): list(map(str, t)) for p, t in terms.items()},
        "clearing_weights": [{"row": list(q), "weight": str(w)} for q, w in proof.items()],
        "weights": {r.label(p): str(w) for p, w in weights.items()},
    }
    if distance:
        reference = sum(w * original[p] for p, w in weights.items())
        floor = distance if mode == "sign" else reference + distance
        out.update(
            original_J_mol=str(reference),
            floor_J_mol=str(floor),
            loss_per_endpoint_J_mol=str(2 * sum(proof.values())),
            opposite_sign=reference < 0 < floor,
            Cp_loss_K=capacity_cost(proof),
        )
    return out


def kernel_integral(series):
    """Enclose integral |sum c_i (s-T_i)_+|/s ds up to the bath.

    On each sign interval use the midpoint tangent and endpoint chord of 1/s.
    Multiplying by the linear |kernel| gives two quadratics, integrated exactly.
    """
    check(
        series and all(r.exact(t) and 0 < t <= r.BATH and r.exact(v) for t, v in series.items()),
        "invalid heat kernel",
        PROOF,
    )
    lower = upper = slope = moment = F(0)
    for a, b in pairwise(sorted({*series, r.BATH})):
        a, b = F(a), F(b)
        slope += series[a]
        moment += a * series[a]
        points = [a, b]
        if slope and a < moment / slope < b:
            points.insert(1, moment / slope)
        for left, right in pairwise(points):
            u, v = abs(slope * left - moment), abs(slope * right - moment)
            if not u and not v:
                continue
            mid = (left + right) / 2
            # Integral of a product of two affine functions from their endpoints.
            l = (right - left) * (2 * u + v) / 6
            h = (right - left) * (u + 2 * v) / 6
            lower += (l * right + h * left) / (mid * mid)
            upper += l / left + h / right
    check(0 <= lower <= upper, "inverted heat kernel", PROOF)
    return lower, upper


def capacity_cost(proof):
    """Sensitivity to an absolute bound on the extra equimolar excess Cp."""
    per_pair = defaultdict(lambda: defaultdict(F))
    for q, w in proof.items():
        for j, x, sign in ((q.a, q.low, 1), (q.b, q.high, -1)):
            p = r.key(q.crystal, j, False)
            per_pair[p][F(q.tick, 1000)] += sign * w * (1 - F(x, r.X_SCALE)) ** 2
    lower = upper = F(0)
    for series in per_pair.values():
        lo, hi = kernel_integral(series)
        lower += 4 * lo
        upper += 4 * hi
    return [str(lower), str(upper)]


def equal_heat(rows, original, subset):
    """Minimum clearing allowance at which every selected total heat could be identical."""
    limits = {
        r.label(p) + suffix: r.Limit({(p, "h"): F(sign, 4), "zero": -sign}, -sign * original[p])
        for p in subset
        for sign, suffix in ((1, "+"), (-1, "-"))
    }
    trial = r.evaluate(rows, "both", limits=limits)
    radius = F(trial["radius_J_mol"])
    if not radius:
        return trial
    # The dual of this different objective normalizes the clearing weights.
    # Convert back to unit absolute heat weight for a comparable sign test.
    dual = {k: F(v) for k, v in trial["hard_multipliers"].items()}
    raw = {r.label(p): dual.get(r.label(p) + "+", 0) - dual.get(r.label(p) + "-", 0) for p in subset}
    norm = sum(map(abs, raw.values()))
    check(norm > 0 and sum(raw.values()) == 0, "missing equal-heat cancellation", PROOF)
    weights = {name: w / norm for name, w in raw.items() if w}
    proof = {r.Row(*term["row"]): F(term["weight"]) / norm for term in trial["cancellation"]}
    reference = sum(weights.get(r.label(p), 0) * original[p] for p in subset)
    bound = 2 * radius / norm
    trial.update(
        weights={k: str(w) for k, w in weights.items()},
        original_J_mol=str(reference),
        floor_J_mol=str(bound),
        opposite_sign=reference < 0,
        loss_per_endpoint_J_mol=str(2 / norm),
        Cp_loss_K=capacity_cost(proof),
    )
    return trial


def adjusted_floor(test, endpoint, cp):
    return F(test["floor_J_mol"]) - endpoint * F(test["loss_per_endpoint_J_mol"]) - cp * F(test["Cp_loss_K"][1])


def design(rows, original, subset):
    tests = {mode: solve(rows, original, subset, mode) for mode in MODES}
    sign = tests["sign"]
    if F(sign["distance_J_mol"]):
        other = equal_heat(rows, original, subset)
        check(
            F(other["radius_J_mol"]) > 0
            and F(other["floor_J_mol"]) <= F(sign["floor_J_mol"])
            and adjusted_floor(sign, F(other["radius_J_mol"]), 0) <= 0,
            "inconsistent heat margins",
            PROOF,
        )
        tests["equal_heat"] = other
    return tests


def sign_test(baseline, tests, data):
    """Select by declared uncertainty only, before consulting response values."""
    endpoint = r.ledger.number(data["endpoint_J_mol"])
    cp = r.ledger.number(data["residual_Cp_J_mol_K"])
    check(min(endpoint, cp) >= 0, "negative physical allowance", FIX)
    candidates = [k for k in ("sign", "equal_heat") if tests.get(k, {}).get("opposite_sign") is True]
    check(candidates, "no opposing sign contrast on this panel", FIX)
    choice = max(candidates, key=lambda k: adjusted_floor(tests[k], endpoint, cp))
    entry = tests[choice]
    weights = {k: F(v) for k, v in entry["weights"].items()}
    check(
        weights
        and entry.get("opposite_sign") is True
        and sum(weights.values()) == 0
        and sum(map(abs, weights.values())) == 1
        and weights.keys() <= baseline.keys(),
        "no opposing sign contrast on this panel",
        FIX,
    )
    original = sum(F(baseline[k]) * w for k, w in weights.items())
    check(
        original == F(entry["original_J_mol"]) < 0 and F(entry["floor_J_mol"]) > 0,
        "inconsistent sign comparison",
        PROOF,
    )
    readings = data["readings_J_mol"]
    check(
        type(readings) is dict and weights.keys() <= readings.keys() <= baseline.keys(),
        "incomplete sign panel",
        FIX,
    )
    center = error = F(0)
    for name, record in readings.items():
        check(type(record) is list and len(record) == 2, "expected heat and radius", FIX)
        value, radius = map(r.ledger.number, record)
        check(radius >= 0, "negative heat radius", FIX)
        w = weights.get(name, F(0))
        center += w * value
        error += abs(w) * radius
    a, b = center - error, center + error
    lower = adjusted_floor(entry, endpoint, cp)
    return report(
        scope="Synthetic core heat sign only, dx=0.001. Shared zero and strictly positive common gain.",
        criterion=choice,
        weights=entry["weights"],
        reading_contrast_J_mol=[str(a), str(b)],
        original_J_mol=str(original),
        corrected_lower_J_mol=str(lower),
        opposite_sign_guaranteed=lower > 0,
        original_sign_excluded=a >= 0,
        corrected_sign_excluded=(lower > 0 and b <= 0) or (lower == 0 and b < 0),
        physical=DomainError("independent heat measurements needed", FIX).detail,
    )


def synthetic(data):
    expected = {
        "origin": "synthetic",
        "support": "simultaneous_box",
        "single_liquid": True,
        "x": "0.5",
        "bath_K": "333.15",
        "pressure_kPa": "101",
        "calibration": "common_zero_positive_gain",
    }
    check(
        type(data) is dict
        and data.keys() == expected.keys() | {"endpoint_J_mol", "residual_Cp_J_mol_K", "readings_J_mol"}
        and data["single_liquid"] is True
        and all(data[k] == v for k, v in expected.items()),
        "expected synthetic heat conditions",
        FIX,
    )
    readings = data["readings_J_mol"]
    check(
        type(readings) is dict and 1 <= len(readings) <= 4 and readings.keys() <= set(map(r.label, r.CORE)),
        "invalid selected liquids",
        FIX,
    )
    params, _, all_rows = r.study_rows()
    original = heats(params)
    subset = tuple(p for p in sorted(original) if r.label(p) in readings)
    tests = design(core(all_rows["0.001"]), original, subset)
    return sign_test({r.label(p): v for p, v in original.items()}, tests, data)


def core(rows):
    return [q for q in rows if max(q.a, q.b) <= 4]


def heats(params):
    return {p: F(fn([0.5, 0.5])[1]) for p, fn in r.warm(params).items()}


def label(subset):
    return ",".join(map(r.label, subset))


def panels(rows, original):
    results = {}
    for size in range(1, len(original) + 1):
        for subset in combinations(sorted(original), size):
            tests = design(rows, original, subset)
            for mode in MODES:
                d = F(tests[mode]["distance_J_mol"])
                if size > 1:
                    check(
                        all(
                            F(results[label(keys)][mode]["distance_J_mol"]) <= d
                            for keys in combinations(subset, size - 1)
                        ),
                        "inconsistent heat subsets",
                        PROOF,
                    )
            check(
                F(tests["absolute"]["distance_J_mol"]) >= F(tests["common_zero"]["distance_J_mol"]),
                "shared zero made panel harder",
                PROOF,
            )
            results[label(subset)] = tests
    return {"inequalities": len(rows), "sha256": sha256(r.score.encode(rows)).hexdigest(), "panels": results}


def exposed():
    params, _, all_rows = r.study_rows()
    baseline = heats(params)
    results = {dx: panels(core(rows), baseline) for dx, rows in all_rows.items()}
    phases, choices = r.grid_limits(r.warm(params))
    grid = {dx: r.evaluate(rows, "both", limits=phases) for dx, rows in all_rows.items()}
    return report(
        scope="Exposed core clearing rows. Conditional necessary heat inequalities only.",
        input_sha256=r.score.INPUT,
        source_sha256=r.score.SOURCE,
        bath_K=float(r.BATH),
        pressure_kPa=101,
        x=0.5,
        model="Original plus x(1-x)(H-TS) on the clearing brackets and through the indicated heat bath. Bounds on extra Cp are conditional.",
        grid_splits=choices,
        complete_with_grid=grid,
        original_J_mol={r.label(p): str(value) for p, value in baseline.items()},
        by_dx=results,
        physical=DomainError("independent phase and heat observations needed", FIX).detail,
    )


def main():
    check(sys.argv[1:] in (["--exposed"], ["--exposed", "--sign"]), "expected --exposed", r.order.SOURCE)
    try:
        if len(sys.argv) == 2:
            return exposed()
        raw = sys.stdin.buffer.read(32769)
        check(len(raw) <= 32768, "oversized heat panel", FIX)
        try:
            data = json.loads(raw, object_pairs_hook=r.ledger.unique)
        except (ValueError, RecursionError) as exc:
            raise DomainError("invalid heat panel JSON", FIX) from exc
        return synthetic(data)
    except OSError as exc:
        raise DomainError("inaccessible clearing study", r.order.SOURCE) from exc


if __name__ == "__main__":
    r.score.trial.run(main)

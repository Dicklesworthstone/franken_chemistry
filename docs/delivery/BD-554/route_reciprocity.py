"""Test a common excess Gibbs energy on both crystallization branches of each liquid."""

import json
import sys
from collections import defaultdict
from fractions import Fraction as F
from hashlib import sha256
from itertools import product
from math import ceil, lcm, log
from pathlib import Path
from typing import NamedTuple

sys.path.insert(0, str(Path(__file__).resolve().parent))
import mixing
import route_offsets as offsets
import route_uncertainty as ledger
from thermal_estimates import DomainError, check, report

order = offsets.order
score = offsets.score
FIX = "Check both crystallization branches, activities and liquid stability of the same binary specimens."
PROOF = "Rebuild the two partial potentials from one Gibbs energy per binary and verify the cancellation."
MODES = ("enthalpy", "entropy", "both")
X_SCALE = 10**4  # the two archived stress grids
UNIT = offsets.SCALE


class Row(NamedTuple):
    tick: int
    crystal: int
    a: int
    b: int
    low: int
    high: int
    gap: int


def fraction(x):
    z = x * X_SCALE
    check(z.denominator == 1 and 0 < z < X_SCALE, "unsupported composition grid", FIX)
    return int(z)


def contrasts(i, windows):
    for tick, bands in sorted(windows.items()):
        for a, b in product(sorted(bands), repeat=2):
            # Include a=b. Even a single corrected branch must retain endpoint order.
            lo, _, x, _ = bands[a]
            _, hi, _, y = bands[b]
            yield Row(tick, i, a, b, fraction(x), fraction(y), lo - hi)


def key(i, j, separate):
    return (i, j) if separate else tuple(sorted((i, j)))


def label(pair):
    return "/".join(map(str, pair))


class Limit(NamedTuple):
    # sum(coefficients[k] * physical_parameter[k]) <= rhs in J/mol (gain bounds dimensionless).
    coefficients: dict
    rhs: F


def exact(x):
    return type(x) in (int, F)


def valid_row(row):
    return (
        type(row) is Row
        and all(type(z) is int for z in row)
        and min(row.tick, row.crystal, row.a, row.b) > 0
        and row.crystal not in (row.a, row.b)
        and 0 < row.low < X_SCALE
        and 0 < row.high < X_SCALE
        and (row.a != row.b or row.low < row.high)
    )


def clearing_terms(row, index, separate=False):
    """Integer coordinates for H and S in the shared clearing constraints."""
    h = [0] * len(index)
    h[index[key(row.crystal, row.a, separate)]] += (X_SCALE - row.low) ** 2
    h[index[key(row.crystal, row.b, separate)]] -= (X_SCALE - row.high) ** 2
    return h, [-row.tick * x for x in h]


def verify(rows, mode, separate, terms, bound, weights, *, limits=None, extra=None, multipliers=None):
    """Check the primal in physical units and independently cancel the two partial potentials."""
    limits, extra, multipliers = limits or {}, extra or {}, multipliers or {}
    check(
        mode in MODES and exact(bound) and bound >= 0 and bool(weights) == (bound > 0),
        "invalid radius or proof",
        PROOF,
    )
    check(
        rows and all(map(valid_row, rows)) and len(rows) == len(set(rows)) and all(map(valid_row, weights)),
        "invalid proof rows",
        PROOF,
    )
    check(set(weights).issubset(rows) and multipliers.keys() <= limits.keys(), "unknown proof row", PROOF)
    check(not multipliers or bound > 0, "spurious multiplier", PROOF)
    check(
        extra.keys()
        == {k for k in ("zero", "gain") if any(k in limit.coefficients for limit in limits.values())},
        "wrong calibration variables",
        PROOF,
    )
    check(
        all(exact(w) and w > 0 for proof in (weights, multipliers) for w in proof.values()),
        "invalid proof weight",
        PROOF,
    )
    check(
        set(terms) == {key(r.crystal, j, separate) for r in rows for j in (r.a, r.b)}, "wrong liquid panel", PROOF
    )
    check(
        all(
            isinstance(pair, (tuple, list)) and len(pair) == 2 and all(map(exact, pair))
            for pair in terms.values()
        )
        and all(map(exact, extra.values())),
        "inexact witness",
        PROOF,
    )
    check(
        all((mode != "enthalpy" or s == 0) and (mode != "entropy" or h == 0) for h, s in terms.values()),
        "inactive term",
        PROOF,
    )
    moments = defaultdict(F)
    total = objective = F(0)
    if limits:
        values = {(p, k): x for p, pair in terms.items() for k, x in zip(("h", "s"), pair, strict=True)}
        check(mode == "both" and extra.keys() <= {"zero", "gain"}, "wrong constrained model", PROOF)
        values.update(extra)
        for name, (coefficients, rhs) in limits.items():
            w = multipliers.get(name, F(0))
            check(
                coefficients.keys() <= values.keys() and exact(rhs) and all(map(exact, coefficients.values())),
                "invalid hard constraint",
                PROOF,
            )
            check(sum(v * values[k] for k, v in coefficients.items()) <= rhs, "violated hard constraint", PROOF)
            objective -= w * rhs * UNIT
            for k, v in coefficients.items():
                moments[k] += w * v
    for r in rows:
        w = weights.get(r, F(0))
        objective += w * r.gap
        total += w
        value = F(r.gap)
        for j, x, sign in ((r.a, r.low, 1), (r.b, r.high, -1)):
            pair = key(r.crystal, j, separate)
            check(pair in terms, "missing liquid", PROOF)
            h, s = terms[pair]
            factor = sign * (1 - F(x, X_SCALE)) ** 2
            temp = F(r.tick, 1000)
            value += UNIT * factor * (h - temp * s)
            if w:
                if mode != "entropy":
                    moments[pair, "h"] += w * factor
                if mode != "enthalpy":
                    moments[pair, "s"] -= w * factor * temp
        check(value <= bound, "invalid Gibbs witness", PROOF)
    check(
        total == int(bound > 0) and objective == bound and not any(moments.values()),
        "invalid Gibbs cancellation",
        PROOF,
    )


def evaluate(rows, mode, *, separate=False, limits=None):
    """Minimize nonnegative widening. The zero row is its own feasible dual basis."""
    limits = limits or {}
    check(not limits or (mode == "both" and not separate), "hard constraints need shared H and S", FIX)
    check(
        rows and mode in MODES and all(map(valid_row, rows)) and len(rows) == len(set(rows)),
        "invalid or repeated comparison",
        FIX,
    )
    pairs = sorted({key(r.crystal, j, separate) for r in rows for j in (r.a, r.b)})
    n = len(pairs)
    check(1 <= n <= 8, "unsupported liquid panel", FIX)
    index = {p: i for i, p in enumerate(pairs)}
    scale = F(X_SCALE**2, UNIT)
    variables = {(p, k): v for k, v in [("h", scale), ("s", 1000 * scale)] for p in pairs}
    extra = [k for k in ("zero", "gain") if any(k in limit.coefficients for limit in limits.values())]
    variables.update(dict.fromkeys(extra, F(1)))
    columns = [[1] + [0] * (n * (2 if mode == "both" else 1) + len(extra))]
    gaps = [0]
    factors = {}
    for name, (coefficients, rhs) in limits.items():
        check(
            coefficients.keys() <= variables.keys() and exact(rhs) and all(map(exact, coefficients.values())),
            "invalid hard constraint",
            FIX,
        )
        # Convert to microjoules, clearing denominators. The leading zero
        # keeps these rows independent of the saturation error allowance.
        vector = [-rhs * UNIT] + [coefficients.get(k, 0) * v * UNIT for k, v in variables.items()]
        factor = lcm(*(x.denominator for x in vector))
        factors[name] = factor
        gaps.append(int(vector[0] * factor))
        columns.append([0] + [int(x * factor) for x in vector[1:]])
    for r in rows:
        h, s = clearing_terms(r, index, separate)
        columns.append([1] + (h if mode == "enthalpy" else s if mode == "entropy" else h + s) + [0] * len(extra))
        gaps.append(r.gap)
    bound, v, support, _ = offsets.minimax(columns, gaps)
    enthalpy = v[:n] if mode != "entropy" else [F(0)] * n
    entropy = v[-n:] if mode == "entropy" else v[n : 2 * n] if mode == "both" else [F(0)] * n
    terms = {p: (scale * h, 1000 * scale * s) for p, h, s in zip(pairs, enthalpy, entropy, strict=True)}
    weights = {rows[i - 1 - len(limits)]: w for i, w in support if i > len(limits) and bound > 0}
    calibration = dict(zip(extra, v[2 * n :], strict=True))
    names = list(limits)
    dual = {names[i - 1]: w * factors[names[i - 1]] for i, w in support if 0 < i <= len(limits) and bound > 0}
    verify(rows, mode, separate, terms, bound, weights, limits=limits, extra=calibration, multipliers=dual)
    result = {
        "radius_J_mol": str(bound / (2 * UNIT)),
        "status": "excluded" if bound else "survives inequalities",
        "witness": {label(p): [str(h), str(s)] for p, (h, s) in terms.items()},
        "cancellation": [{"row": list(r), "weight": str(w)} for r, w in weights.items()],
    }
    if limits:
        result["hard_multipliers"] = {k: str(w) for k, w in dual.items()}
    if calibration:
        result["calibration"] = {k: str(v) for k, v in calibration.items()}
    return result


def panel(rows, *, separate=False):
    return {
        "inequalities": len(rows),
        "comparisons": sum(r.a != r.b for r in rows),
        "sha256": sha256(score.encode(rows)).hexdigest(),
        "tests": {mode: evaluate(rows, mode, separate=separate) for mode in MODES},
    }


def without(rows, pair):
    return [r for r in rows if all(key(r.crystal, j, False) != pair for j in (r.a, r.b))]


def heat_intervals(weights):
    """Abel summation in inverse T. A/T has derivative delta H / (x(1-x))."""
    beta = defaultdict(lambda: defaultdict(F))
    objective = F(0)
    for r, w in weights.items():
        check(w > 0, "invalid heat weight", PROOF)
        objective += w * r.gap
        t = F(r.tick, 1000)
        for j, x, sign in ((r.a, r.low, 1), (r.b, r.high, -1)):
            beta[key(r.crystal, j, False)][t] += sign * w * t * (1 - F(x, X_SCALE)) ** 2
    check(sum(weights.values()) == 1 and objective > 0, "missing positive entropy conflict", PROOF)
    coefficients = {}
    for pair, series in sorted(beta.items()):
        running = F(0)
        previous = None
        for t, b in sorted(series.items()):
            if running:
                coefficients[pair, previous, t] = -running * (1 / previous - 1 / t)
            previous = t
            running += b
        check(not running, "entropy did not cancel", PROOF)
    norm = sum(map(abs, coefficients.values()))
    check(norm > 0, "temperature dependence cannot resolve the inequalities", PROOF)
    # At x=1/2 the excess enthalpy correction is one fourth of the coefficient.
    return objective / (4 * UNIT * norm), {k: z / norm for k, z in coefficients.items()}


def phase_warning(crystals, pair, hottest, dx):
    """Even the warm end can be below the clearing point of an equimolar feed."""
    for i, j in (pair, pair[::-1]):
        for k, x, t, u, group in crystals[i]:
            if k == j and x + dx < F(1, 2) and t - u > hottest:
                return {"crystal": i, "group": group}
    return None


BATH = F("333.15")
CORE = tuple(product((1, 2), (3, 4)))


def warm(params):
    """The same reference energies for the signed contrast and the single-liquid tests."""
    return {
        pair: mixing.Mixture(counts=[order.COUNTS[i] for i in pair], **params).at(float(BATH)) for pair in CORE
    }


def mixing_energy(profile, x):
    # The continuous pure limits of x ln x and the mixing energy are zero.
    if x == 0 or x == 1:
        return F(0)
    ideal = mixing.R * float(BATH) * (x * log(x) + (1 - x) * log(1 - x))
    return F(profile([x, 1 - x])[0]) + F(ideal)


def split_cap(profile):
    """Original replay. Compare against an equal-mole split into 1/4 and 3/4."""
    gap = (mixing_energy(profile, 0.25) + mixing_energy(profile, 0.75)) / 2 - mixing_energy(profile, 0.5)
    return F(ceil(16 * UNIT * gap), UNIT)


def split_grid(profile, n=128):
    """Tightest necessary equimolar bound on this finite composition grid."""
    check(type(n) is int and 4 <= n <= 256 and n % 4 == 0, "invalid split grid", FIX)
    energy = [mixing_energy(profile, i / n) for i in range(n + 1)]
    m = n // 2
    # Distances from the feed are i/n and j/n. The lever amounts
    # are j/(i+j) and i/(i+j). Their variance is ij/n².
    left = [(energy[m - i] - energy[m]) / i for i in range(1, m + 1)]
    right = [(energy[m + j] - energy[m]) / j for j in range(1, m + 1)]
    cap, i, j = min(
        ((a + b) * n * n / (i + j), i, j) for i, a in enumerate(left, 1) for j, b in enumerate(right, 1)
    )
    x, y, amount = F(m - i, n), F(m + j, n), F(j, i + j)
    gap = amount * energy[m - i] + (1 - amount) * energy[m + j] - energy[m]
    check(
        amount * x + (1 - amount) * y == F(1, 2) and gap == cap * (F(1, 2) - x) * (y - F(1, 2)),
        "invalid lever balance",
        PROOF,
    )
    return {
        "cap_J_mol": str(F(ceil(UNIT * cap), UNIT)),
        "x_left": str(x),
        "x_right": str(y),
        "left_mole_share": str(amount),
        "splits": m * m,
    }


def grid_limits(profiles):
    choices = {label(p): split_grid(fn) for p, fn in profiles.items()}
    limits = {
        label(p): Limit({(p, "h"): 1, (p, "s"): -BATH}, F(choices[label(p)]["cap_J_mol"])) for p in profiles
    }
    check(all(limits[label(p)].rhs <= split_cap(fn) for p, fn in profiles.items()), "lost reference split", PROOF)
    return limits, choices


def phase_limits(profiles):
    return {label(p): Limit({(p, "h"): 1, (p, "s"): -BATH}, split_cap(fn)) for p, fn in profiles.items()}


def heat_test(core, crystals, params, stress):
    """A heat implication only when the entropy-only family is excluded."""
    entropy = core["tests"]["entropy"]
    if entropy["status"] != "excluded":
        return None
    proof = {Row(*e["row"]): F(e["weight"]) for e in entropy["cancellation"]}
    limit, weights = heat_intervals(proof)
    grouped = defaultdict(F)
    windows = []
    for (pair, cold, hot), w in weights.items():
        grouped[pair] += w
        windows.append(
            {
                "binary": label(pair),
                "cold_K": str(cold),
                "hot_K": str(hot),
                "weight": str(w),
                "equimolar_crystal_warning": phase_warning(crystals, pair, hot, F(stress)),
            }
        )
    # A separate extrapolation. For constant H and S the heat correction is
    # temperature independent. Choose a bath above all four pure melting points.
    baseline = {}
    reference = F(0)
    profiles = warm(params)
    for (i, j), w in sorted(grouped.items()):
        h = profiles[i, j]([0.5, 0.5])[1]
        baseline[label((i, j))] = round(h, 6)
        reference += w * F(h)
    return {
        "model": "Additional molar excess Gibbs energy x(1-x)A(T), continuously differentiable A on each liquid branch.",
        "target": "Equimolar excess enthalpy minus original UNIFAC, averaged uniformly in inverse temperature on each interval.",
        "weighted_lower_J_mol": str(limit),
        "intervals": windows,
        "constant_H_S_only": {
            "bath_K": 333.15,
            "x": 0.5,
            "pressure_kPa": 101,
            "weights": {label(p): str(w) for p, w in grouped.items()},
            "original_excess_H_J_mol": baseline,
            "original_ratio_J_mol": str(reference),
            "total_lower_ratio_J_mol": str(reference + limit),
            "weighted_original_J_mol": round(float(reference), 6),
            "weighted_total_lower_J_mol": round(float(reference + limit), 6),
            "scope": "Extrapolation only. Require all four homogeneous liquids and pure-liquid references at a common bath.",
        },
    }


def original_panel(readings, baseline, zero, gain):
    """Eliminate the common zero, then intersect all implied gain intervals exactly."""
    check(
        readings.keys() == baseline.keys() and all(map(exact, baseline.values())), "missing original heats", FIX
    )
    # Each reading requires lower - center*g <= zero_error <= upper - center*g.
    bands = [(-zero, zero, F(0))]
    for name, (center, error) in readings.items():
        shift = F(baseline[name]) - center
        bands.append((shift - error, shift + error, center))
    lo, hi = -gain, gain
    for (lower, _, a), (_, upper, b) in product(bands, repeat=2):
        if a > b:
            lo = max(lo, (lower - upper) / (a - b))
        elif a < b:
            hi = min(hi, (lower - upper) / (a - b))
        elif lower > upper:
            return False
    return lo <= hi


def heat_limits(readings, baseline, zero, gain):
    limits = {}
    for sign, tag in ((1, "high"), (-1, "low")):
        limits["zero_" + tag] = Limit({"zero": sign}, zero)
        limits["gain_" + tag] = Limit({"gain": sign}, gain)
        for pair in CORE:
            name = label(pair)
            center, error = readings[name]
            limits[name + "_" + tag] = Limit(
                {(pair, "h"): F(sign, 4), "zero": -sign, "gain": -sign * center},
                sign * (center - baseline[name]) + error,
            )
    return limits


def calorimetry(target, data, *, profiles, rows=None):
    """Propagate one common zero, one common gain and independent reading errors."""
    fields = {
        "origin",
        "support",
        "single_liquid",
        "bath_K",
        "pressure_kPa",
        "x",
        "zero_J_mol",
        "gain",
        "readings_J_mol",
    }
    check(
        isinstance(data, dict)
        and set(data) == fields
        and data["origin"] == "synthetic"
        and data["support"] == "simultaneous_box"
        and data["single_liquid"] is True
        and (data["bath_K"], data["pressure_kPa"], data["x"]) == ("333.15", "101", "0.5"),
        "expected matched synthetic equimolar liquid heats",
        FIX,
    )
    weights = {k: F(w) for k, w in target["weights"].items()}
    readings = data["readings_J_mol"]
    check(isinstance(readings, dict) and readings.keys() == weights.keys(), "incomplete heat panel", FIX)
    zero, gain = ledger.number(data["zero_J_mol"]), ledger.number(data["gain"])
    check(zero >= 0 and 0 <= gain < 1, "invalid shared calibration", FIX)
    baseline = {label(p): F(fn([0.5, 0.5])[1]) for p, fn in profiles.items()}
    check(
        baseline.keys() == weights.keys()
        and sum(w * baseline[k] for k, w in weights.items()) == F(target["original_ratio_J_mol"]),
        "changed original heats",
        PROOF,
    )
    panel = {}
    terms = {(): F(0), ("zero",): sum(weights.values()) * zero}
    for k, w in weights.items():
        record = readings[k]
        check(isinstance(record, list) and len(record) == 2, "expected heat and error radius", FIX)
        value, error = map(ledger.number, record)
        check(error >= 0, "negative heat error", FIX)
        panel[k] = value, error
        terms[()] += w * value
        terms[(k,)] = w * error
    terms[("gain",)] = terms[()] * gain
    lo, hi = ledger.bounds(terms)
    reference = F(target["original_ratio_J_mol"])
    threshold = F(target["total_lower_ratio_J_mol"])
    matches = original_panel(panel, baseline, zero, gain)
    check(not matches or lo <= reference <= hi, "inconsistent original contrast", PROOF)
    result = report(
        scope="Synthetic 333.15 K core four-liquid panel under the 0.001 stress only. No physical scoring.",
        weighted_J_mol=[str(lo), str(hi)],
        sources_J_mol=ledger.trace(terms),
        original_in_box=matches,
        original_contrast_in_interval=lo <= reference <= hi,
        below_contrast_floor=hi < threshold,
        physical=DomainError("independent calorimetry needed", FIX).detail,
    )
    if rows is not None:
        phases, choices = grid_limits(profiles)
        result["warm_split_screen"] = choices
        limits = phases | heat_limits(panel, baseline, zero, gain)
        result["joint"] = evaluate(rows, "both", limits=limits)
        result["constant_H_S_excluded"] = F(result["joint"]["radius_J_mol"]) > 0
        check(hi >= threshold or result["constant_H_S_excluded"], "inconsistent heat limits", PROOF)
    return result


def study_rows():
    groups = score.study()
    params = score.locked(score.project(score.masked(groups)), score.INPUT)["parameters"]
    crystals = order.records(groups)
    all_rows = defaultdict(list)
    for i, data in sorted(crystals.items()):
        for stress, windows, _ in offsets.brackets(i, data, params):
            all_rows[stress].extend(contrasts(i, windows))
    return params, crystals, all_rows


def exposed():
    params, crystals, all_rows = study_rows()
    results = {}
    for stress, rows in all_rows.items():
        six = [r for r in rows if 5 not in (r.a, r.b)]
        core = [r for r in six if 6 not in (r.a, r.b)]
        coupled = panel(core)
        single = panel(core, separate=True)
        extra = panel(six)
        full = panel(rows)
        omissions = {label(pair): panel(without(core, pair)) for pair in product((1, 2), (3, 4))}
        for mode in MODES:

            def radius(data, family=mode):
                return F(data["tests"][family]["radius_J_mol"])

            check(
                max(map(radius, [single, *omissions.values()]))
                <= radius(coupled)
                <= radius(extra)
                <= radius(full),
                "liquid subsets out of order",
                PROOF,
            )
        results[stress] = {
            "heat_test": heat_test(coupled, crystals, params, stress),
            "complete": full,
            "without_5": extra,
            "core": coupled,
            "separate_branches": single,
            "drop_one": omissions,
        }
    return report(
        scope="Exposed saturation brackets only. No prediction changed.",
        source_sha256=score.SOURCE,
        input_sha256=score.INPUT,
        assumptions="Same pure crystal across solvents per bath, increasing saturation branch and increasing corrected partial potential across each bracket at nominal 101 kPa.",
        model="Additional molar excess Gibbs energy x(1-x)(H-TS). Witness pairs [H J/mol, S J/mol/K]. No stability or mechanism inference from survival.",
        proof_row="mK, crystal, lower solvent, upper solvent, lower and upper crystal fractions in 1e-4, gap in microJ/mol",
        by_dx=results,
        physical=DomainError("independent paired activities needed", FIX).detail,
    )


def main():
    check(sys.argv[1:] in (["--exposed"], ["--exposed", "--calorimetry"]), "expected --exposed", order.SOURCE)
    try:
        if len(sys.argv) == 2:
            return exposed()
        raw = sys.stdin.buffer.read(32769)
        check(len(raw) <= 32768, "oversized heat panel", FIX)
        try:
            data = json.loads(raw, object_pairs_hook=ledger.unique)
        except (ValueError, RecursionError) as exc:
            raise DomainError("invalid heat panel JSON", FIX) from exc
        params, crystals, all_rows = study_rows()
        rows = [r for r in all_rows["0.001"] if max(r.a, r.b) <= 4]
        target = heat_test(panel(rows), crystals, params, "0.001")["constant_H_S_only"]
        return calorimetry(target, data, profiles=warm(params), rows=rows)
    except OSError as exc:
        raise DomainError("inaccessible clearing study", order.SOURCE) from exc


if __name__ == "__main__":
    score.trial.run(main)

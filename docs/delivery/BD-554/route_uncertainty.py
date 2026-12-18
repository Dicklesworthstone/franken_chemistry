"""Bound two physical contrasts with named simultaneous errors. See ROUTE_UNCERTAINTY.md."""

import json
import re
import sys
from decimal import ROUND_CEILING, ROUND_FLOOR, Decimal, localcontext
from fractions import Fraction
from hashlib import sha256
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import clearing_trial as trial
from thermal_estimates import DomainError, check, report

# Roles fix the signs. Sources live on [-1, 1] and a repeated ID denotes the same unknown.
UNITS = {
    "heat_difference": {"A_heat": "J", "A_mass": "g", "B_heat": "J", "B_mass": "g"},
    "log_ratio": {"M_cold": "Pa", "T_cold": "Pa", "M_warm": "Pa", "T_warm": "Pa"},
}
FIX = "Supply four distinct uncensored events with signed calibration effects and simultaneous bounds."


def number(value):
    check(isinstance(value, str) and 0 < len(value) <= 32 and all(c in "0123456789.-/" for c in value),
          "expected a short exact decimal or fraction string", FIX)
    try:
        return Fraction(value)
    except (ValueError, ZeroDivisionError) as exc:
        raise DomainError("invalid rational coefficient", FIX) from exc


def identifier(value):
    return isinstance(value, str) and re.fullmatch(r"[A-Za-z0-9_.-]{1,64}", value) is not None


def read_events(operation, rows):
    check(identifier(operation) and operation in UNITS and isinstance(rows, list) and len(rows) == 4,
          "unsupported panel", FIX)
    events, names, result = set(), {}, {}
    for row in rows:
        check(isinstance(row, dict) and set(row) == {
            "role", "event", "specimen", "unit", "value", "individual", "offset", "gain", "censored"
        }, "wrong reading fields", FIX)
        role, event = row["role"], row["event"]
        check(identifier(event) and identifier(row["specimen"]) and event not in events,
              "missing or duplicate event identity", FIX)
        check(identifier(role) and role in UNITS[operation] and role not in result and row["unit"] == UNITS[operation][role],
              "duplicate role or incompatible units", FIX)
        check(row["censored"] is False, "censored observation", "Obtain a resolved reading for " + event)
        events.add(event)
        # Internal conversions can multiply several short inputs. JSON readings still go through number().
        value = row["value"]
        center = value if isinstance(value, Fraction) else number(value)
        radius = number(row["individual"])
        check(radius >= 0, "negative individual error", FIX)
        terms = {(): center, ("reading." + event,): radius}
        for kind in ("offset", "gain"):
            effects = row[kind]
            check(isinstance(effects, dict) and len(effects) <= 4, "invalid calibration map", FIX)
            scale = center if kind == "gain" else 1
            gain_radius = 0
            for name, value in effects.items():
                check(identifier(name), "invalid source name", FIX)
                identity = (kind, "relative" if kind == "gain" else row["unit"])
                check(names.setdefault(name, identity) == identity, "incompatible shared source", FIX)
                coefficient = number(value)
                terms[("cal." + name,)] = scale * coefficient
                gain_radius += abs(coefficient)
            check(kind != "gain" or gain_radius < 1, "gain could change sign", FIX)
        if row["unit"] != "J":
            check(bounds(terms)[0] > 0, "mass or fugacity could be nonpositive", FIX)
        result[role] = terms
    if operation == "heat_difference":
        owners = {row["role"]: row["specimen"] for row in rows}
        for arm in ("A", "B"):
            check(owners[arm + "_heat"] == owners[arm + "_mass"], "heat and mass specimens differ", FIX)
    return result


def product(left, right):
    """Combine like terms before bounding. Each input is affine."""
    out = {}
    for a, ca in left.items():
        for b, cb in right.items():
            key = tuple(sorted(a + b))
            out[key] = out.get(key, 0) + ca * cb
    return out


def bounds(poly):
    lo = hi = poly.get((), Fraction(0))
    for key, value in poly.items():
        if len(key) == 2 and key[0] == key[1]:
            lo += min(value, 0)
            hi += max(value, 0)
        elif key:
            lo -= abs(value)
            hi += abs(value)
    return lo, hi


def trace(poly):
    return {"*".join(k) or "1": str(v) for k, v in poly.items() if v}


def log_bound(x, upper):
    # Round the argument outwards. Decimal.ln is correctly rounded to nearest.
    with localcontext() as ctx:
        ctx.prec = 34
        ctx.rounding = ROUND_CEILING if upper else ROUND_FLOOR
        y = (Decimal(x.numerator) / Decimal(x.denominator)).ln()
        # An argument rounded out to exactly 1 already has an exact bound of 0.
        # Stepping past zero would introduce a spurious million-place exponent.
        return str(y if y.is_zero() else y.next_plus() if upper else y.next_minus())


def evaluate(panel):
    check(isinstance(panel, dict) and set(panel) == {"operation", "support", "rows"}
          and panel["support"] == "simultaneous_box", "need joint bounds, marginal errors are insufficient", FIX)
    operation, rows = panel["operation"], panel["rows"]
    terms = read_events(operation, rows)
    a, b, c, d = (terms[k] for k in UNITS[operation])
    # Heat is (a*d - b*c)/(b*d). Fugacity contrast is log((a*d)/(b*c)).
    left, right = product(a, d), product(b, c)
    logarithm = operation == "log_ratio"
    scale = left[()] / right[()] if logarithm else 1
    residual = {key: left.get(key, 0) - scale * right.get(key, 0) for key in left.keys() | right.keys()}
    denominator = [x * y for x, y in zip(bounds(b), bounds(c if logarithm else d), strict=True)]
    ratios = [x / y for x in bounds(residual) for y in denominator]
    lo, hi = min(ratios), max(ratios)
    if logarithm:
        # N/D = scale + (N - scale*D)/D. Intersect with a second positive enclosure.
        lo = max(scale + lo, bounds(a)[0] * bounds(d)[0] / denominator[1])
        hi = min(scale + hi, bounds(a)[1] * bounds(d)[1] / denominator[0])
        interval = [log_bound(lo, False), log_bound(hi, True)]
    else:
        interval = [str(lo), str(hi)]
    zero = int(logarithm)
    ordered = [dict(row, value=str(row["value"])) for row in sorted(rows, key=lambda row: row["role"])]
    return report(
        operation=operation, support=panel["support"], unit="1" if logarithm else "J/g",
        interval=interval, sign="positive" if lo > zero else "negative" if hi < zero else "unresolved",
        inputs_sha256=sha256(trial.encode({**panel, "rows": ordered})).hexdigest(),
        events={r["role"]: [r["event"], r["specimen"]] for r in ordered},
        affine_terms={k: trace(v) for k, v in terms.items()}, residual_terms=trace(residual),
        subtracted_factor=str(scale), denominator_bounds=list(map(str, denominator)),
        scope="conservative simultaneous enclosure under the specified affine errors",
    )


def unique(pairs):
    check(len(dict(pairs)) == len(pairs), "duplicate JSON key", FIX)
    return dict(pairs)


def main():
    raw = sys.stdin.buffer.read(32769)
    check(len(raw) <= 32768 and len(sys.argv) == 1, "expected one JSON panel on stdin, up to 32 KiB", FIX)
    try:
        return evaluate(json.loads(raw, object_pairs_hook=unique))
    except DomainError:
        raise
    except (ValueError, TypeError, RecursionError) as exc:
        raise DomainError("invalid observation panel", FIX) from exc


if __name__ == "__main__":
    trial.run(main)

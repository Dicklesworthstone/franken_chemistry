"""Score coded last-solid endpoints after reveal. This never confers validation or custody."""

import argparse
import json
import re
import sys
from decimal import Decimal
from fractions import Fraction as F
from hashlib import sha256
from hmac import compare_digest
from itertools import combinations
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from thermal_equilibrium import outward
from thermal_estimates import DomainError, check, report

FIX = "Reconcile every coded specimen and cycle with the independent codebook, assay, DSC and hot-stage records."
ROUTES = ("direct", "pooled")
POOLS = ("35", "50", "65")
FILLS = ("A", "B", *(f"{method}_{p}" for method in ROUTES for p in POOLS))
METHODS = ("dsc_end_C", "last_crystal_C")
SOURCES = ("assay", "calibration", "dsc", "microscopy", "phase")
INCOMPLETE = "unresolved"
MEETS = "meets"
FAIL = "misses"


def require(valid, reason):
    check(valid, reason, FIX)


def unique(items):
    result = {}
    for k, v in items:
        require(k not in result, "duplicate JSON key")
        result[k] = v
    return result


def parse(raw):
    def invalid(_):
        raise DomainError("nonfinite reading", FIX)

    try:
        return json.loads(raw, object_pairs_hook=unique, parse_float=Decimal, parse_constant=invalid)
    except (json.JSONDecodeError, UnicodeError) as exc:
        raise DomainError("invalid panel JSON", FIX) from exc


def fields(row, names):
    require(isinstance(row, dict) and set(row) == set(names), "incomplete or unexpected fields")


def code(x):
    require(
        isinstance(x, str) and re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9_.-]{0,79}", x), "invalid blinded code"
    )
    return x


def digest(x):
    require(isinstance(x, str) and re.fullmatch(r"[a-f0-9]{64}", x), "missing evidence digest")
    return x


def integer(x):
    return isinstance(x, int) and not isinstance(x, bool)


def expand(plan):
    fields(plan, ("protocol_sha256", "cycles", "preparations"))
    digest(plan["protocol_sha256"])
    n = plan["cycles"]
    blocks = plan["preparations"]
    require(
        integer(n) and n > 0 and isinstance(blocks, dict) and 0 < len(blocks) * n <= 10000,
        "empty or oversized panel",
    )
    mapping = {}
    for block, arms in blocks.items():
        code(block)
        fields(arms, FILLS)
        for fill, name in arms.items():
            require(code(name) not in mapping, "specimen assigned more than once")
            mapping[name] = (block, fill)
    return {(name, k): (block, k, fill) for name, (block, fill) in mapping.items() for k in range(1, n + 1)}


def temperature(row, key):
    values = row[key]
    require(isinstance(values, list) and len(values) == 2, "expected two simultaneous Celsius limits")
    for v in values:
        require(
            (integer(v) or (isinstance(v, Decimal) and v.is_finite() and abs(v.as_tuple().exponent) <= 100))
            and Decimal("-273.15") < v < 10000,
            "invalid Celsius endpoint",
        )
    a, b = map(F, values)
    require(a <= b, "reversed temperature limits")
    return a, b


def at35(pair):
    lo, hi = pair
    return "clear" if hi < 35 else "crystal" if lo > 35 else INCOMPLETE


def verdict(values):
    return FAIL if FAIL in values else INCOMPLETE if INCOMPLETE in values else MEETS


def gap(first, second, required):
    lo, hi = first[0] - second[1], first[1] - second[0]
    test = MEETS if lo >= required else FAIL if hi < required else INCOMPLETE
    return {"K": [outward(lo, True), outward(hi, False)], "test": test}


def reading(row, seen):
    fields(row, ("code", "cycle", "evidence", "phase", "at_35_C", "dsc_onset_C", *METHODS))
    fields(row["evidence"], SOURCES)
    for name, item in row["evidence"].items():
        fields(item, ("sha256", "locator"))
        ref = (digest(item["sha256"]), code(item["locator"]))
        if name in ("dsc", "microscopy"):
            require(ref not in seen, "reused thermal or microscopy trace")
            seen.add(ref)
    phase = row["phase"]
    observed = row["at_35_C"]
    require(
        phase in ("separate_crystals", "mixed_crystal", "two_liquids", INCOMPLETE), "unknown phase flag"
    )
    require(observed in ("clear", "crystal", INCOMPLETE), "unknown microscope result")
    onset = temperature(row, "dsc_onset_C")
    end = temperature(row, "dsc_end_C")
    hot = temperature(row, "last_crystal_C")
    require(onset[0] <= end[1], "DSC begins after completion")
    issues = []
    if phase != "separate_crystals":
        issues.append("phase_" + phase)
    if max(end[0], hot[0]) > min(end[1], hot[1]):
        issues.append("disjoint_completion_intervals")
    interpretations = (at35(end), at35(hot), observed)
    if INCOMPLETE in interpretations:
        issues.append("indeterminate_state")
    if len(set(interpretations) - {INCOMPLETE}) > 1:
        issues.append("inconsistent_state")
    return {
        "dsc_end_C": end,
        "last_crystal_C": hot,
        "phase": phase,
        "observed": observed,
        "issues": issues,
        "onset_C": [outward(onset[0], True), outward(onset[1], False)],
    }


def compare(rows, route, method):
    a, b = rows["A"][method], rows["B"][method]
    p, e, m = (rows[f"{route}_{x}"][method] for x in POOLS)
    gaps = {"equal_minus_pool": gap(e, p, 3), "B_minus_pool": gap(b, p, 5), "A_minus_B": gap(a, b, 5)}
    states = {}
    for arm in ("A", "B", *(f"{route}_{x}" for x in POOLS)):
        required = "clear" if arm == f"{route}_35" else "crystal"
        measurements = (at35(rows[arm][method]), rows[arm]["observed"])
        states[arm] = verdict(
            [INCOMPLETE if x == INCOMPLETE else MEETS if x == required else FAIL for x in measurements]
        )
    main = [
        *(g["test"] for g in gaps.values()),
        *(value for k, value in states.items() if k != f"{route}_65"),
    ]
    return {
        "gaps": gaps,
        "state_tests": states,
        "primary": verdict(main),
        "mirror": verdict([states[f"{route}_{x}"] for x in ("35", "65")]),
        "mirror_minus_pool": gap(m, p, 0)["K"],
    }


def run_block(rows):
    issues = {k: v["issues"] for k, v in rows.items() if v["issues"]}
    tests = {route: {key: compare(rows, route, key) for key in METHODS} for route in ROUTES}
    scores = [v for arm in tests.values() for v in arm.values()]
    paths = {}
    for method in METHODS:
        paths[method] = {
            p: gap(rows["pooled_" + p][method], rows["direct_" + p][method], 0)["K"] for p in POOLS
        }
    return {
        "routes": tests,
        "pooled_minus_direct_K": paths,
        "issues": issues,
        "primary": verdict([s["primary"] for s in scores]),
        "mirror": verdict([s["mirror"] for s in scores]),
        "specimens": {
            k: {
                "onset_C": v["onset_C"],
                "at_35_C": v["observed"],
                "phase": v["phase"],
                **{m: [outward(v[m][0], True), outward(v[m][1], False)] for m in METHODS},
            }
            for k, v in rows.items()
        },
    }


def reversals(data):
    """Find opposing strict orders even when each individual route meets the target gaps."""
    order = {}
    for (block, cycle), rows in sorted(data.items()):
        for route in ROUTES:
            for method in METHODS:
                arms = {
                    k: rows[k if k in ("A", "B") else route + "_" + k][method] for k in ("A", "B", *POOLS)
                }
                for left, right in combinations(arms, 2):
                    a, b = arms[left], arms[right]
                    if a[1] < b[0] or b[1] < a[0]:
                        earlier = left if a[1] < b[0] else right
                        order.setdefault(left + "/" + right, {}).setdefault(
                            earlier, [block, cycle, route, method]
                        )
    return {pair: values for pair, values in order.items() if len(values) > 1}


def score(plan_raw, observed_raw, plan_digest, observed_digest):
    require(
        compare_digest(sha256(plan_raw).hexdigest(), digest(plan_digest))
        and compare_digest(sha256(observed_raw).hexdigest(), digest(observed_digest)),
        "different plan or observations",
    )
    plan = parse(plan_raw)
    expected = expand(plan)
    observed = parse(observed_raw)
    fields(observed, ("plan_sha256", "rows"))
    require(
        compare_digest(digest(observed["plan_sha256"]), plan_digest) and isinstance(observed["rows"], list),
        "wrong codebook",
    )
    total = len(expected)
    seen = set()
    data = {}
    for row in observed["rows"]:
        require(isinstance(row, dict) and integer(row.get("cycle")), "invalid cycle")
        pair = (code(row.get("code")), row["cycle"])
        require(pair in expected, "unexpected or duplicate specimen cycle")
        block, k, fill = expected.pop(pair)
        data.setdefault((block, k), {})[fill] = reading(row, seen)
    require(not expected, "missing specimen cycles")
    scores = [{"preparation": b, "cycle": k, **run_block(rows)} for (b, k), rows in sorted(data.items())]
    primary = verdict([item["primary"] for item in scores])
    mirror = verdict([item["mirror"] for item in scores])
    changed = reversals(data)
    stop = bool(changed) or any(item["issues"] for item in scores) or primary != MEETS or mirror != MEETS
    return report(
        plan_sha256=plan_digest,
        observations_sha256=observed_digest,
        specimen_cycles=total,
        method_readouts=2 * total,
        blocks=scores,
        order_reversals=changed,
        primary=primary,
        mirror=mirror,
        stop=stop,
        basis="Conditional endpoint arithmetic only. Digests bind input bytes. "
        "Custody, calibration, source content, preparation, optical performance and durability "
        "remain outside this calculation.",
        next_experiment=FIX
        if stop
        else "Independently audit preparation, phases and traces before testing optical response.",
    )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("plan", type=Path)
    parser.add_argument("observations", type=Path)
    parser.add_argument("--plan-sha256", required=True)
    parser.add_argument("--observations-sha256", required=True)
    args = parser.parse_args()
    try:
        result = score(
            args.plan.read_bytes(),
            args.observations.read_bytes(),
            args.plan_sha256,
            args.observations_sha256,
        )
        print(json.dumps(result, allow_nan=False, sort_keys=True, indent=2))
        return 0
    except DomainError as exc:
        print(json.dumps(exc.detail), file=sys.stderr)
    except (ArithmeticError, OSError, RecursionError, ValueError):
        print(json.dumps(DomainError("unreadable coded panel", FIX).detail), file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main())

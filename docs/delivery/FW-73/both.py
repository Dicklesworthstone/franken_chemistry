"""Which melting temperatures clear both contact and recharge on the FW-77 chart?

    both.py 26 27.5 --pair 113.4 4 --threshold 0.9
    both.py 26 27.5 --pair 113.4 2 --pair 113.4 4 --threshold 0.9 --json

The tests use the same hypothetical material in separate initial states.
For a sequence of contacts with an intervening rest, see repeat.py.
"""
import json
import runpy
import sys
import tomllib
from fractions import Fraction as F
from itertools import combinations, pairwise
from pathlib import Path

HERE = Path(__file__).resolve().parent
chart = runpy.run_path(str(HERE / "decision.py"))
YES, NO, MAYBE = "Satisfied", "Violated", "Indeterminate"
NEXT = ("Measure the melting interval, fusion heat and freezing shift on one prepared lot. "
        "Measure heat uptake and overnight recovery at the specified thickness and compression.")


def parse(argv):
    p = chart["Parser"](description=__doc__, allow_abbrev=False)
    number = chart["number"]
    p.add_argument("low", type=number, help="lowest melting midpoint in °C")
    p.add_argument("high", type=number, help="highest melting midpoint in °C, inclusive")
    p.add_argument("--pair", action="append", type=number, nargs=2, metavar=("J/g", "K"), required=True,
                   help="core fusion heat and supercooling, repeat for up to eight alternatives")
    p.add_argument("--threshold", choices=("0.8", "0.9", "0.95"), required=True,
                   help="illustrative fraction of full latent heat to recover in eight hours")
    p.add_argument("--seconds", choices=("60", "1800", "28800"), default="1800",
                   help="contact duration, default 1800")
    p.add_argument("--reference-errors", nargs=2, type=number, metavar=("K", "J/g"), default=(F(0), F(0)),
                   help="independent melting and fusion heat half-widths for the contact reference")
    p.add_argument("--measure", type=number, nargs=4, metavar=("MELT_K", "FREEZE_K", "HEAT_J/G", "BIAS_K"),
                   help="find the fewest readings needed. Give three absolute errors and one common temperature offset bound")
    p.add_argument("--read", nargs=3, metavar=("MELT_C", "FREEZE_C", "HEAT_J/G"),
                   type=lambda x: None if x == "-" else number(x),
                   help="with --measure, enter available readings. Use - for an unread channel")
    p.add_argument("--json", action="store_true", help="exact rational endpoints and marginal envelopes")
    flags = [arg.partition("=")[0] for arg in argv if arg.startswith("--") and arg != "--pair"]
    if len(flags) != len(set(flags)):
        raise ValueError("only --pair may be repeated")
    args = p.parse_args(argv)
    if args.low > args.high or min(args.reference_errors) < 0:
        raise ValueError("use low <= high and nonnegative reference errors")
    if len(args.pair) > 8 or len(set(map(tuple, args.pair))) != len(args.pair):
        raise ValueError("give at most eight distinct pairs")
    if args.measure and min(args.measure) < 0:
        raise ValueError("use nonnegative measurement errors and offset bound")
    if args.read and (not args.measure or all(x is None for x in args.read)):
        raise ValueError("give --measure and at least one reading with --read")
    return args


def roots(knots, margin):
    """At fixed fusion heat each edge of a margin is affine between adjacent knots."""
    samples = {t: margin(t) for t in knots}
    cuts = set(knots)
    for a, b in pairwise(knots):
        for u, v in zip(samples[a], samples[b]):
            if u * v < 0:
                cuts.add(a + (b - a) * u / (u - v))
    return cuts, [min(m[0] for m in samples.values()), max(m[1] for m in samples.values())]


def verdict(margin):
    lo, hi = margin
    return YES if lo > 0 else NO if hi < 0 else MAYBE


def both(a, b):
    if NO in (a, b):
        return NO
    return YES if a == b == YES else MAYBE


def consensus(values):
    labels = set(values)
    if not labels:
        raise ValueError("empty material support")
    return labels.pop() if len(labels) == 1 else MAYBE


def regions(cuts, classify):
    """Classify each singleton and open segment, coalescing adjacent equal labels.

    This handles a tangency at one knot and a threshold shared by a whole plateau.
    No rounded display value participates in the sign or endpoint tests.
    """
    out = []

    def add(lo, hi, closed):
        label = classify((lo + hi) / 2)
        if out and out[-1]["verdict"] == label:
            out[-1].update(high_C=hi, include_high=closed)
        else:
            out.append({"low_C": lo, "high_C": hi, "include_low": closed, "include_high": closed,
                        "verdict": label})

    ordered = sorted(cuts)
    for a, b in pairwise(ordered):
        add(a, a, True)
        add(a, b, False)
    add(ordered[-1], ordered[-1], True)
    return out


CHANNELS = ("melting_C", "freezing_C", "fusion_J_g")


def compatible(case, errors, readings):
    """Intersect readings at z = true melting midpoint + the one thermometer offset."""
    em, ef, eh, bias = errors
    m, f, h = readings
    heat, shift = case["core_fusion_J_g"], case["supercooling_K"]
    if h is not None and abs(h - heat) > eh:
        return None
    rows = case["together"]
    a, b = rows[0]["low_C"], rows[-1]["high_C"]
    lo, hi = a - bias, b + bias
    for value, delta, err in ((m, 0, em), (f, shift, ef)):
        if value is not None:
            lo = max(lo, value + delta - err)
            hi = min(hi, value + delta + err)
    if lo > hi:
        return None

    # Project z back onto the material. Preserve isolated ties and open endpoints.
    left, right = max(a, lo - bias), min(b, hi + bias)
    kept = []
    for row in rows:
        x, y = row["low_C"], row["high_C"]
        u, v = max(left, x), min(right, y)
        inc_u, inc_v = u > x or row["include_low"], v < y or row["include_high"]
        if u < v or (u == v and inc_u and inc_v):
            kept.append(dict(row, low_C=u, high_C=v, include_low=inc_u, include_high=inc_v))
    return {"core_fusion_J_g": heat, "supercooling_K": shift,
            "melting_plus_offset_C": [lo, hi], "together": kept,
            "verdict": consensus(r["verdict"] for r in kept)}


def explanation(case, z, t=None):
    if t is None:
        rows = case["together"]
        t = max(rows[0]["low_C"], min(z, rows[-1]["high_C"]))
    return {"melting_C": t, "offset_K": z - t, "core_fusion_J_g": case["core_fusion_J_g"],
            "supercooling_K": case["supercooling_K"], "verdict": case["verdict"]}


def collision(a, b, errors, selected):
    """Two opposite answers can give identical readings iff their z difference fits all constraints."""
    em, ef, eh, _ = errors
    if 2 in selected and abs(a["core_fusion_J_g"] - b["core_fusion_J_g"]) > 2 * eh:
        return None
    ai, aj = a["melting_plus_offset_C"]
    bi, bj = b["melting_plus_offset_C"]
    lo, hi = ai - bj, aj - bi
    if 0 in selected:
        lo, hi = max(lo, -2 * em), min(hi, 2 * em)
    if 1 in selected:
        shift = a["supercooling_K"] - b["supercooling_K"]
        lo, hi = max(lo, shift - 2 * ef), min(hi, shift + 2 * ef)
    if lo > hi:
        return None
    difference = (lo + hi) / 2
    za = max(ai, bi + difference)
    return [explanation(a, za), explanation(b, za - difference)]


def measurement_plan(cases, errors, readings):
    support = [row for case in cases if (row := compatible(case, errors, readings))]
    if not support:
        raise ValueError("no stated material and shared offset explain all readings. "
                         "Check lot identity, midpoint definitions, errors and calibration")
    # On a connected interval of true midpoints, opposite strict verdicts must
    # cross an indeterminate state. Even perfect readings cannot resolve that state.
    unresolved = None
    for case in support:
        if case["verdict"] == MAYBE:
            region = next(row for row in case["together"] if row["verdict"] == MAYBE)
            t = (region["low_C"] + region["high_C"]) / 2
            lo, hi = case["melting_plus_offset_C"]
            unresolved = [explanation(case, max(lo, min(hi, t)), t)]
            break
    conflicts = [(a, b) for a, b in combinations(support, 2) if a["verdict"] != b["verdict"]]

    def trial(selected):
        states = unresolved
        if not states:
            for a, b in conflicts:
                states = collision(a, b, errors, selected)
                if states:
                    break
        result = {"additional": [CHANNELS[i] for i in selected], "decides": states is None}
        if states:
            # Use the midpoint between predictions on new channels. Existing
            # readings stay fixed, even when they lie right on an error limit.
            predictions = []
            for state in states:
                z = state["melting_C"] + state["offset_K"]
                predictions.append((z, z - state["supercooling_K"], state["core_fusion_J_g"]))
            shared = list(readings)
            for i in selected:
                shared[i] = sum(p[i] for p in predictions) / len(states)
            result.update(explanations=states, possible_readings=dict(zip(CHANNELS, shared)))
        return result

    remaining = [i for i, value in enumerate(readings) if value is None]
    trials = [trial(s) for k in range(len(remaining) + 1) for s in combinations(remaining, k)]
    size = next((len(r["additional"]) for r in trials if r["decides"]), None)
    return {
        "errors": dict(zip(("melting_K", "freezing_K", "fusion_J_g", "common_offset_K"), errors)),
        "readings": dict(zip(CHANNELS, readings)), "survivors": support,
        "minimum_additional": size,
        "choices": [r["additional"] for r in trials if r["decides"] and len(r["additional"]) == size],
        "trials": trials,
        "scope": ("One lot. Melting and freezing midpoints share one bounded additive offset. "
                  "Other errors vary independently within inclusive limits. The core heat is a separate reading. "
                  "A set decides if every compatible reading leaves one strict chart verdict. "
                  "Count readings only. No cost, probability, instrument specification or product approval."),
    }


def solve(args):
    doc = json.loads(chart["checked"](chart["TABLE"], chart["TABLE_SHA256"]), parse_float=F)
    s = tomllib.loads(chart["checked"](HERE / "scenario.toml", chart["SCENARIO"]), parse_float=F)
    axes, heat, rest = doc["grid"], doc["contact"][args.seconds], doc["recharge"]
    grid, split = chart["Grid"], chart["split"]
    h = axes["fusion_heat_J_g"]
    contact = grid(axes["melting_point_C"], h, heat["heat_kJ_m2_by_melting_point_and_fusion_heat"],
                   heat["allowance"])
    recharge = grid(axes["recharge_melting_point_C"], h, rest["fraction"], rest["allowance"])
    ref = s["reference_candidate"]
    rt, rh = ref["melting_point_C"]["value"], ref["fusion_heat_J_g"]["value"]
    ref_lo, ref_hi = contact.bounds(rt, rh, *args.reference_errors)
    low, high = args.low, args.high
    if high > s["contact"]["temperature_C"]["value"] - s["foam"]["melting_width_K"]["value"] / 2:
        raise ValueError("recharge requires a fully liquid start at 34 °C throughout the interval")
    contact_knots = split(contact.t, low, high)
    target = F(args.threshold)

    def intervals(fusion, shift):
        if not 0 <= shift <= s["grid"]["supercooling_K"][-1]:
            raise ValueError("supercooling must be between 0 and 8 K")
        split(h, fusion, fusion)
        freezing = split(recharge.t, low - shift, high - shift)
        rest_knots = [t + shift for t in freezing]

        def advantage(t):
            q = contact.at(t, fusion)
            # bounds() already widened the reference. Widen the rival just once.
            return q - contact.allowance - ref_hi, q + contact.allowance - ref_lo

        def recovery(t):
            d = recharge.at(t - shift, fusion) - target
            return d - recharge.allowance, d + recharge.allowance

        a, contact_margin = roots(contact_knots, advantage)
        b, rest_margin = roots(rest_knots, recovery)

        def joint(t):
            return both(verdict(advantage(t)), verdict(recovery(t)))

        report = {
            "core_fusion_J_g": fusion, "supercooling_K": shift,
            "contact_difference_kJ_m2": contact_margin, "recharge_minus_threshold": rest_margin,
            "contact": regions(a, lambda t: verdict(advantage(t))),
            "recharge": regions(b, lambda t: verdict(recovery(t))),
            "together": regions(a | b, joint),
        }
        return report, joint

    # Combine only the supplied alternatives. Failure everywhere needs a failure
    # in every pair, possibly on a different test in each pair.
    cases, classify = zip(*(intervals(*pair) for pair in args.pair))
    cuts = {t for case in cases for r in case["together"] for t in (r["low_C"], r["high_C"])}
    combined = regions(cuts, lambda t: consensus(f(t) for f in classify))
    result = {
        "colour": "Estimated", "admitted": False, "grants": [],
        "grid_sha256": chart["TABLE_SHA256"], "scenario_sha256": chart["SCENARIO"],
        "melting_C": [low, high], "contact_seconds": int(args.seconds),
        "reference": {"melting_C": rt, "fusion_J_g": rh, "independent_errors_K_J_g": args.reference_errors},
        "illustrative_recharge_threshold": target,
        "numerical_allowances": {"per_contact_surface_kJ_m2": contact.allowance, "recharge_fraction": recharge.allowance},
        "cases": list(cases), "across_pairs": combined,
        "conditional_verdict": consensus(r["verdict"] for r in combined),
        "product_verdict": MAYBE, "product_threshold": "ThresholdUnset (OPEN-OWN-11)",
        "protocol": ("Separate trials on the same assumed 25 mm layer. Contact at 34 °C starts from 22 °C. "
                     "Eight hours at 22 °C start from a fully melted layer at 34 °C. No repeat-use prediction."),
        "scope": ("The chart uses previously seen examples and observed numerical allowances. "
                  "The decision includes the full numerical allowance even at 0% and 100% capacity. "
                  "Physical model error remains unknown. Each listed pair spans the entire melting interval. "
                  "Both margins must be positive. A negative upper limit on either rules out that pair. "
                  "A tie without a clear failure leaves the answer open. All pairs must agree for a decision."),
        "next_measurement": NEXT,
    }
    if args.measure:
        plan = measurement_plan(cases, args.measure, args.read or [None] * 3)
        result["measurement"] = plan
        result["prior_verdict"] = result["conditional_verdict"]
        result["conditional_verdict"] = consensus(case["verdict"] for case in plan["survivors"])
        result["scope"] += (" The cases and across_pairs describe the inputs before conditioning. "
                            "The conditional verdict uses only the surviving states and readings.")
        result["next_measurement"] = ("For a physical comparison measure heat uptake and overnight recovery directly "
                                      "on one prepared lot at the specified thickness and compression.")
    return result


def display(report):
    def ranges(rows):
        points = {x for r in rows for x in (r["low_C"], r["high_C"])}
        text = {x: f"{float(x):.9g}" for x in points}
        if len(set(text.values())) < len(points):
            text = {x: str(x) for x in points}
        for r in rows:
            a, b = text[r["low_C"]], text[r["high_C"]]
            left, right = "[" if r["include_low"] else "(", "]" if r["include_high"] else ")"
            span = f"{left}{a}, {b}{right}" if a != b else f"{{{a}}}"
            print(f"  {span}  {r['verdict']}")

    ref = report["reference"]
    print("Estimated · melting midpoint in °C. Brackets include an endpoint. Parentheses exclude it.",
          "Displayed boundaries are approximate. Use --json for the chart ratios.", report["protocol"], sep="\n")
    print(f"Contact for {report['contact_seconds']} s against {float(ref['melting_C']):g} °C, "
          f"{float(ref['fusion_J_g']):g} J/g. Recovery target {float(report['illustrative_recharge_threshold']):.0%}.")
    print("Reference half-widths in K and J/g", *map(str, ref["independent_errors_K_J_g"]))
    print("Contact asks whether the rival absorbs more heat. Recovery asks whether it exceeds the target.")
    if "measurement" in report:
        plan = report["measurement"]
        names = dict(zip(CHANNELS, ("melting midpoint", "freezing midpoint", "fusion heat")))
        units = dict(zip(CHANNELS, ("°C", "°C", "J/g")))

        def readings(row):
            return ", ".join(f"{names[k]} {float(v):.12g} {units[k]}" for k, v in row.items() if v is not None)

        print("\nBefore readings ·", report["prior_verdict"])
        print("Absolute errors in K, K and J/g, then shared offset bound in K ·",
              *(f"{float(x):g}" for x in plan["errors"].values()))
        print("Given readings ·", readings(plan["readings"]) or "none")
        for case in plan["survivors"]:
            print(f"Core {float(case['core_fusion_J_g']):.12g} J/g · shift {float(case['supercooling_K']):.12g} K")
            ranges(case["together"])
        print("Remaining comparison ·", report["conditional_verdict"])
        if plan["minimum_additional"] == 0:
            print("No more readings needed for this comparison.")
        elif plan["minimum_additional"] is None:
            last = plan["trials"][-1]
            print("Even all readings can leave the choice open. One possible record ·", readings(last["possible_readings"]))
            for state in last["explanations"]:
                print(f"  {state['verdict']} · melt {float(state['melting_C']):.9g} °C, "
                      f"shift {float(state['supercooling_K']):.9g} K, heat {float(state['core_fusion_J_g']):.9g} J/g, "
                      f"offset {float(state['offset_K']):+.9g} K")
            print("The chart itself leaves this state unresolved." if len(last["explanations"]) == 1 else
                  "These alternatives can give the same readings. Check calibration and reading precision.")
        else:
            print("Fewest additional readings ·", plan["minimum_additional"])
            for choice in plan["choices"]:
                print("  " + " + ".join(names[k] for k in choice))
        print(plan["scope"], "Product threshold unset. No admission or grants.", report["next_measurement"], sep="\n")
        return
    for case in report["cases"]:
        print(f"\nCore {float(case['core_fusion_J_g']):.12g} J/g · shift {float(case['supercooling_K']):.12g} K")
        for key, name, field, unit in (
            ("contact", "Contact", "contact_difference_kJ_m2", "kJ/m²"),
            ("recharge", "Recovery", "recharge_minus_threshold", "of full capacity"),
        ):
            lo, hi = case[field]
            if key == "recharge":
                target = report["illustrative_recharge_threshold"]
                if lo < -target or hi > 1 - target:
                    print("Recovery margin shown within 0–100% capacity. Full numerical margin in --json.")
                lo, hi = max(lo, -target), min(hi, 1 - target)
            print(f"{name} · margin over the range {float(lo):+.6g} to {float(hi):+.6g} {unit}")
            ranges(case[key])
        print("Both")
        ranges(case["together"])
    if len(report["cases"]) > 1:
        print("\nAcross the stated pairs")
        ranges(report["across_pairs"])
    print("\nAcross the full request ·", report["conditional_verdict"])
    print(report["scope"], "Product threshold unset. No admission or grants.", NEXT, sep="\n")


def main(argv):
    try:
        args = parse(argv)
        result = solve(args)
    except (ValueError, OSError) as error:
        print(json.dumps({"refusal": "FCHEM-RUNG-OUT-OF-DOMAIN", "reason": str(error),
                          "admitted": False, "grants": [], "next_measurement": NEXT}, ensure_ascii=False))
        return 2
    if args.json:
        print(json.dumps(result, ensure_ascii=False, indent=2, default=str))
    else:
        display(result)
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))

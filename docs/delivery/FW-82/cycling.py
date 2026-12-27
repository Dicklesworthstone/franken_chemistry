"""Compare paired thermal and mechanical cycle records using fchem durability retention.

All scans of a given program refer to the same initial melting event. Which
differences can be removed by choosing a single reference in each program?
"""
import argparse
from fractions import Fraction as F
from io import StringIO
from pathlib import Path
import json
import runpy
import subprocess
import sys

HERE = Path(__file__).resolve().parent
bridge = runpy.run_path(str(HERE / "dry_reference.py"))
recharged = runpy.run_path(str(HERE / "recharged.py"))
dma = runpy.run_path(str(HERE / "dma.py"))
crossings = runpy.run_path(str(HERE / "recovery_pair.py"))["crossings"]
Refused, require = dma["Refused"], dma["require"]
b3_bytes = runpy.run_path(str(HERE.parent / "records" / "verify_index.py"))["b3_bytes"]
BRIDGE = bridge["BRIDGE"]
POOLED = "FCHEM-ID-POOLED-METHOD"
CHECK = "Check the staged binary and run fchem durability retention on each original TOML file."
MATCH = ("Use two separate coupons of the same material with matched scans and visits. "
         "State why the programs are comparable. Do not fill in missing measurements.")
INPUT = "Supply one thermal and one mechanical TOML record plus --matched-by TEXT. See CYCLING.md."


def interval(values):
    return list(map(str, values))


def closest(thermal, mechanical):
    """Minimize the largest absolute retention difference using one reference per series.

    For reference areas a, b, set r = b/a. The smallest possible absolute
    difference at a visit is the distance between r times the thermal
    interval and the mechanical interval, divided by b. Minimize all these
    distances simultaneously at fixed r by taking the largest feasible b.
    """
    (a0, a1), (b0, b1) = thermal[0], mechanical[0]
    left, right = b0/a1, b1/a0
    lines = [(F(0), F(0))]
    for (x0, x1), (y0, y1) in zip(thermal[1:], mechanical[1:], strict=True):
        lines.extend(((-x1, y0), (x0, -y1)))
    # Between changes of the active line or the upper bound on b, the
    # ratio is linear-fractional with positive denominator, hence monotone.
    knots = {left, right, b1/a1}
    knots.update(r for r, _ in crossings(lines) if left <= r <= right)

    def best(r):
        b = min(b1, r*a1)
        gap = max(m*r + c for m, c in lines)/b
        return gap, b/r, b

    return min(map(best, knots))


def compare(thermal, mechanical):
    """Inputs are nonnegative interval heats in mJ, with cycle zero first."""
    require(len(thermal) == len(mechanical) and 2 <= len(thermal) <= 64
            and all(0 <= lo <= hi for series in (thermal, mechanical) for lo, hi in series)
            and min(thermal[0][0], mechanical[0][0]) > 0,
            "Require ordered heat intervals and strictly positive initial heats", BRIDGE, CHECK)
    gap, a, b = closest(thermal, mechanical)
    observed = []
    for x, y in zip(thermal[1:], mechanical[1:], strict=True):
        # Fix the two references once. Use equal retentions when possible,
        # otherwise take the nearest pair of endpoints. Later visits are free.
        u = min(x[1], max(x[0], y[0]*a/b))
        v = min(y[1], max(y[0], u*b/a))
        delta = v/b - u/a
        lo = y[0]/mechanical[0][1] - x[1]/thermal[0][0]
        hi = y[1]/mechanical[0][0] - x[0]/thermal[0][1]
        observed.append(dict(mechanical_minus_thermal_pp=interval((100*lo, 100*hi)),
                             example=dict(thermal_mJ=str(u), mechanical_mJ=str(v),
                                          thermal_percent=str(100*u/a), mechanical_percent=str(100*v/b),
                                          difference_pp=str(100*delta), at_maximum=abs(delta) == gap)))
    return dict(observations=observed, can_agree_at_every_visit=gap == 0,
                minimum_max_abs_difference_pp=str(100*gap),
                example=dict(initial_thermal_mJ=str(a), initial_mechanical_mJ=str(b)))


def heat_series(payload):
    """Cancel a common gain exactly. Never divide by the surviving mass."""
    shared = payload["gain_mode"] == "shared"
    axis = "full_indicated_mJ" if shared else "total_mJ"
    cycles = payload["cycles"]
    require(payload["gain_mode"] in ("shared", "per_scan") and 2 <= len(cycles) <= 64,
            "Missing calibration rule or scans", BRIDGE, CHECK)
    numbers = [row["cycle_index"] for row in cycles]
    require(all(type(n) is int and n >= 0 for n in numbers)
            and numbers == sorted(set(numbers)) and numbers[0] == 0
            and len({row["scan_id"] for row in cycles}) == len(cycles),
            "Expected distinct scan IDs and cycles in order starting at zero", BRIDGE, CHECK)
    series = []
    for row in cycles:
        if shared:
            require(all(row[key] == cycles[0][key] for key in ("gain_source", "correction_gain")),
                    "A shared gain changed between visits", BRIDGE, CHECK)
        indicated = bridge["endpoints"](row["full_indicated_mJ"])
        gain = bridge["endpoints"](row["correction_gain"])
        total = bridge["endpoints"](row["total_mJ"])
        require(indicated[0] >= 0 and gain[0] > 0
                and total == tuple(x*y for x, y in zip(indicated, gain, strict=True)),
                "Inconsistent gain or energy", BRIDGE, CHECK)
        lo, hi = indicated if shared else total
        require(lo >= 0 and (series or lo > 0), "The reference must remain strictly positive", BRIDGE, CHECK)
        bounds = (lo/series[0][1], hi/series[0][0]) if series else (F(1), F(1))
        require(bridge["endpoints"](row["retention"]) == bounds
                and bridge["endpoints"](row["retention_percent"]) == tuple(100*q for q in bounds),
                "Native retention differs from the paired heat calculation", BRIDGE, CHECK)
        series.append((lo, hi))
    return series, axis



def paired(thermal, mechanical, matched_by):
    """Condition on an explicit pairing. Equal counts say nothing about equal stress."""
    for kind, arm in (("thermal", thermal), ("mechanical", mechanical)):
        require(arm["schema"] == "fchem.pcm-retention.v1" and arm["property"] == "pcm_latent_retention"
                and arm["sample"] == "whole-composite" and arm["mass_basis"] == "original"
                and arm["origin"] in ("instrument", "synthetic")
                and arm["admitted"] is False and arm["grants"] == []
                and arm["source_documents_verified"] is False and arm["product_verdict"] == "Indeterminate"
                and all(bridge["named"](arm[k]) for k in
                        ("specimen", "capsule_state", "cycle_descriptor", "baseline_method", "mass_source"))
                and bridge["endpoints"](arm["original_mass_mg"])[0] > 0
                and F(arm["scan_rate_K_min"]) > 0, "Expected a native whole-coupon estimate", BRIDGE, CHECK)
        require(arm["cycle_kind"] == kind, "Expected the " + kind + " program here", POOLED, MATCH)
    require(bridge["named"](matched_by) and thermal["specimen"] != mechanical["specimen"],
            "Give the pairing rationale and two distinct specimens", POOLED, MATCH)
    for key in ("origin", "capsule_state", "baseline_method", "scan_rate_K_min", "window_K"):
        require(thermal[key] == mechanical[key], "Mismatched " + key, POOLED, MATCH)
    a, ax = heat_series(thermal)
    b, bx = heat_series(mechanical)
    visits = [s["cycle_index"] for s in thermal["cycles"]]
    require(visits == [s["cycle_index"] for s in mechanical["cycles"]],
            "Different checkpoints. All visits must be paired.", POOLED, MATCH)
    result = compare(a, b)
    for i, row in enumerate(result["observations"], start=1):
        row.update(cycle_index=visits[i], thermal_scan=thermal["cycles"][i]["scan_id"],
                   mechanical_scan=mechanical["cycles"][i]["scan_id"])
    return dict(schema="fchem.paired-cycling.v1", claim_class="Estimated", admitted=False, grants=[],
                writes_to_chemdb=False, source_documents_verified=False, product_verdict="Indeterminate",
                origin=thermal["origin"], matched_by=matched_by,
                programs={"thermal": thermal, "mechanical": mechanical},
                heat_axis={"thermal": ax, "mechanical": bx},
                scope=("Each coupon keeps one initial scan. Other errors vary freely within their bounds "
                       "after shared gains cancel. An example is a feasible choice, not a fitted trajectory. "
                       "Equal cycle counts do not imply equal stress. No inference of cause or service life."),
                next_actions=["Repeat the initial and limiting scans on matched coupons under recorded programs.",
                              "Measure contact heat after the same recharge at each visit."],
                **result)


def check_input(payload, raw):
    require(payload["input_blake3"] == b3_bytes(raw),
            "The native scan digest differs from the supplied bytes", BRIDGE, CHECK)


def read_series(program, path, kind):
    raw = bridge["source"](dma, path, kind + " scan record", CHECK)
    command = ["durability", "retention"]
    doc = bridge["native"](dma, program, [*command, "-", "--format", "json"], raw, CHECK)
    bridge["envelope"](dma, doc, command, CHECK)
    check_input(doc["payload"], raw)
    return doc["payload"], doc["inputs_blake3"]


def read_contact(path, programs):
    check = recharged["CHECK"]
    try:
        raw = bridge["source"](dma, path, "recharged contact JSON", check)
        doc = dma["LP"]["document"](StringIO(raw.decode("utf8")))
        series = {kind: heat_series(arm)[0] for kind, arm in programs.items()}
        analysis = recharged["read"](doc, programs, series, bridge["named"], crossings)
        return dict(analysis, input_blake3=b3_bytes(raw))
    except Refused:
        raise
    except recharged["Invalid"] as exc:
        raise Refused(str(exc), exc.code, exc.action) from exc
    except (ValueError, RecursionError) as exc:
        raise Refused("Cannot read the contact record: " + str(exc), recharged["SCHEMA"], check) from exc
    except (OSError, subprocess.SubprocessError, ArithmeticError) as exc:
        raise Refused("Cannot calculate contact heat: " + str(exc), BRIDGE, check) from exc


def evaluate(thermal, mechanical, matched_by, program, contact=None):
    require(bridge["named"](matched_by), "State why the programs are comparable", POOLED, MATCH)
    require(len({thermal, mechanical, contact}) == 3,
            "Supply distinct records and use stdin at most once", POOLED, MATCH)
    try:
        a, first = read_series(program, thermal, "thermal")
        b, second = read_series(program, mechanical, "mechanical")
        result = dict(paired(a, b, matched_by), inputs_blake3=dict(thermal=first, mechanical=second))
        if contact is not None:
            result["contact"] = read_contact(contact, result["programs"])
            result["next_actions"][-1] = ("Check the shared zero against a blank and repeat the signed contacts "
                                          "with independently calibrated instruments.")
        return result
    except Refused:
        raise
    except (OSError, subprocess.SubprocessError, ArithmeticError, KeyError, TypeError, IndexError,
            RecursionError, ValueError, AttributeError) as exc:
        raise Refused("Cannot read both native scan results: " + str(exc), BRIDGE, CHECK) from exc


def bound(value, lower):
    # Round outwards including negative values between -1 and 0.
    x = F(value)
    return "-" + dma["label"](str(-x), not lower) if x < 0 else dma["label"](value, lower)


def span(bounds):
    lo, hi = bounds
    return f"[{bound(lo, True)}, {bound(hi, False)}]"


def summary(result):
    lines = [f"{result['origin']} | Estimated, unadmitted | Whole composite, original mass",
             "Matched by " + result["matched_by"]]
    for kind, p in result["programs"].items():
        lines.extend([f"{kind} {p['specimen']} | {p['cycle_descriptor']}",
                      f"  {p['input_blake3']} | {p['gain_mode']} gain | {result['heat_axis'][kind]}"])
    lines.append("cycles | thermal % | mechanical % | mechanical minus thermal (percentage points) | example")
    def retention(kind, i):
        row = result["programs"][kind]["cycles"][i]
        return span(bridge["endpoints"](row["retention_percent"]))
    for i, row in enumerate(result["observations"], start=1):
        lines.append(f"{row['cycle_index']} | {retention('thermal', i)} | {retention('mechanical', i)} | "
                     f"{span(row['mechanical_minus_thermal_pp'])} | {row['example']['difference_pp']}")
    gap = result["minimum_max_abs_difference_pp"]
    example = result["example"]
    lines.extend([f"Smallest possible worst difference: {gap} percentage points",
                  f"Example initial mJ: thermal {example['initial_thermal_mJ']}, "
                  f"mechanical {example['initial_mechanical_mJ']}",
                  "Agreement at every visit is " + ("possible." if result["can_agree_at_every_visit"]
                                                     else "impossible within the supplied intervals."),
                  result["scope"], *result["next_actions"]])
    if "contact" in result:
        lines.extend(recharged["summary"](result["contact"], span))
    return "\n".join(lines)


class Parser(argparse.ArgumentParser):
    def error(self, message):
        raise Refused(message, dma["INVALID"], INPUT)


class Once(argparse.Action):
    def __call__(self, parser, namespace, values, option_string=None):
        if getattr(namespace, self.dest) is not None:
            parser.error(f"Repeat of {option_string}")
        setattr(namespace, self.dest, values)


def main(argv):
    p = Parser(description=__doc__, allow_abbrev=False)
    p.add_argument("thermal", help="thermal scan TOML or -")
    p.add_argument("mechanical", help="mechanical scan TOML or -")
    p.add_argument("--matched-by", required=True, action=Once, help="why the two programs are paired")
    p.add_argument("--fchem", action=Once, help="trusted fchem executable (default fchem on PATH)")
    p.add_argument("--contact", action=Once, help="optional signed post-recharge contact JSON or -")
    p.add_argument("--json", action="store_true")
    try:
        args = p.parse_args(argv)
        result = evaluate(args.thermal, args.mechanical, args.matched_by,
                          "fchem" if args.fchem is None else args.fchem, args.contact)
        print(json.dumps(result, sort_keys=True) if args.json else summary(result))
    except Refused as exc:
        if "--json" in argv:
            print(json.dumps(dict(claim_class="Refused", code=exc.code, reason=str(exc),
                                  next_actions=[exc.action], admitted=False, grants=[])))
        else:
            print(f"{exc.code}: {exc}\n{exc.action}", file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

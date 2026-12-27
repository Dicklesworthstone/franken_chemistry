"""How much remelt heat falls below a contact ceiling or within a specified band?

Use fchem durability retention on the same coupon before and after one
specified rest. The face and bath have their own thermometry. A single
unknown additive correction applies to cooling and both heating ramps.
"""
import argparse
from datetime import date
from fractions import Fraction as F
from io import StringIO
import json
from pathlib import Path
import runpy
import subprocess
import sys
import tomllib
from typing import NamedTuple

cycling = runpy.run_path(str(Path(__file__).with_name("cycling.py")))
remelt = runpy.run_path(str(Path(__file__).with_name("remelt_band.py")))
dma, contact, bridge = (cycling[k] for k in ("dma", "recharged", "bridge"))
Refused, require, b3 = (cycling[k] for k in ("Refused", "require", "b3_bytes"))
bounds, number, fields = (contact[k] for k in ("bounds", "number", "fields"))
named, interval = bridge["named"], bridge["endpoints"]
SCHEMA, POOLED, DOMAIN = (contact[k] for k in ("SCHEMA", "POOLED", "DOMAIN"))
GUIDE = "Supply a return-window JSON record and the two-scan TOML bound to it. See OPERATING_WINDOW.md."
MATCH = "Match the reference, the one timed thermal cycle and the article face. Check specimen, capsule state and raw bytes."
CHECK = "Run fchem durability retention on the original scans. Cover every indicated temperature on both ramps."
LIMITS = ("The article face sets the comparison temperature. These data do not identify "
          "crystallized fraction, contact heat, mechanism or service life.")
SCOPE = "Cumulative scan response, relative to the initial full heat with the declared gains. " + LIMITS
BAND_SCOPE = ("Response between corrected temperatures, relative to the initial full heat. "
              "Both band edges exclude omitted heat. " + LIMITS)


class Setting(NamedTuple):
    onset_margin: tuple
    ceiling: tuple
    cutoffs: tuple
    favorable_offset: F | None
    favorable_cutoff: F | None


def settings(doc, digest):
    fields(doc, "schema origin source scans_blake3 specimen capsule_state reference_scan remelt_scan "
           "conditioning matched_by cooling thermometry face duty", "return window")
    require(doc["schema"] == "fchem.return-window.v1" and doc["origin"] in ("instrument", "synthetic")
            and all(named(doc[k]) for k in ("source", "specimen", "capsule_state", "reference_scan",
                                             "remelt_scan", "matched_by")), "Identify all matched readings", SCHEMA, GUIDE)
    require(doc["scans_blake3"] == digest and doc["conditioning"] == "full-melt-then-timed-hold",
            "The scan bytes or conditioning do not match the return record", POOLED, MATCH)
    contact["duty"](doc["duty"], named)
    rest = number(doc["duty"]["rest_K"])
    require(rest == number(doc["duty"]["initial_foam_K"]), "The contact starts at a different temperature", POOLED, MATCH)
    cool, meter, face = (doc[k] for k in ("cooling", "thermometry", "face"))
    fields(cool, "date scan_id rate_K_min onset_K criterion", "cooling run")
    fields(meter, "basis correction_K source", "common thermometer")
    fields(face, "specimen location maximum_K margin_K source margin_source", "article face")
    require(named(cool["date"]) and date.fromisoformat(cool["date"]).isoformat() == cool["date"]
            and named(cool["scan_id"]) and named(cool["criterion"]) and number(cool["rate_K_min"]) > 0,
            "Need a dated cooling onset, its convention and positive scan speed", SCHEMA, GUIDE)
    require(len({cool["scan_id"], doc["reference_scan"], doc["remelt_scan"]}) == 3
            and meter["basis"] == "one-dsc-offset" and named(meter["source"])
            and face["location"] == "article-face"
            and all(named(face[k]) for k in ("specimen", "source", "margin_source")),
            "Use three distinct scans, one DSC correction and the maximum on the article side", POOLED, MATCH)
    a, b = bounds(face["maximum_K"])
    c, d = bounds(face["margin_K"])
    low, high = bounds(meter["correction_K"])
    u, v = bounds(cool["onset_K"])
    require(c >= 0 and a > d and u > 0 and u + low > 0 and a - d > high,
            "Check kelvin, transfer margin and thermometer correction", DOMAIN, GUIDE)
    # An upward correction helps onset, but the same physical ceiling is
    # reached earlier on the indicated heating ramp. Keep that dependence.
    best = max(low, rest - v)
    return Setting((u + low - rest, v + high - rest), (a - d, b - c),
                   (a - d - high, b - c - low),
                   best if best <= high else None, b - c - best if best <= high else None)


def floor_values(args):
    if args is None:
        return None
    try:
        initial, returned, available = (number("0" + x if x.startswith(".") else x) for x in args)
        if 0 <= initial <= 1 and min(returned, available) >= 0:
            return initial, returned, available
    except (ValueError, AttributeError):
        pass
    raise Refused("Expected an initial share in [0,1] and two nonnegative ratios", SCHEMA,
                  "Use decimal fractions in --floors, for example 0.6 0.7 0.4.")


class Reading(NamedTuple):
    reference: tuple  # full indicated mJ
    window: F         # reference mJ inside the recorded window
    prefix: F         # reference mJ inside the window up to the cutoff
    split: bool       # may omitted reference heat precede the window?
    initial: tuple
    returned: tuple
    available: tuple


def mismatch(condition, reason):
    require(condition, reason, bridge["BRIDGE"], CHECK)


def prefix_heat(row, part):
    """Check that the native prefix and full heat use the same tail and instrument gain."""
    recorded, before = F(row["trapezoid_mJ"]), F(part["in_window_mJ"])
    low, high = interval(row["full_indicated_mJ"])
    split = row["tail_method"] == "bounded"
    mismatch(0 <= before <= recorded <= low and row["tail_method"] in ("bounded", "first-order-return")
             and interval(row["window_correction_mJ"]) == (0, 0), "Unsupported prefix or tail")
    indicated = before, before + (high - recorded if split else 0)
    total = tuple(q * g for q, g in zip(indicated, interval(row["correction_gain"]), strict=True))
    mismatch(indicated == interval(part["indicated_mJ"]) and total == interval(part["total_mJ"]),
             "Different prefix, omitted area or calibration")
    if low == 0:
        mismatch(part["fraction_of_scan"] is None, "Undefined fraction of a possibly empty scan")
    else:
        mismatch(interval(part["fraction_of_scan"]) == (before / high, indicated[1] / (high if split else low)),
                 "Inconsistent fraction of the heating scan")
    return before, recorded, split


def matched_pair(doc, series, ramp):
    """Use the native integrations and gain model. Require a single, identified scan pair."""
    mismatch(series["schema"] == "fchem.pcm-retention.v1" and series["property"] == "pcm_latent_retention"
             and series["admitted"] is False and series["grants"] == []
             and series["product_verdict"] == "Indeterminate" and series["source_documents_verified"] is False,
             "Unexpected retention result or grant")
    require(all(series[k] == doc[k] for k in ("specimen", "capsule_state", "origin"))
            and series["sample"] == "whole-composite" and series["mass_basis"] == "original"
            and series["cycle_kind"] == "thermal", "Wrong scan specimen, state or basis", POOLED, MATCH)
    rows, parts = series["cycles"], ramp["cycles"]
    require(len(rows) == 2 and all(bridge["matches"](r["cycle_index"], i) for i, r in enumerate(rows))
            and [r["scan_id"] for r in rows] == [doc["reference_scan"], doc["remelt_scan"]],
            "Need cycle zero and one remelt on the same coupon", POOLED, MATCH)
    mismatch(len(parts) == 2 and all(bridge["matches"](r["cycle_index"], i) for i, r in enumerate(parts)),
             "Mismatched ramp visits")
    return cycling["heat_series"](series)


def reading(doc, series, ramp, cutoff):
    heat, axis = matched_pair(doc, series, ramp)
    rows, parts = series["cycles"], ramp["cycles"]
    start, end = interval(series["window_K"])
    rate = F(series["scan_rate_K_min"])
    mismatch(start <= cutoff <= end and rate > 0 and F(ramp["through_K"]) == cutoff
             and F(ramp["elapsed_s"]) * rate == 60 * (cutoff - start), "Different heating ramp or cutoff")
    prefix, area, split = prefix_heat(rows[0], parts[0])
    prefix_heat(rows[1], parts[1])
    # The shared gain cancels. With per-scan gains use calibrated heat.
    numerator = interval(parts[1]["indicated_mJ" if axis == "full_indicated_mJ" else "total_mJ"])
    initial = interval(parts[0]["fraction_of_initial_full"])
    available = interval(parts[1]["fraction_of_initial_full"])
    mismatch(initial == interval(parts[0]["fraction_of_scan"])
             and available == (numerator[0] / heat[0][1], numerator[1] / heat[0][0]),
             "Changed initial full heat denominator")
    return Reading(interval(rows[0]["full_indicated_mJ"]), area, prefix, split, initial,
                   interval(rows[1]["retention"]), available)


def common_reference(best, floors):
    """Possible original full signals when all three weak floors must hold.

    At fixed reference D, any head in its omitted area can sit before
    the cutoff. The largest initial fraction is then 1 - (A-P)/D. A
    first-order tail is wholly after the window, giving P/D instead.

    Both return ratios favor the same gains, largest return tail and
    earliest allowed allocation of that tail. The native highs use the
    *smallest* D. Multiply back by that D before intersecting the floors.
    """
    lo, hi = best.reference
    lower, upper = [("reference lower bound", lo)], [("reference upper bound", hi)]
    initial, returned, available = floors
    if best.split:
        remaining = best.window - best.prefix
        if initial == 1 and remaining:
            return dict(feasible_mJ=None, conflict="Initial scan still has response above the limit")
        if initial < 1:
            lower.append(("initial_by_limit", remaining / (1 - initial)))
    elif initial:
        upper.append(("initial_by_limit", best.prefix / initial))
    if returned:
        upper.append(("full_after_rest", best.returned[1] * lo / returned))
    if available:
        upper.append(("after_rest_by_limit", best.available[1] * lo / available))
    low, high = max(lower, key=lambda t: t[1]), min(upper, key=lambda t: t[1])
    return dict(feasible_mJ=(low[1], high[1]) if low[1] <= high[1] else None,
                lower_mJ=low[1], lower_from=low[0], upper_mJ=high[1], upper_from=high[0])


def apply_floors(report, floors, feasible):
    trial = {}
    for (key, (a, b)), floor in zip(report["observables"].items(), (F(0), *floors), strict=True):
        status = "inside" if a > floor else "outside" if b < floor else "unresolved"
        trial[key] = dict(floor=floor, margin=(a - floor, b - floor), status=status)
    clear = all(row["status"] == "inside" for row in trial.values())
    status = "excluded" if not feasible else "inside" if clear else "unresolved"
    mismatch(not clear or feasible, "Inconsistent joint and marginal ranges")
    report.update(trial=trial, joint_trial=status)


def comparison(setting, readings, floors):
    low, high = (readings[t] for t in setting.cutoffs)
    values = dict(onset_above_return_K=setting.onset_margin, initial_by_limit=(low.initial[0], high.initial[1]),
                  full_after_rest=low.returned, after_rest_by_limit=(low.available[0], high.available[1]))
    report = dict(ceiling_K=setting.ceiling, indicated_cutoff_K=setting.cutoffs, observables=values)
    if floors is None:
        return report
    # The highest face, smallest transfer margin and smallest DSC correction
    # allowed by cooling maximize both prefixes for every tail allocation.
    if setting.favorable_cutoff is None:
        support = dict(feasible_mJ=None, conflict="No common correction reaches the cooling onset floor")
    else:
        best = readings[setting.favorable_cutoff]
        support = common_reference(best, floors)
        support.update(correction_K=setting.favorable_offset, cutoff_K=setting.favorable_cutoff,
                       initial_upper=best.initial[1], after_rest_upper=best.available[1])
    report["common_reference"] = support
    apply_floors(report, floors, support["feasible_mJ"] is not None)
    return report


class BandReading(NamedTuple):
    initial: tuple
    returned: tuple
    available: tuple
    support: dict | None


def band_reading(doc, series, band, scans, start, end, offsets, onset, floors):
    """One ceiling. Validate the native ranges and intersect the two scan floors."""
    matched_pair(doc, series, band)
    rate = F(series["scan_rate_K_min"])
    first, last = interval(series["window_K"])
    mismatch(rate > 0 and F(band["start_K"]) == start and F(band["end_K"]) == end
             and interval(band["offset_K"]) == offsets and F(band["duration_s"]) * rate == 60 * (end - start)
             and 0 < first + offsets[0] and first <= start - offsets[1] <= end - offsets[0] <= last,
             "Different corrected band, duration or calibration range")
    rows, parts = series["cycles"], band["cycles"]
    traces = []
    for i, row in enumerate(rows):
        scan = scans[str(i)]
        trace = remelt["Trace"](scan, first, rate)
        mismatch(trace.knots[0] == first and trace.knots[-1] == last and bridge["matches"](row["samples"], len(trace.knots))
                 and row["scan_id"] == scan["scan_id"] and row["sign_convention"] == scan["sign_convention"]
                 and row["tail_method"] in ("bounded", "first-order-return")
                 and interval(row["window_correction_mJ"]) == (0, 0)
                 and trace.area[-1] == F(row["trapezoid_mJ"]) <= interval(row["full_indicated_mJ"])[0],
                 "Different raw trace or unlocated correction inside the scan")
        traces.append(trace)
    # Neither omitted head nor tail contributes. The smallest full
    # reference helps all three ratios. The two return ratios also
    # agree on the most favorable return gain and reference gain.
    d_lo, d_hi = interval(rows[0]["full_indicated_mJ"])
    g0, g1 = (interval(row["correction_gain"]) for row in rows)
    gain = (F(1), F(1)) if series["gain_mode"] == "shared" else (g1[0] / g0[1], g1[1] / g0[0])
    returned = interval(rows[1]["retention"])
    minima, support = None, None
    if floors is not None:
        support = dict(ceiling_K=end, correction_K=None)
        if onset is None:
            support["conflict"] = "No common correction reaches the cooling onset floor"
        elif returned[1] < floors[1]:
            support["conflict"] = "Even the full return scan misses its floor"
        else:
            minima = floors[0] * d_lo, floors[2] * d_lo / gain[1]
            support.update(allowed_correction_K=(onset, offsets[1]), minima_indicated_mJ=minima,
                           initial_full_indicated_mJ=d_lo, return_gain_ratio=gain[1],
                           return_full_indicated_mJ=interval(rows[1]["full_indicated_mJ"])[1])
    ranges, witness = remelt["sweep"](traces, start, end, offsets, onset, minima)
    signals = []
    for row, part, trace, expected in zip(rows, parts, traces, ranges, strict=True):
        signal = interval(part["indicated_mJ"])
        extrema = [F(part[k]) for k in ("min_heat_offset_K", "max_heat_offset_K")]
        mismatch(signal == expected and all(offsets[0] <= z <= offsets[1] for z in extrema)
                 and tuple(trace.heat(start, end, z) for z in extrema) == signal
                 and tuple(q*g for q, g in zip(signal, interval(row["correction_gain"]), strict=True))
                 == interval(part["total_mJ"]), "Band integrals, extremizing offsets or gains disagree")
        signals.append(signal)
    if minima is not None:
        if witness is None:
            support["conflict"] = "No single correction meets both band floors and the cooling onset"
        else:
            support["correction_K"] = witness.exact()
    initial = signals[0][0] / d_hi, signals[0][1] / d_lo
    available = signals[1][0] * gain[0] / d_hi, signals[1][1] * gain[1] / d_lo
    return BandReading(initial, returned, available, support)


def band_comparison(setting, start, offsets, readings, floors):
    # At a fixed correction both signals are nondecreasing in the upper
    # edge. Their dependence on a translation of the whole band can turn.
    low, high = (readings[t] for t in setting.ceiling)
    values = dict(onset_above_return_K=setting.onset_margin, initial_in_band=(low.initial[0], high.initial[1]),
                  full_after_rest=low.returned, after_rest_in_band=(low.available[0], high.available[1]))
    report = dict(ceiling_K=setting.ceiling, indicated_cutoff_K=setting.cutoffs, from_K=start,
                  indicated_start_K=(start - offsets[1], start - offsets[0]), observables=values)
    if floors is not None:
        support = high.support
        report.update(common_correction=support)
        apply_floors(report, floors, support["correction_K"] is not None)
    return report


def from_scans(doc, setting, raw, program, floors, start=None):
    command = ["durability", "retention"]
    offsets = bounds(doc["thermometry"]["correction_K"])
    points = set(setting.cutoffs if start is None else setting.ceiling)
    if start is None and floors is not None and setting.favorable_cutoff is not None:
        points.add(setting.favorable_cutoff)
    readings, calls = {}, []
    series = scans = None
    for t in sorted(points):
        if start is None:
            options = ["--through-k", str(t)]
            call = dict(through_K=t)
        else:
            options = ["--between-k", str(start), str(t), "--offset-k", *map(str, offsets)]
            call = dict(start_K=start, end_K=t, offset_K=offsets)
        args = [*command, "-", *options, "--format", "json"]
        result = bridge["native"](dma, program, args, raw, CHECK)
        bridge["envelope"](dma, result, command, CHECK)
        payload = result["payload"]
        mismatch(payload["input_blake3"] == doc["scans_blake3"], "The native reader used different scan bytes")
        ramp = payload.pop("ramp" if start is None else "corrected_band")
        if series is None:
            series = payload
            if start is not None:
                scans = tomllib.loads(raw.decode("utf8"))["scans"]
        mismatch(series == payload, "The full scans changed across temperature limits")
        if start is None:
            point = reading(doc, payload, ramp, t)
        else:
            point = band_reading(doc, payload, ramp, scans, start, t, offsets, setting.favorable_offset,
                                 floors if t == setting.ceiling[1] else None)
        if readings:
            prev = next(reversed(readings.values()))
            mismatch(all(x <= y for x, y in zip(prev.initial + prev.available, point.initial + point.available, strict=True))
                     and (start is not None or point.prefix >= prev.prefix), "Nonmonotone response to a higher ceiling")
        readings[t] = point
        calls.append(dict(call, inputs_blake3=result["inputs_blake3"]))
    report = (comparison(setting, readings, floors) if start is None
              else band_comparison(setting, start, offsets, readings, floors))
    report.update(heating_rate_K_min=series["scan_rate_K_min"], gain_mode=series["gain_mode"],
                  cycle=series["cycle_descriptor"], histories=[s["history"] for s in series["cycles"]],
                  integrations=calls)
    return report


def evaluate(scan_path, window_path, program, requested=None, from_k=None):
    require(scan_path != window_path, "Supply separate files and use stdin at most once", POOLED, GUIDE)
    try:
        floors = floor_values(requested)
        raw = bridge["source"](dma, scan_path, "scan pair", GUIDE)
        info = bridge["source"](dma, window_path, "window", GUIDE)
        doc = dma["LP"]["document"](StringIO(info.decode("utf8")))
        setting = settings(doc, b3(raw))
        start = None if from_k is None else number(from_k)
        if start is not None:
            require(number(doc["duty"]["initial_foam_K"]) <= start < setting.ceiling[0],
                    "The band must start at or above the initial foam temperature and below every ceiling",
                    DOMAIN, "Choose --from-k within the duty range and cover both edges on both heating scans.")
    except Refused:
        raise
    except contact["Invalid"] as exc:
        raise Refused(str(exc), exc.code, GUIDE) from exc
    except (OSError, subprocess.SubprocessError, ArithmeticError, ValueError, RecursionError, TypeError) as exc:
        raise Refused("Cannot read the matched window: " + str(exc), SCHEMA, GUIDE) from exc
    try:
        report = from_scans(doc, setting, raw, program, floors, start)
    except Refused:
        raise
    except (OSError, subprocess.SubprocessError, ArithmeticError, KeyError, TypeError, IndexError,
            RecursionError, ValueError, AttributeError) as exc:
        raise Refused("Cannot use the native ramp: " + str(exc), bridge["BRIDGE"], CHECK) from exc
    report.update(schema="fchem.return-window.result.v1", origin=doc["origin"], claim_class="Estimated",
                  product_verdict="Indeterminate", admitted=False, grants=[], writes_to_chemdb=False,
                  scope=SCOPE if start is None else BAND_SCOPE,
                  window=doc, window_blake3=b3(info),
                  next_actions=["Check the shared thermometer against a reference through both ramps.",
                                "Measure the remelt and contact heat after the same hold. "
                                "Resolve induction and growth with timed capsule observations."])
    return report


def summary(result):
    doc, span = result["window"], cycling["span"]
    decimal, bound = dma["unit_value"], cycling["bound"]
    duty, cooling = doc["duty"], doc["cooling"]
    lines = [f"{doc['specimen']} | {doc['origin']} | Estimated | no product verdict",
             f"Cooling at {cooling['rate_K_min']} K/min | rest {duty['rest_s']} s at {duty['rest_K']} K"
             f" | heating at {result['heating_rate_K_min']} K/min",
             f"Face less margin {span(result['ceiling_K'])} K | indicated cutoff {span(result['indicated_cutoff_K'])} K",
             "Heat ratios use the initial full scan | ranges round outwards"]
    if "from_K" in result:
        lines.append(f"Band from {result['from_K']} K | indicated start {span(result['indicated_start_K'])} K")
        labels = ("Cooling onset minus rest (K)", "Initial in band", "Full after rest", "After rest in band")
    else:
        labels = ("Cooling onset minus rest (K)", "Initial by cutoff", "Full after rest", "After rest by cutoff")
    for label, (key, values) in zip(labels, result["observables"].items(), strict=True):
        line = f"  {label:29} {span(values)}"
        if "trial" in result:
            trial = result["trial"][key]
            line += f"  minimum {decimal(trial['floor'])}  {trial['status']}"
        lines.append(line)
    if "trial" in result:
        lines.append("Trial floors together: " + result["joint_trial"])
    if "common_correction" in result:
        support = result["common_correction"]
        if "conflict" in support:
            lines.append(support["conflict"])
        else:
            z = support["correction_K"]
            if isinstance(z, dict):
                sign = "+" if z["sign"] > 0 else "-"
                z = f"{z['base_K']} {sign} sqrt({z['radicand_K2']})"
            lines.append(f"One correction meeting all minima including ties is {z} K at a {support['ceiling_K']} K ceiling.")
    if "common_reference" in result:
        joint = result["common_reference"]
        if "correction_K" in joint:
            lines.append(f"Best indicated cutoff compatible with onset: {decimal(joint['cutoff_K'])} K"
                         f" (correction {decimal(joint['correction_K'])} K)."
                         f" At most {bound(100 * joint['after_rest_upper'], False)}% of the initial full heat by then.")
        if joint["feasible_mJ"] is not None:
            lines.append("Initial full indicated heat allowing all minima, including ties (mJ): "
                         + span(joint["feasible_mJ"]))
        elif "conflict" in joint:
            lines.append(joint["conflict"])
        else:
            lines.append(f"Initial full indicated heat would have to be at least {joint['lower_mJ']} mJ"
                         f" ({joint['lower_from']}) and at most {joint['upper_mJ']} mJ ({joint['upper_from']}).")
    lines.extend([result["scope"], *result["next_actions"]])
    return "\n".join(lines)


class Parser(argparse.ArgumentParser):
    def error(self, message):
        raise Refused(message, SCHEMA, GUIDE)


def main(argv):
    parser = Parser(description=__doc__, allow_abbrev=False)
    once = cycling["Once"]
    parser.add_argument("scans", help="two-scan thermal program as TOML or -")
    parser.add_argument("window", help="matched return-window JSON or -")
    parser.add_argument("--fchem", action=once, help="trusted fchem executable (default fchem on PATH)")
    parser.add_argument("--from-k", action=once, metavar="K",
                        help="count only heat between this corrected temperature and the face limit")
    parser.add_argument("--floors", nargs=3, action=once, metavar=("INITIAL", "RETURNED", "AVAILABLE"),
                        help="trial minima as fractions of original total heat, with equality unresolved")
    parser.add_argument("--request", action=once, choices=("readings", "product", "crystal-fraction", "contact-heat"))
    parser.add_argument("--json", action="store_true")
    try:
        args = parser.parse_args(argv)
        if args.request == "product":
            raise Refused("These are trial cutoffs", "FCHEM-GYM-THRESHOLD-UNSET",
                          "Obtain approved product thresholds and measurements on the actual article.")
        if args.request == "crystal-fraction":
            raise Refused("A remelt signal does not determine a crystal fraction", DOMAIN,
                          "Measure capsule induction, growth and an independent phase indicator during the hold.")
        if args.request == "contact-heat":
            raise Refused("The maximum face temperature does not give heat uptake", DOMAIN,
                          "Integrate signed contact heat flux over the stated dwell on the matched foam.")
        result = evaluate(args.scans, args.window, "fchem" if args.fchem is None else args.fchem, args.floors, args.from_k)
        print(json.dumps(result, default=str, sort_keys=True) if args.json else summary(result))
    except Refused as exc:
        if "--json" in argv:
            print(json.dumps(dict(claim_class="Refused", code=exc.code, reason=str(exc),
                                  next_actions=[exc.action], admitted=False, grants=[])))
        else:
            print(f"{exc.code} · {exc}\n{exc.action}", file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

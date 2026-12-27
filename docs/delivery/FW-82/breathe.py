"""Compare steady plate and airflow readings alongside a pair of cooling trials.

The inputs are measurements or explicit synthetic controls. No foam transport model runs.
Pass --limits for four separate hypothetical comparisons. See BREATHE.md for the axes.
"""
import argparse
from fractions import Fraction as F
from hashlib import sha256
from itertools import product
import json
from pathlib import Path
import re
import runpy
import sys
import unicodedata

contact = runpy.run_path(str(Path(__file__).with_name("recharged.py")))
Invalid, fields, number, bounds = (contact[k] for k in ("Invalid", "fields", "number", "bounds"))
SCHEMA, DOMAIN, POOLED = (contact[k] for k in ("SCHEMA", "DOMAIN", "POOLED"))
AXIS = "FCHEM-ID-MISSING-AXIS"
GUIDE = "Supply the two matched records, blanks and stated units in BREATHE.md."
LIMIT = 512 * 1024
ROLES = ("reference", "candidate")
FLUX_COLUMNS = ["start_s", "end_s", "reference_W_m2", "candidate_W_m2"]
CHANNELS = ("R_ct_m2_K_W", "R_et_m2_Pa_W", "evaporation_W_m2", "air_m_s",
            "touch_K", "front_J_m2", "remelt_ratio")
REFUSALS = {
    "aggregate": ("FCHEM-GYM-SPEC-LOOPHOLE", "Compare the four limits separately. Keep any opposing changes visible."),
    "pumping": ("FCHEM-PROT-NO-PHYSICS", "Measure cyclic airflow under load. This reader uses a fixed pressure drop."),
    "perception": ("FCHEM-CLM-PERCEPTION-UNQUALIFIED", "Qualify a sensory model for this population and protocol."),
    "virtual": ("FCHEM-WK-NOT-ADMITTED", "Use recorded plate data until the worker vapour path is admitted."),
    "product": ("FCHEM-GYM-THRESHOLD-UNSET", "Use explicit trial limits. Product criteria require owner evidence.")
}


def check(ok, message, code=DOMAIN, action=GUIDE):
    if not ok:
        raise Invalid(message, code, action)


def named(label):
    return isinstance(label, str) and label.isprintable() and 0 < len(label.strip()) <= 240


# Printable fillers and variation selectors can make two IDs look identical.
HIDDEN = re.compile(
    r"[\u034f\u115f\u1160\u17b4\u17b5\u180b-\u180d\u180f\u2800\u3164"
    r"\ufe00-\ufe0f\uffa0\U000e0100-\U000e01ef]"
)


def digest_id(value):
    return isinstance(value, str) and re.fullmatch("[0-9a-f]{64}", value) is not None


def coupon_key(value):
    """Compare cuts by canonical spelling without rewriting the recorded ID."""
    check(named(value) and value == value.strip() and not HIDDEN.search(value),
          "Use visible coupon IDs without padding, fillers or variation selectors", POOLED)
    return unicodedata.normalize("NFC", value)


def unique(pairs):
    data = {}
    for k, v in pairs:
        check(k not in data, "Repeated JSON key", SCHEMA)
        data[k] = v
    return data


def reject_number(_):
    raise Invalid("Use quoted finite decimals with explicit units", SCHEMA, GUIDE)


def positive(doc, key):
    interval = bounds(doc[key])
    check(interval[0] > 0, f"{key} must stay positive")
    return interval


def span(values):
    values = tuple(values)
    return min(values), max(values)


def difference(a, b):
    return a[0]-b[1], a[1]-b[0]


def plate_pair(drop, gain, blank, reference, candidate, cap=None):
    """Return reference, candidate and paired changes for R and corrected flux.

    In reciprocal indicated flux x, corrected flux is g/x, R = drop*(x-b)/g.
    Both specimens require x >= b for the SAME blank. In the wet test, a
    stationary water balance requires g <= cap*b, hence also g <= cap*x.
    """
    def reciprocal(pair):
        return 1/pair[1], 1/pair[0]

    (b0, b1), (u0, u1), (v0, v1) = map(reciprocal, (blank, reference, candidate))
    lo, hi = gain
    top = min(b1, u1, v1)
    check(b0 <= top, "A sample transmits more than the bare plate throughout the stated errors", DOMAIN,
          "Repeat the blank at the same drive, check edge and sensible-heat corrections and bound drift.")
    limited = b1 > min(u0, v0)
    gains = {lo, hi}
    if cap is not None:
        limited |= hi > cap*b0
        hi = min(hi, cap*top)
        check(lo <= hi, "No common calibration and blank obey the water supply", DOMAIN,
              "Measure liquid feed, drainage and storage over the same interval, then repeat the wet blank.")
        gains = {lo, hi, *(cap*x for x in (b0, u0, v0) if lo <= cap*x <= hi)}

    resistance, flux = [], []
    # At each g, extrema use a blank endpoint and independently attainable
    # sample endpoints. For differences the blank cancels or merely narrows
    # the same two sample intervals. Between listed gains each expression
    # is affine in g or 1/g, including where the wet supply binds.
    for g in sorted(gains):
        bottom = b0 if cap is None else max(b0, g/cap)
        for b in (bottom, top):
            for u, v in product((max(b, u0), u1), (max(b, v0), v1)):
                flux.append((g/u, g/v, g/v-g/u))
                for d in drop:
                    resistance.append((d*(u-b)/g, d*(v-b)/g, d*(v-u)/g))

    def ranges(rows):
        return tuple(span(column) for column in zip(*rows, strict=True))

    return dict(resistance=ranges(resistance), flux=ranges(flux), gain=(lo, hi), bounds_restricted=limited)


def axes(doc):
    env = doc["conditions"]
    check(isinstance(env, dict) and env.keys() == {
        "temperature_K", "RH_percent", "air_velocity_m_s", "compressive_strain", "specimen_thickness_mm",
        "sweat_rate_g_m2_h", "vaporization_J_g", "flow_area_m2", "flow_pressure_drop_Pa", "air_method"
    }, "Missing or unrecognized specimen, chamber or flow axes", AXIS)
    check(named(env["air_method"]), "Describe the pressure-driven flow test", AXIS)
    values = {k: number(v) for k, v in env.items() if k != "air_method"}
    check(values["temperature_K"] >= 100 and 0 <= values["RH_percent"] < 100
          and 0 <= values["compressive_strain"] < 1 and values["air_velocity_m_s"] >= 0,
          "Check kelvin, unsaturated air, fractional compression and air speed")
    for key in ("specimen_thickness_mm", "sweat_rate_g_m2_h", "vaporization_J_g", "flow_area_m2",
                "flow_pressure_drop_Pa"):
        check(values[key] > 0, f"{key} must be positive")
    duration = contact["duty"](doc["duty"], named)
    check(all(number(doc["duty"][k]) >= 100 for k in ("rest_K", "initial_foam_K", "initial_probe_K")),
          "Supply the rest and initial temperatures in kelvin")
    check(number(doc["duty"]["compressive_strain"]) == values["compressive_strain"],
          "Plate and contact compressions differ", POOLED)
    scan = doc["remelt"]
    fields(scan, "method mass_basis hold_s hold_K scan_K_min window_K", "remelt method")
    check(named(scan["method"]) and scan["mass_basis"] == "original-composite" and number(scan["scan_K_min"]) > 0,
          "Use one heating method and the original composite mass for each pair of scans", POOLED)
    window = positive(scan, "window_K")
    check(100 <= window[0] < window[1], "Remelt temperature must increase in kelvin")
    for unit in ("s", "K"):
        check(number(scan["hold_"+unit]) == number(doc["duty"]["rest_"+unit]),
              "Contact and remelt rests differ", POOLED)
    return values, duration


def read_coupons(doc):
    identifiers = set()
    for role in ROLES:
        row = doc[role]
        fields(row, "material state coupons dry_W_m2 wet_W_m2 air_L_min touch_K residual_J_m2 full_J_kg return_J_kg",
               role)
        check(named(row["material"]) and named(row["state"]), "Give each material and state", AXIS)
        fields(row["coupons"], "dry wet air contact remelt", "sister coupon IDs")
        for identifier in row["coupons"].values():
            key = coupon_key(identifier)
            check(key not in identifiers, "Supply distinct coupon IDs across the two matched sets", POOLED)
            identifiers.add(key)


def plate_results(doc, settings):
    p = doc["plate"]
    fields(p, "method correction dry_drop_K wet_drop_Pa dry_gain wet_gain dry_blank_W_m2 wet_blank_W_m2", "plate")
    check(p["method"] == "steady-dry-isothermal-wet" and named(p["correction"]),
          "State the dry and isothermal wet corrections", POOLED)
    cap = settings["sweat_rate_g_m2_h"]*settings["vaporization_J_g"]/3600

    def reduce(kind, axis, supply):
        return plate_pair(positive(p, axis), positive(p, kind+"_gain"), positive(p, kind+"_blank_W_m2"),
                          *(positive(doc[role], kind+"_W_m2") for role in ROLES), cap=supply)

    dry = reduce("dry", "dry_drop_K", None)
    wet = reduce("wet", "wet_drop_Pa", cap)
    data = dict(R_ct_m2_K_W=dry["resistance"], R_et_m2_Pa_W=wet["resistance"], evaporation_W_m2=wet["flux"])
    support = dict(water_supply_W_m2=cap, dry_gain=dry["gain"], wet_gain=wet["gain"],
                   dry_bounds_restricted=dry["bounds_restricted"], wet_bounds_restricted=wet["bounds_restricted"])
    return data, support


def contact_signals(doc, duration):
    """Return shared gain, time-integrated zero and both uncorrected heat intervals."""
    pair = doc["contact"]
    fields(pair, "temperature_at_s meter flux_columns interval_means_W_m2", "contact")
    check(0 < number(pair["temperature_at_s"]) <= duration, "Give a touch time within the recorded contact")
    check(pair["flux_columns"] == FLUX_COLUMNS,
          "Flux columns must be ordered time, time, reference, candidate", SCHEMA)
    gain, zero = contact["calibration"](pair["meter"], named, duration)
    areas = contact["integrate"](pair["interval_means_W_m2"], duration)
    signals = [tuple(a+x for x in bounds(doc[role]["residual_J_m2"])) for role, a in zip(ROLES, areas, strict=True)]
    return gain, zero, signals


def contact_results(doc, duration):
    gain, zero, signals = contact_signals(doc, duration)
    heat = [span(g*(h-z) for g, h, z in product(gain, signal, zero)) for signal in signals]
    # Equal durations on one meter: cancel its zero before comparing.
    delta = span(g*x for g, x in product(gain, difference(signals[1], signals[0])))
    return (*heat, delta)


def per_coupon(row, settings):
    flow, after = bounds(row["air_L_min"]), bounds(row["return_J_kg"])
    check(flow[0] >= 0 and after[0] >= 0, "Check flow direction and the positive remelting convention")
    speed = tuple(x/(60000*settings["flow_area_m2"]) for x in flow)
    full = positive(row, "full_J_kg")
    temperature = positive(row, "touch_K")
    check(temperature[0] >= 100, "Supply contact temperature in kelvin")
    return dict(air_m_s=speed, touch_K=temperature, remelt_ratio=(after[0]/full[1], after[1]/full[0]))


def trial_limits(requested):
    if requested is None:
        return None
    check(isinstance(requested, (list, tuple)) and len(requested) == 4 and all(isinstance(x, str) for x in requested),
          "Supply four trial limits", SCHEMA)
    try:
        max_ret, max_touch, min_heat, min_return = (
            number("0"+x if x.startswith(".") else x) for x in requested)
    except Invalid as exc:
        raise Invalid("Use four decimal limits in Pa m²/W, K, J/m² and returned fraction",
                      SCHEMA, "Try --limits 20 306 500 0.7") from exc
    check(max_ret >= 0 and max_touch >= 100 and min_heat >= 0 and 0 <= min_return <= 1,
          "Check resistance, kelvin, absorbed heat and minimum returned fraction")
    return max_ret, max_touch, min_heat, min_return


def compare_limits(values, thresholds):
    names = ("R_et_m2_Pa_W", "touch_K", "front_J_m2", "remelt_ratio")
    results = {}
    for name, edge in zip(names, thresholds, strict=True):
        upper = name in names[:2]
        margin = span(edge-x if upper else x-edge for x in values[name])
        status = "inside" if margin[0] > 0 else "outside" if margin[1] < 0 else "unresolved"
        results[name] = dict(limit=edge, kind="maximum" if upper else "minimum", margin=margin, status=status)
    return results


def analyze(raw, requested=None):
    _, result = measure(raw, trial_limits(requested))
    return result


def measure(raw, thresholds=None):
    """Return the source and its reduction together for the paired contact tools."""
    check(0 < len(raw) <= LIMIT, "Supply one record up to 512 KiB", SCHEMA)
    try:
        doc = json.loads(raw.decode("utf-8"), object_pairs_hook=unique, parse_int=reject_number,
                         parse_float=reject_number, parse_constant=reject_number)
    except (json.JSONDecodeError, UnicodeError, RecursionError) as exc:
        raise Invalid("Expected a UTF-8 JSON object", SCHEMA, GUIDE) from exc
    fields(doc, "schema origin source matched_by conditions plate duty contact remelt reference candidate", "record")
    check(doc["schema"] == "fchem.foam-plate.v1" and doc["origin"] in ("synthetic", "reported"),
          "Identify the schema and declare synthetic or reported readings", SCHEMA)
    check(named(doc["source"]) and named(doc["matched_by"]), "Give sources and a reason to match the cuts", AXIS)
    settings, duration = axes(doc)
    read_coupons(doc)
    measurements, support = plate_results(doc, settings)
    measurements["front_J_m2"] = contact_results(doc, duration)
    ref, cand = (per_coupon(doc[role], settings) for role in ROLES)
    for k, value in ref.items():
        measurements[k] = value, cand[k], difference(cand[k], value)

    outcomes = {}
    for i, role in enumerate(ROLES):
        values = {key: measurements[key][i] for key in CHANNELS}
        outcomes[role] = dict(material=doc[role]["material"], state=doc[role]["state"],
                              coupons=doc[role]["coupons"], readings=values)
        if thresholds is not None:
            outcomes[role]["limits"] = compare_limits(values, thresholds)
    differences = {k: measurements[k][2] for k in CHANNELS}

    def lower(key):
        lo, hi = differences[key]
        return "candidate" if hi < 0 else "reference" if lo > 0 else None

    def higher(key):
        lo, hi = differences[key]
        return "candidate" if lo > 0 else "reference" if hi < 0 else None

    penalty = higher("R_et_m2_Pa_W")
    better = dict(touch_K=lower("touch_K"), front_J_m2=higher("front_J_m2"), remelt_ratio=higher("remelt_ratio"))
    summary = dict(higher_vapour_resistance=penalty, clear_leader_by_readout=better,
                   gains_with_moisture_penalty=[k for k, role in better.items() if penalty and role == penalty])
    # Bind all readings, including the signed bin stream, without echoing it.
    result = dict(schema="fchem.foam-plate.result.v1", claim_class="Estimated", admitted=False, grants=[],
                  writes_to_chemdb=False, product_verdict="Indeterminate", source_documents_verified=False,
                  input_sha256=sha256(raw).hexdigest(), origin=doc["origin"], source=doc["source"],
                  matched_by=doc["matched_by"], conditions=doc["conditions"], duty=doc["duty"],
                  plate=doc["plate"], remelt=doc["remelt"], calibration=doc["contact"]["meter"],
                  temperature_at_s=doc["contact"]["temperature_at_s"], plate_support=support,
                  samples=outcomes, candidate_minus_reference=differences, comparison=summary,
                  scope="Steady net readings and matched sister coupons only. Common blanks, drives and gains per "
                        "channel. Remelt heat on original mass is distinct from net heat during contact.",
                  next_actions=["Repeat both plate blanks at the same compression and measure water storage and drainage.",
                                "Repeat the signed contacts and remelt visits after the same rest on matched cuts."])
    return doc, result


def display(report):
    print(f"Estimated · {report['origin']} · {report['source']}")
    a, b = (report["samples"][role] for role in ROLES)
    env, duty = report["conditions"], report["duty"]
    print(f"Chamber · {env['temperature_K']} K · {env['RH_percent']}% RH · "
          f"{env['specimen_thickness_mm']} mm under strain {env['compressive_strain']}")
    print(f"Touch at {report['temperature_at_s']} s · contact for {duty['contact_s']} s "
          f"after {duty['rest_s']} s at {duty['rest_K']} K")
    print(f"Reference · {a['material']}     Candidate · {b['material']}")
    print(f"{'Readout':<24} {'Reference':>16} {'Candidate':>16} {'Change':>16}")

    def show(interval):
        lo, hi = interval
        return str(lo) if lo == hi else f"{lo} to {hi}"

    for key in CHANNELS:
        print(f"{key:<24} {show(a['readings'][key]):>16} {show(b['readings'][key]):>16} "
              f"{show(report['candidate_minus_reference'][key]):>16}")
    print("Change is candidate minus reference. Each comparison uses one calibration for both.")
    support = report["plate_support"]
    if support["dry_bounds_restricted"] or support["wet_bounds_restricted"]:
        print("Conditional bounds · some input combinations violate the blank or water balance.")
    gains = report["comparison"]["gains_with_moisture_penalty"]
    if gains:
        role = report["comparison"]["higher_vapour_resistance"]
        print(role.title()+" · higher vapour resistance despite gains in " + ", ".join(gains) + ".")
    for name, row in report["samples"].items():
        if "limits" in row:
            print(name.title() + " limits · " + ", ".join(k+" "+v["status"] for k, v in row["limits"].items()))
    print(report["scope"])
    print("Product verdict · " + report["product_verdict"])


class Once(argparse.Action):
    def __call__(self, parser, namespace, values, option_string=None):
        if getattr(namespace, self.dest) is not None:
            parser.error(f"Specify {option_string} only once.")
        setattr(namespace, self.dest, values)


class Parser(argparse.ArgumentParser):
    def error(self, message):
        raise Invalid(message, SCHEMA, "Use --help for the required file and optional comparisons.")


def main(argv):
    parser = Parser(description=__doc__, allow_abbrev=False)
    parser.add_argument("file", help="one matched pair as JSON, or - for standard input")
    parser.add_argument("--limits", nargs=4, action=Once, metavar=("MAX_RET", "MAX_TOUCH_K", "MIN_J_M2", "MIN_RETURN"),
                        help="hypothetical vapour, first-touch, contact heat and remelt limits. Equality is unresolved")
    parser.add_argument("--request", choices=("measurements", *REFUSALS), action=Once,
                        help="only measurements are supported. Other requests explain what is missing")
    parser.add_argument("--json", action="store_true", help="include exact fractions, bounds, axes and source digest")
    raw = None
    try:
        args = parser.parse_args(argv)
        if args.request in REFUSALS:
            code, action = REFUSALS[args.request]
            raise Invalid("This record cannot support " + args.request, code, action)
        thresholds = trial_limits(args.limits)
        if args.file == "-":
            raw = sys.stdin.buffer.read(LIMIT+1)
        else:
            with Path(args.file).open("rb") as f:
                raw = f.read(LIMIT+1)
        _, result = measure(raw, thresholds)
    except (Invalid, OSError) as exc:
        if isinstance(exc, OSError):
            exc = Invalid(f"Cannot read paired record ({exc.strerror})", SCHEMA, GUIDE)
        action = GUIDE if exc.action == contact["CHECK"] else exc.action
        if "--json" in argv:
            digest = sha256(raw).hexdigest() if raw is not None and len(raw) <= LIMIT else None
            print(json.dumps(dict(claim_class="Refused", admitted=False, grants=[], code=exc.code,
                                  input_sha256=digest, reason=str(exc), next_actions=[action]), sort_keys=True))
        else:
            print(f"{exc.code} · {exc}\n{action}", file=sys.stderr)
        return 2
    if args.json:
        print(json.dumps(result, default=str, sort_keys=True))
    else:
        display(result)
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))

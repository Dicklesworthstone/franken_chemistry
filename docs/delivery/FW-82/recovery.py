"""Measure compression set and sampled recovery from height series.

  python3 -IB recovery.py foam-recovery.csv --height-fraction 0.95 --max-set-percent 5

Supply simultaneous height intervals in mm, elapsed times in s and temperatures in K.
Each file must refer to one coupon, original height, stop and method. A separate
--linear-solid check is available for isothermal compression at or below 0.001.
--crossing-window uses a maximum speed from an independent source and permits rebound.
"""
import argparse
import csv
from decimal import Decimal
from fractions import Fraction as F
from functools import lru_cache
from hashlib import sha256
import io
from itertools import product
import json
from pathlib import Path
import re
import runpy
import sys
import tomllib

HEADER = ("specimen,state,condition,property,method_variant,basis,indentor_geometry,dwell_s,dwell_K,recovery_K,"
          "initial_min_mm,initial_max_mm,stop_min_mm,stop_max_mm,recovery_s,height_min_mm,height_max_mm").split(",")
REGISTRY = Path(__file__).resolve().parents[3] / "registries/property_keys.toml"
BASES = ("original_thickness", "deflection")
LIMIT = 64*1024
INVALID = "FCHEM-IO-ANALYTICAL-CONVENTION"
MISSING = "FCHEM-ID-MISSING-AXIS"
FIX = "Check the RECOVERY.md header, simultaneous height bounds in mm and protocol settings."


class Refused(ValueError):
    def __init__(self, reason, code=INVALID, action=FIX):
        super().__init__(reason)
        self.code, self.action = code, action


def require(ok, *why):
    if not ok:
        raise Refused(*why)


def number(value, name, *, zero=False):
    require(isinstance(value, str) and re.fullmatch(r"[0-9]{1,13}(?:\.[0-9]{1,12})?", value),
            f"Supply {name} as an unsigned decimal with at most 13 integer and 12 fractional digits.")
    x = F(value)
    require(zero or x > 0, f"{name} must be positive")
    return x


@lru_cache(maxsize=1)
def methods(raw):
    """Read the current property keys. New measurement axes need an explicit input field."""
    try:
        registry = tomllib.loads(raw.decode("utf-8"))
        if registry["schema_version"] != "fchem.property-keys.v1":
            raise ValueError("schema")
        keys = {item["name"]: set(item["mandatory_axes"]) for item in registry["key"]
                if item["family"] == "compression_set" and item["name"].startswith("compression_set_")}
        supported = {"method_variant", "basis", "strain", "dwell_duration", "dwell_temperature",
                     "recovery_time", "recovery_temperature"}
        return frozenset(k for k, axes in keys.items() if axes <= supported)
    except (KeyError, AttributeError, TypeError, ValueError) as exc:
        raise Refused("Could not read the compression-set method axes", "FCHEM-DATA-AXES-MISSING",
                      "Check registries/property_keys.toml in this checkout.") from exc


def series(raw, keys):
    require(0 < len(raw) <= LIMIT, "Supply a nonempty height series up to 64 KiB")
    try:
        rows = csv.reader(io.StringIO(raw.decode("utf-8"), newline=""), strict=True)
        require(next(rows, None) == HEADER, "Missing or changed column names, order or units", MISSING)
        rows = list(rows)
    except (UnicodeError, csv.Error) as exc:
        raise Refused("Malformed UTF-8 or CSV") from exc
    require(rows, "Supply at least one recovery observation")
    protocol, readings, sources = None, {}, {}
    for i, row in enumerate(rows, 2):
        require(len(row) == len(HEADER) and all(row), f"Row {i} lacks the required fields", MISSING)
        require(all(re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9_.-]{0,79}", key) for key in row[:7]),
                f"Row {i} needs explicit specimen, state, condition, method, basis and geometry keys", MISSING)
        require(row[3] in keys and row[5] in (*BASES, "unknown"),
                f"Row {i} needs a supported compression-set key and basis", MISSING)
        nums = {key: number(v, key, zero=key == "recovery_s")
                for key, v in zip(HEADER[7:], row[7:], strict=True)}
        point = dict(zip(HEADER[:7], row[:7], strict=True), **nums)
        when, lo, hi = (point.pop(k) for k in HEADER[-3:])
        require(lo <= hi, f"Row {i} reverses the height bounds")
        if protocol is None:
            protocol = point
        require(protocol == point, f"Conditions or reference heights changed at row {i}",
                "FCHEM-ID-POOLED-METHOD", "Keep one specimen, state, conditioning, method, stop and history per file.")
        sources.setdefault(when, []).append(dict(row=i, height_mm=[str(lo), str(hi)]))
        if when in readings:
            a, b = readings[when]
            lo, hi = max(a, lo), min(b, hi)
            require(lo <= hi, f"No common height for the repeated time at row {i}",
                    "FCHEM-PROT-EXTRACT-UNDEFINED", "Recheck the repeated height and its simultaneous bounds.")
        readings[when] = lo, hi
    require(min(protocol["dwell_K"], protocol["recovery_K"]) >= 100,
            "Check temperatures in K. This reader starts at 100 K.")
    original = protocol["initial_min_mm"], protocol["initial_max_mm"]
    stop = protocol["stop_min_mm"], protocol["stop_max_mm"]
    require(original[0] <= original[1] and stop[0] <= stop[1], "Reversed reference height bounds")
    require(stop[1] < original[0], "Compression must be positive for all allowed heights",
            "FCHEM-PROT-EXTRACT-UNDEFINED", "Resolve the initial and stop heights to establish positive deflection.")
    return protocol, original, stop, sorted(readings.items()), sources, len(rows)


def interval(values):
    return [str(min(values)), str(max(values))]


def observed(original, stop, height):
    """Positive denominators make each ratio linear-fractional in one coordinate at a time."""
    direct, relative = [], []
    for h, s, r in product(original, stop, height):
        direct.append((h-r)/h)
        relative.append((h-r)/(h-s))
    result = {}
    for key, values in zip(BASES, (direct, relative), strict=True):
        result[key] = dict(fraction=interval(values), percent=interval([100*x for x in values]))
    return result


def position(bounds, threshold):
    low, high = map(F, bounds)
    return "above" if low > threshold else "below" if high < threshold else "unresolved"


def first_sample(original, readings, fraction):
    """A possible first hit uses the same h0 at all times, with earlier readings strictly below."""
    lower, upper = (v*fraction for v in original)
    previous = F(0)
    possible = []
    for time, (lo, hi) in readings:
        # A threshold H in [lower, upper] must exceed each previous lower
        # reading and be at most this upper reading. The largest such H
        # is a witness. No assumption about monotonicity between readings.
        highest = min(upper, hi)
        if highest >= lower and highest > previous:
            possible.append(dict(recovery_s=str(time), initial_mm=str(highest/fraction)))
        previous = max(previous, lo)
    return dict(height_fraction=str(fraction), possible_first_samples=possible, can_miss_every_sample=upper > previous,
                scope="First recorded height at or above the fraction of initial height. "
                      "No crossing time between samples is inferred.")


@lru_cache(maxsize=1)
def linear_model():
    return runpy.run_path(str(Path(__file__).with_name("linear_recovery.py")))


@lru_cache(maxsize=1)
def crossing_model():
    return runpy.run_path(str(Path(__file__).with_name("recovery_window.py")))


def window_bounds(fraction, options):
    require(fraction is not None and isinstance(options, (tuple, list)) and len(options) == 3,
            "Supply a height fraction and --crossing-window EARLY_S LATE_S MAX_MM_S")
    start = number(options[0], "window start (s)", zero=True)
    end = number(options[1], "window end (s)")
    speed = number(options[2], "maximum absolute speed (mm/s)")
    require(start < end, "The crossing interval must start before it ends",
            "FCHEM-PROT-OUT-OF-BAND", "Check the window order.")
    return start, end, speed


def crossing(registry, meta, initial, readings, fraction, options):
    return assess_window(registry, meta, initial, readings, fraction, window_bounds(fraction, options))


def assess_window(registry, meta, initial, readings, fraction, options):
    axes = {"strain", "dwell_duration", "temperature", "height_fraction", "indentor_geometry"}
    try:
        keys = tomllib.loads(registry.decode("utf-8"))["key"]
        matches = [entry for entry in keys if entry["name"] == "recovery_time_to_fraction"]
        registered = (len(matches) == 1 and matches[0]["family"] == "compression_set"
                      and set(matches[0]["mandatory_axes"]) == axes)
    except (KeyError, TypeError, ValueError):
        registered = False
    require(registered, "Check the recovery time axes in the registry",
            "FCHEM-DATA-AXES-MISSING", "Update the measurement reader for the registered recovery property.")
    require(meta["basis"] in BASES and meta["dwell_K"] == meta["recovery_K"],
            "Supply a known reporting basis and one temperature during compression and release", MISSING,
            "Record the reporting denominator and measure isothermal recovery on this specimen.")
    start, end, speed = options
    require(end <= readings[-1][0], "The ordered time window must end within the measurements",
            "FCHEM-PROT-OUT-OF-BAND", "Measure through the upper time limit and check the window order.")
    try:
        return crossing_model()["assess"](initial, readings, fraction, (start, end), speed)
    except ValueError as exc:
        raise Refused(str(exc), "FCHEM-PROT-EXTRACT-UNDEFINED",
                      "Check elapsed times, height calibration, uncertainties and the independent speed bound.") from exc


def series_options(height_fraction, max_set_percent, solid, crossing_window):
    limit = None if max_set_percent is None else number(max_set_percent, "maximum set percent", zero=True)
    fraction = None if height_fraction is None else number(height_fraction, "height fraction")
    require(fraction is None or fraction <= 1, "Use a height fraction in (0, 1]")
    params = None
    if solid is not None:
        require(isinstance(solid, (list, tuple)) and len(solid) == 3, "Supply equilibrium Pa, transient Pa and relaxation time in seconds")
        params = (number(solid[0], "equilibrium Pa"), number(solid[1], "transient Pa", zero=True),
                  number(solid[2], "relaxation seconds"))
    window = None if crossing_window is None else window_bounds(fraction, crossing_window)
    return fraction, limit, params, window


def analyze(raw, *, height_fraction=None, max_set_percent=None, solid=None, crossing_window=None):
    return analyze_series(raw, *series_options(height_fraction, max_set_percent, solid, crossing_window))


def analyze_series(raw, fraction, limit, params, crossing_window):
    try:
        registry = REGISTRY.read_bytes()
    except OSError as exc:
        raise Refused("Missing compression-set registry", "FCHEM-DATA-AXES-MISSING",
                      "Run this tool from a checkout with registries/property_keys.toml.") from exc
    meta, initial, stop, readings, sources, count = series(raw, methods(registry))
    selected = meta["basis"]
    require(limit is None or selected in BASES, "Cannot compare a set limit on an unknown basis", MISSING,
            "Recover the reported denominator or omit the set limit to inspect both views.")
    strain = interval([(h-s)/h for h, s in product(initial, stop)])
    rows = []
    for time, height in readings:
        ratio = [str(height[0]/initial[1]), str(height[1]/initial[0])]
        views = observed(initial, stop, height)
        row = dict(recovery_s=str(time), height_mm=list(map(str, height)), height_fraction=ratio,
                   source_readings=sources[time], **views)
        flags = []
        if height[1] > initial[0]:
            flags.append("above_initial" if height[0] > initial[1] else "possibly_above_initial")
        if height[0] < stop[1]:
            flags.append("below_stop" if height[1] < stop[0] else "possibly_below_stop")
        if flags:
            row["height_flags"] = flags
        if limit is not None:
            row["against_maximum"] = position(views[selected]["percent"], limit)
        if fraction is not None:
            row["against_height"] = position(ratio, fraction)
        rows.append(row)
    report = dict(claim_class="Estimated", admitted=False, grants=[], product_verdict="Indeterminate",
                  input_sha256=sha256(raw).hexdigest(), property_keys_sha256=sha256(registry).hexdigest(),
                  input_rows=count, strain_fraction=strain, basis_known=[int(selected in BASES)]*2,
                  protocol={k: str(v) for k, v in meta.items()}, observations=rows,
                  scope="Arithmetic on one coupon and its supplied simultaneous height bounds. "
                        "No standard compliance, model of permanent damage or service-life prediction.")
    if limit is not None:
        report["max_set_percent"] = str(limit)
    if fraction is not None:
        report["sampled_recovery"] = first_sample(initial, readings, fraction)
    if crossing_window is not None:
        report["crossing"] = assess_window(registry, meta, initial, readings, fraction, crossing_window)
    if params is not None:
        require(selected in BASES, "State the reporting basis before comparing a recovery model", MISSING,
                "Recover the original-thickness or deflection basis from the method record.")
        require(meta["dwell_K"] == meta["recovery_K"], "The linear solid needs one isothermal history",
                "FCHEM-PROT-TTS-INVALID", "Use a constant-temperature hold and recovery or supply measurements alone.")
        model = linear_model()
        strain_limits = tuple(map(F, strain))
        require(strain_limits[1] <= model["CEILING"],
                "The possible compression exceeds the 0.001 linear verification limit",
                "FCHEM-PROT-STRAIN-DOMAIN",
                "Read the heights without --linear-solid or use a provider admitted at this compression.")
        try:
            report["linear_solid"] = model["calculated"](initial, stop, readings, meta["dwell_s"],
                                                          strain_limits, params, fraction)
        except ArithmeticError as exc:
            raise Refused(str(exc), "FCHEM-PROT-EXTRACT-UNDEFINED",
                          "Check the input resolution and reproduce the isothermal calculation.") from exc
    return report


def decimal(value):
    x = F(value)
    return format(Decimal(x.numerator)/Decimal(x.denominator), "f")


def bounds(pair, places=4):
    scale = 10**places
    def edge(x, direction):
        n = direction*((direction*F(x)*scale)//1)
        return f"{'-' if n < 0 else ''}{abs(n)//scale}.{abs(n)%scale:0{places}d}"
    return f"{edge(pair[0], 1)} to {edge(pair[1], -1)}"


def display(report):
    p = report["protocol"]
    print(f"{p['specimen']} · {p['state']} · {p['condition']} · {p['property']} · {p['method_variant']}")
    print(f"Estimated from heights · strain fraction {bounds(report['strain_fraction'])} · "
          f"dwell {decimal(p['dwell_s'])} s at {decimal(p['dwell_K'])} K · recovery at {decimal(p['recovery_K'])} K")
    print(f"Reported basis · {p['basis']} · geometry · {p['indentor_geometry']}")
    if "max_set_percent" in report:
        print(f"Compare the reported basis with {decimal(report['max_set_percent'])}%")
    for row in report["observations"]:
        print(f"{decimal(row['recovery_s'])} s · height {bounds(row['height_mm'])} mm")
        if "height_flags" in row:
            print("  Check height ·", ", ".join(row["height_flags"]))
        for key in BASES:
            suffix = " · " + row["against_maximum"] if key == p["basis"] and "against_maximum" in row else ""
            print(f"  {key} · {bounds(row[key]['percent'])}%{suffix}")
        if "against_height" in row:
            print(f"  Fraction of initial height · {bounds(row['height_fraction'])} · {row['against_height']}")
    if "sampled_recovery" in report:
        result = report["sampled_recovery"]
        times = [decimal(v["recovery_s"])+" s" for v in result["possible_first_samples"]]
        if result["can_miss_every_sample"]:
            times.append("no recorded hit")
        print(f"First sample reaching {decimal(result['height_fraction'])} of initial height · " + " or ".join(times))
        print(result["scope"])
    if "crossing" in report:
        crossing_model()["display"](report["crossing"])
    print(report["scope"])
    if "linear_solid" in report:
        model = report["linear_solid"]
        print("Linear solid · free recovery clock", model["recovery_clock_s"], "s")
        for v in model["visits"]:
            print(f"{decimal(v['recovery_s'])} s · predicted mm {bounds(v['height_mm'], 9)} · "
                  f"deflection loss fraction {bounds(v['deflection_fraction'], 9)} · "
                  f"original loss fraction {bounds(v['original_thickness_fraction'], 9)}"
                  + (" · outside measured heights" if v["separated"] else ""))
        print(f"One initial height and stop · {model['joint']} · least extra mm per observation "
              f"{bounds(model['minimum_extra_mm'], 12)}")
        initial, stop = model["example_initial_mm"], model["example_stop_mm"]
        print(f"Example at the upper error bound · initial mm {bounds([initial]*2, 12)} · "
              f"stop mm {bounds([stop]*2, 12)}")
        if "continuous_recovery" in model:
            hit = model["continuous_recovery"]
            when = "only as time tends to infinity" if hit["time_s"] is None else bounds(hit["time_s"], 6)+" s"
            print(f"Modeled first crossing of {decimal(hit['height_fraction'])} · {when}")
        print(model["scope"])
        print(model["next_actions"][0])


def conditioning(rh_percent, hold):
    require(all(isinstance(pair, (tuple, list)) and len(pair) == 2 for pair in (rh_percent, hold)),
            "Supply --rh-percent DRY HUMID and --hold SECONDS K for the conditioning.", MISSING)
    low, high = (number(x, "RH percent", zero=True) for x in rh_percent)
    require(low < high <= 100, "Use dry RH < humid RH, both within 0 to 100 percent.")
    seconds, kelvin = number(hold[0], "hold duration"), number(hold[1], "hold temperature")
    require(kelvin >= 100, "Check hold temperature in K. This reader starts at 100 K.")
    return low, high, seconds, kelvin


def paired(dry_raw, humid_raw, *, rh_percent, hold):
    conditions = conditioning(rh_percent, hold)
    return compare_series(analyze(dry_raw), analyze(humid_raw), conditions)


def compare_series(dry, humid, conditions):
    low, high, seconds, kelvin = conditions
    require(dry["property_keys_sha256"] == humid["property_keys_sha256"], "Property registry changed. Retry.")
    left, right = dry["protocol"], humid["protocol"]
    require(left["basis"] in BASES and right["basis"] in BASES,
            "Establish the reporting basis before comparing two series.", MISSING)
    require(left["specimen"] != right["specimen"] and left["condition"] != right["condition"],
            "Use distinct coupons and identify the two conditioning histories separately.", MISSING)
    for key in ("state", "property", "method_variant", "basis", "indentor_geometry", "dwell_s", "dwell_K",
                "recovery_K"):
        require(left[key] == right[key], f"Unmatched {key} in recovery series.", "FCHEM-ID-POOLED-METHOD",
                "Compare one material state and compression protocol under two conditioning humidities.")
    dry_times, humid_times = ([r["recovery_s"] for r in report["observations"]] for report in (dry, humid))
    require(len(dry_times) >= 2 and dry_times == humid_times,
            "The coupons need the same two or more distinct recovery times.", "FCHEM-PROT-EXTRACT-UNDEFINED",
            "Measure each coupon on the same recovery schedule. No times are interpolated or discarded.")

    contrast = runpy.run_path(str(Path(__file__).with_name("recovery_pair.py")))["paired"]
    result = contrast(dry, humid, left["basis"] == "deflection")
    require(result is not None, "The two strain ranges do not overlap.", "FCHEM-PROT-EXTRACT-UNDEFINED",
            "Check both initial and stop thicknesses or repeat at a common imposed strain.")
    return dict(schema="fchem.recovery-contrast.v1", claim_class="Estimated", admitted=False, grants=[],
                product_verdict="Indeterminate", dry=dry, humid=humid, basis=left["basis"],
                conditioning=dict(dry_RH_percent=str(low), humid_RH_percent=str(high),
                                  hold_s=str(seconds), hold_K=str(kelvin)),
                scope="Conditional on one common imposed strain. Only the recorded coupons and times. "
                      "No prediction at another humidity or attribution of permanent damage.", **result)


def show_pair(report):
    c = report["conditioning"]
    print(f"Estimated · {report['dry']['protocol']['specimen']} at {decimal(c['dry_RH_percent'])}% RH and "
          f"{report['humid']['protocol']['specimen']} at {decimal(c['humid_RH_percent'])}% RH · "
          f"{decimal(c['hold_s'])} s at {decimal(c['hold_K'])} K")
    print(f"Humid minus dry set in percentage points · {report['basis']}")
    for row in report["observations"]:
        print(f"{decimal(row['recovery_s'])} s · {bounds(row['humid_minus_dry_pp'])}")
    gap = report["minimum_max_abs_difference_pp"]
    if report["can_agree_at_all_samples"]:
        print("One pair of reference heights allows equal set at every recorded time.")
    else:
        print(f"Smallest possible maximum absolute gap · {gap} percentage points ({bounds([gap, gap])})")
        times = [decimal(row["recovery_s"]) + " s" for row in report["observations"] if row["example"]["at_maximum"]]
        print(f"The closest pair reaches this gap at {', '.join(times)}.")
    print(f"Product verdict · {report['product_verdict']} · {report['scope']}")


def read_file(name):
    if name == "-":
        return sys.stdin.buffer.read(LIMIT+1)
    path = Path(name)
    require(path.is_file(), "Supply a regular CSV file or - for stdin")
    with path.open("rb") as stream:
        return stream.read(LIMIT+1)


class Arguments(argparse.ArgumentParser):
    def error(self, message):
        raise Refused(message, INVALID, "See --help for the file and optional comparisons.")


class Once(argparse.Action):
    def __call__(self, parser, namespace, values, option_string=None):
        require(getattr(namespace, self.dest) is None, f"Specify {option_string} only once")
        setattr(namespace, self.dest, values)


def main():
    cli = Arguments(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter, allow_abbrev=False)
    cli.add_argument("csv", help="one compression and recovery series or - for stdin")
    cli.add_argument("--height-fraction", action=Once, help="first sampled height at least this fraction of the initial")
    cli.add_argument("--crossing-window", action=Once, nargs=3, metavar=("EARLY_S", "LATE_S", "MAX_MM_S"),
                     help="bound first reach of --height-fraction with this maximum absolute height speed")
    cli.add_argument("--max-set-percent", action=Once, help="hypothetical maximum set in percent on the reported basis")
    cli.add_argument("--linear-solid", action=Once, nargs=3, metavar=("EQUILIBRIUM_PA", "TRANSIENT_PA", "TAU_S"),
                     help="check small isothermal compression against one standard linear solid")
    cli.add_argument("--compare-humid", action=Once, metavar="CSV",
                     help="compare a dry series to a humid coupon at common imposed strain")
    cli.add_argument("--rh-percent", action=Once, nargs=2, metavar=("DRY", "HUMID"),
                     help="relative humidities for the two conditioning holds")
    cli.add_argument("--hold", action=Once, nargs=2, metavar=("SECONDS", "K"),
                     help="common conditioning duration and temperature")
    cli.add_argument("--json", action="store_true", help="include exact intervals and original file digest")
    raw = humid = None
    try:
        args = cli.parse_args()
        if args.compare_humid is not None:
            require(args.linear_solid is None and args.crossing_window is None,
                    "Use --linear-solid and --crossing-window with a single isothermal series.")
            require(args.height_fraction is None and args.max_set_percent is None,
                    "Use --height-fraction and --max-set-percent on individual series.")
            require(args.csv != "-" or args.compare_humid != "-", "Only one series can come from stdin.")
            conditions = conditioning(args.rh_percent, args.hold)
            # Validate the named companion before waiting for the live series.
            if args.csv == "-":
                humid = read_file(args.compare_humid)
                wet = analyze(humid)
                raw = read_file(args.csv)
                dry = analyze(raw)
            else:
                raw = read_file(args.csv)
                dry = analyze(raw)
                humid = read_file(args.compare_humid)
                wet = analyze(humid)
            report = compare_series(dry, wet, conditions)
        else:
            require(args.rh_percent is None and args.hold is None, "Use conditioning options with --compare-humid.")
            options = series_options(args.height_fraction, args.max_set_percent, args.linear_solid, args.crossing_window)
            raw = read_file(args.csv)
            report = analyze_series(raw, *options)
    except (Refused, OSError) as exc:
        if isinstance(exc, OSError):
            exc = Refused(f"Could not read the recovery file ({exc.strerror})")
        if "--json" in sys.argv:
            digest = sha256(raw).hexdigest() if raw is not None and len(raw) <= LIMIT else None
            failure = dict(claim_class="Refused", admitted=False, grants=[], input_sha256=digest,
                           code=exc.code, reason=str(exc), next_actions=[exc.action])
            if humid is not None:
                failure["humid_sha256"] = sha256(humid).hexdigest() if len(humid) <= LIMIT else None
            print(json.dumps(failure, sort_keys=True))
        else:
            print(f"{exc.code} · {exc}\n{exc.action}", file=sys.stderr)
        return 2
    if args.json:
        print(json.dumps(report, sort_keys=True))
    elif args.compare_humid is not None:
        show_pair(report)
    else:
        display(report)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

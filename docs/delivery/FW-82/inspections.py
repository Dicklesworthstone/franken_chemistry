"""Which coating counts can occur together at two inspections?

    inspections.py --gain 1 2 --limit 20 J/m2 --seconds 10 20 --coupon A 30 10 --coupon B 20 missing
    inspections.py --gain 1 2 --files panel.exposure a-wet.tack a-dry.tack b-wet.tack --if B dry clear
    inspections.py --gain 1 2 --panel - --json

One common multiplicative force gain. Fixed area, baseline and separation.
A missing visit may lie on either side of the limit. No population model.
"""
import argparse
import json
import re
import sys
from fractions import Fraction as F
from itertools import pairwise, product
from pathlib import Path

UNITS = {"probe_tack_work": "J/m2", "probe_tack_max_stress": "Pa"}
EVENTS = ("ever", "final", "both")
REFUSAL = "FCHEM-DUR-PATH-LAW-UNDECLARED"
NEXT = ("Recover missing acquisitions at the scheduled visits or resolve the shared calibration. "
        "A later inspection cannot reconstruct an earlier one.")
MAX_COUPONS = 16
MAX_BYTES = 1 << 20
MAX_SEPARATION_M = F(1, 2)
MAX_FORCE_N = F(500)
MAX_AREA_M2 = F(1, 10)
MAX_FILM_M = F(1, 10)
MAX_RATE_M_S = F(1, 2)
MIN_TEMP_K = F(100)


class ForceSignError(ValueError):
    """The withdrawal may have recorded tension with the wrong sign."""


class TraceUnitError(ValueError):
    """A withdrawal field or sample exceeds this tool's SI probe-tack input limits."""

    def __init__(self, reason, next_measurement):
        super().__init__(reason)
        self.next_measurement = next_measurement


def require(condition, message):
    if not condition:
        raise ValueError(message)


MAX_EXPONENT = 30
PLAIN_NUMBER = re.compile(r"[+-]?(?:[0-9]{1,38}(?:/[1-9][0-9]{0,37}|\.[0-9]{1,24})?|\.[0-9]{1,24})")
TRACE_EXPONENT = re.compile(r"([+-]?[0-9]+(?:\.[0-9]+)?)[eE]([+-]?)0*([0-9]{1,2})")


def trace_power(mantissa, sign, digits):
    # tack_documents::exact parses the mantissa as a Rational before scaling.
    # Ignore exponent padding without ever constructing an unbounded integer.
    require(len(mantissa) <= 256 and int(digits) <= MAX_EXPONENT,
            "expected a bounded trace number with an exponent from -30 to 30")
    whole, _, places = mantissa.partition(".")
    places = places.rstrip("0")
    value = int(whole + places)
    require(len(places) <= 38 and abs(value) < 2**128, "out of range trace mantissa")
    base = F(value, 10**len(places))
    scale = 10**int(digits)
    result = base / scale if sign == "-" else base * scale
    for q in (base, result):
        require(-(2**127) <= q.numerator < 2**127 and q.denominator < 2**127,
                "trace number exceeds exact rational limits")
    return result


def number(text, *, scientific=False):
    require(isinstance(text, str), "expected a bounded integer, decimal or fraction")
    if PLAIN_NUMBER.fullmatch(text):
        return F(text)
    if scientific and (match := TRACE_EXPONENT.fullmatch(text)):
        return trace_power(*match.groups())
    raise ValueError("expected a bounded integer, decimal or fraction")


def pair(text, *, scientific=False):
    values = tuple(number(x.strip(), scientific=scientific) for x in text.split(","))
    require(len(values) == 2, "expected two values")
    return values


def label(s):
    require(isinstance(s, str) and s == s.strip() and 0 < len(s.encode()) <= 1024 and s.isprintable(),
            "missing or invalid label")
    return s


def insert(store, key, value):
    require(key not in store, "duplicate field, visit, acquisition, specimen or condition")
    store[key] = value


def fields(text, *multiple):
    """Read only the bounded, two-visit, common-scale subset of the example documents."""
    record = {k: [] for k in multiple}
    for line in text.replace("\r\n", "\n").split("\n"):
        require(line.replace("\t", " ").isprintable(), "control character in panel or withdrawal")
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        k, sep, v = line.partition("=")
        require(sep, "expected key=value")
        k, v = label(k.strip()), label(v.strip())
        if k in multiple:
            record[k].append(v)
        else:
            insert(record, k, v)
    return record


def columns(row, n):
    parts = [label(s.strip()) for s in row.split("|")]
    require(len(parts) == n, f"expected {n} columns")
    return parts


def sign_turned(points, pressure_pa, area):
    """Flag a reversed-sign pull or drifted baseline before reducing a trace.

    Preserves the exact zero-tension drop screen (no pressure floor) when all
    samples are nonpositive, and applies native fchem's `sign_turned` check
    (with its 1,000 Pa pressure floor) when positive samples are present.
    """
    first = points[0][1]
    low = min(force for _, force in points)
    peak = max(force for _, force in points)
    if peak <= 0:
        if first - low > pressure_pa * area / 10:
            return ("has no positive tension and becomes more compressive "
                    "by over a tenth of the contact load during withdrawal.")
        return None
    depth = -low
    noise = max(pressure_pa, F(1000)) * area / 10
    if depth > noise and -first <= depth / 10 and peak <= depth / 2:
        return (f"goes {depth} N below zero (above the {noise} N threshold) "
                f"while peaking at only {peak} N during withdrawal.")
    return None


def sampled_trace(record, area, *, acquisition, baseline_floor=F(0)):
    """Parse a withdrawal after its identity and calibration rows have been read."""
    require(area > 0, "need positive original area")
    r = record.copy()
    points = r.pop("sample")
    require(2 <= len(points) <= 4096, "expected 2 to 4096 withdrawal samples")
    points = [pair(row, scientific=True) for row in points]
    if max(points[0][1], points[-1][1]) > baseline_floor:
        raise TraceUnitError(
            f"{acquisition} must start and end at or below the lowest supported baseline ({baseline_floor} N).",
            "Repeat the pull from compression to a free probe, or measure the unloaded force more closely.",
        )
    for (x, _), (y, _) in pairwise(points):
        require(x >= 0 and y > x, "expected increasing nonnegative separation in metres")
    for key in ("baseline_source", "area_source", "residue", "failure_mode"):
        r.pop(key)
    axes = ("probe_material", "probe_geometry", "probe_surface_finish", "substrate", "contamination")
    method = {k: r.pop(k) for k in (*axes, "calibration_source")}
    for key in ("contact_time_s", "contact_pressure_pa", "relative_humidity", "debond_rate_m_s",
                "temperature_k", "film_thickness_m"):
        if key == "relative_humidity":
            raw = r.pop(key)
            try:
                value = number(raw, scientific=True)
                require(0 <= value <= 1, "humidity outside [0, 1]")
            except ValueError as exc:
                raise TraceUnitError(
                    f"{acquisition} relative_humidity ({raw}) must be a fraction from 0 through 1.",
                    "Check the recorded humidity and enter a fraction. For 50% relative humidity use 0.5 or 1/2.",
                ) from exc
        else:
            value = number(r.pop(key), scientific=True)
            require(value >= 0 if key.startswith("contact_") else value > 0, f"invalid {key}")
        method[key] = value
    require(not r, "unknown withdrawal field")
    if area > MAX_AREA_M2:
        raise TraceUnitError(
            f"{acquisition} original_area_m2 ({area} m²) exceeds this tool's maximum of {MAX_AREA_M2} m².",
            "Enter contact area in m² (e.g. 100 mm² as 0.0001 m² or 1/10000) and resubmit the trace.",
        )
    max_sep = points[-1][0]
    if max_sep > MAX_SEPARATION_M:
        raise TraceUnitError(
            f"{acquisition} sample separation ({max_sep} m) exceeds this tool's maximum of {MAX_SEPARATION_M} m.",
            "Enter withdrawal separation in metres (e.g. 2 mm as 0.002 m) and resubmit the trace.",
        )
    for _, force in points:
        if abs(force) > MAX_FORCE_N:
            raise TraceUnitError(
                f"{acquisition} sample force ({force} N) exceeds this tool's maximum magnitude of {MAX_FORCE_N} N.",
                "Enter withdrawal force in newtons (e.g. 3000 mN as 3 N) and resubmit the trace.",
            )
    if method["film_thickness_m"] > MAX_FILM_M:
        raise TraceUnitError(
            f"{acquisition} film_thickness_m ({method['film_thickness_m']} m) exceeds this tool's maximum of {MAX_FILM_M} m.",
            "Enter film thickness in metres (e.g. 100 µm as 0.0001 m or 1/10000) and resubmit the trace.",
        )
    if method["debond_rate_m_s"] > MAX_RATE_M_S:
        raise TraceUnitError(
            f"{acquisition} debond_rate_m_s ({method['debond_rate_m_s']} m/s) exceeds this tool's maximum of {MAX_RATE_M_S} m/s.",
            "Enter debond rate in m/s (e.g. 1 mm/s as 0.001 m/s or 1/1000) and resubmit the trace.",
        )
    if method["temperature_k"] < MIN_TEMP_K:
        raise TraceUnitError(
            f"{acquisition} temperature_k ({method['temperature_k']} K) is below this tool's minimum of {MIN_TEMP_K} K.",
            "Enter test temperature in kelvin (e.g. 25 °C as 298.15 K) and resubmit the trace.",
        )
    return points, method


def check_sign(points, method, area, *, acquisition):
    # Compare nominal forces before applying any hypothetical shared gain.
    # A genuine unloading can start in compression and relax towards zero.
    sign_problem = sign_turned(points, method["contact_pressure_pa"], area)
    if sign_problem is not None:
        raise ForceSignError(f"{acquisition} {sign_problem}")


def on_trace(record, endpoint, gain, *, acquisition="withdrawal"):
    """Return the nominal positive-tension integral or peak. Both scale linearly here."""
    r = record.copy()
    area = number(r.pop("original_area_m2"), scientific=True)
    require(area > 0 and pair(r.pop("area_support_m2"), scientific=True) == (area, area),
            "need fixed positive original area")
    require(pair(r.pop("force_gain"), scientific=True) == gain
            and pair(r.pop("baseline_offset_n"), scientific=True) == (0, 0)
            and pair(r.pop("separation_gain"), scientific=True) == (1, 1),
            "only the declared shared force gain may vary")
    points, method = sampled_trace(r, area, acquisition=acquisition)
    check_sign(points, method, area, acquisition=acquisition)
    peak = max(force for _, force in points)
    work = F(0)
    for (x, a), (y, b) in pairwise(points):
        # A baseline crossing can add a different denominator to each work
        # segment. Peak stress depends only on the largest recorded force.
        if endpoint == "probe_tack_max_stress":
            continue
        high, low = max(a, b), min(a, b)
        if high > 0:
            # Trapezoid if both forces are positive. Otherwise integrate only the tensile triangle.
            work += (y - x) / 2 * (a + b if low >= 0 else high * high / (high - low))
            require(work.denominator.bit_length() <= 256, "work exceeds supported arithmetic size")
    measure = work if endpoint == "probe_tack_work" else max(F(0), peak)
    return measure / area, method


def from_documents(manifest, documents, gain):
    """Join by acquisition ID, never file order. Check the planned and recorded site independently."""
    p = fields(manifest, "specimen", "checkpoint", "visit", "missing")
    roster = p.pop("specimen")
    require(1 <= len(roster) <= MAX_COUPONS and len(set(roster)) == len(roster), "invalid specimen roster")
    schedule = p.pop("checkpoint")
    require(len(schedule) == 2, "need exactly two scheduled checkpoints")
    t, names = zip(*(columns(row, 2) for row in schedule))
    times = tuple(map(number, t))
    require(names[0] != names[1] and 0 <= times[0] < times[1] == number(p.pop("horizon_s")),
            "need different checkpoints, increasing times and a horizon at the second visit")
    event = p.pop("event")
    require(event in ("first", "terminal", "persistent"), "unknown panel event")
    if event == "persistent":
        require(number(p.pop("dwell_s")) == times[1] - times[0], "dwell must equal the time between inspections")
    origin = p.pop("origin")
    require(origin in ("synthetic-control", "declared-measurement"), "unknown origin")
    endpoint, unit, limit = p.pop("endpoint"), p.pop("unit"), number(p.pop("threshold"))
    require(UNITS.get(endpoint) == unit, "wrong endpoint or unit")
    exposure = p.pop("exposure_protocol")
    info = {"exposure": exposure, "sites": p.pop("site_sampling_premise"),
            "limit_source": p.pop("threshold_source"), "acquisitions": []}
    docs = {}
    for document in documents:
        r = fields(document, "sample")
        insert(docs, r.pop("trace_source"), r)
    visits, reasons, seen, method = {}, {}, set(), None
    for row in p.pop("visit"):
        who, when, site, source = columns(row, 4)
        require((who, site) not in seen, "a specimen cannot reuse a probe site")
        seen.add((who, site))
        require(source in docs, "missing or reused withdrawal")
        r = docs.pop(source)
        require((r.pop("specimen"), r.pop("checkpoint"), r.pop("origin"), r.pop("probe_site"),
                 r.pop("exposure_protocol")) == (who, when, origin, site, exposure),
                "recorded withdrawal differs from the planned acquisition")
        value, axes = on_trace(r, endpoint, gain, acquisition=f"{who} at {when} ({source})")
        require(method is None or method == axes, "different methods or calibration sources")
        method = axes
        insert(visits, (who, when), value)
        info["acquisitions"].append(dict(specimen=who, checkpoint=when, site=site, trace_source=source))
    for row in p.pop("missing"):
        who, when, reason = columns(row, 3)
        insert(visits, (who, when), None)
        reasons[who, when] = reason
    require(not p and not docs and method and set(visits) == set(product(roster, names)),
            "every planned visit needs one withdrawal or an explicit absence, with no extras")
    info["method"] = method
    readings = {who: tuple(visits[who, name] for name in names) for who in roster}
    return dict(origin=origin, unit=unit, limit=limit, names=names, times=times, readings=readings, reasons=reasons,
                gain=gain, event=event, context=info)


def events(a, b):
    return int(a or b), int(b), int(a and b)


def check_export(doc, panel):
    """Reconstruct the Rust example's one-event projection before conditioning on anything."""
    which = {"first": 0, "terminal": 1, "persistent": 2}[panel["event"]]
    unit, limit, gain = panel["unit"], panel["limit"], panel["gain"]
    rows = []
    for who, values in panel["readings"].items():
        visits = []
        for name, t, v in zip(panel["names"], panel["times"], values, strict=True):
            bounds = None if v is None else {"lo": str(v * gain[0]), "hi": str(v * gain[1])}
            visits.append(dict(checkpoint=name, time_s=str(t), support=bounds))
        low = events(*(v is not None and v * gain[0] > limit for v in values))[which]
        high = events(*(v is None or v * gain[1] > limit for v in values))[which]
        rows.append(dict(specimen=who, certain=bool(low), possible=bool(high), inspections=visits))
    a, b = (sum(row[k] for row in rows) for k in ("certain", "possible"))
    expected = dict(protocol="PROT-TACK-01", estimand="instrumental tack in inspected panel", origin=panel["origin"],
                    endpoint=next(k for k, v in UNITS.items() if v == unit), failure_if="strictly-above",
                    threshold=str(limit), unit=unit, event=panel["event"], horizon_s=str(panel["times"][1]),
                    specimen_count=len(rows), certain_count=a, possible_count=b,
                    panel_fraction={"lo": str(F(a, len(rows))), "hi": str(F(b, len(rows)))},
                    specimens=rows, admitted=False, grants=[])
    # JSON equality in Python would accept 1 for true or false for an integer zero.
    require(json.dumps(doc, sort_keys=True) == json.dumps(expected, sort_keys=True),
            "export differs from the supplied documents or the two-inspection contract")


def unique(items):
    out = {}
    for k, v in items:
        insert(out, k, v)
    return out


def read_files(paths):
    remaining = MAX_BYTES
    for path in paths:
        if path == "-":
            raw = sys.stdin.buffer.read(remaining + 1)
        else:
            require(Path(path).is_file(), "need a regular input file or -")
            with open(path, "rb") as src:
                raw = src.read(remaining + 1)
        remaining -= len(raw)
        require(remaining >= 0, "total input exceeds 1 MiB")
        yield raw.decode("utf8")


class Parser(argparse.ArgumentParser):
    def error(self, message):
        raise ValueError(message)


def parse(argv):
    p = Parser(description=__doc__, allow_abbrev=False, formatter_class=argparse.RawDescriptionHelpFormatter)
    source = p.add_mutually_exclusive_group(required=True)
    source.add_argument("--coupon", nargs=3, action="append", metavar=("NAME", "WET", "DRY"),
                        help="nominal values or missing, once per coupon")
    source.add_argument("--files", nargs="+", metavar="FILE", help="panel.exposure and its .tack files")
    source.add_argument("--panel", help="coating_crossing tack-panel JSON file, or - for standard input")
    p.add_argument("--gain", required=True, nargs=2, type=number, metavar=("LO", "HI"),
                   help="assume one shared force gain for every reading, positive range including one")
    p.add_argument("--limit", nargs=2, metavar=("LIMIT", "UNIT"), help="strict upper limit in J/m2 or Pa for --coupon")
    p.add_argument("--seconds", nargs=2, type=number, metavar=("WET", "DRY"), help="inspection times for --coupon")
    p.add_argument("--if", dest="conditions", action="append", nargs=3, default=[],
                   metavar=("NAME", "CHECKPOINT", "CLASS"), help="condition on clear or over, never impute silently")
    p.add_argument("--json", action="store_true")
    flags = [a.partition("=")[0] for a in argv if a.startswith("--") and a not in ("--coupon", "--if")]
    require(len(flags) == len(set(flags)), "only --coupon and --if can repeat")
    args = p.parse_args(argv)
    gain = tuple(args.gain)
    require(0 < gain[0] <= 1 <= gain[1], "the common positive gain interval must include 1")
    if args.coupon:
        require(args.limit and args.seconds and args.limit[1] in UNITS.values(),
                "supply --seconds and --limit in J/m2 or Pa")
        require(0 <= args.seconds[0] < args.seconds[1], "need increasing times")
        require(len(args.coupon) <= MAX_COUPONS, "at most 16 coupons")
        readings = {}
        names = ("wet", "dry")
        for who, a, b in args.coupon:
            insert(readings, label(who), tuple(None if v == "missing" else number(v) for v in (a, b)))
        reasons = {(who, k): "declared missing" for who, row in readings.items()
                   for k, v in zip(names, row) if v is None}
        panel = dict(origin="hypothetical", unit=args.limit[1], limit=number(args.limit[0]), names=names,
                     times=tuple(args.seconds), readings=readings, reasons=reasons, gain=gain, context={})
    else:
        require(not args.limit and not args.seconds, "use the limit and times from the panel")
        if args.panel is not None:
            raw, = read_files([args.panel])
            doc = json.loads(raw, object_pairs_hook=unique)
            require(isinstance(doc, dict), "need an exported object")
            manifest, docs = doc.pop("panel_document"), doc.pop("withdrawal_documents")
            require(isinstance(manifest, str) and isinstance(docs, list) and 1 <= len(docs) <= 2 * MAX_COUPONS
                    and all(isinstance(s, str) for s in docs), "invalid embedded documents")
            panel = from_documents(manifest, docs, gain)
            check_export(doc, panel)
        else:
            require(2 <= len(args.files) <= 1 + 2 * MAX_COUPONS and args.files.count("-") <= 1, "need panel and traces")
            manifest, *docs = read_files(args.files)
            panel = from_documents(manifest, docs, gain)
    values = [v for row in panel["readings"].values() for v in row if v is not None]
    require(values and min(values) >= 0 and panel["limit"] >= 0,
            "need at least one reading. All readings and the threshold must be nonnegative")
    conditions = {}
    for who, when, state in args.conditions:
        require(who in panel["readings"] and when in panel["names"] and state in ("over", "clear"),
                "condition needs a roster member, a checkpoint and clear or over")
        insert(conditions, (who, when), state == "over")
    return panel, conditions, args.json


def regimes(panel, conditions):
    """For a positive reading v, v * g > limit starts strictly AFTER limit/v.

    Classify at the right endpoint. A crossing at the lower boundary needs its
    own singleton. Missing measurements remain free in every gain interval.
    """
    lo, hi = panel["gain"]
    limit = panel["limit"]
    visits = {(who, k): v for who, row in panel["readings"].items() for k, v in zip(panel["names"], row)}
    cuts = {limit / v for v in visits.values() if v and lo <= limit / v < hi}
    start = lo
    closed = True
    for end in sorted(cuts | {hi}):
        flags = {key: None if v is None else v * end > limit for key, v in visits.items()}
        if all(flags[k] is None or flags[k] == state for k, state in conditions.items()):
            flags.update(conditions)
            yield (start, end, closed), flags
        start = end
        closed = False


def joint_counts(panel, flags):
    """Convolve feasible *triples* coupon by coupon without enumerating all complete rosters."""
    feasible = {(0, 0, 0)}
    for who in panel["readings"]:
        values = [flags[who, name] for name in panel["names"]]
        options = [events(a, b) for a, b in product(*[(False, True) if v is None else (v,) for v in values])]
        feasible = {(x + a, y + b, z + c) for x, y, z in feasible for a, b, c in options}
    return feasible


def bounds(counts):
    return {name: (min(col), max(col)) for name, col in zip(EVENTS, zip(*counts), strict=True)}


def alternatives(panel, scenarios, key, state):
    """For each compatible gain range all three counts are monotone in the missing flags."""
    extremes = []
    for _, flags in scenarios:
        if flags[key] is not None and flags[key] != state:
            continue
        for other in (False, True):
            values = {k: state if k == key else other if v is None else v for k, v in flags.items()}
            rows = (events(*(values[who, cp] for cp in panel["names"])) for who in panel["readings"])
            extremes.append(tuple(map(sum, zip(*rows))))
    return bounds(extremes) if extremes else None


def solve(panel, conditions):
    scenarios = list(regimes(panel, conditions))
    require(scenarios, "the conditions contradict the readings or require different force gains")
    counts, slices = set(), []
    for (lo, hi, closed), flags in scenarios:
        allowed = joint_counts(panel, flags)
        counts |= allowed
        slices.append(dict(low=lo, high=hi, include_low=closed, include_high=True, triples=sorted(allowed)))
    limits = bounds(counts)
    questions = []
    visits = []
    for who, row in panel["readings"].items():
        for name, v in zip(panel["names"], row):
            key = who, name
            sides = {flags[key] for _, flags in scenarios}
            choices = [False, True] if None in sides else sorted(sides)
            visits.append(dict(specimen=who, checkpoint=name, nominal=v, missing_reason=panel["reasons"].get(key),
                               assumed=key in conditions, possibilities=["over" if x else "clear" for x in choices]))
            if v == 0 and panel["context"]:
                visits[-1]["limitation"] = ("No positive tension was sampled. Check the force sign and baseline "
                                             "before interpreting this zero.")
            if len(choices) == 1:
                continue
            clear, over = (alternatives(panel, scenarios, key, state) for state in choices)
            decides = [k for k, (a, b) in limits.items() if a < b
                       and all(x[k][0] == x[k][1] for x in (clear, over))]
            questions.append(dict(specimen=who, checkpoint=name, action="recover visit" if v is None else "resolve gain",
                                  if_clear=clear, if_over=over, decides=decides))
    return dict(colour="Estimated", admitted=False, grants=[], origin=panel["origin"],
                threshold=panel["limit"], unit=panel["unit"], failure_if="strictly-above", context=panel["context"],
                endpoint=next(k for k, unit in UNITS.items() if unit == panel["unit"]),
                checkpoints=panel["names"], seconds=panel["times"], common_force_gain=panel["gain"],
                specimen_count=len(panel["readings"]), visits=visits, order=EVENTS, ranges=limits,
                triples=sorted(counts), by_gain=slices, questions=questions, next_measurement=NEXT,
                scope=("Conditional on the supplied data, fresh matched sites, one common force calibration "
                       "and otherwise exact inputs. Missing classifications are unrestricted unless assumed. "
                       "Only the named coupons and the two visits count. Both means over at both inspections. "
                       "No inference about intervening events, perception, mechanisms, population rates or service life."))


def display(report):
    def compact(b):
        return ", ".join(f"{event} {lo}" if lo == hi else f"{event} {lo}–{hi}" for event, (lo, hi) in b.items())

    print(f"Estimated · {report['origin']} · strictly over {report['threshold']} {report['unit']} · "
          f"{report['specimen_count']} coupons")
    print("Inspections at " + " and ".join(f"{n} ({s} s)" for n, s in zip(report["checkpoints"], report["seconds"])))
    if report["context"]:
        print("Limit from " + report["context"]["limit_source"] + ". " + report["context"]["exposure"] + ".")
    for v in report["visits"]:
        why = f"missing ({v['missing_reason']})" if v["nominal"] is None else str(v["nominal"])
        status = " or ".join(v["possibilities"])
        print(f"  {v['specimen']} · {v['checkpoint']} · {why} → {status}" + (" (assumed)" if v["assumed"] else ""))
        if "limitation" in v:
            print("    " + v["limitation"])
    print("\nCounts together · ever, final, both")
    for r in report["by_gain"]:
        a, b = r["low"], r["high"]
        interval = f"{{{a}}}" if a == b else ("[" if r["include_low"] else "(") + f"{a}, {b}]"
        options = r["triples"]
        show = " ".join(map(str, options)) if len(options) <= 12 else f"{len(options)} triples (see --json)"
        print(f"  Common gain {interval} → {show}")
    print("Counts across those possibilities · " + compact(report["ranges"]))
    for q in report["questions"]:
        print(f"\n{q['specimen']} · {q['checkpoint']} · {q['action']}")
        print("  If clear · " + compact(q["if_clear"]))
        print("  If over  · " + compact(q["if_over"]))
        if q["decides"]:
            print("  Either result settles " + ", ".join(q["decides"]) + ".")
        else:
            print("  No single open count is settled under both outcomes.")
    print("\n" + report["scope"])
    if report["questions"]:
        print(NEXT)
    print("No admission or grants.")


def main(argv):
    try:
        panel, assumptions, machine = parse(argv)
        result = solve(panel, assumptions)
    except TraceUnitError as exc:
        print(json.dumps(dict(refusal="FCHEM-PROT-EXTRACT-UNDEFINED", reason=str(exc), admitted=False, grants=[],
                              next_measurement=exc.next_measurement)))
        return 2
    except ForceSignError as exc:
        print(json.dumps(dict(refusal="FCHEM-PROT-EXTRACT-UNDEFINED", reason=str(exc), admitted=False, grants=[],
                              next_measurement="Check the force sign and baseline against a known pull. "
                              "If the instrument records tension as negative, reverse the sign of every force "
                              "sample and resubmit the trace. If uncertain, repeat the withdrawal on a fresh site.")))
        return 2
    except (ValueError, OSError, KeyError, RecursionError) as exc:
        reason = f"required field missing: {exc}" if isinstance(exc, KeyError) else str(exc)
        print(json.dumps(dict(refusal=REFUSAL, reason=reason, admitted=False, grants=[],
                              next_measurement="Supply a complete roster, two visits and a single supported gain. "
                              + NEXT)))
        return 2
    if machine:
        print(json.dumps(result, default=str, indent=2))
    else:
        display(result)
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))

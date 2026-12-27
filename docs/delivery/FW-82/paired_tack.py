"""How did the work and peak stress of two matched withdrawals differ?

    paired_tack.py paired-reference.tack paired-return.tack --shared-calibration "same zero, sensor and punch"

The change is the second reading minus the first. With --dry-control,
subtract the dry film's change from the exposed film's change. One force
zero, both gains and one original area apply to every pull. See PAIRED_TACK.md.
"""
import argparse
import hashlib
import json
import runpy
import sys
from decimal import Decimal, ROUND_CEILING, ROUND_FLOOR, ROUND_HALF_EVEN, localcontext
from fractions import Fraction as F
from itertools import pairwise
from pathlib import Path
from typing import NamedTuple

PANEL = runpy.run_path(str(Path(__file__).with_name("inspections.py")))
UNDEFINED = "FCHEM-PROT-EXTRACT-UNDEFINED"
MISSING = "FCHEM-ID-MISSING-AXIS"
MISMATCH = "FCHEM-ID-POOLED-METHOD"
CALIBRATION = ("baseline_offset_n", "force_gain", "separation_gain", "area_support_m2")
LOCATION = ("origin", "exposure_protocol", "checkpoint", "specimen", "probe_site", "trace_source",
            "baseline_source", "area_source", "failure_mode", "residue")
METHOD_FIX = ("Use fresh sites on matched material, with the same exposure schedule and probe method. "
              "Record the common zero, gains and original area, or reduce each withdrawal separately.")
ZERO = F(0)
ONE = F(1)
MAX_BITS = 8192


class Refused(ValueError):
    def __init__(self, code, reason, fix):
        super().__init__(reason)
        self.code = code
        self.fix = fix


class Pull(NamedTuple):
    points: list
    method: dict
    identity: dict
    area: F
    bounds: dict
    setup: dict


def check(condition, message, fix=METHOD_FIX, code=UNDEFINED):
    if not condition:
        raise Refused(code, message, fix)


def units(points, method, bounds):
    """Apply the calibrated SI checks of fchem tack trace before the sign heuristic."""
    offset = bounds["baseline_offset_n"][0]
    gain = bounds["force_gain"][1]
    stretch = bounds["separation_gain"][1]
    area_min, area_max = bounds["area_support_m2"]
    film = method["film_thickness_m"]
    peak = max(ZERO, max(f for _, f in points) - offset)
    start = points[0][0]
    travel = (points[-1][0] - start) * stretch
    loaded = max((x - start for x, f in points if f > offset and 10 * (f - offset) >= peak), default=ZERO)
    check(150 <= method["temperature_k"] <= 800, "temperature outside 150 to 800 K",
          "Check the temperature in kelvin at the time of each pull.")
    check(film <= F(1, 100) and area_max <= F(1, 100),
          "film exceeds 0.01 m or supported punch area exceeds 0.01 m²",
          "Check the measured thickness in metres and the original probe area in square metres.")
    check(travel <= F(1, 10) and loaded * stretch <= 1000 * film,
          "calibrated travel exceeds 0.1 m or the loaded pull exceeds 1000 film thicknesses",
          "Check displacement in metres, travel gain and film thickness. Verify the last return to baseline.")
    check(peak * gain <= 10_000_000 * area_min, "calibrated peak exceeds 10 MPa",
          "Check newtons, the force zero and gain, and the minimum original probe area in square metres.")


def read(text, role):
    record = PANEL["fields"](text, "sample")
    identity = {name: record[name] for name in LOCATION}
    for key in ("origin", "exposure_protocol", "checkpoint", "specimen", "probe_site", "trace_source"):
        record.pop(key)
    check(identity["origin"] in ("synthetic-control", "declared-measurement"), "unsupported origin")
    identity["sha256"] = hashlib.sha256(text.encode()).hexdigest()
    # Retain the original calibration text for companion-scan replay.
    setup = {k: record[k] for k in ("baseline_source", "area_source", "failure_mode", "residue",
                                     "original_area_m2", *CALIBRATION)}
    area = PANEL["number"](record.pop("original_area_m2"), scientific=True)
    bounds = {name: PANEL["pair"](record.pop(name), scientific=True) for name in CALIBRATION}
    for name, nominal in zip(CALIBRATION, (ZERO, ONE, ONE, area), strict=True):
        lo, hi = bounds[name]
        check(lo <= nominal <= hi and (name == "baseline_offset_n" or lo > 0),
              f"{role} {name} must contain the nominal value and only the offset may be nonpositive",
              "Measure the force zero, both gains and original area. Include 0 N, unit gains and the indicated area.")
    points, method = PANEL["sampled_trace"](
        record, area, acquisition=role, baseline_floor=bounds["baseline_offset_n"][0])
    units(points, method, bounds)
    PANEL["check_sign"](points, method, area, acquisition=role)
    identity["samples"] = len(points)
    return Pull(points, method, identity, area, bounds, setup)


def same_instrument(a, b):
    for key in ("origin", "baseline_source", "area_source"):
        check(a.identity[key] == b.identity[key], f"different {key}", code=MISMATCH)
    for key in a.method:
        check(a.method[key] == b.method[key], f"different {key}", code=MISMATCH)
    check(a.area == b.area and a.bounds == b.bounds, "different areas or calibration supports", code=MISMATCH)


def matched(a, b):
    same_instrument(a, b)
    check(a.identity["exposure_protocol"] == b.identity["exposure_protocol"],
          "different exposure_protocol", code=MISMATCH)
    check(a.identity["trace_source"] != b.identity["trace_source"], "reused acquisition", code=MISMATCH)
    check(any(a.identity[key] != b.identity[key] for key in ("specimen", "probe_site")),
          "a specimen cannot reuse a probe site", code=MISMATCH)


def bounded(x):
    if max(x.numerator.bit_length(), x.denominator.bit_length()) > MAX_BITS:
        raise Refused("FCHEM-WK-BUDGET", "exact work exceeds the arithmetic budget",
                      "Export at instrument precision with the original samples and a supported calibration.")
    return x


def tensile(points, zero):
    """Peak above zero in N and tensile work in J, before applying gains."""
    work = ZERO
    for (x, f), (y, g) in pairwise(points):
        low, high = sorted((f - zero, g - zero))
        if high > 0:
            twice_mean = high + low if low >= 0 else high * high / (high - low)
            work = bounded(work + (y - x) * twice_mean / 2)
    return max(ZERO, max(f for _, f in points) - zero), work


def work_extrema(curves, interval):
    """Sweep the exact signed quadratic, including flat segments and simultaneous kinks."""
    start, stop = interval
    # A rising or falling segment contributes a line until the zero crosses
    # its lower force. Add c*(zero-low)^2 there and subtract c*(zero-high)^2
    # at the upper force. A flat span changes slope in a single step.
    changes = {}
    terms = (ZERO, ZERO, ZERO)

    def add(a, b):
        return tuple(bounded(x + y) for x, y in zip(a, b, strict=True))

    def change(at, delta):
        if start < at < stop:
            changes[at] = add(changes.get(at, (ZERO, ZERO, ZERO)), delta)

    for points, sign in curves:
        for (x, f), (y, g) in pairwise(points):
            low, high = sorted((f, g))
            if high <= start:
                continue
            width = sign * (y - x)
            line = (ZERO, -width, width * (low + high) / 2)
            if low == high:
                terms = add(terms, line)
                change(low, (ZERO, width, -width * low))
                continue
            c = width / (2 * (high - low))
            if low <= start:
                terms = add(terms, (c, -2 * c * high, c * high * high))
            else:
                terms = add(terms, line)
                change(low, (c, -2 * c * low, c * low * low))
            change(high, (-c, 2 * c * high, -c * high * high))

    def candidates():
        p = terms
        left = start
        for right in [*sorted(changes), stop]:
            a, b, c = p
            yield bounded((a * left + b) * left + c), left
            if a:
                vertex = bounded(-b / (2 * a))
                if left < vertex < right:
                    yield bounded((a * vertex + b) * vertex + c), vertex
            if right == stop:
                yield bounded((a * right + b) * right + c), right
                return
            p = add(p, changes[right])
            left = right

    values = candidates()
    small = large = next(values)
    for value in values:
        if value[0] < small[0]:
            small = value
        if value[0] > large[0]:
            large = value
    return small, large


def peak_extrema(curves, interval):
    """A signed sum of clipped peak forces is linear between successive peak forces."""
    lower, upper = interval
    peaks = [(max(f for _, f in points), sign) for points, sign in curves]
    grid = {lower, upper, *(peak for peak, _ in peaks if lower < peak < upper)}
    values = [(sum(sign * max(ZERO, peak - z) for peak, sign in peaks), z) for z in grid]
    return min(values), max(values)


def corrected(raw, bounds, *, high, work):
    """Choose gains by the sign of the difference, reversing the scale for a loss."""
    value, offset = raw
    larger = int(high == (value >= 0))
    gain = bounds["force_gain"][larger]
    stretch = bounds["separation_gain"][larger] if work else ONE
    area = bounds["area_support_m2"][1 - larger]
    return dict(value=bounded(value * gain * stretch / area), baseline_offset_n=offset,
                force_gain=gain, separation_gain=stretch, original_area_m2=area)


def direction(lo, hi, *, difference=False):
    plus, minus, zero = ("positive", "negative", "zero") if difference else ("increased", "decreased", "unchanged")
    if lo == hi == 0:
        return zero
    if lo > 0:
        return plus
    if hi < 0:
        return minus
    if lo == 0:
        return f"{zero} or {plus}"
    if hi == 0:
        return f"{zero} or {minus}"
    return "both signs"


def individual(pull):
    lo, hi = pull.bounds["baseline_offset_n"]
    nominal = tensile(pull.points, ZERO)
    low = tensile(pull.points, hi)
    high = tensile(pull.points, lo)
    report = {}
    for i, name in enumerate(("max_stress_pa", "work_j_m2")):
        report[name] = dict(
            nominal=bounded(nominal[i] / pull.area),
            lo=corrected((low[i], hi), pull.bounds, high=False, work=i == 1)["value"],
            hi=corrected((high[i], lo), pull.bounds, high=True, work=i == 1)["value"])
    return report


MEASURES = (("work_j_m2", "Work per original area", "J/m²"), ("max_stress_pa", "Peak stress", "Pa"))


def change(curves, bounds, name, *, difference=False):
    work = name == "work_j_m2"
    extrema = work_extrema if work else peak_extrema
    low, high = extrema(curves, bounds["baseline_offset_n"])
    lo = corrected(low, bounds, high=False, work=work)
    hi = corrected(high, bounds, high=True, work=work)
    return dict(shared_change=[lo["value"], hi["value"]],
                direction=direction(lo["value"], hi["value"], difference=difference),
                minimum=lo, maximum=hi)


def pair_rows(a, b):
    fixed, changed = individual(a), individual(b)
    result = dict(reference=a.identity, second=b.identity)
    for name, _, _ in MEASURES:
        old, new = fixed[name], changed[name]
        result[name] = dict(
            reference=old, second=new, nominal_change=bounded(new["nominal"] - old["nominal"]),
            separate_intervals=[bounded(new["lo"] - old["hi"]), bounded(new["hi"] - old["lo"])],
            **change(((a.points, -1), (b.points, 1)), a.bounds, name))
    return result


def compare(first, second, shared):
    """Conditional on the caller's declaration of matched film and common calibration."""
    basis = PANEL["label"](shared)
    a, b = read(first, "reference"), read(second, "second")
    matched(a, b)
    return dict(schema="fchem.paired-tack.v1", claim_class="NoClaim", admitted=False, grants=[],
                product_verdict="Indeterminate", source_documents_verified=False, shared_calibration=basis,
                method=a.method, original_area_m2=a.area, calibration=a.bounds,
                **pair_rows(a, b),
                limitations=[
                    "Second minus reference at two fresh sites. Positive tension only, linear between samples.",
                    "One calibration over both traces is a caller declaration. Each endpoint has its own witnesses.",
                    "Separate intervals subtract opposite bounds and can combine incompatible calibrations.",
                    "No sampling uncertainty, mechanism, population, stickiness or service-life inference."])


DRY_FIX = ("Supply two fresh sites on each of two distinct films, with matching before and after visits. "
           "Record separate exposure histories and the same drying schedule for the exposed and dry films.")


def dry_contrast(first, second, control_first, control_second, shared, drying_plan):
    """Subtract the dry arm's change before optimizing over the one instrument correction."""
    basis, plan = PANEL["label"](shared), PANEL["label"](drying_plan)
    a, b = read(first, "exposed before"), read(second, "exposed after")
    c, d = read(control_first, "dry before"), read(control_second, "dry after")
    for x, y in ((a, b), (c, d)):
        matched(x, y)
        check(x.identity["specimen"] == y.identity["specimen"],
              "specimen changed within an arm", DRY_FIX, MISMATCH)
        check(x.identity["checkpoint"] != y.identity["checkpoint"],
              "before and after checkpoints must differ", DRY_FIX, MISMATCH)
    same_instrument(a, c)
    for x, y in ((a, c), (b, d)):
        check(x.identity["checkpoint"] == y.identity["checkpoint"],
              "checkpoints differ between arms", DRY_FIX, MISMATCH)
    for key in ("specimen", "exposure_protocol"):
        check(a.identity[key] != c.identity[key], f"same {key} in exposed and dry arms", DRY_FIX, MISMATCH)
    check(len({p.identity["trace_source"] for p in (a, b, c, d)}) == 4,
          "reused acquisition across arms", DRY_FIX, MISMATCH)

    exposed, dry = pair_rows(a, b), pair_rows(c, d)
    curves = ((a.points, -1), (b.points, 1), (c.points, 1), (d.points, -1))
    adjusted = {}
    for name, _, _ in MEASURES:
        left, right = exposed[name], dry[name]
        e0, e1 = left["shared_change"]
        d0, d1 = right["shared_change"]
        adjusted[name] = dict(
            nominal_change=bounded(left["nominal_change"] - right["nominal_change"]),
            separate_pairs=[bounded(e0 - d1), bounded(e1 - d0)],
            **change(curves, a.bounds, name, difference=True))
    return dict(schema="fchem.dry-control-tack.v1", claim_class="NoClaim", admitted=False, grants=[],
                product_verdict="Indeterminate", source_documents_verified=False, shared_calibration=basis,
                drying_plan=plan, method=a.method, original_area_m2=a.area, calibration=a.bounds,
                exposed=exposed, dry_control=dry, adjusted=adjusted,
                limitations=[
                    "After minus before on exposed film, less after minus before on dry control.",
                    "Each pull uses a fresh site, positive tension only, linear between samples.",
                    "The two histories, matched drying and one calibration for all four are caller declarations.",
                    "Each extreme has its own settings. Separate pairs can combine incompatible corrections.",
                    "No sampling uncertainty, reversibility, mechanism, population, stickiness or service-life inference."])


def shown(x, rounding=ROUND_HALF_EVEN):
    with localcontext() as ctx:
        ctx.prec = 8
        ctx.rounding = rounding
        value = Decimal(x.numerator) / Decimal(x.denominator)
        return str(value)


def span(bounds):
    lo, hi = bounds
    return f"[{shown(lo, ROUND_FLOOR)}, {shown(hi, ROUND_CEILING)}]"


def settings(row):
    for key in ("minimum", "maximum"):
        at = row[key]
        print(f"  {key.capitalize()} at force zero {shown(at['baseline_offset_n'])} N, "
              f"force gain {shown(at['force_gain'])}, travel gain {shown(at['separation_gain'])}, "
              f"area {shown(at['original_area_m2'])} m²")


def display_pair(result):
    for key in ("reference", "second"):
        row = result[key]
        print(f"{key.capitalize()}  {row['specimen']} at {row['checkpoint']}, site {row['probe_site']} "
              f"({row['origin']})")
    print("Common calibration  " + result["shared_calibration"])
    for name, title, unit in MEASURES:
        row = result[name]
        print(f"\n{title} ({unit})")
        for key in ("reference", "second"):
            arm = row[key]
            print(f"  {key.capitalize():<10} {shown(arm['nominal'])} nominal, range {span((arm['lo'], arm['hi']))}")
        print(f"  Change     {shown(row['nominal_change'])} nominal, shared {span(row['shared_change'])} "
              f"({row['direction']})")
        print(f"  Subtracting separate intervals gives {span(row['separate_intervals'])}")
        settings(row)


def display_dry(result):
    print("Drying plan  " + result["drying_plan"])
    print("Common calibration  " + result["shared_calibration"])
    for key, label in (("exposed", "Exposed"), ("dry_control", "Dry control")):
        pair = result[key]
        before, after = pair["reference"], pair["second"]
        print(f"{label}  {before['specimen']} ({before['origin']})  {before['exposure_protocol']}")
        print(f"  {before['checkpoint']} at {before['probe_site']} to {after['checkpoint']} at {after['probe_site']}")
    for name, title, unit in MEASURES:
        print(f"\n{title} ({unit})")
        for key, label in (("exposed", "Exposed"), ("dry_control", "Dry control")):
            row = result[key][name]
            print(f"  {label:<12} {shown(row['reference']['nominal'])} to {shown(row['second']['nominal'])} nominal")
            print(f"  Change       {shown(row['nominal_change'])} nominal, shared {span(row['shared_change'])}")
        row = result["adjusted"][name]
        print(f"  Difference   {shown(row['nominal_change'])} nominal, shared {span(row['shared_change'])} "
              f"({row['direction']})")
        print(f"  Subtracting separate pair ranges gives {span(row['separate_pairs'])}")
        settings(row)


def display(result):
    if "adjusted" in result:
        display_dry(result)
    else:
        display_pair(result)
    print("\nDisplayed bounds round outwards. Use --json for exact values and settings.")
    print("\n".join(result["limitations"]))
    print("Product verdict  Indeterminate")


def main(argv):
    parser = PANEL["Parser"](description=__doc__, allow_abbrev=False, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("reference", help="first complete .tack withdrawal or -")
    parser.add_argument("second", help="comparison withdrawal or -")
    parser.add_argument("--shared-calibration", required=True, action="append", metavar="BASIS",
                        help="why the fresh sites are matched and one correction and punch area apply to all")
    parser.add_argument("--dry-control", nargs=2, action="append", metavar=("BEFORE", "AFTER"),
                        help="matched dry-only .tack files at the two visits, in the same order as the exposed film")
    parser.add_argument("--drying-plan", action="append", metavar="PLAN",
                        help="with --dry-control, state both exposure histories and the matched drying schedule")
    parser.add_argument("--json", action="store_true")
    try:
        args = parser.parse_args(argv)
        if len(args.shared_calibration) != 1:
            raise ValueError("give --shared-calibration once")
        basis = PANEL["label"](args.shared_calibration[0])
        paths = [args.reference, args.second]
        plan = None
        if args.dry_control or args.drying_plan:
            if len(args.dry_control or []) != 1 or len(args.drying_plan or []) != 1:
                raise Refused(MISSING, "give --dry-control BEFORE AFTER and --drying-plan once each", DRY_FIX)
            plan = PANEL["label"](args.drying_plan[0])
            paths.extend(args.dry_control[0])
        if len(set(paths)) != len(paths):
            raise ValueError("need distinct acquisitions and at most one -")
        for path in paths:
            if path != "-" and not Path(path).is_file():
                raise ValueError("need a regular input file or -")
        files = PANEL["read_files"](paths)
        result = compare(*files, basis) if plan is None else dry_contrast(*files, basis, plan)
    except (ValueError, OSError, KeyError) as exc:
        code, reason, fix = "FCHEM-IO-SCHEMA-INVALID", str(exc), METHOD_FIX
        if isinstance(exc, Refused):
            code, fix = exc.code, exc.fix
        elif isinstance(exc, PANEL["TraceUnitError"]):
            code, fix = UNDEFINED, exc.next_measurement
        elif isinstance(exc, PANEL["ForceSignError"]):
            code, fix = UNDEFINED, "Check the force zero and verify positive tension against a known pull."
        elif isinstance(exc, KeyError):
            code, reason = MISSING, f"required field missing: {exc}"
        print(json.dumps(dict(claim_class="Refused", refusal=code, reason=reason, next_measurement=fix,
                              admitted=False, grants=[], product_verdict="Indeterminate")))
        return 2
    if args.json:
        print(json.dumps(result, default=str, allow_nan=False))
    else:
        display(result)
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))

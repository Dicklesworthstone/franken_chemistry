"""Test a first contact against temperature and compliance windows on a measured grid.

Use full-face force in N, the nominal area in mm², both heights in mm and
early temperature in K. See LOADED_TOUCH.md. No scoring of comfort or reuse.
"""
import argparse
from fractions import Fraction as F
from hashlib import sha256
from itertools import product
import json
from pathlib import Path
import runpy
import sys

HERE = Path(__file__).resolve().parent
plate = runpy.run_path(str(HERE / "breathe.py"))
force = runpy.run_path(str(HERE / "firmness.py"))
Invalid, SCHEMA, DOMAIN, POOLED, AXIS = (plate[k] for k in ("Invalid", "SCHEMA", "DOMAIN", "POOLED", "AXIS"))
check, number, span, positive = (plate[k] for k in ("check", "number", "span", "positive"))
coupon_key = plate["coupon_key"]
GUIDE = "See loaded-touch.json and LOADED_TOUCH.md for the first-contact record."
MATCH = "Use the same conditioned cut, probe footprint, load, clock and early readings as in the plate record."
SIZE = 128 * 1024
TEXT = "source material state conditioning contact_condition probe"
FIELDS = ("schema origin " + TEXT + " loading_mm_s temperature_at_s flux_bin_s flux_direction "
          "foam_K probe_K pressure_kPa meter readings")
ROW = "coupon initial_foam_K initial_probe_K force_N unloaded_mm loaded_mm touch_K mean_flux_W_m2"


def keys(row, names, where):
    check(isinstance(row, dict), f"Expected a table for {where}", SCHEMA, GUIDE)
    missing = sorted(set(names.split()) - row.keys())
    check(not missing, f"Missing {', '.join(missing)} for {where}", AXIS, GUIDE)
    check(row.keys() == set(names.split()), f"Unknown field in {where}", SCHEMA, GUIDE)


def decode(raw):
    try:
        return json.loads(raw.decode("utf-8"), object_pairs_hook=plate["unique"], parse_int=plate["reject_number"],
                          parse_float=plate["reject_number"], parse_constant=plate["reject_number"])
    except Invalid as exc:
        raise Invalid(str(exc), exc.code, GUIDE) from exc
    except (ValueError, RecursionError) as exc:
        raise Invalid("Malformed input or repeated JSON key", SCHEMA, GUIDE) from exc


def named(value):
    return plate["named"](value) and value == value.strip()


def reduce_row(row, area, gain, zero):
    keys(row, ROW, "contact")
    check(named(row["coupon"]), "Give a distinct coupon ID", AXIS, GUIDE)
    point = number(row["initial_foam_K"]), number(row["initial_probe_K"])
    check(100 <= point[0] < point[1], "Use kelvin and a warmer probe at first contact", DOMAIN, GUIDE)
    raw = plate["bounds"](row["force_N"])
    check(raw[0] > zero[1], "A contact may have no compressive load", DOMAIN,
          "Resolve the unloaded zero and the positive normal force at the temperature reading.")
    pressure = 1000*gain[0]*(raw[0]-zero[1])/area[1], 1000*gain[1]*(raw[1]-zero[0])/area[0]
    free, loaded = (positive(row, name) for name in ("unloaded_mm", "loaded_mm"))
    check(loaded[1] <= free[0], "A loaded thickness may exceed the unloaded thickness", DOMAIN,
          "Check the direction of loading and bound both thicknesses under the same initial condition.")
    strain = 1-loaded[1]/free[0], 1-loaded[0]/free[1]
    touch = positive(row, "touch_K")
    check(touch[0] >= 100, "Enter the interface temperature in K", DOMAIN, GUIDE)
    return dict(coupon=row["coupon"], initial_K=point, touch_K=touch, mean_flux_W_m2=plate["bounds"](row["mean_flux_W_m2"]),
                force_N=raw, unloaded_mm=free, loaded_mm=loaded, pressure_kPa=pressure, strain=strain,
                compliance_per_kPa=(strain[0]/pressure[1], strain[1]/pressure[0]))


def grid(raw):
    check(0 < len(raw) <= SIZE, "Expected a nonempty file up to 128 KiB", "FCHEM-WK-BUDGET", GUIDE)
    doc = decode(raw)
    keys(doc, FIELDS, "grid")
    check(doc["schema"] == "fchem.loaded-touch.v1" and doc["origin"] in ("synthetic", "reported"),
          "Identify the schema and origin", SCHEMA, GUIDE)
    check(all(named(doc[k]) for k in TEXT.split()) and number(doc["loading_mm_s"]) > 0,
          "Supply the preparation, contact and loading axes", AXIS, GUIDE)
    start, end = plate["bounds"](doc["flux_bin_s"])
    check(0 <= start < end and start <= number(doc["temperature_at_s"]) <= end and
          number(doc["temperature_at_s"]) > 0 and doc["flux_direction"] == "into-foam",
          "Give a signed mean into the foam over a nonempty interval containing the temperature reading", AXIS, GUIDE)
    meter = doc["meter"]
    keys(meter, "source gain unloaded_N area_mm2", "force scale")
    check(named(meter["source"]), "Missing force calibration", AXIS, GUIDE)
    scale = positive(meter, "area_mm2"), positive(meter, "gain"), plate["bounds"](meter["unloaded_N"])
    axes = []
    count = 1
    for name in ("foam_K", "probe_K"):
        check(isinstance(doc[name], list) and doc[name], f"List the declared {name} settings", AXIS, GUIDE)
        count *= len(doc[name])
        check(count <= 64, "At most 64 measured contacts", "FCHEM-WK-BUDGET", GUIDE)
        coordinate = tuple(map(number, doc[name]))
        check(len(set(coordinate)) == len(coordinate), f"Repeated {name} setting", POOLED, GUIDE)
        axes.append(coordinate)
    points = set(product(*axes))
    check(isinstance(doc["readings"], list) and len(doc["readings"]) == len(points),
          "Supply one reading at each declared temperature pair", AXIS, GUIDE)
    rows = [reduce_row(r, *scale) for r in doc["readings"]]
    check({r["initial_K"] for r in rows} == points and len({coupon_key(r["coupon"]) for r in rows}) == len(rows),
          "One distinct first contact per temperature pair is required", POOLED, GUIDE)
    return doc, scale, rows, positive(doc, "pressure_kPa")


def target_pressure(row, pressure, window):
    """Eliminate strain e from e_min <= e <= e_max and C_min*p <= e <= C_max*p."""
    a, b = pressure
    if "required_pressure_kPa" in row:
        p = row["required_pressure_kPa"]
        if not a <= p <= b:
            return None
        a = b = p
    if window is None:
        return a, b
    lo, hi = window
    minimum, maximum = row["strain"]
    if hi > 0:
        a = max(a, minimum/hi)
    elif minimum > 0:
        return None
    if lo > 0:
        b = min(b, maximum/lo)
    return None if a > b else (a, b)


def assess(scale, rows, pressure, trial, *, anchor=None):
    """Check a simultaneous choice of area, force scale, tare and all readings."""
    area, gain, zero = scale
    ceiling, window = trial if trial else (None, None)
    status = "inside"
    restrictions = []
    for row in rows:
        lo, hi = row["touch_K"]
        if ceiling is not None and lo > ceiling:
            return dict(status="outside", conflict=[row["coupon"]], reason="temperature")
        if ceiling is not None and hi >= ceiling:
            status = "unresolved"
        for name, limits in (("pressure_kPa", pressure), ("compliance_per_kPa", window)):
            if limits and force["position"](row[name], limits) != "inside":
                status = "unresolved"
        if "required_pressure_kPa" in row and not pressure[0] <= row["required_pressure_kPa"] <= pressure[1]:
            return dict(status="outside", conflict=[row["coupon"]], reason="pressure outside the requested band")
        band = target_pressure(row, pressure, window)
        if band is None:
            return dict(status="outside", conflict=[row["coupon"]], reason="strain at the requested pressure")
        restrictions.append((row["force_N"], band))

    def constraints(indices):
        # The plate pressure is an assumption even if the trial at that
        # coupon is left out when reducing a conflict.
        if anchor is not None:
            yield anchor["force_N"], anchor["pressure_kPa"]
        for i in indices:
            yield restrictions[i]

    def support(indices):
        return force["scale_support"](area, gain, zero, constraints(indices), stress=True)

    def calibration(result, indices):
        if result is None:
            return None
        lo, hi, tare_min = result
        # For each feasible x, area = 1000*g*x. Both zero bounds are
        # nonincreasing in x, so their outer limits use opposite ends.
        tare_max = min([zero[1]] + [raw[1] - band[0]*lo for raw, band in constraints(indices)])
        return dict(gain=(max(gain[0], area[0]/(1000*hi)), min(gain[1], area[1]/(1000*lo))),
                    unloaded_N=(tare_min, tare_max))

    indices = list(range(len(rows)))
    result = support(indices)
    if result is None:
        # A deletion cannot make a feasible subsystem infeasible. A single pass
        # leaves a conflict that disappears if any one remaining row is omitted.
        for i in reversed(range(len(rows))):
            smaller = [j for j in indices if j != i]
            if support(smaller) is None:
                indices = smaller
        return dict(status="outside", conflict=[rows[i]["coupon"] for i in indices],
                    separate=[dict(coupon=rows[i]["coupon"], calibration=calibration(support([i]), [i]))
                              for i in indices],
                    reason="no common force calibration and loaded area")

    x_lo, x, z = result
    face = min(area[1], 1000*gain[1]*x)
    g = face/(1000*x)
    witness = []
    for row, (raw, band) in zip(rows, restrictions, strict=True):
        indicated = max(raw[0], z + band[0]*x)
        p = (indicated-z)/x
        e = max(row["strain"][0], p*window[0]) if window else row["strain"][0]
        free = max(row["unloaded_mm"][0], row["loaded_mm"][0]/(1-e))
        witness.append(dict(coupon=row["coupon"], indicated_N=indicated, pressure_kPa=p, strain=e,
                            unloaded_mm=free, loaded_mm=free*(1-e), compliance_per_kPa=e/p,
                            touch_K=row["touch_K"][0]))
    return dict(status=status, scale_N_per_kPa=(x_lo, x), calibration=calibration(result, indices),
                witness=dict(area_mm2=face, gain=g, unloaded_N=z, readings=witness))


def on_plate_scale(rows, anchor, limits, zero):
    """Condition the remaining pressure ranges on one exact pressure in the grid."""
    lo, hi, _ = limits
    f0, f1 = anchor["force_N"]
    z0, z1 = zero
    load = anchor["required_pressure_kPa"]
    # At a given x the possible zero lies in [f0-load*x, f1-load*x]
    # intersected with [z0, z1]. Between the two possible changes of active
    # bound each pressure endpoint is affine in 1/x.
    knots = {lo, hi}
    for x in ((f0-z0)/load, (f1-z1)/load):
        if lo < x < hi:
            knots.add(x)
    result = []
    for r in rows:
        if r["coupon"] == anchor["coupon"]:
            result.append(anchor)
            continue
        a, b = r["force_N"]
        p_min = min((a-min(z1, f1-load*x))/x for x in knots)
        p_max = max((b-max(z0, f0-load*x))/x for x in knots)
        e, f = r["strain"]
        result.append(dict(r, pressure_kPa=(p_min, p_max), compliance_per_kPa=(e/p_max, f/p_min)))
    return result


def interval_mean(data, role, interval):
    """Average complete bins on a plate whose clock and coverage were checked by integrate."""
    column = 2 + plate["ROLES"].index(role)
    start, end = interval
    cursor, heat = start, F(0)
    for row in data["contact"]["interval_means_W_m2"]:
        a, b = number(row[0]), number(row[1])
        if a == cursor and b <= end:
            heat += (b-a)*number(row[column])
            cursor = b
            if cursor == end:
                return heat/(end-start)
    raise Invalid("The flux window must contain only whole recorded bins", POOLED, MATCH)


def plate_link(record, doc, rows, scale, pressure, trial):
    """Check declarations at the named contact, without treating them as new readings."""
    data, report = record
    duty = report["duty"]
    samples = report["samples"]
    ids = {r["coupon"] for r in rows}
    matched = [k for k, v in samples.items() if v["coupons"]["contact"] in ids]
    # Require an exact link, but count equivalent spellings as reuse of the same cut.
    overlap = {coupon_key(x) for v in samples.values() for x in v["coupons"].values()} & set(map(coupon_key, ids))
    check(len(matched) == len(overlap) == 1, "Match one contact coupon only", POOLED, MATCH)
    role = matched[0]
    row = samples[role]
    found = row["coupons"]["contact"]
    point = next(r for r in rows if r["coupon"] == found)
    target = (number(duty["initial_foam_K"]), number(duty["initial_probe_K"]))
    check(report["origin"] == doc["origin"] and all(doc[k] == row[k] for k in ("state", "material"))
          and doc["contact_condition"] == duty["contact_condition"] and target == point["initial_K"]
          and number(report["temperature_at_s"]) == number(doc["temperature_at_s"])
          and point["touch_K"] == row["readings"]["touch_K"],
          "Plate and grid refer to different early contacts", POOLED, MATCH)
    check(plate["bounds"](data[role]["residual_J_m2"]) == (0, 0),
          "A full-contact residual cannot be assigned to the early bin", "FCHEM-PROT-EXTRACT-UNDEFINED",
          "Report a resolved early flux bin with no unallocated residual.")
    meter = report["calibration"]
    gain, zero = (plate["bounds"](meter[k]) for k in ("gain", "zero_W_m2"))
    indicated = interval_mean(data, role, plate["bounds"](doc["flux_bin_s"]))
    check(point["mean_flux_W_m2"] == span(
        g*(indicated-z) for g, z in product(gain, zero)), "Early flux interval or calibration differs", POOLED, MATCH)

    face = 10**6 * number(duty["area_m2"])
    load = number(duty["pressure_Pa"])/1000
    e = number(duty["compressive_strain"])
    height = number(report["conditions"]["specimen_thickness_mm"])
    free = height/(1-e)
    area, gain, zero = scale
    fixed = (face, face), gain, zero
    limits = force["scale_support"](*fixed, [(point["force_N"], (load, load))], stress=True)
    check(area[0] <= face <= area[1] and point["loaded_mm"][0] <= height <= point["loaded_mm"][1]
          and point["unloaded_mm"][0] <= free <= point["unloaded_mm"][1] and limits is not None,
          "Recorded force or heights exclude the stated plate area, pressure and strain", POOLED, MATCH)
    # The secondary question fixes just the plate row to the declared load.
    # Keep the raw-grid result independent of this conditional comparison.
    conditional = dict(point, loaded_mm=(height, height), unloaded_mm=(free, free), strain=(e, e),
                       compliance_per_kPa=(e/load, e/load), pressure_kPa=(load, load),
                       required_pressure_kPa=load)
    conditioned = on_plate_scale(rows, conditional, limits, zero)
    ranges = [{k: r[k] for k in ("coupon", "pressure_kPa", "compliance_per_kPa")} for r in conditioned]
    return dict(input_sha256=report["input_sha256"], role=role, coupon=found, pressure_kPa=load,
                strain=e, area_mm2=face, loaded_mm=height, conditional_ranges=ranges,
                at_declared_load=assess(fixed, conditioned, pressure, trial, anchor=conditional))


def trial_limits(limits):
    if limits is None:
        return None
    check(isinstance(limits, (tuple, list)) and len(limits) == 3, "Use three trial limits", SCHEMA, GUIDE)
    try:
        upper, low, high = map(number, limits)
    except Invalid as exc:
        raise Invalid(str(exc), exc.code, GUIDE) from exc
    check(upper >= 100 and 0 <= low <= high, "Check the temperature in K and the compliance limits", DOMAIN, GUIDE)
    return upper, (low, high)


def analyze(raw, limits=None, plate_raw=None):
    trial = trial_limits(limits)
    paired = None if plate_raw is None else plate["measure"](plate_raw)
    return compare(grid_record(raw), trial, paired)


def grid_record(raw):
    try:
        return sha256(raw).hexdigest(), grid(raw)
    except Invalid as exc:
        if exc.action in (plate["GUIDE"], plate["contact"]["CHECK"]):
            raise Invalid(str(exc), exc.code, GUIDE) from exc
        raise


def compare(record, trial, paired):
    digest, (doc, scale, rows, pressure) = record
    answer = dict(schema="fchem.loaded-touch.result.v1", task="TASK-J-A-01-01", origin=doc["origin"],
                  input_sha256=digest, claim_class="Estimated", admitted=False, grants=[],
                  product_verdict="Indeterminate", writes_to_chemdb=False, source_documents_verified=False,
                  axes={k: v for k, v in doc.items() if k != "readings"}, readings=rows,
                  limits=None if trial is None else dict(max_K=trial[0], compliance_per_kPa=trial[1]),
                  comparison=assess(scale, rows, pressure, trial),
                  scope="One calibration, a fixed probe footprint and separate first contacts at the listed settings. "
                        "Secant compliance at this load and time only. No comfort, duty heat or recharge inference.")
    if paired is not None:
        answer["plate"] = plate_link(paired, doc, rows, scale, pressure, trial)
    if answer["comparison"].get("reason") == "temperature":
        answer["next_action"] = "Repeat the early temperature reading on the identified cut and a fresh matched cut."
    else:
        answer["next_action"] = ("Check zero and reference loads spanning the readings on the same footprint. "
                                 "Repeat force and both thicknesses on fresh cuts at the stated time.")
    return answer


def render(x, up=False):
    """Keep input decimals exact. Round nonterminating endpoints outwards."""
    places = 12 if (x*10**12).denominator == 1 else 7
    unit = 10**places
    if x and abs(x)*unit < 1:
        return str(x)
    sign = -1 if up else 1
    q = sign*((x*sign*unit)//1)
    digits = f"{abs(q)//unit}.{abs(q)%unit:0{places}d}".rstrip("0").rstrip(".")
    return ("-" if q < 0 else "") + digits


def describe(value):
    a, b = render(value[0]), render(value[1], True)
    return a if a == b else f"[{a}, {b}]"


def display(result):
    axes = result["axes"]
    limits = result["limits"]
    lines = [f"Estimated · {result['origin']} · {axes['material']} · product Indeterminate",
             f"At {axes['temperature_at_s']} s · pressure {'–'.join(axes['pressure_kPa'])} kPa · "
             f"mean flux over {'–'.join(axes['flux_bin_s'])} s, positive into foam"]
    if limits:
        lines.append(f"Trial · at most {render(limits['max_K'])} K · compliance "
                     f"{describe(limits['compliance_per_kPa'])} per kPa")
    for r in result["readings"]:
        a, b = r["initial_K"]
        lines.append(f"{r['coupon']} · foam {render(a)} K, probe {render(b)} K · {describe(r['touch_K'])} K at contact · "
                     f"{describe(r['mean_flux_W_m2'])} W/m² · {describe(r['pressure_kPa'])} kPa · "
                     f"{describe(r['compliance_per_kPa'])} per kPa")

    def comparison(label, item):
        if "conflict" in item:
            note = [f"{label} · outside · {item['reason']} · {', '.join(item['conflict'])}"]
            for cut in item.get("separate", []):
                c = cut["calibration"]
                info = (f"gain {describe(c['gain'])}, zero {describe(c['unloaded_N'])} N"
                        if c else "no compatible calibration")
                note.append(f"  {cut['coupon']} alone · {info}")
            return "\n".join(note)
        w, c = item["witness"], item["calibration"]
        return (f"{label} · {item['status']} · gain {describe(c['gain'])}, zero {describe(c['unloaded_N'])} N\n"
                f"  One compatible setting · gain {w['gain']}, zero {w['unloaded_N']} N, area {w['area_mm2']} mm²")

    lines.append(comparison("Joint trial" if limits else "Pressure only", result["comparison"]))
    if "plate" in result:
        p = result["plate"]
        lines.append(comparison(f"If {p['coupon']} carried {render(p['pressure_kPa'])} kPa", p["at_declared_load"]))
        for r in p["conditional_ranges"]:
            lines.append(f"  {r['coupon']} · {describe(r['pressure_kPa'])} kPa · "
                         f"{describe(r['compliance_per_kPa'])} per kPa")
    return "\n".join(lines + [result["scope"], result["next_action"]])


def read(path, limit):
    if path == "-":
        return sys.stdin.buffer.read(limit + 1)
    file = Path(path)
    check(file.is_file(), "Use a regular file or - for standard input", SCHEMA, GUIDE)
    with file.open("rb") as stream:
        return stream.read(limit + 1)


def read_plate(path):
    return plate["measure"](read(path, plate["LIMIT"]))


def read_replay(path, schema):
    saved = read(path, 8*SIZE)
    check(len(saved) <= 8*SIZE, "Replay exceeds 1 MiB", "FCHEM-WK-BUDGET", GUIDE)
    doc = decode(saved)
    check(isinstance(doc, dict) and doc.get("schema") == schema, "Saved answer has the wrong schema",
          "FCHEM-GYM-REPLAY-DIFFERS", GUIDE)
    return json.dumps(doc, sort_keys=True)


class Parser(argparse.ArgumentParser):
    def error(self, message):
        raise Invalid(message, SCHEMA, "Use --help for the grid, plate and trial options.")


def main(argv):
    cli = Parser(description=__doc__, allow_abbrev=False)
    once = force["Once"]
    cli.add_argument("grid", help="first-contact grid JSON or -")
    cli.add_argument("--plate", action=once, help="optional foam-plate.json with one matching contact or -")
    cli.add_argument("--limits", nargs=3, action=once, metavar=("MAX_K", "C_MIN", "C_MAX"),
                     help="trial contact temperature ceiling and strain per kPa limits")
    cli.add_argument("--replay", action=once, help="recompute and compare the full JSON result")
    cli.add_argument("--json", action="store_true", help="include exact ranges and a compatible set of readings")
    try:
        args = cli.parse_args(argv)
        check((args.grid, args.plate, args.replay).count("-") <= 1, "Only one input may use stdin", SCHEMA, GUIDE)
        trial = trial_limits(args.limits)
        schema = "fchem.loaded-touch.result.v1"
        saved = None if args.replay in (None, "-") else read_replay(args.replay, schema)
        paired = None if args.plate in (None, "-") else read_plate(args.plate)
        record = grid_record(read(args.grid, SIZE))
        if args.plate == "-":
            paired = read_plate("-")
        result = compare(record, trial, paired)
        report = json.dumps(result, default=str, sort_keys=True)
        if args.replay is not None:
            if args.replay == "-":
                saved = read_replay("-", schema)
            check(saved == report, "Saved answer differs",
                  "FCHEM-GYM-REPLAY-DIFFERS", "Use the original inputs, trial limits and unedited report.")
            if not args.json:
                print("Replay matched.")
        print(report if args.json else display(result))
    except (Invalid, force["Refused"], OSError) as exc:
        if isinstance(exc, OSError):
            exc = Invalid(f"Input read failed ({exc.strerror})", SCHEMA, GUIDE)
        if isinstance(exc, force["Refused"]):
            exc = Invalid(str(exc), SCHEMA, GUIDE)
        if "--json" in argv:
            print(json.dumps(dict(claim_class="Refused", code=exc.code, reason=str(exc),
                                  next_actions=[exc.action], admitted=False, grants=[])))
        else:
            print(f"{exc.code} · {exc}\n{exc.action}", file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

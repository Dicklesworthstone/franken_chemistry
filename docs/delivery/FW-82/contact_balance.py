"""Can the same two heat meters close both foam contacts?

Use the paired front-plate file, rear flux bins and independent changes in
sensible and transition heat. Try --min-gains with --tolerance to check
front and melting gains together. With --hot-shape, check matched free-edge
cuts above the end of melting. Add --touch-grid to test one recorded flux
window against the same balances. See CONTACT_BALANCE.md and HOT_SHAPE.md.
No reconstructed PCM reading, protocol qualification or product score.
"""
import argparse
from fractions import Fraction as F
from hashlib import sha256
from itertools import combinations, product
import json
from pathlib import Path
import runpy
import sys

touch = runpy.run_path(str(Path(__file__).with_name("loaded_touch.py")))
shape = runpy.run_path(str(Path(__file__).with_name("hot_shape.py")))
gains = runpy.run_path(str(Path(__file__).with_name("contact_gains.py")))
plate = touch["plate"]
Invalid, SCHEMA, DOMAIN, POOLED, AXIS = (touch[k] for k in ("Invalid", "SCHEMA", "DOMAIN", "POOLED", "AXIS"))
bounds, number, positive, span, difference = (plate[k] for k in ("bounds", "number", "positive", "span", "difference"))
ROLES = plate["ROLES"]
PHASES = ("matrix_J_m2", "solid_J_m2", "liquid_J_m2")
GUIDE = "Use contact-balance.json and CONTACT_BALANCE.md. Supply an independent reading for each channel."
REPEAT = ("Check polarity and unloaded zero on both faces. Repeat synchronized flux, temperature and phase "
          "measurements on the same contacts. Account separately for edge losses and mechanical work.")


def check(ok, reason, code=DOMAIN):
    plate["check"](ok, reason, code, GUIDE)


def total(*pairs):
    return tuple(map(sum, zip(*pairs, strict=True)))


def corrected(gain, zero, signal):
    return span(g*(a-z) for g, a, z in product(gain, signal, zero))


def minimum(planes, xs, ys):
    """Minimize the largest a*x + b*y + c on a gain rectangle, in rationals."""
    # Within a region of constant ordering the objective is affine. Its
    # minimum occurs at a corner, a tie meeting a side or a crossing of ties.
    lines = {(1, 0, -x) for x in xs} | {(0, 1, -y) for y in ys}
    for p, q in combinations(planes, 2):
        a, b, c = (v-w for v, w in zip(p, q, strict=True))
        if a or b:
            lines.add((a, b, c))
    best = None
    for (a, b, c), (d, e, f) in combinations(lines, 2):
        det = a*e - b*d
        if not det:
            continue
        x, y = (b*f - c*e)/det, (c*d - a*f)/det
        if xs[0] <= x <= xs[1] and ys[0] <= y <= ys[1]:
            option = max(i*x + j*y + k for i, j, k in planes), x, y
            if best is None or option < best:
                best = option
    return best


def align(front, rear, storage):
    """Find the least attainable worst absolute mismatch and two common zeros."""
    gx, zx, fs = front
    gy, zy, rs = rear
    # Let d = y*z_rear - x*z_front. A cut with indicated heats f,r and
    # storage s has residual x*f - y*r + d - s. For a tolerance t the
    # permissible d lies between two lines, widened by ±t only on cuts.
    lower = [(-zx[1], zy[0], F(0), 0)]
    upper = [(-zx[0], zy[1], F(0), 0)]
    for f, r, s in zip(fs, rs, storage, strict=True):
        lower.append((-f[1], r[0], s[0], 1))
        upper.append((-f[0], r[1], s[1], 1))
    # Every lower bound must be below every upper bound for one common d.
    planes = {(F(0), F(0), F(0))}
    for (a, b, c, i), (u, v, w, j) in product(lower, upper):
        if i+j:
            planes.add(((a-u)/(i+j), (b-v)/(i+j), (c-w)/(i+j)))
    t, x, y = minimum(planes, gx, gy)
    d = max(a*x+b*y+c-i*t for a, b, c, i in lower)
    z_front = max(zx[0], (y*zy[0]-d)/x)
    z_rear = (d+x*z_front)/y
    return t, (x, z_front), (y, z_rear)


def readings(row, f, r, first, second):
    """Recover component readings at the closest residual for fixed meters."""
    (x, a), (y, b) = first, second
    lo, hi = row["stored_J_m2"]
    low, high = x*(f[0]-a) - y*(r[1]-b) - hi, x*(f[1]-a) - y*(r[0]-b) - lo
    target = min(high, max(low, F(0)))
    # Walk from the lowest residual to the highest. Front increases while
    # rear and each storage contribution decrease over their own support.
    w = (target-low)/(high-low) if high > low else F(0)
    front = f[0] + w*(f[1]-f[0])
    rear = r[1] - w*(r[1]-r[0])
    parts = {k: row[k][1] - w*(row[k][1]-row[k][0]) for k in (*PHASES, "latent_J_m2")}
    latent = parts["latent_J_m2"]
    mass, enthalpy = gains["transition"](row, latent)
    return dict(coupon=row["coupon"], front_indicated_J_m2=front, rear_indicated_J_m2=rear,
                front_J_m2=x*(front-a), rear_J_m2=y*(rear-b), **parts,
                melted_kg_m2=mass, transition_J_kg=enthalpy, residual_J_m2=target)


def balance_record(raw, paired=None):
    try:
        return storage(raw, paired)
    except Invalid as exc:
        raise Invalid(str(exc), exc.code, GUIDE) from exc


def storage(raw, paired):
    check(0 < len(raw) <= plate["LIMIT"], "Supply a heat record up to 512 KiB", "FCHEM-WK-BUDGET")
    data = touch["decode"](raw)
    fields = plate["fields"]
    fields(data, "schema origin source plate_sha256 contact_s area_m2 rear reference candidate", "paired heat")
    check(data["schema"] == "fchem.contact-balance.v1" and touch["named"](data["source"]),
          "Identify the source and balance format", SCHEMA)
    check(data["origin"] in ("synthetic", "reported") and plate["digest_id"](data["plate_sha256"]),
          "Identify the original plate and its origin", POOLED)
    duration = number(data["contact_s"])
    check(duration > 0 and number(data["area_m2"]) > 0, "Require a positive contact time and area", AXIS)
    if paired is not None:
        check_link(data, paired[1])
    rear = data["rear"]
    fields(rear, "meter flux_columns interval_means_W_m2", "rear")
    check(rear["flux_columns"] == plate["FLUX_COLUMNS"], "Rear bin columns differ", AXIS)
    meter = rear["meter"]
    fields(meter, "source direction gain zero_W_m2", "rear meter")
    check(touch["named"](meter["source"]) and meter["direction"] == "out-of-foam",
          "Identify a second independent meter with positive flux out of the back", AXIS)
    gain = positive(meter, "gain")
    zero = tuple(duration*x for x in bounds(meter["zero_W_m2"]))
    areas = plate["contact"]["integrate"](rear["interval_means_W_m2"], duration)
    signals = []
    samples = {}
    for role, area in zip(ROLES, areas, strict=True):
        row = data[role]
        fields(row, "coupon rear_residual_J_m2 sensible_source matrix_J_m2 solid_J_m2 liquid_J_m2 "
               "transition_source melted_kg_m2 transition_J_kg", role)
        check(touch["named"](row["coupon"]), "Name the contact coupon", AXIS)
        check(all(touch["named"](row[k]) for k in ("sensible_source", "transition_source")),
              "Identify both storage measurements", AXIS)
        signals.append(tuple(area+x for x in bounds(row["rear_residual_J_m2"])))
        phases = {k: bounds(row[k]) for k in PHASES}
        mass, h = bounds(row["melted_kg_m2"]), positive(row, "transition_J_kg")
        check(mass[0] >= 0, "Require nonnegative melted mass on a heating path")
        latent = mass[0]*h[0], mass[1]*h[1]
        sensible = total(*phases.values())
        samples[role] = dict(coupon=row["coupon"], **phases, melted_kg_m2=mass, transition_J_kg=h,
                             rear_J_m2=corrected(gain, zero, signals[-1]), sensible_J_m2=sensible,
                             latent_J_m2=latent, stored_J_m2=total(sensible, latent))
    check(len({plate["coupon_key"](x["coupon"]) for x in samples.values()}) == len(ROLES),
          "Use distinct coupons for the two heat records", POOLED)
    return sha256(raw).hexdigest(), data, (gain, zero, signals), samples


def check_link(data, report):
    duty = report["duty"]
    duration = number(duty["contact_s"])
    check(data["plate_sha256"] == report["input_sha256"] and data["origin"] == report["origin"]
          and duration == number(data["contact_s"]) and number(data["area_m2"]) == number(duty["area_m2"]),
          "Use the original plate bytes, origin, dwell and loaded area", POOLED)


def trial_options(tolerance, min_gains):
    try:
        if tolerance is not None:
            tolerance = number(tolerance)
            check(tolerance >= 0, "The trial bound in J/m² must be nonnegative")
        if min_gains is not None:
            check(tolerance is not None, "Give --tolerance for a paired gain comparison", AXIS)
            check(isinstance(min_gains, (list, tuple)) and len(min_gains) == 2,
                  "Give minimum front and latent gains in J/m²", SCHEMA)
            min_gains = tuple(map(number, min_gains))
    except Invalid as exc:
        raise Invalid(str(exc), exc.code, GUIDE) from exc
    return tolerance, min_gains


def grid_options(supplied, tolerance, limits):
    check(supplied or limits is None, "Give --touch-grid with --touch-limits", AXIS)
    check(not supplied or tolerance is not None, "Give --tolerance to condition a flux window", AXIS)
    return touch["trial_limits"](limits)


def analyze(raw, plate_raw, tolerance=None, *, hot_raw=None, limits=None, min_gains=None,
            touch_raw=None, touch_limits=None):
    tolerance, min_gains = trial_options(tolerance, min_gains)
    window = grid_options(touch_raw is not None, tolerance, touch_limits)
    paired = plate["measure"](plate_raw)
    loaded = None if touch_raw is None else touch["compare"](touch["grid_record"](touch_raw), window, paired)
    result = balance(balance_record(raw, paired), paired, tolerance, min_gains, loaded)
    trial = None if limits is None else shape["trial_limits"](touch, limits)
    hot = None if hot_raw is None else hot_record(hot_raw)
    return with_hot(result, paired[0], hot, trial)


def conditioned_flux(result, loaded, original, front, rear, rows, duration, tolerance, min_gains):
    link = loaded["plate"]
    role, coupon = link["role"], link["coupon"]
    interval = loaded["axes"]["flux_bin_s"]
    indicated = touch["interval_mean"](original, role, bounds(interval))
    observed = next(r["mean_flux_W_m2"] for r in loaded["readings"] if r["coupon"] == coupon)
    report = dict(role=role, coupon=coupon, flux_bin_s=interval, indicated_W_m2=indicated,
                  observed_W_m2=observed, compatible_W_m2=None, endpoint_readings=None,
                  scope="Conditional on both heat balances and any requested gain floors. "
                        "Force, compliance and temperature trials are separate.")
    if result["minimum_worst_J_m2"] > tolerance:
        return dict(report, status="inconsistent", next_action=REPEAT)
    if min_gains is not None and not result["paired_gains"]["compatible"]:
        return dict(report, status="outside", next_action="Check independent melting and face heat readings "
                    "against both floors at the stated tolerance.")
    values, endpoints = gains["window_flux"](front, rear, rows, PHASES, duration, tolerance, min_gains, indicated)
    return dict(report, status="compatible", compatible_W_m2=values, endpoint_readings=endpoints,
                next_action="Check the common gain and unloaded zero independently over the full contact.")


def check_coupons(samples, report):
    for role, row in samples.items():
        check(report["samples"][role]["coupons"]["contact"] == row["coupon"],
              "Match storage to the contact coupon", POOLED)


def balance(record, paired, tolerance, min_gains, loaded=None):
    digest, data, rear, samples = record
    original, report = paired
    check_link(data, report)
    check_coupons(samples, report)
    front = plate["contact_signals"](original, number(data["contact_s"]))
    for role, row in samples.items():
        sample = report["samples"][role]
        heat = sample["readings"]["front_J_m2"]
        row.update(material=sample["material"], state=sample["state"], front_J_m2=heat,
                   residual_J_m2=difference(heat, total(row["rear_J_m2"], row["stored_J_m2"])))
    ref, cand = (samples[k] for k in ROLES)
    change = {k: difference(cand[k], ref[k]) for k in (*PHASES, "sensible_J_m2", "latent_J_m2", "stored_J_m2")}
    change["front_J_m2"] = report["candidate_minus_reference"]["front_J_m2"]
    # Equal integration times. Subtract indicated integrals before applying
    # one gain. The zero of the corresponding meter cancels on each face.
    gain, _, signals = rear
    change["rear_J_m2"] = corrected(gain, (F(0),), difference(signals[1], signals[0]))
    change["residual_J_m2"] = difference(change["front_J_m2"], total(change["stored_J_m2"], change["rear_J_m2"]))
    closest, a, b = align(front, rear, [samples[k]["stored_J_m2"] for k in ROLES])
    worst = max(abs(x) for r in samples.values() for x in r["residual_J_m2"])
    duration = number(data["contact_s"])
    witness = dict(front_gain=a[0], front_zero_W_m2=a[1]/duration, rear_gain=b[0], rear_zero_W_m2=b[1]/duration,
                   samples={role: readings(samples[role], f, r, a, b)
                            for role, f, r in zip(ROLES, front[2], rear[2], strict=True)})
    trial = None
    if tolerance is not None:
        position = "outside" if closest > tolerance else "inside" if worst < tolerance else "unresolved"
        trial = dict(absolute_tolerance_J_m2=tolerance, status=position)
    result = dict(schema="fchem.contact-balance.result.v1", task="TASK-J-A-01-02", claim_class="Estimated",
                  admitted=False, grants=[], writes_to_chemdb=False, product_verdict="Indeterminate",
                  source_documents_verified=False, origin=data["origin"], input_sha256=digest,
                  plate_sha256=report["input_sha256"], duty=report["duty"], source=data["source"],
                  plate_source=report["source"], front_meter=report["calibration"], rear_meter=data["rear"]["meter"],
                  storage_sources={k: {name: data[k][name] for name in ("sensible_source", "transition_source")}
                                   for k in ROLES},
                  samples=samples, candidate_minus_reference=change, minimum_worst_J_m2=closest,
                  maximum_worst_J_m2=worst, closest_readings=witness, trial=trial,
                  scope="One dwell. Storage is independently supplied. No inference of capacity, repeat use or "
                        "comfort. The closest readings are possible settings, not a correction to the data.",
                  next_action=REPEAT)
    if min_gains is not None:
        result["paired_gains"] = gains["compare"](front, rear, (ref, cand), PHASES, duration, tolerance, min_gains)
    if loaded is not None:
        result["loaded_touch"] = loaded
        result["conditioned_flux"] = conditioned_flux(result, loaded, original, front, rear, (ref, cand),
                                                      duration, tolerance, min_gains)
    return result


def hot_record(raw):
    try:
        check(0 < len(raw) <= touch["SIZE"], "Hot record exceeds 128 KiB or is empty", "FCHEM-WK-BUDGET")
        return sha256(raw).hexdigest(), shape["prepare"](touch, touch["decode"](raw))
    except Invalid as exc:
        if exc.action in (shape["HOT"], shape["CONTROL"]):
            raise
        raise Invalid(str(exc), exc.code, shape["GUIDE"]) from exc


def distinct_cuts(readings, hot):
    key = plate["coupon_key"]
    ids = {key(r["coupon"]) for r in readings}
    plate["check"](all(key(hot[k]["coupon"]) not in ids for k in ROLES),
                   "Use fresh hot sister cuts distinct from all grid coupons", POOLED, shape["GUIDE"])


def with_hot(result, original, record, limits):
    if record is None:
        check(limits is None, "Give --hot-shape to try heat, shape and release limits", AXIS)
    else:
        digest, prepared = record
        if "loaded_touch" in result:
            distinct_cuts(result["loaded_touch"]["readings"], prepared["record"])
        hot = shape["assess"](touch, prepared, result, original, limits)
        result["hot_shape"] = dict(input_sha256=digest, **hot)
    return result


def display(result):
    show = touch["describe"]
    lines = [f"Estimated · {result['origin']} · product Indeterminate · {result['duty']['contact_s']} s",
             "J/m² · front in − sensible − latent − rear out = residual"]
    for k, row in [*result["samples"].items(), ("Candidate minus reference", result["candidate_minus_reference"])]:
        label = f"{row['coupon']} · {row['material']}" if "coupon" in row else k
        values = " − ".join(f"({show(row[key+'_J_m2'])})" for key in ("front", "sensible", "latent", "rear"))
        lines.append(f"{label} · {values} = {show(row['residual_J_m2'])}")
        lines.append("  Sensible · " + " · ".join(f"{n.split('_')[0]} {show(row[n])}" for n in PHASES))
    a, b = result["minimum_worst_J_m2"], result["maximum_worst_J_m2"]
    lines.append(f"Worst absolute residual across the two cuts · smallest {a}, largest {b} J/m²")
    if (trial := result["trial"]) is not None:
        lines.append(f"Trial bound {touch['render'](trial['absolute_tolerance_J_m2'])} J/m² · {trial['status']}")
    lines.extend((result["scope"], result["next_action"]))
    if "paired_gains" in result:
        lines.extend(gains["display"](result["paired_gains"], show))
    if "loaded_touch" in result:
        lines.append(touch["display"](result["loaded_touch"]))
        flux = result["conditioned_flux"]
        values = flux["compatible_W_m2"]
        detail = f"{show(values)} W/m²" if values else f"no compatible range ({flux['status']})"
        lines.append(f"{flux['coupon']} · mean over {'–'.join(flux['flux_bin_s'])} s · "
                     f"observed {show(flux['observed_W_m2'])} W/m² · with heat constraints {detail}")
        lines.extend((flux["scope"], flux["next_action"]))
    if "hot_shape" in result:
        lines.extend(shape["display"](result["hot_shape"], show))
    return "\n".join(lines)


class Parser(argparse.ArgumentParser):
    def error(self, message):
        raise Invalid(message, SCHEMA, "Use --help for the two inputs and optional trial bound.")


def read_grid(path):
    try:
        return touch["grid_record"](touch["read"](path, touch["SIZE"]))
    except OSError as exc:
        raise Invalid(f"Touch grid read failed ({exc.strerror})", SCHEMA, touch["GUIDE"]) from exc


def match_grid(grid, heat, hot):
    """Reject fixed grid contradictions even while the plate is still live."""
    doc, scale, rows, _ = grid[1]
    key = plate["coupon_key"]
    ids = {r["coupon"] for r in rows}
    contacts = {heat[k]["coupon"] for k in ROLES}
    area = 10**6 * number(heat["area_m2"])
    check(doc["origin"] == heat["origin"] and scale[0][0] <= area <= scale[0][1]
          and number(doc["flux_bin_s"][1]) <= number(heat["contact_s"])
          and len(ids & contacts) == len(set(map(key, ids)) & set(map(key, contacts))) == 1,
          "Match one balance contact, origin, area and clock to the loaded grid", POOLED)
    if hot is not None:
        role = next(k for k in ROLES if heat[k]["coupon"] in ids)
        check(all(hot[role][k] == doc[k] for k in ("material", "state")),
              "Match the hot cut preparation to the grid", POOLED)


def read_records(args, hot, grid, window):
    """Check everything the fixed records can decide before reading the one live input."""
    data = None if hot is None else hot[1]["record"]
    paired = None if args.plate == "-" else touch["read_plate"](args.plate)
    if data is not None and "-" in (args.balance, args.touch_grid):
        shape["match_plate"](plate, data, paired[0])
    if grid is not None and data is not None and "-" in (args.balance, args.plate):
        distinct_cuts(grid[1][2], data)
    loaded = None if grid is None or paired is None else touch["compare"](grid, window, paired)
    record = balance_record(touch["read"](args.balance, plate["LIMIT"]), paired)
    digest, heat, _, samples = record
    if data is not None and "-" in (args.plate, args.touch_grid):
        shape["match_balance"](plate, data, digest, heat["origin"], {k: samples[k]["coupon"] for k in ROLES})
    if paired is None:
        if grid is not None:
            match_grid(grid, heat, data)
        paired = touch["read_plate"]("-")
    if args.touch_grid == "-":
        check_coupons(samples, paired[1])
        grid = read_grid("-")
    if grid is not None and loaded is None:
        loaded = touch["compare"](grid, window, paired)
    return record, paired, loaded


def main(argv):
    parser = Parser(description=__doc__, allow_abbrev=False)
    once = touch["force"]["Once"]
    parser.add_argument("plate", help="original paired foam-plate.json or -")
    parser.add_argument("balance", help="independent signed rear and stored heat record or -")
    parser.add_argument("--tolerance", action=once, metavar="J_PER_M2", help="trial absolute closure error per cut")
    parser.add_argument("--min-gains", action=once, nargs=2, metavar=("FRONT", "LATENT"),
                        help="with --tolerance, try both candidate minus reference floors in J/m² together")
    parser.add_argument("--touch-grid", action=once, metavar="FILE",
                        help="with --tolerance, constrain one loaded contact mean by both heat balances")
    parser.add_argument("--touch-limits", action=once, nargs=3, metavar=("MAX_K", "C_MIN", "C_MAX"),
                        help="with --touch-grid, separately try temperature and compliance per kPa limits")
    parser.add_argument("--hot-shape", action=once, metavar="FILE", help="hot sister cuts and collector controls")
    parser.add_argument("--limits", action=once, nargs=3, metavar=("FRONT_MIN", "CHANGE_MAX", "RELEASE_MAX"),
                        help="with --hot-shape, try minimum face heat (J/m²), maximum dimension change (%%) "
                             "and maximum released mass (mg)")
    parser.add_argument("--json", action="store_true", help="include exact fractions and the closest readings")
    parser.add_argument("--replay", action=once, help="recompute and compare a saved JSON result")
    read = touch["read"]
    try:
        args = parser.parse_args(argv)
        check((args.plate, args.balance, args.hot_shape, args.touch_grid, args.replay).count("-") <= 1,
              "Only one input may use stdin", SCHEMA)
        tolerance, gains_trial = trial_options(args.tolerance, args.min_gains)
        window = grid_options(args.touch_grid is not None, tolerance, args.touch_limits)
        trial = None
        if args.limits is not None:
            check(args.hot_shape is not None, "Give --hot-shape to try heat, shape and release limits", AXIS)
            trial = shape["trial_limits"](touch, args.limits)
        schema = "fchem.contact-balance.result.v1"
        saved = None if args.replay in (None, "-") else touch["read_replay"](args.replay, schema)
        hot = None
        if args.hot_shape not in (None, "-"):
            try:
                hot = hot_record(read(args.hot_shape, touch["SIZE"]))
            except Invalid as exc:
                if exc.action != touch["GUIDE"]:
                    raise
                raise Invalid(str(exc), exc.code, shape["GUIDE"]) from exc
            except OSError as exc:
                raise Invalid(f"Hot record read failed ({exc.strerror})", SCHEMA, shape["GUIDE"]) from exc
        grid = None if args.touch_grid in (None, "-") else read_grid(args.touch_grid)
        record, paired, loaded = read_records(args, hot, grid, window)
        result = balance(record, paired, tolerance, gains_trial, loaded)
        if args.hot_shape == "-":
            hot = hot_record(read("-", touch["SIZE"]))
        with_hot(result, paired[0], hot, trial)
        encoded = json.dumps(result, default=str, sort_keys=True)
        if args.replay is not None:
            if args.replay == "-":
                saved = touch["read_replay"]("-", schema)
            plate["check"](saved == encoded, "Saved answer differs",
                           "FCHEM-GYM-REPLAY-DIFFERS", "Use the original inputs, trial and unedited answer.")
            if not args.json:
                print("Replay matched.")
        print(encoded if args.json else display(result))
    except (Invalid, OSError, touch["force"]["Refused"]) as exc:
        if not isinstance(exc, Invalid):
            exc = Invalid(str(exc) if not isinstance(exc, OSError) else f"Input read failed ({exc.strerror})",
                          SCHEMA, GUIDE)
        action = exc.action
        if action == touch["GUIDE"] and not any(a.partition("=")[0] == "--touch-grid" for a in argv):
            action = GUIDE
        if "--json" in argv:
            print(json.dumps(dict(claim_class="Refused", admitted=False, grants=[], reason=str(exc),
                                  code=exc.code, next_actions=[action])))
        else:
            print(f"{exc.code} · {exc}\n{action}", file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

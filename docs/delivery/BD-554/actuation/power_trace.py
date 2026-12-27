"""Compare two synchronized, complete touch commands, including the cost of returning to rest."""
from fractions import Fraction as F
import hashlib
from heapq import merge
from itertools import combinations
import json
from math import ceil, floor
from pathlib import Path
import runpy
import sys

D = Path(__file__).resolve().parent
contact = runpy.run_path(str(D/"contact_trace.py"))
gap, cycle = contact["gap"], contact["cycle"]
check, Refused = cycle["check"], cycle["Refused"]
SCHEMA = "quiet.power.v1"
SERIES = "quiet.power.rests.v1"
RESTS = ("open", "short", "biased")
FIXTURE = ("source", "mounting", "protocol", "receiver_mass_mg", "spring_mN_m", "mount_nm", "range_nm",
           "cutoff_us", "shutdown_us", "zero_rail_us", "force_floor_uN", "energy_limit_pJ")
COLUMNS = ["t_us", "film_uA", "supply_mV", "supply_uA", "pad_heat_uW", "driver_heat_uW"]
ERRORS = set(COLUMNS[1:]) | {"peak_underread_nm", "work_pJ", "film_pJ", "supply_pJ", "pad_heat_pJ",
                            "driver_heat_pJ", "through_nC", "start_velocity_um_s"}
BANDS = ("pad_storage_pJ", "driver_storage_pJ", "forward_ppm", "overhead_pJ")
FIELDS = {"contact", "basis", "rest", "samples", "absolute_bounds", "start_velocity_um_s", *BANDS}
MATCH = ("peak_tolerance_nm", "duration_tolerance_us")
ARMS = ("polar", "ordinary")
LIMIT = 10**15


def plus(*boxes):
    return [sum(side) for side in zip(*boxes, strict=True)]


def minus(a, b):
    return [a[0]-b[1], a[1]-b[0]]


def widen(x, radius):
    return [x-radius, x+radius]


def show(box):
    """Exact rational endpoints as strings. Units are in the result field."""
    return [str(F(x)) for x in box]


def validate(run):
    check(type(run) is dict and run.keys() == FIELDS and type(run["start_velocity_um_s"]) is int
          and abs(run["start_velocity_um_s"]) <= 10**9 and type(run["basis"]) is str
          and 0 < len(run["basis"].strip()) <= 300 and run["rest"] in RESTS,
          "unknown ports, rest or calibration", "Name the boundary before removal and the energy and driver basis.")
    doc = run["contact"]
    events = contact["analyze"](json.dumps(doc).encode())
    check(doc["force_kind"] == "signed_normal", "missing signed receiver force",
          "Measure the full normal reaction, including attraction, at the moving receiver.", cycle["EXTRACT"])
    rows = run["samples"]
    check(type(rows) is list and len(rows) == len(doc["samples"]) and
          all(type(row) is list and len(row) == len(COLUMNS) and
              all(type(x) is int and abs(x) <= 10**9 for x in row) and row[0] == sample[0]
              for row, sample in zip(rows, doc["samples"], strict=True)),
          "power and contact samples do not align", "Use identical times and signed integer columns.")
    e = run["absolute_bounds"]
    external = doc["source"] == "external"
    check(type(e) is dict and e.keys() == ERRORS and
          all(type(x) is int and (1 if external else 0) <= x <= LIMIT for x in e.values()),
          "invalid port or integration errors", "Bound meter, timing, quadrature and peak error together.",
          cycle["UNCERTAIN"])
    for name in BANDS:
        b = run[name]
        check(type(b) is list and len(b) == 2 and all(type(x) is int for x in b) and -LIMIT <= b[0] <= b[1] <= LIMIT,
              "missing or inverted "+name, "Bound both storage changes, forward efficiency and fixed cost.",
              cycle["UNCERTAIN"])
        if external and name.endswith("storage_pJ"):
            check(b[0] < b[1], "unbounded precision for "+name, "Include endpoint storage uncertainty.",
                  cycle["UNCERTAIN"])
    check(0 < run["forward_ppm"][0] <= run["forward_ppm"][1] <= 1000000 and run["overhead_pJ"][0] >= 0,
          "invalid forward efficiency or fixed cost", "Use 1–1000000 ppm and nonnegative pJ.", cycle["BOX"])
    return events


def port(samples, dv, di, quadrature_pj):
    """mV × µA × µs = fJ. Round split areas outward per segment to bound denominator growth."""
    gross = [0, 0]
    returned = [0, 0]
    sixths, twice_charge, error = 0, 0, 1000*quadrature_pj
    for (t, v, i), (u, w, j) in zip(samples, samples[1:]):
        dt = u-t
        parts = cycle["split"](v, i, w, j, dt, unit=F(1))
        for totals, area in zip((gross, returned), parts, strict=True):
            totals[0] += floor(area)
            totals[1] += ceil(area)
        sixths += dt*(2*v*i+v*j+w*i+2*w*j)
        twice_charge += dt*(i+j)
        error += dt*(di*max(abs(v), abs(w))+dv*max(abs(i), abs(j))+di*dv)

    def outward(box):
        return [F(max(0, box[0]-error), 1000), F(box[1]+error, 1000)]

    return dict(gross=outward(gross), returned=outward(returned),
                net=widen(F(sixths, 6000), F(error, 1000)), charge_nC=F(twice_charge, 2000))


def mechanical(rows, dx, df, quadrature_pj):
    """Signed force at the receiver. Shared displacement errors telescope over adjacent legs."""
    twice_force = [a[4]+b[4] for a, b in zip(rows, rows[1:])]
    move = [b[2]-a[2] for a, b in zip(rows, rows[1:])]
    value = sum(f*x for f, x in zip(twice_force, move, strict=True))
    variation = sum(abs(x-y) for x, y in zip([0]+twice_force, twice_force+[0]))
    error = dx*variation + 2*df*sum(abs(x)+2*dx for x in move) + 2000*quadrature_pj
    return widen(F(value, 2000), F(error, 2000))


def heat(rows, j, meter, quadrature_pj):
    energy = sum((b[0]-a[0])*(a[j]+b[j]) for a, b in zip(rows, rows[1:]))
    return widen(F(energy, 2), meter*(rows[-1][0]-rows[0][0])+quadrature_pj)


def length(spans):
    return sum((F(b)-F(a) for a, b in spans), F(0))


def contact_timing(contacts, tolerance, names=ARMS):
    """Enclose the time with exactly one arm in compression, on the original clock."""
    def edges(spans, index):
        for a, b in spans:
            yield F(a), index, True
            yield F(b), index, False

    # Intervals are ordered and disjoint within each channel. A tie between
    # edges has zero duration. No resampling, rounding or time shift is needed.
    channels = [contacts[arm][name] for arm in names for name in ("forced_us", "possible_us")]
    active = [False]*4
    both = [F(0), F(0)]
    one = [F(0), F(0)]
    start = F(0)
    witness = None
    for t, k, entering in merge(*(edges(spans, i) for i, spans in enumerate(channels))):
        if t > start:
            a, maybe_a, b, maybe_b = active
            dt = t-start
            if a and b:
                both[0] += dt
            if maybe_a and maybe_b:
                both[1] += dt
            if (a and not maybe_b) or (b and not maybe_a):
                one[0] += dt
                if witness is None:
                    witness = dict(arm=names[0] if a else names[1], interval_us=show([start, t]))
            # If both are uncertain the same instant still counts at most once.
            if (maybe_a and not b) or (maybe_b and not a):
                one[1] += dt
        active[k] = entering
        start = t
    return dict(both_compressing_us=show(both), only_one_compressing_us=show(one),
                first_forced_only=witness, tolerance_us=tolerance,
                result="within" if one[1] <= tolerance else ("mismatch" if one[0] > tolerance else "unresolved"))


def ledger(run):
    events = validate(run)
    doc, rows, e = run["contact"], run["samples"], run["absolute_bounds"]
    c, bounds = doc["samples"], doc["absolute_bounds"]
    film = port([(r[0], s[6], r[1]) for r, s in zip(rows, c, strict=True)],
                bounds["rail_mV"], e["film_uA"], e["film_pJ"])
    source = port([(r[0], r[2], r[3]) for r in rows], e["supply_mV"], e["supply_uA"], e["supply_pJ"])
    work = mechanical(c, bounds["receiver_nm"], bounds["normal_uN"], e["work_pJ"])
    pad = heat(rows, 4, e["pad_heat_uW"], e["pad_heat_pJ"])
    driver = heat(rows, 5, e["driver_heat_uW"], e["driver_heat_pJ"])
    # Both conservation equations must admit the SAME value for net film input.
    demand = plus(work, pad, run["pad_storage_pJ"])
    available = minus(source["net"], plus(driver, run["driver_storage_pJ"]))
    common = [max(demand[0], available[0], film["net"][0]), min(demand[1], available[1], film["net"][1])]
    check(common[0] <= common[1], "no common film input satisfies the pad and driver ledgers",
          "Check polarity, timing, thermal boundaries, receiver work, both storage changes and omitted ports.",
          cycle["EXTRACT"])
    # Sensitivity model, not an extra term on top of the metered source.
    lines = driver_lines(dict(film_gross_pJ=film["gross"], film_returned_pJ=film["returned"],
                              common_film_net_pJ=common, forward_ppm=run["forward_ppm"],
                              overhead_pJ=run["overhead_pJ"]))
    cost = [base for base, _ in lines]
    charge = widen(film["charge_nC"], e["through_nC"]+F(rows[-1][0]*e["film_uA"], 1000))
    change = widen(c[-1][5]-c[0][5], 2*bounds["terminal_nC"])
    peak = max(s[2] for s in c)-c[0][2]
    travel = [max(0, peak-2*bounds["receiver_nm"]), peak+2*bounds["receiver_nm"]+e["peak_underread_nm"]]
    duration = [length(events["compression"][k]) for k in ("forced_us", "possible_us")]
    initial = contact["receiver"](doc, initial_velocity=run["start_velocity_um_s"],
                                  initial_error=e["start_velocity_um_s"])
    reset = (initial["result"] == "within"
             and c[0][3]-bounds["gap_nm"]-doc["speed_mm_s"]*bounds["time_us"] > doc["range_nm"][1]
             and events["idle"]["interaction_clearance"] == "outside" and events["receiver"]["result"] == "within")
    values = dict(film_gross_pJ=film["gross"], film_returned_pJ=film["returned"], film_net_pJ=film["net"],
                  source_gross_pJ=source["gross"], source_returned_pJ=source["returned"], source_net_pJ=source["net"],
                  receiver_work_pJ=work, pad_heat_pJ=pad, driver_heat_pJ=driver,
                  common_film_net_pJ=common, pad_storage_pJ=run["pad_storage_pJ"],
                  driver_storage_pJ=run["driver_storage_pJ"], through_nC=charge, terminal_change_nC=change,
                  unassigned_transfer_nC=minus(charge, change), modeled_zero_recovery_pJ=cost,
                  peak_travel_nm=travel, compression_us=duration)
    return dict(specimen=doc["specimen"], state=doc["state"], rest=run["rest"], basis=run["basis"],
                forward_ppm=run["forward_ppm"], overhead_pJ=run["overhead_pJ"], receiver_reset=reset,
                start_receiver=initial, end_receiver=events["receiver"], idle=events["idle"],
                hits_at_least=len(events["compression"]["witnesses_us"]),
                **{k: show(v) for k, v in values.items()}), events["compression"], events["mount_nm"]


def driver_lines(arm):
    """Two (cost before credit, returned) pairs bounding G/eta + H - cR for every c in [0,1].

    Require the SAME G-R to fit the signed film port, driver and pad. For fixed G, the
    cheapest return choice is min(Rhi, G-Nlo), the dearest max(Rlo, G-Nhi). On either
    branch cost increases with G or stays flat because 1/eta >= c. Thus the same two
    vertices work for all recovery fractions, even when some intervals collapse.
    """
    low, high = map(F, arm["film_gross_pJ"])
    rlo, rhi = map(F, arm["film_returned_pJ"])
    nlo, nhi = map(F, arm["common_film_net_pJ"])
    low, high = max(low, nlo+rlo), min(high, nhi+rhi)
    check(low <= high, "gross and returned readings cannot supply the common film net",
          "Check both integration signs and the storage and heat bounds.", cycle["EXTRACT"])
    eta, fixed = arm["forward_ppm"], arm["overhead_pJ"]
    return [(fixed[0]+low*1000000/eta[1], min(rhi, low-nlo)),
            (fixed[1]+high*1000000/eta[0], max(rlo, high-nhi))]


def independent(arms, ppm):
    lines = {name: driver_lines(arms[name]) for name in ARMS}

    def cost(name):
        return [base-returned*F(ppm[name][1-i], 1000000)
                for i, (base, returned) in enumerate(lines[name])]

    polar, ordinary = map(cost, ARMS)
    delta = minus(ordinary, polar)
    choice = ("polar" if delta[0] > 0 else "ordinary" if delta[1] < 0 else
              "tie" if delta[0] == delta[1] == 0 else "unresolved")
    (low, at_low), (high, at_high) = lines["ordinary"]
    # Hold the polar driver's range fixed. Scan the full [0,1] for the ordinary
    # driver, so a tie outside its current settings is still visible.
    equal = tie((low-polar[1], at_low), (high-polar[0], at_high))
    return dict(polar_pJ=show(polar), ordinary_pJ=show(ordinary), ordinary_minus_polar_pJ=show(delta),
                lower_modeled_cost=choice, possible_equal_ordinary_fraction=None if equal is None else show(equal),
                scope="Separate recovery on the same waveforms and compatible net energy. "
                      "The tie range varies ordinary recovery alone over 0 to 1.")


def crossing(delta_cost, delta_return):
    """Common recovery fraction with independent cost and return intervals."""
    return tie((delta_cost[0], delta_return[1]), (delta_cost[1], delta_return[0]))


def tie(lower, upper):
    """Find c in [0,1] with lower[0]-c*lower[1] <= 0 <= upper[0]-c*upper[1]."""
    lo, hi = F(0), F(1)
    for a, b in (lower, (-upper[0], -upper[1])):
        # a - c b <= 0
        if b > 0:
            lo = max(lo, F(a)/b)
        elif b < 0:
            hi = min(hi, F(a)/b)
        elif a > 0:
            return None
    return None if lo > hi else [lo, hi]


def band(row, key):
    return [F(x) for x in row[key]]


def match_errors(a, b, limits, timing):
    errors, reasons = {}, []
    for k, tolerance in zip(("peak_travel_nm", "compression_us"), limits, strict=True):
        left, right = minus(band(a, k), band(b, k))
        low, high = max(0, left, -right), max(abs(left), abs(right))
        errors[k] = show([low, high])
        if high > tolerance:
            reasons.append(k+(" mismatch" if low > tolerance else " unresolved"))
    if timing["result"] != "within":
        reasons.append("contact timing "+timing["result"])
    return errors, reasons


def compare(arms, limits, storage_limit, timing, *, rest_issues=()):
    reason = list(rest_issues)
    if arms["polar"]["rest"] != arms["ordinary"]["rest"]:
        reason.append("different electrical rest conditions")
    for role in ARMS:
        if not arms[role]["receiver_reset"]:
            reason.append(role+" initial state, idle or receiver return outside limits or unresolved")
        if arms[role]["hits_at_least"] == 0:
            reason.append(role+" touch unconfirmed")
        elif arms[role]["hits_at_least"] > 1:
            reason.append(role+" additional touch")
        for key in ("pad_storage_pJ", "driver_storage_pJ"):
            if max(abs(F(x)) for x in arms[role][key]) > storage_limit:
                reason.append(role+" "+key+" outside tolerance or unresolved")
    errors, mismatch = match_errors(arms["ordinary"], arms["polar"], limits, timing)
    reason.extend(mismatch)
    delta = minus(band(arms["ordinary"], "source_net_pJ"), band(arms["polar"], "source_net_pJ"))
    result = dict(matched=not reason, reasons=reason, absolute_mismatch=errors, contact_timing=timing,
                  metered_ordinary_minus_polar_pJ=show(delta))
    if reason:
        return dict(**result, modeled=None, next="Match the touches and resolve full return before repricing.")
    # Use the return paired with each feasible gross, even at common recovery.
    polar, ordinary = (driver_lines(arms[k]) for k in ARMS)
    lower, upper = [(o_cost-p_cost, o_return-p_return)
                    for (o_cost, o_return), (p_cost, p_return) in zip(ordinary, reversed(polar), strict=True)]
    common = tie(lower, upper)
    return dict(**result, modeled=dict(ordinary_minus_polar_at_zero_pJ=show([lower[0], upper[0]]),
                ordinary_minus_polar_at_full_pJ=show([lower[0]-lower[1], upper[0]-upper[1]]),
                possible_equal_cost_fraction=show(common) if common is not None else None),
                next="Check the source meter and both drivers over the same duty and rest conditions.")


def read_pair(doc, digest=None, *, require_rest=False):
    fields = {"schema", "columns", "positive_current", "positive_heat", "storage_tolerance_pJ", *MATCH, *ARMS}
    check(type(doc) is dict and doc.keys()-{"recovery_ppm", "timing_tolerance_us"} == fields
          and type(doc["storage_tolerance_pJ"]) is int and 0 <= doc["storage_tolerance_pJ"] <= LIMIT
          and doc["schema"] == SCHEMA and doc["columns"] == COLUMNS and doc["positive_current"] == "into_each_stage"
          and doc["positive_heat"] == "outward" and all(type(doc[k]) is int and 0 <= doc[k] <= 10**9 for k in MATCH),
          "wrong fields, units, tolerance or sign", "Use the exact --show-input schema and declare both tolerances.")
    recovery = doc.get("recovery_ppm")
    if "recovery_ppm" in doc:
        check(type(recovery) is dict and recovery.keys() == set(ARMS)
              and all(gap["reader"]["interval"](band) for band in recovery.values()),
              "invalid recovery_ppm", "Give polar and ordinary intervals in integer ppm from 0 to 1000000.",
              cycle["BOX"])
    tolerance = doc.get("timing_tolerance_us", doc["duration_tolerance_us"])
    check(type(tolerance) is int and 0 <= tolerance <= 10**9, "invalid timing_tolerance_us",
          "Declare a nonnegative integer limit on time with just one arm in compression.", cycle["BOX"])
    arms, contacts, mounts = {}, {}, {}
    for k in ARMS:
        arms[k], contacts[k], mounts[k] = ledger(doc[k])
    a, b = (doc[k]["contact"] for k in ARMS)
    check(all(a[k] == b[k] for k in FIXTURE)
          and a["samples"][-1][0] == b["samples"][-1][0] and a["specimen"].strip() != b["specimen"].strip(),
          "unmatched fixture, receiver, history duration or identity",
          "Record separate specimens on the same fixture with a common protocol, timing and thresholds.")
    mount = contact["shared"](*mounts.values(), "mounting zero")
    timing = contact_timing(contacts, tolerance)
    issues = []
    if require_rest or a["cutoff_us"] < a["shutdown_us"]:
        for role in ARMS:
            problem = rest_readings(doc[role])
            if problem:
                issues.append(role+": "+problem)
    comparison = compare(arms, [doc[k] for k in MATCH], doc["storage_tolerance_pJ"], timing, rest_issues=issues)
    if recovery is not None:
        comparison["recovery_ppm"] = recovery
        comparison["drivers"] = independent(arms, recovery) if comparison["matched"] else None
    report = dict(schema="quiet.power.result.v1", status="Estimated", grants=[], admitted=False,
                  **({"input_sha256": digest} if digest else {}),
                  source=a["source"], mounting=a["mounting"], protocol=a["protocol"],
                  period_us=a["samples"][-1][0], **{k: doc[k] for k in MATCH}, **arms,
                  storage_tolerance_pJ=doc["storage_tolerance_pJ"], comparison=comparison,
                  scope="Compatible interval balances only. Modeled common recovery assumes unchanged waveforms. "
                        "No material, loss mechanism, lifetime, or safety inference.")
    return report, contacts, mount


def rest_readings(run):
    """Check samples strictly inside the rest, allowing error at both ends of a time difference."""
    doc = run["contact"]
    errors = doc["absolute_bounds"]
    mode = run["rest"]
    dt = 2*errors["time_us"]
    count, sign = 0, 0
    for row, power in zip(doc["samples"], run["samples"], strict=True):
        t, v = row[0], row[6]
        if not doc["cutoff_us"]+dt < t < doc["shutdown_us"]-dt:
            continue
        count += 1
        problem = None
        if mode == "open" and abs(power[1]) > run["absolute_bounds"]["film_uA"]:
            problem = "open film carries resolved current"
        if mode == "short" and abs(v) > errors["rail_mV"]:
            problem = "shorted film has resolved voltage"
        if mode == "biased":
            if abs(v) <= errors["rail_mV"]:
                problem = "bias not resolved from zero"
            elif sign*v < 0:
                problem = "bias changes sign"
            sign = v
        if problem:
            return f"{problem} at {t} us"
    if not count:
        return "no sample resolves the interval between cutoff and shutdown"
    return None


def same_drive(runs):
    """One compatible sampled drive on each film up to and including command cutoff."""
    contacts = [r["contact"] for r in runs]
    end = contacts[0]["cutoff_us"]
    for key in ("specimen", "state"):
        check(all(c[key] == contacts[0][key] for c in contacts), "different "+key+" across rests",
              "Use the same specimen and starting condition for each electrical rest.", cycle["UNCERTAIN"])
    for rows in zip(*(c["samples"] for c in contacts), strict=False):
        t = rows[0][0]
        check(all(row[0] == t for row in rows), "different command sample times across rests",
              "Record the same drive on the same clock through the cutoff.", cycle["UNCERTAIN"])
        intervals = [widen(row[6], c["absolute_bounds"]["rail_mV"]) for row, c in zip(rows, contacts, strict=True)]
        if max(x[0] for x in intervals) > min(x[1] for x in intervals):
            return f"incompatible drive voltages at {t} us"
        if t == end:  # every validated contact includes the cutoff
            return None
    raise Refused(cycle["EXTRACT"], "incomplete drive", "Record every drive through the cutoff.")


def source_cost(arm):
    """Intersect the source meter with both signed ledgers. Do not reprice electrical recovery."""
    film = band(arm, "common_film_net_pJ")
    split = minus(band(arm, "film_gross_pJ"), band(arm, "film_returned_pJ"))
    def intersect(*bands):
        lo, hi = max(b[0] for b in bands), min(b[1] for b in bands)
        check(lo <= hi, "no common signed energy", "Recheck split energies, heat boundaries and storage.",
              cycle["EXTRACT"])
        return [lo, hi]

    demand = plus(intersect(film, split), band(arm, "driver_heat_pJ"), band(arm, "driver_storage_pJ"))
    signed = minus(band(arm, "source_gross_pJ"), band(arm, "source_returned_pJ"))
    return intersect(signed, band(arm, "source_net_pJ"), demand)


def price_sign(delta):
    if delta[0] > 0:
        return "polar"
    if delta[1] < 0:
        return "ordinary"
    return "equal" if delta == [0, 0] else "unresolved"


def read_rests(doc, **identity):
    """Three matched pairs do not establish one common duty. Check all twelve cross-pair contrasts."""
    check(doc.keys() == {"schema", *RESTS}, "expected open, short and biased pairs",
          "Supply one complete quiet.power.v1 pair per condition.")
    reports, contacts, arms, reasons = {}, {}, {}, []
    reference = doc["open"]
    common = None
    for rest in RESTS:
        pair = doc[rest]
        report, spans, mount = read_pair(pair, require_rest=True)
        reports[rest] = report
        if common is None:
            common = mount
            tolerance = report["comparison"]["contact_timing"]["tolerance_us"]
        else:
            common = contact["shared"](common, mount, "mounting zero")
            check(all(pair["polar"]["contact"][k] == reference["polar"]["contact"][k] for k in FIXTURE)
                  and report["period_us"] == reports["open"]["period_us"]
                  and all(pair[k] == reference[k] for k in (*MATCH, "storage_tolerance_pJ"))
                  and report["comparison"]["contact_timing"]["tolerance_us"] == tolerance,
                  "fixture, clock or tolerance changed across rests",
                  "Hold the installation and all acceptance limits fixed for the three runs.", cycle["UNCERTAIN"])
        reasons.extend(rest+": "+s for s in report["comparison"]["reasons"])
        for role in ARMS:
            name = rest+"."+role
            check(pair[role]["rest"] == rest, "wrong condition for "+name,
                  "Put both commands recorded at each electrical rest under its own label.")
            arms[name], contacts[name] = report[role], spans[role]
    for role in ARMS:
        problem = same_drive([doc[r][role] for r in RESTS])
        if problem:
            reasons.append(role+": "+problem)

    failures = []
    for a, b in combinations(arms, 2):
        if a.split(".")[0] == b.split(".")[0]:
            continue  # checked by read_pair
        timing = contact_timing(contacts, tolerance, (a, b))
        errors, why = match_errors(arms[a], arms[b], [reference[k] for k in MATCH], timing)
        if why:
            failures.append(dict(pair=[a, b], reasons=why, absolute_mismatch=errors, contact_timing=timing))

    costs = {r: {k: source_cost(reports[r][k]) for k in ARMS} for r in RESTS}
    delta = {r: minus(c["ordinary"], c["polar"]) for r, c in costs.items()}
    ranking = None
    action = "Match timing, motion and return across all six records. Resolve drive and rest readings."
    if not reasons and not failures:
        signs = {r: price_sign(d) for r, d in delta.items()}
        reversal = "polar" in signs.values() and "ordinary" in signs.values()
        ranking = dict(lower_net_source=signs, reversal_resolved=reversal,
                       change_in_ordinary_minus_polar_pJ={
                           b+"_minus_"+a: show(minus(delta[b], delta[a])) for a, b in combinations(RESTS, 2)})
        action = ("Reduce source, driver heat and storage uncertainty where the cost intervals overlap."
                  if "unresolved" in signs.values() else
                  "Repeat in held-out order with independently rated films and recorded switching and temperature.")
    return dict(schema="quiet.power.rests.result.v1", status="Estimated", admitted=False, grants=[],
                **identity, source=reference["polar"]["contact"]["source"], common_mount_nm=common,
                runs=reports, reasons=reasons, cross_condition_mismatches=failures,
                balanced_source_pJ={r: {k: show(v) for k, v in c.items()} for r, c in costs.items()},
                ordinary_minus_polar_pJ={r: show(d) for r, d in delta.items()}, ranking=ranking,
                scope="Signed supply energy over the full command, conditional on compatible meter and ledger bounds. "
                      "Rest labels describe the declared circuit. Samples cannot establish its topology, a continuous "
                      "waveform, causality, material superiority, physical rating or safety.", next=action)


def analyze(raw):
    doc = gap["reader"]["decode"](raw)
    digest = hashlib.sha256(raw).hexdigest()
    if type(doc) is dict and doc.get("schema") == SERIES:
        return read_rests(doc, input_sha256=digest)
    return read_pair(doc, digest)[0]


def rest_files(records):
    files = dict(zip(RESTS, records, strict=True))
    pairs = {rest: gap["reader"]["decode"](raw) for rest, raw in files.items()}
    digests = {rest: hashlib.sha256(raw).hexdigest() for rest, raw in files.items()}
    return read_rests(dict(schema=SERIES, **pairs), input_sha256_by_rest=digests)


def rest_example():
    """Same film histories. Route some of the energy received by each driver back to its supply."""
    doc = {"schema": SERIES}
    for mode, voltage, credits in (("open", 1000, (0, 40)), ("short", 0, (0, 0)), ("biased", 2000, (10, 30))):
        pair = doc[mode] = example("matched")
        for role, credit in zip(ARMS, credits, strict=True):
            run = pair[role]
            run["rest"] = mode
            run["basis"] = "synthetic meter and a driver routing stored return during rest"
            c, rows = run["contact"], run["samples"]
            c.update(cutoff_us=50000, shutdown_us=80000, zero_rail_us=90000)
            returned = rows[4][5]
            rows[4][5] = 0
            # One triangular pulse of base 20 ms at 5 V. Credit is in µJ.
            rows[7][3] = -20*credit
            rows[7][5] = returned-100*credit
            for j in (6, 7, 8):
                c["samples"][j][6] = voltage
            for t in (90000, 100000, 110000):
                c["samples"].append([t, *c["samples"][-1][1:6], 0])
                rows.append([t, 0, 5000, 0, 0, 0])
    return doc


def example(kind):
    """Analytic sign and balance controls, unrelated to material properties."""
    if kind == "rests":
        return rest_example()

    def arm(role, delivered, returned):
        travel = 200000 if role == "ordinary" and kind == "mismatch" else 100000
        positions, readings, charge, previous = [], [], 0, 0
        lag = 1 if role == "ordinary" and kind == "shifted" else 0
        gaps = [1, 0, -1, 0, 1, 1, 1, 1, 1]
        for j in range(len(gaps)):
            t = j*10000
            g = gaps[max(0, j-lag)]
            y = travel if j-lag == 2 else 0
            rail = 1000 if 0 < j < 6 else 0
            current = delivered if j == 2 else (-returned if j == 4 else 0)
            charge += 5*(current+previous)
            previous = current
            positions.append([t, 100000+y-g*100000, y, g*100000, 4*y//5, charge, rail])
            readings.append([t, current, 5000, delivered//5 if j == 2 else 0,
                             delivered-returned if j == 3 else 0, returned if j == 4 else 0])
        motion = dict(schema=contact["SCHEMA"], source="synthetic", columns=contact["COLUMNS"],
                      positive_gap="separated", specimen=role+" control", mounting="analytic common spring",
                      state="rest", protocol="one reversible receiver stroke and complete return",
                      force_kind="signed_normal", uncertainty_source="exact authored coordinates",
                      speed_source="piecewise affine gap", range_source="no attraction", speed_mm_s=10,
                      mount_nm=100000, range_nm=[0, 0], receiver_mass_mg=[1000, 1000], spring_mN_m=[800000, 800000],
                      end_velocity_um_s=0, energy_limit_pJ=40000, force_floor_uN=100, cutoff_us=60000,
                      shutdown_us=60000, zero_rail_us=60000, absolute_bounds={k: 0 for k in sorted(contact["ERRORS"])},
                      samples=positions)
        return dict(contact=motion, rest="short", start_velocity_um_s=0,
                    basis="ideal sign test with zero metered recovery",
                    samples=readings, absolute_bounds={k: 0 for k in sorted(ERRORS)},
                    pad_storage_pJ=[0, 0], driver_storage_pJ=[0, 0], forward_ppm=[1000000, 1000000],
                    overhead_pJ=[0, 0])

    doc = dict(schema=SCHEMA, columns=COLUMNS, positive_current="into_each_stage", positive_heat="outward",
               peak_tolerance_nm=500, duration_tolerance_us=100, storage_tolerance_pJ=0, polar=arm("polar", 3000, 1000),
               ordinary=arm("ordinary", 5000, 5000))
    if kind in ("drivers", "shifted"):
        doc["recovery_ppm"] = dict(polar=[950000, 950000], ordinary=[400000, 400000])
    return doc


def main(argv=None):
    return gap["reader"]["run_cli"](argv, __doc__, ("matched", "mismatch", "drivers", "shifted", "rests"),
                                    "analytic controls including open, short and biased electrical rests",
                                    example, analyze, series=("--rests", ("OPEN", "SHORT", "BIASED"), rest_files))


if __name__ == "__main__":
    sys.exit(main())

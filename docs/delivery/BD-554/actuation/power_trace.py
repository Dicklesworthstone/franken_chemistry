"""Compare two synchronized, complete touch commands, including the cost of returning to rest."""
from fractions import Fraction as F
import hashlib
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
          and 0 < len(run["basis"].strip()) <= 300 and run["rest"] in ("open", "short", "biased"),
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
    cost = [run["overhead_pJ"][j] + film["gross"][j]*1000000/run["forward_ppm"][1-j] for j in (0, 1)]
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
                **{k: show(v) for k, v in values.items()})


def crossing(delta_cost, delta_return):
    """Intersect both affine constraints on the same recovery fraction with [0, 1]."""
    lo, hi = F(0), F(1)
    for a, b in ((delta_cost[0], delta_return[1]), (-delta_cost[1], -delta_return[0])):
        # a - c b <= 0
        if b > 0:
            lo = max(lo, F(a)/b)
        elif b < 0:
            hi = min(hi, F(a)/b)
        elif a > 0:
            return None
    return None if lo > hi else [lo, hi]


def compare(arms, limits, storage_limit):
    def difference(k):
        return minus(*([F(x) for x in arms[name][k]] for name in ("ordinary", "polar")))

    reason = []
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
    errors = {}
    for k, tolerance in zip(("peak_travel_nm", "compression_us"), limits, strict=True):
        a, b = difference(k)
        low, high = max(0, a, -b), max(abs(a), abs(b))
        errors[k] = show([low, high])
        if high > tolerance:
            reason.append(k+(" mismatch" if low > tolerance else " unresolved"))
    delta = difference("source_net_pJ")
    result = dict(matched=not reason, reasons=reason, absolute_mismatch=errors,
                  metered_ordinary_minus_polar_pJ=show(delta))
    if reason:
        return dict(**result, modeled=None, next="Match the touches and resolve full return before repricing.")
    cost, credit = difference("modeled_zero_recovery_pJ"), difference("film_returned_pJ")
    common = crossing(cost, credit)
    return dict(**result, modeled=dict(ordinary_minus_polar_at_zero_pJ=show(cost),
                ordinary_minus_polar_at_full_pJ=show(minus(cost, credit)),
                possible_equal_cost_fraction=show(common) if common is not None else None),
                next="Check the source meter and both drivers over the same duty and rest conditions.")


def analyze(raw):
    check(0 < len(raw) <= cycle["LIMIT"], "record size", "Supply one pair up to 4 MiB.", cycle["BUDGET"])
    try:
        doc = json.loads(raw.decode("utf8"), object_pairs_hook=cycle["unique"])
    except Refused:
        raise
    except (ValueError, RecursionError) as exc:
        raise Refused(cycle["CONVENTION"], "invalid record", "Supply one UTF-8 JSON pair.") from exc
    check(type(doc) is dict and doc.keys() == {"schema", "columns", "positive_current", "positive_heat",
                                             "storage_tolerance_pJ", *MATCH, *ARMS}
          and type(doc["storage_tolerance_pJ"]) is int and 0 <= doc["storage_tolerance_pJ"] <= LIMIT
          and doc["schema"] == SCHEMA and doc["columns"] == COLUMNS and doc["positive_current"] == "into_each_stage"
          and doc["positive_heat"] == "outward" and all(type(doc[k]) is int and 0 <= doc[k] <= 10**9 for k in MATCH),
          "wrong fields, units, tolerance or sign", "Use the exact --show-input schema and declare both tolerances.")
    arms = {k: ledger(doc[k]) for k in ARMS}
    a, b = (doc[k]["contact"] for k in ARMS)
    check(all(a[k] == b[k] for k in ("source", "mounting", "protocol", "receiver_mass_mg", "spring_mN_m",
                                     "mount_nm", "range_nm", "cutoff_us", "shutdown_us", "zero_rail_us",
                                     "force_floor_uN", "energy_limit_pJ"))
          and a["samples"][-1][0] == b["samples"][-1][0] and a["specimen"] != b["specimen"],
          "unmatched fixture, receiver, history duration or identity",
          "Record separate specimens on the same fixture with a common protocol, timing and thresholds.")
    return dict(schema="quiet.power.result.v1", status="Estimated", grants=[], admitted=False,
                input_sha256=hashlib.sha256(raw).hexdigest(), source=a["source"], mounting=a["mounting"],
                protocol=a["protocol"], period_us=a["samples"][-1][0], **{k: doc[k] for k in MATCH}, **arms,
                storage_tolerance_pJ=doc["storage_tolerance_pJ"],
                comparison=compare(arms, [doc[k] for k in MATCH], doc["storage_tolerance_pJ"]),
                scope="Compatible interval balances only. Modeled common recovery assumes unchanged waveforms. "
                      "No material, loss mechanism, lifetime, or safety inference.")


def example(kind):
    """Analytic sign and balance controls, unrelated to material properties."""
    def arm(role, delivered, returned):
        travel = 200000 if role == "ordinary" and kind == "mismatch" else 100000
        positions, readings, charge, previous = [], [], 0, 0
        for j, g in enumerate([1, 0, -1, 0, 1, 1, 1, 1, 1]):
            t = j*10000
            y = travel if j == 2 else 0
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

    return dict(schema=SCHEMA, columns=COLUMNS, positive_current="into_each_stage", positive_heat="outward",
                peak_tolerance_nm=500, duration_tolerance_us=100, storage_tolerance_pJ=0, polar=arm("polar", 3000, 1000),
                ordinary=arm("ordinary", 5000, 5000))


def main(argv=None):
    return gap["run_cli"](argv, __doc__, ("matched", "mismatch"), "analytic pair of commands", example, analyze)


if __name__ == "__main__":
    sys.exit(main())

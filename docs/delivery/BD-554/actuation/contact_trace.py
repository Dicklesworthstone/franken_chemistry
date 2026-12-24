"""Read a complete pad command, shutdown and idle on one clock. Positive gap means separated."""
from fractions import Fraction
import hashlib
import json
from math import sqrt
from pathlib import Path
import runpy
import sys

D = Path(__file__).resolve().parent
gap = runpy.run_path(str(D/"release_window.py"))
cycle = gap["cycle"]
check, Refused = gap["check"], gap["Refused"]
SCHEMA = "quiet.contact.v1"
COLUMNS = ["t_us", "pad_nm", "receiver_nm", "gap_nm", "normal_uN", "terminal_nC", "rail_mV"]
ERRORS = {"time_us", "pad_nm", "receiver_nm", "gap_nm", "normal_uN", "terminal_nC", "rail_mV",
          "end_velocity_um_s", "mount_nm"}
TEXT = ("specimen", "mounting", "state", "protocol", "uncertainty_source", "speed_source", "range_source")
FIELDS = {"schema", "source", "columns", "positive_gap", "force_kind", "samples", "absolute_bounds",
          "speed_mm_s", "mount_nm", "range_nm", "receiver_mass_mg", "spring_mN_m", "end_velocity_um_s",
          "force_floor_uN", "energy_limit_pJ", "cutoff_us", "shutdown_us", "zero_rail_us", *TEXT}


def pair(value, minimum):
    return (type(value) is list and len(value) == 2 and all(type(x) is int for x in value)
            and minimum <= value[0] <= value[1] <= 10**9)


def read(raw):
    check(0 < len(raw) <= cycle["LIMIT"], "record size", "Supply at most 4 MiB.", cycle["BUDGET"])
    try:
        doc = json.loads(raw.decode("utf8"), object_pairs_hook=cycle["unique"])
    except Refused:
        raise
    except (ValueError, RecursionError) as exc:
        raise Refused(cycle["CONVENTION"], "invalid record", "Supply one UTF-8 JSON object.") from exc
    check(type(doc) is dict and doc.keys() == FIELDS and doc["schema"] == SCHEMA
          and doc["columns"] == COLUMNS and doc["source"] in ("external", "synthetic")
          and doc["positive_gap"] == "separated" and doc["force_kind"] in ("signed_normal", "compressive_only"),
          "wrong fields, units or polarity", "Use the exact --show-input columns and specify the force channel.")
    check(all(type(doc[k]) is str and 0 < len(doc[k].strip()) <= 300 for k in TEXT),
          "missing identity, state or calibration", "Name the mounting, state, protocol and bounds.", cycle["UNCERTAIN"])
    errors = doc["absolute_bounds"]
    external = doc["source"] == "external"
    check(type(errors) is dict and errors.keys() == ERRORS and all(
        type(e) is int and (1 if external else 0) <= e <= 10**9 for e in errors.values()),
        "invalid error budget", "Bound all channels simultaneously, including clock alignment.", cycle["UNCERTAIN"])
    check(all(pair(doc[k], m) for k, m in (("range_nm", 0), ("receiver_mass_mg", 1), ("spring_mN_m", 1)))
          and all(type(doc[k]) is int and 0 < doc[k] <= 10**9 for k in
                  ("mount_nm", "force_floor_uN", "speed_mm_s", "energy_limit_pJ"))
          and type(doc["end_velocity_um_s"]) is int and abs(doc["end_velocity_um_s"]) <= 10**9
          and doc["mount_nm"] > errors["mount_nm"] and doc["speed_mm_s"] <= 10**6,
          "invalid geometry, speed, receiver or thresholds",
          "Use integer units, ordered bounds, a positive unloaded gap, mass and spring rate.", cycle["BOX"])
    rows = doc["samples"]
    check(type(rows) is list and 5 <= len(rows) <= 32768, "record length",
          "Supply 5–32768 synchronized rows through the end of idle.", cycle["BUDGET"])
    prev = -1
    for row in rows:
        check(type(row) is list and len(row) == len(COLUMNS) and all(
            type(x) is int and abs(x) <= 10**9 for x in row) and prev < row[0] <= 10**6,
            "invalid or unordered samples", "Check column units and use strictly increasing integer µs within 1 s.")
        check(doc["force_kind"] == "signed_normal" or row[4] >= -errors["normal_uN"],
              "compressive component is negative", "Identify signed net force or correct the compression channel.",
              cycle["EXTRACT"])
        prev = row[0]
    times = [row[0] for row in rows]
    marks = [doc[k] for k in ("cutoff_us", "shutdown_us", "zero_rail_us")]
    check(all(type(t) is int and t in times for t in marks)
          and times[0] == 0 < marks[0] <= marks[1] <= marks[2] < times[-1]
          and errors["time_us"] < times[-1]-marks[2],
          "incomplete command or idle", "Sample the end of the command, shutdown request and zero-rail boundary.",
          cycle["EXTRACT"])
    check(all(abs(row[-1]) <= errors["rail_mV"] for row in rows if row[0] >= marks[2]),
          "observed rail inconsistent with zero during idle",
          "Check the terminal reference, ramp and true drive removal time.", cycle["EXTRACT"])
    return doc, times, [times.index(t) for t in marks]


def geometry(doc, times):
    """Fit the same mounting zero to all simultaneous readings and all speed cones."""
    e = doc["absolute_bounds"]
    speed = doc["speed_mm_s"]
    allowance = speed*e["time_us"]
    body = e["receiver_nm"]+e["pad_nm"]
    low = doc["mount_nm"]-e["mount_nm"]
    high = doc["mount_nm"]+e["mount_nm"]
    lo, hi, relative_lo, relative_hi = [], [], [], []
    for t, pad, receiver, reading, *_ in doc["samples"]:
        relative = receiver-pad
        zero = reading-relative
        low = max(low, zero-body-e["gap_nm"])
        high = min(high, zero+body+e["gap_nm"])
        check(low <= high, f"gap and body positions disagree at {t} µs",
              "Check gap zero and synchronize the two position channels before widening for clock error.",
              cycle["EXTRACT"])
        lo.append(reading-e["gap_nm"]-allowance)
        hi.append(reading+e["gap_nm"]+allowance)
        relative_lo.append(relative-body-allowance)
        relative_hi.append(relative+body+allowance)
    gap["tighten"](times, lo, hi, speed)
    gap["tighten"](times, relative_lo, relative_hi, speed)
    # With fixed zero M, max(lo, M + relative_lo) and min(hi, M + relative_hi)
    # inherit the speed limit. They are attainable if ordered at every node.
    for i in range(len(times)):
        low = max(low, lo[i]-relative_hi[i])
        high = min(high, hi[i]-relative_lo[i])
    check(low <= high, "no single mounting zero fits the speed bounds",
          "Check drift, position registration and the independent relative speed.", cycle["EXTRACT"])
    for i in range(len(times)):
        lo[i] = max(lo[i], low+relative_lo[i])
        hi[i] = min(hi[i], high+relative_hi[i])
    return lo, hi, [low, high]


def excursions(times, values, speed, *, forced):
    """Strict negative intervals of the upper (forced) or lower (possible) gap envelope.

    Scale time by speed so that every boundary is an integer. A strict equality
    at a shared node splits two components even if their closures meet there.
    """
    spans = []

    def append(a, b, joined):
        if a < b:
            if joined and spans and spans[-1][1] == a:
                spans[-1][1] = b
            else:
                spans.append([a, b])

    for i in range(1, len(times)):
        a, b = speed*times[i-1], speed*times[i]
        u, v = values[i-1], values[i]
        if forced:
            # min(u+s-a, v+b-s) < 0 when either cone is strictly negative.
            if a-u > b+v:
                append(a, b, u < 0)
            else:
                append(a, a-u, u < 0)
                append(b+v, b, False)
        else:
            # max(u-s+a, v-b+s) < 0 requires both cones to be negative.
            append(max(a, a+u), min(b, b-v), u < 0)
    return [[str(Fraction(x, speed)) for x in span] for span in spans]


def receiver(doc, *, initial_velocity=None, initial_error=None):
    """Endpoint energy and equivalent undamped free amplitude. Use exact pJ for decisions."""
    e = doc["absolute_bounds"]

    def square(value, delta):
        return (max(0, abs(value)-delta)**2, (abs(value)+delta)**2)

    if initial_velocity is None:
        x2 = square(doc["samples"][-1][2], e["receiver_nm"])
        v2 = square(doc["end_velocity_um_s"], e["end_velocity_um_s"])
    else:
        x2 = square(doc["samples"][0][2], e["receiver_nm"])
        v2 = square(initial_velocity, initial_error)
    m, k = doc["receiver_mass_mg"], doc["spring_mN_m"]
    twice = [k[j]*x2[j]+1000*m[j]*v2[j] for j in range(2)]
    limit = 2*10**9*doc["energy_limit_pJ"]
    return dict(energy_pJ=[q/(2*10**9) for q in twice],
                equivalent_amplitude_nm=[sqrt(x2[j]+1000*m[j]*v2[j]/k[1-j]) for j in range(2)],
                limit_pJ=doc["energy_limit_pJ"],
                result="within" if twice[1] <= limit else ("exceeds" if twice[0] > limit else "unresolved"))


def analyze(raw):
    doc, t, (cut, off, idle) = read(raw)
    lo, hi, mount = geometry(doc, t)
    rows, speed, e = doc["samples"], doc["speed_mm_s"], doc["absolute_bounds"]
    reach = doc["range_nm"]
    # A separate hit needs a witness of prior departure. Requiring evidence
    # of departure at or after a boundary avoids dating an earlier onset late.
    contacts, departures, escapes = [], [], []
    active = False
    for i, stamp in enumerate(t):
        if hi[i] < 0 and not active:
            contacts.append(stamp)
            active = True
        if lo[i] > 0 and active:
            departures.append(stamp)
            active = False
        if contacts and lo[i] > reach[1] and (not escapes or escapes[-1] < contacts[-1]):
            escapes.append(stamp)

    def tail(start):
        bound = gap["bounds"](t, lo, hi, speed, start)
        low, high = bound["rest_minimum_nm"]
        state = "outside" if low > reach[1] else ("within_or_at_edge" if high <= reach[0] else "unresolved")
        first = next((j for j in range(start, len(t)) if contacts and t[j] > contacts[0] and lo[j] > 0), None)
        later = None if first is None else next((t[j] for j in range(first+1, len(t)) if hi[j] < 0), None)
        return dict(start_us=t[start], minimum_gap_nm=[low, high], clearance=bound["rest"],
                    interaction_clearance=state, worst_interval_us=bound["worst_interval_us"],
                    new_compression_after_open_us=later)

    quiet = [i for i, r in enumerate(rows) if abs(r[4])+e["normal_uN"] <= doc["force_floor_uN"]]
    q = [r[5] for r in rows[idle:]]
    result = dict(schema="quiet.contact.result.v1", status="Estimated", grants=[], admitted=False,
                  input_sha256=hashlib.sha256(raw).hexdigest(), source=doc["source"],
                  **{k: doc[k] for k in ("specimen", "mounting", "state", "protocol", "force_kind")},
                  compression=dict(forced_us=excursions(t, hi, speed, forced=True),
                                   possible_us=excursions(t, lo, speed, forced=False),
                                   witnesses_us=contacts, distinct_with_opening_at_least=len(contacts)),
                  opening_witnesses_us=departures, escape_witnesses_us=escapes, range_nm=reach, mount_nm=mount,
                  force_floor_uN=doc["force_floor_uN"],
                  quiet_without_departure_us=next((t[i] for i in quiet if hi[i] <= 0), None),
                  quiet_inside_range_us=next((t[i] for i in quiet if lo[i] > 0 and hi[i] <= reach[0]), None),
                  after_command=tail(cut), after_request=tail(off), idle=tail(idle),
                  idle_sampled_terminal_nC=[min(q)-e["terminal_nC"], max(q)+e["terminal_nC"]],
                  end_terminal_nC=[q[-1]-e["terminal_nC"], q[-1]+e["terminal_nC"]],
                  receiver=receiver(doc),
                  scope="Open interval interiors and sample witnesses. No total hit count, adhesion law, "
                        "internal charge, wear, acoustic or repeatability inference.")
    result["next"] = ("Resolve the indicated interval with tighter gap, speed and timing bounds."
                      if result["idle"]["interaction_clearance"] == "unresolved" else
                      "Compare fresh and withheld runs on this mounting with matched load, dwell and temperature.")
    return result


def example(kind):
    """Use only reported channels and endpoint speed. Never import the event detector's answers."""
    rest = runpy.run_path(str(D/"restcurves.py"))
    pkg, net, micro = (rest[k] for k in ("pkg", "net", "micro"))
    mat = net["source"]()[.32]
    if kind == "biased":
        data = pkg["trial"](mat, pkg["geometry"](), "B", .1, {}, drive=rest["off"]["command"](True),
                            span=8, wave_cycle="finish")
    else:
        geo = pkg["geometry"](45., 4.2)
        data = micro["run"](mat, "B", .1, length=geo["active_mm"], volume=geo["active_cm3"],
                            pad_mass=geo["effective_pad_kg"], d_nm=5., drive=rest["zero"]["pulse"](),
                            rest=0., span=8, wave_cycle="finish")
    wave = data["wave"]
    channels = ("t_ms", "film_mm", "load_mm", "gap_um", "force_N", "port_mC", "applied_MVm")
    factors = (1000, 10**6, 10**6, 1000, 10**6, 10**6, 5000)
    rows = [[round(x*f) for x, f in zip(row, factors, strict=True)]
            for row in zip(*(wave[k] for k in channels), strict=True)]
    return dict(schema=SCHEMA, source="synthetic", columns=COLUMNS, positive_gap="separated",
                specimen="Q51 reference" if kind == "biased" else "Q52 reference",
                mounting=kind+" reference geometry with 10 percent B", state="after five slots, ideal insulation",
                protocol="Last command, request at 100 ms, idle after rail reaches zero. Assumed illustrative limits.",
                force_kind="compressive_only", uncertainty_source="Illustrative simultaneous bounds including rounding",
                speed_source="Illustrative upper bound on relative motion", range_source="B cohesive interaction law",
                speed_mm_s=300, mount_nm=round(data["gap_um"]*1000), range_nm=[20000, 20000],
                receiver_mass_mg=[1000, 1000], spring_mN_m=[829231, 829232],
                end_velocity_um_s=round(data["cycles"][-1]["end_m_s"]*10**6),
                energy_limit_pJ=41462, force_floor_uN=1000, cutoff_us=60000, shutdown_us=100000,
                zero_rail_us=120000 if kind == "biased" else 100000,
                absolute_bounds=dict(time_us=5, pad_nm=500, receiver_nm=500, gap_nm=500, mount_nm=1,
                                     normal_uN=50, terminal_nC=1, rail_mV=1, end_velocity_um_s=10),
                samples=rows)


def main(argv=None):
    return gap["run_cli"](argv, __doc__, ("biased", "neutral"), "synthetic Q51 or Q52 shutdown", example, analyze)


if __name__ == "__main__":
    sys.exit(main())

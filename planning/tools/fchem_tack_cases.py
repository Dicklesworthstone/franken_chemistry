"""FW-82.03 checks `fchem tack trace` and `fchem tack panel` with an exact calculation that shares neither code nor method.

The command bounds a trace with interval arithmetic and a panel with its lowest and its highest path. This module applies
each of the 16 corners of the calibration to the samples themselves, and it goes through every history that the bounds
and the missing visits leave possible. Work is taken between the points where the force is zero, with the value halfway.

It reads the plain documents that this module and the examples write. Agreement says that two programs read the same
documents the same way. It says nothing about how a trace was taken.
"""
from dataclasses import dataclass
from fractions import Fraction as F
from itertools import permutations, product
from math import lcm
import json
from pathlib import Path
from random import Random
import re

from fchem_e2e_cases import ROOT, USAGE, Case

INPUTS = ROOT / "annex/fchem-durability/examples/inputs"
SINGLE = INPUTS / "withdrawal.tack"
PLAN = INPUTS / "tack-panel/panel.exposure"
TRACES = tuple(INPUTS / "tack-panel" / name for name in ("a-wet.tack", "a-dry.tack", "b-wet.tack"))
LAW = INPUTS / "tack-crossing.exposure"
TRACE, PANEL = ("tack", "trace"), ("tack", "panel")
NO_SCHEDULE, UNDEFINED = "FCHEM-DUR-PATH-LAW-UNDECLARED", "FCHEM-PROT-EXTRACT-UNDEFINED"
MISSING = "FCHEM-ID-MISSING-AXIS"
DIFFERS, INCOMPLETE = "FCHEM-GYM-REPLAY-DIFFERS", "FCHEM-GYM-REPLAY-INCOMPLETE"
OPEN = "Indeterminate"
WORK, STRESS = "probe_tack_work", "probe_tack_max_stress"
UNITS = {WORK: "J/m2", STRESS: "Pa"}
BOX = ("baseline_offset_n", "force_gain", "separation_gain", "area_support_m2")
METHOD = ("probe_material", "probe_geometry", "probe_surface_finish", "contact_time_s", "contact_pressure_pa",
          "debond_rate_m_s", "temperature_k", "relative_humidity", "film_thickness_m", "substrate", "contamination")
WORDS = {"probe_material", "probe_geometry", "probe_surface_finish", "substrate", "contamination"}


def lines(text):
    for line in text.splitlines():
        if line.strip() and not line.startswith("#"):
            key, value = line.split("=", 1)
            yield key, value


def pull(samples):
    """Peak force and work of a curve that is straight between its samples. Compression does no work here."""
    points = [samples[0]]
    for (x, f), (y, g) in zip(samples, samples[1:]):
        if f * g < 0:
            points.append((x + (y - x) * f / (f - g), F(0)))
        points.append((y, g))
    halfway = (((y - x), (f + g) / 2) for (x, f), (y, g) in zip(points, points[1:]))
    return max(F(0), *(f for _, f in points)), sum((width * force for width, force in halfway if force > 0), F(0))


def exact_prefix(prefix, piece, total):
    """Can the accumulator add nonnegative areas before cancelling the common factor?"""
    if not fits_i128(piece) or max(total.numerator, total.denominator) > 10**24:
        return False
    # At unlike denominators the unreduced numerator must fit signed i128. At equal denominators
    # Rational adds magnitudes as u128, which can hold the sum of two nonnegative i128s.
    if prefix.denominator == piece.denominator:
        return True
    common = lcm(prefix.denominator, piece.denominator)
    return total.numerator * (common // total.denominator) < 2**127


def work_limits(samples, offset=F(0)):
    """Outward bounds on work in N m before applying the positive calibration factors.

    Split each straight segment independently at its zero using pull(). When either running endpoint exceeds the
    fraction budget, round the prefix and the new segment separately to the 2⁻⁵³ grid. A single rounding of the
    final integral would miss visits whose threshold falls inside the resulting interval.
    """
    low = high = F(0)
    scale = 2**53
    points = [(x, force - offset) for x, force in samples]
    for a, b in zip(points, points[1:]):
        piece = pull((a, b))[1]
        ends = low + piece, high + piece
        if exact_prefix(low, piece, ends[0]) and exact_prefix(high, piece, ends[1]):
            low, high = ends
        else:
            low = F((low * scale).__floor__() + (piece * scale).__floor__(), scale)
            high = F((high * scale).__ceil__() + (piece * scale).__ceil__(), scale)
    return low, high


def fits_i128(value):
    return -2**127 <= value.numerator < 2**127 and value.denominator < 2**127


def scale_work_bound(raw, force_per_area, separation_gain, up):
    """Scale one nonnegative work endpoint; round raw work outwards to 2^-53 only on signed i128 overflow."""
    if raw < 0 or force_per_area <= 0 or separation_gain <= 0:
        raise ValueError("expected nonnegative work and positive calibration factors")
    if not (fits_i128(force_per_area) and fits_i128(separation_gain)):
        raise OverflowError("calibration factor exceeds signed i128")
    # Only the reduced product matters. The final gain can cancel an oversized prefix.
    scaled = raw * force_per_area * separation_gain
    if fits_i128(scaled):
        return scaled, False
    scale = 2**53
    rounded = F((raw * scale).__ceil__() if up else (raw * scale).__floor__(), scale)
    scaled = rounded * force_per_area * separation_gain
    if not (fits_i128(rounded) and fits_i128(scaled)):
        raise OverflowError("scaled work exceeds signed i128")
    return scaled, rounded != raw


def too_long(samples):
    low, high = work_limits(samples)
    return low != high


@dataclass(frozen=True)
class Trace:
    fields: dict
    samples: tuple

    def at(self, offset=F(0), force=F(1), travel=F(1), area=None):
        """Peak stress and work if the instrument had exactly these errors."""
        area = area or F(self.fields["original_area_m2"])
        peak, work = pull([(travel * x, force * (f - offset)) for x, f in self.samples])
        return {STRESS: peak / area, WORK: work / area}

    @property
    def box(self):
        if "calibration_source" not in self.fields:
            return None
        return [tuple(map(F, self.fields[name].split(","))) for name in BOX]

    def corners(self):
        return [self.at(*corner) for corner in product(*self.box)]

    def range(self, endpoint):
        """Each error moves both numbers in one direction only, so they are lowest and highest at corners."""
        values = [values[endpoint] for values in self.corners()]
        return min(values), max(values)

    def calibrated_work(self):
        """The smallest and largest possible work, with a separate bound on numerical rounding at each end."""
        offsets, forces, travels, areas = self.box
        intervals = [work_limits(self.samples, offset) for offset in offsets]
        low, low_scaled = scale_work_bound(intervals[1][0], forces[0] / areas[1], travels[0], False)
        high, high_scaled = scale_work_bound(intervals[0][1], forces[1] / areas[0], travels[1], True)
        # Check the result also against all 16 physical corners, without rounding any of their integrals.
        exact_low, exact_high = self.range(WORK)
        slack = F(2 * (len(self.samples) - 1), 2**53) * forces[1] * travels[1] / areas[0]
        if not (0 <= exact_low - low <= slack and 0 <= high - exact_high <= slack):
            raise ValueError("work enclosure is unsound or wider than the rounding budget")
        return (low, high), any(a != b for a, b in intervals) or low_scaled or high_scaled

    def reported_range(self, endpoint):
        if endpoint == WORK:
            return self.calibrated_work()[0]
        return self.range(endpoint)

    def rounded_work(self):
        return too_long(self.samples) or bool(self.box and self.calibrated_work()[1])


def read_trace(text):
    fields, samples = {}, []
    for key, value in lines(text):
        if key == "sample":
            samples.append(tuple(map(F, value.split(","))))
        elif key in fields:
            raise ValueError(f"{key} is there twice")
        else:
            fields[key] = value
    return Trace(fields, tuple(samples))


def happens(event, above, times, dwell=None):
    """`above` and `times` end at the horizon."""
    if event == "first":
        return any(above)
    if event == "terminal":
        return above[-1]
    return any(all(above[i:j + 1]) and times[j] - times[i] >= dwell for i in range(len(times)) for j in range(i, len(times)))


@dataclass(frozen=True)
class Panel:
    fields: dict
    checkpoints: list  # (time, label)
    specimens: list
    visits: dict  # (specimen, label) -> ("visit", site, reference) or ("missing", reason)
    traces: dict  # reference -> (file, text, trace)

    def rounded_work(self):
        """A panel uses calibration extremes only, even if the nominal trace rounded."""
        return self.fields["endpoint"] == WORK and any(
            trace.calibrated_work()[1] for _, _, trace in self.traces.values())

    def filed(self, specimen, label):
        kind, *rest = self.visits[specimen, label]
        return self.traces[rest[1]] if kind == "visit" else None

    def range(self, specimen, label):
        filed = self.filed(specimen, label)
        return filed and filed[2].reported_range(self.fields["endpoint"])

    def states(self, specimen):
        """What each inspection up to the horizon can have been: above the limit, not above it, or both."""
        limit, states = F(self.fields["threshold"]), []
        for time, label in self.checkpoints:
            if time <= F(self.fields["horizon_s"]):
                low, high = self.range(specimen, label) or (limit, limit + 1)
                states.append([above for above in (False, True) if (high > limit if above else low <= limit)])
        return states

    def outcomes(self, specimen, event=None, dwell=None, fixed=()):
        """Every answer that some possible history of this specimen gives. `fixed` replaces the state of some inspections."""
        states = self.states(specimen)
        for index, above in fixed:
            states[index] = [above]
        event = event or self.fields["event"]
        if event == "persistent":
            dwell = dwell or F(self.fields["dwell_s"])
        times = [time for time, _ in self.checkpoints][:len(states)]
        return {happens(event, history, times, dwell) for history in product(*states)}

    def open(self):
        """Inspections on which the answer of their specimen can turn: (specimen, label, state, if clear, if above)."""
        event, dwell = self.fields["event"], F(self.fields.get("dwell_s", 0))
        for specimen in self.specimens:
            if len(self.outcomes(specimen)) == 1:
                continue
            states = self.states(specimen)
            times = [time for time, _ in self.checkpoints][:len(states)]
            for index, state in enumerate(states):
                both = [[*history[:index], above, *history[index + 1:]] for above in (False, True)
                        for history in product(*states)] if len(state) == 2 else []
                if any(happens(event, a, times, dwell) != happens(event, b, times, dwell)
                       for a, b in zip(both, both[len(both) // 2:])):
                    label = self.checkpoints[index][1]
                    yield (specimen, label, "open" if self.filed(specimen, label) else "missing",
                           *(said(self.outcomes(specimen, fixed=[(index, above)])) for above in (False, True)))


def said(outcomes):
    return "open" if len(outcomes) == 2 else "yes" if True in outcomes else "no"


def read_panel(plan, traces):
    """`traces` maps the name of each file to its text."""
    fields, checkpoints, specimens, visits = {}, [], [], {}
    for key, value in lines(plan):
        if key == "checkpoint":
            time, label = value.split("|")
            checkpoints.append((F(time), label))
        elif key == "specimen":
            specimens.append(value)
        elif key in ("visit", "missing"):
            specimen, label, *rest = value.split("|")
            visits[specimen, label] = (key, *rest)
        else:
            fields[key] = value
    read = {}
    for file, text in traces.items():
        trace = read_trace(text)
        read[trace.fields["trace_source"]] = file, text, trace
    return Panel(fields, checkpoints, specimens, visits, read)


def same(what, found, expected):
    if found != expected:
        raise ValueError(f"{what}: the command says {found!r}, and the exact calculation {expected!r}")


def rounded(what, shown, exact, down):
    """`shown` is the exact value to six decimals, never on the wrong side of it."""
    gap = exact - F(str(shown))
    if not 0 <= (gap if down else -gap) < F(1, 10**6):
        raise ValueError(f"{what}: the command prints {shown}, and exact is {float(exact)}")


def check_range(what, row, exact, expected, unit):
    same(f"{what} exact", tuple(map(F, exact)), expected)
    rounded(f"{what} low", row["lo"], expected[0], True)
    rounded(f"{what} high", row["hi"], expected[1], False)
    same(f"{what} unit", row["unit"], unit)


def check_method(shown, trace):
    expected = {name: trace.fields[name] if name in WORDS else F(trace.fields[name]) for name in METHOD}
    same("method", {name: value if name in WORDS else F(value) for name, value in shown.items()}, expected)


def check_trace(file, text, payload, digest):
    trace = read_trace(text)
    same("schema", payload["schema"], "fchem.tack-trace.v1")
    same("product verdict", payload["product_verdict"], OPEN)
    same("document", payload["document"], {"file": file, "blake3": digest(text)})
    nominal, exact = trace.at(), payload["exact"]
    long = too_long(trace.samples)
    same("work has no exact value", exact["work_j_m2"] is None, long)
    if long:
        low, high = F(str(payload["work"]["lo"])), F(str(payload["work"]["hi"]))
        if not low <= nominal[WORK] <= high or high - low > F(3, 10**6) or "value" in payload["work"]:
            raise ValueError(f"work bounds: the command prints {float(low)} to {float(high)}, and exact is {float(nominal[WORK])}")
        same("work unit", payload["work"]["unit"], UNITS[WORK])
    for name, endpoint in (("max_stress", STRESS), ("work", WORK))[:1 if long else 2]:
        same(f"{name} exact", F(exact["max_stress_pa" if endpoint == STRESS else "work_j_m2"]), nominal[endpoint])
        rounded(name, payload[name]["value"], nominal[endpoint], True)
        same(f"{name} unit", payload[name]["unit"], UNITS[endpoint])
    bounds = payload["with_calibration"]
    same("calibration is stated", (bounds is not None, exact["with_calibration"] is not None), (trace.box is not None,) * 2)
    if bounds:
        for name, key, endpoint in (("max_stress", "max_stress_pa", STRESS), ("work", "work_j_m2", WORK)):
            check_range(f"{name} with calibration", bounds[name], exact["with_calibration"][key], trace.reported_range(endpoint), UNITS[endpoint])
        same("calibration source", bounds["source"], trace.fields["calibration_source"])
        for name, box in zip((*BOX[:3], "original_area_m2"), trace.box):
            same(name, tuple(map(F, bounds[name])), box)
    for name in ("origin", "specimen", "checkpoint", "trace_source", "probe_site", "exposure_protocol", "failure_mode", "residue",
                 "baseline_source", "area_source"):
        same(name, payload[name], trace.fields.get(name))
    same("area", F(payload["original_area_m2"]), F(trace.fields["original_area_m2"]))
    same("samples", payload["samples"], len(trace.samples))
    check_method(payload["method"], trace)
    check_rounding(payload, long or bool(trace.box and trace.calibrated_work()[1]))


def check_rounding(payload, expected):
    shown = any("rounded outwards" in line for line in payload["limitations"])
    same("work rounding disclosure", shown, expected)


def check_panel(plan_file, plan, traces, payload, digest, *, shared=False):
    panel = read_panel(plan, traces)
    fields, unit = panel.fields, UNITS[panel.fields["endpoint"]]
    limit, horizon = F(fields["threshold"]), F(fields["horizon_s"])
    same("schema", payload["schema"], "fchem.tack-panel.v1")
    same("product verdict", payload["product_verdict"], OPEN)
    same("event", payload["event"], fields["event"])
    same("limit", [payload["limit"]["observable"], F(payload["limit"]["value"]), payload["limit"]["unit"], payload["limit"]["source"]],
         [fields["endpoint"], limit, unit, fields["threshold_source"]])
    same("horizon", F(payload["horizon_s"]), horizon)
    same("dwell", payload["dwell_s"] and F(payload["dwell_s"]), F(fields["dwell_s"]) if fields["event"] == "persistent" else None)
    for name in ("origin", "exposure_protocol", "site_sampling_premise"):
        same(name, payload[name], fields[name])

    same("planned specimens", payload["planned_specimens"], len(panel.specimens))
    outcomes = {specimen: panel.outcomes(specimen) for specimen in panel.specimens}
    same("specimens", [(row["specimen"], row["event"]) for row in payload["specimens"]],
         [(specimen, said(answers)) for specimen, answers in outcomes.items()])
    low, high = (sum(pick(answers) for answers in outcomes.values()) for pick in (min, max))
    same("count", (payload["above"]["lo"], payload["above"]["hi"]), (low, high))
    same("share", (F(payload["share"]["lo"]), F(payload["share"]["hi"])), (F(low, len(outcomes)), F(high, len(outcomes))))

    planned = [(specimen, time, label) for specimen in panel.specimens for time, label in panel.checkpoints]
    same("visits", [(row["specimen"], F(row["time_s"]), row["checkpoint"]) for row in payload["visits"]], planned)
    documents = [("schedule", plan_file, digest(plan), None, None)]
    for row, (specimen, time, label) in zip(payload["visits"], planned):
        what, bounds, filed = f"{specimen} {label}", panel.range(specimen, label), panel.filed(specimen, label)
        same(f"{what} counts", row["counts"], time <= horizon)
        if filed:
            file, text, trace = filed
            documents.append(("trace", file, digest(text), specimen, label))
            check_range(what, row, row["exact"], bounds, unit)
            same(f"{what} state", row["state"], "above" if bounds[0] > limit else "open" if bounds[1] > limit else "not above")
        else:
            same(what, (row["state"], row["lo"], row["hi"], row["exact"]), ("missing", None, None, None))
        same(f"{what} reason", row["missing_because"], None if filed else panel.visits[specimen, label][1])
        for name in ("trace_source", "probe_site", "calibration_source"):
            same(f"{what} {name}", row[name], trace.fields.get(name) if filed else None)
    same("documents", [tuple(row[name] for name in ("role", "file", "blake3", "specimen", "checkpoint")) for row in payload["documents"]],
         documents)
    check_method(payload["method"], next(iter(panel.traces.values()))[2])
    check_rounding(payload, panel.rounded_work())

    left = list(panel.open())
    same("open visits", [tuple(row[name] for name in ("specimen", "checkpoint", "state", "if_clear", "if_above")) for row in payload["open"]], left)
    check_next(payload["next"], left, high - low, panel)
    same("requested shared gain", "joint" in payload, shared)
    if shared:
        check_shared(panel, payload["joint"])


def check_next(text, left, undecided, panel):
    """The advice may name only a visit that decides its specimen whichever way it comes out."""
    settling = {(specimen, label) for specimen, label, _, *answers in left if "open" not in answers}
    if not undecided:
        same("advice", text.startswith("Nothing is open"), True)
    elif settling:
        found = re.match(r"Specimen (.*) at (.*) \((.*) s\) settles (the count|that specimen) either way\.", text)
        if not found or found.groups()[:2] not in settling:
            raise ValueError(f"advice: {text!r}, and these visits settle something: {sorted(settling)}")
        same("time in the advice", F(found[3]), next(time for time, label in panel.checkpoints if label == found[2]))
        same("reach of the advice", found[4], "the count" if undecided == 1 else "that specimen")
    else:
        same("advice", text.startswith(f"No single visit settles specimen {left[0][0]} whichever way"), True)


def check_tack(args, payload, digest):
    """Read the files that an invocation named, and check its answer."""
    def text(name):
        return (ROOT / name).read_text(encoding="utf-8")  # an absolute name stays what it is

    files, shared = [], False
    rest = iter(args[2:])
    for word in rest:
        if word == "--out-receipt":
            next(rest)
        elif word == "--shared-force-gain":
            shared = True
        else:
            files.append(word)
    if tuple(args[:2]) == TRACE:
        return check_trace(files[0], text(files[0]), payload, digest)
    return check_panel(files[0], text(files[0]), {name: text(name) for name in files[1:]}, payload, digest, shared=shared)


def swap(text, *pairs):
    for old, new in pairs:
        if text.count(old) != 1:
            raise ValueError(f"{old!r} is there {text.count(old)} times")
        text = text.replace(old, new)
    return text


def example():
    return PLAN.read_text(encoding="utf-8"), {path.name: path.read_text(encoding="utf-8") for path in TRACES}


def event(plan, name, dwell="10"):
    return swap(plan, ("event=first", f"event={name}" + (f"\ndwell_s={dwell}" if name == "persistent" else "")))


def stress(plan):
    return swap(plan, (f"endpoint={WORK}", f"endpoint={STRESS}"), ("threshold=20\n", "threshold=20000\n"), ("unit=J/m2", "unit=Pa"))


def completed(gain, dry):
    """One history of the example with nothing left open: the shared force gain is known, and B was tested dry at `dry` N."""
    plan, traces = example()
    exact = ("force_gain=1,2", "force_gain=1,1")
    done = {}
    for name, text in traces.items():
        peak = read_trace(text).samples[1][1]
        done[name] = swap(text, exact, (f"sample=0.001,{peak}", f"sample=0.001,{peak * gain}"))
    done["b-dry.tack"] = swap(traces["a-dry.tack"], exact, ("specimen=A", "specimen=B"), ("trace_source=A/dry", "trace_source=B/dry"),
                              ("sample=0.001,1", f"sample=0.001,{dry}"))
    return swap(plan, ("missing=B|dry|post-drying acquisition unavailable", "visit=B|dry|right|B/dry")), done


HISTORIES = {(1, 1): (1, 0, 0), (1, 3): (2, 1, 0), (2, 1): (2, 0, 0), (2, 3): (2, 1, 1)}
CALIBRATED = ("baseline_offset_n=-0.5,0.5", "force_gain=0.9,1.1", "separation_gain=0.8,1.2", "area_support_m2=0.00009,0.00011")


def write_trace(samples, box=None, **fields):
    """A trace like the one of the example, with these samples as (separation, force) text."""
    head = SINGLE.read_text(encoding="utf-8").split("\nsample=")[0]
    for name, value in fields.items():
        head, count = re.subn(rf"^{name}=.*$", lambda _: f"{name}={value}", head, flags=re.MULTILINE)
        if not count:
            head += f"\n{name}={value}"
    rows = [f"sample={x},{f}" for x, f in samples]
    if box:
        rows += ["calibration_source=authored bounds", *box]
    return "\n".join([head, *rows]) + "\n"


def signed():
    return write_trace([("0", "-2"), ("0.002", "2"), ("0.005", "-1")], CALIBRATED)


def draw_samples(draw):
    """It starts and ends at -1 N or below, so that every offset in `draw_box` leaves a complete pull-off."""
    x, rows = F(0), [("0", str(F(-draw.randrange(100, 400), 100)))]
    for _ in range(draw.randrange(1, 8)):
        x += F(draw.randrange(1, 300), 10**5)
        rows.append((str(x), str(F(draw.randrange(-300, 500), 100))))
    return [*rows, (str(x + F(1, 1000)), str(F(-draw.randrange(100, 300), 100)))]


def draw_box(draw):
    def around(center, most):
        return ",".join(str(center + sign * F(draw.randrange(most), 100) * (center or 1)) for sign in (-1, 1))

    return tuple(f"{name}={around(center, most)}" for name, center, most in zip(BOX, (F(0), F(1), F(1), F(1, 10**4)), (90, 30, 30, 20)))


def draw_panel(draw):
    """A panel with a limit in the middle of its own values, so that all three states occur."""
    specimens, labels = [f"S{i}" for i in range(draw.randrange(1, 5))], [f"c{i}" for i in range(draw.randrange(1, 5))]
    times = sorted(draw.sample(range(0, 100), len(labels)))
    rows, traces, ends = [], {}, []
    endpoint = draw.choice((WORK, STRESS))
    for specimen, label in product(specimens, labels):
        # The first visit always has a trace, because the method of a panel comes from one.
        if traces and draw.random() < 0.2:
            rows.append(f"missing={specimen}|{label}|lost {specimen} {label}")
            continue
        reference = f"{specimen}/{label}"
        rows.append(f"visit={specimen}|{label}|site {label}|{reference}")
        text = write_trace(draw_samples(draw), draw_box(draw), specimen=specimen, checkpoint=label, trace_source=reference,
                           probe_site=f"site {label}", exposure_protocol="authored protocol")
        traces[f"{specimen}-{label}.tack"] = text
        ends += read_trace(text).range(endpoint)
    kind = draw.choice(("first", "terminal", "persistent"))
    # Sometimes the limit is exactly one of the ends: equal is not above.
    limit = sorted(ends)[len(ends) // 2] + draw.choice((0, 1))
    head = ["exposure_protocol=authored protocol", "site_sampling_premise=authored premise", "origin=synthetic-control",
            f"endpoint={endpoint}", f"threshold={limit}", f"unit={UNITS[endpoint]}", "threshold_source=authored limit", f"event={kind}",
            f"horizon_s={draw.choice(times)}"]
    if kind == "persistent":
        head.append(f"dwell_s={draw.randrange(1, 60)}")
    draw.shuffle(rows)
    return "\n".join([*head, *(f"checkpoint={t}|{label}" for t, label in zip(times, labels)),
                      *(f"specimen={name}" for name in specimens), *rows]) + "\n", traces


def offset_rounding():
    """The nominal trace has zero work. Only the lowest possible baseline gives a long fraction."""
    _, traces = example()
    head = traces["a-wet.tack"].split("sample=", 1)[0]
    return head + """sample=0,-0.5
sample=0.0000123,-0.000000000001
sample=0.0000234,-0.512345678901
calibration_source=synthetic baseline uncertainty
baseline_offset_n=-0.5,0.5
force_gain=1,1
separation_gain=1,1
area_support_m2=0.0001,0.0001
"""


def noisy():
    """One pull with a tail that crosses zero at every sample. No calibration, so only the length of the sum is new."""
    forces = "-0.05 2 -0.0041 0.006 -0.0043 0.0064 -0.0045 0.0068 -0.0059 0.0072 -0.0065 0.0074 -0.0075 0.0076 -0.0081 0.0082 -0.0041"
    return write_trace([(str(F(i, 10**5)), force) for i, force in enumerate(forces.split())])


# `fchem` asks about units and signs before it answers. The library below it integrates whatever it reads.
ONLY_FCHEM = {"in-millimetres", "tension-as-negative"}


def nominal_rounding():
    """Zero crossings round only in the nominal trace; both calibration extremes stay exact and complete."""
    return swap(
        offset_rounding(),
        ("0.0000123,-0.000000000001", "0.0000123,0.499999999999"),
        ("0.0000234,-0.512345678901", "0.0000234,-0.012345678901\nsample=0.0000345,-0.5"),
    )


def compression_offset(only=False):
    """The shifted compression alone overflows i128. It is below zero at every calibration corner."""
    _, traces = example()
    below = "-10000000000000000000/10000000000000000001"
    return swap(traces["a-wet.tack"],
                ("sample=0,0", "sample=0," + ("-1" if only else below)),
                ("sample=0.001,3", "sample=0.001," + (below if only else "3")),
                ("sample=0.002,0", "sample=0.002,-1"),
                ("baseline_offset_n=0,0", "baseline_offset_n=-1e-20,0"))


def short_crossing(rising=False):
    """One tensile triangle needs a denominator larger than signed i128, even after reduction."""
    _, traces = example()
    peak_at = "0.000000000001" if rising else "0.001"
    return swap(traces["a-wet.tack"],
                ("sample=0,0", "sample=0,-1"),
                ("sample=0.001,3", f"sample={peak_at},1.0000000000001"),
                ("sample=0.002,0", "sample=0.001000000001,-1"))


def scaling_rounding(gains="0.99999997,1.00000003"):
    """Exact raw work fits 10^24, while scaling by the gains overflows signed i128 and rounds raw work to 2^-53."""
    _, traces = example()
    head = traces["a-wet.tack"].split("sample=", 1)[0]
    return head + f"""sample=0,-50
sample=0.02,50.000001
sample=0.04,-100
calibration_source=synthetic scaling overflow bounds
baseline_offset_n=0,0
force_gain={gains}
separation_gain={gains}
area_support_m2=0.0001,0.0001
"""


def crossing_sum(half=False):
    """Two crossings. Halving both distances lets the unreduced sum fit in signed i128."""
    middle, end = ("0.015", "0.03") if half else ("0.03", "0.06")
    samples = [("0", "-91818.181818181819"), (middle, "90000"), (end, "-91818.181818181820636363636363636371")]
    return write_trace(samples, original_area_m2="0.01", film_thickness_m="0.01",
                       area_source="100 mm square original contact footprint", probe_geometry="100 mm square flat punch")


def trace_questions():
    """(name, text, exit, refusal code, words that the answer must show)"""
    yield "signed", signed(), 0, "", ("243/22", "275/4")
    yield "twice-the-travel", write_trace([("0", "-2"), ("0.004", "2"), ("0.010", "-1")], CALIBRATED), 0, "", ()
    yield "two-lobes", write_trace([("0", "-1"), ("0.001", "2"), ("0.002", "-1"), ("0.003", "3"), ("0.004", "3"), ("0.006", "-2")]), 0, "", ()
    yield "noisy-tail", noisy(), 0, "", ("rounded outwards",)
    yield "sum-before-cancelling", crossing_sum(), 0, "", ("rounded outwards",)
    yield "half-the-travel", crossing_sum(half=True), 0, "", ()
    yield "rounded-offset", offset_rounding(), 0, "", ("rounded outwards",)
    yield "rounded-nominal", nominal_rounding(), 0, "", ("rounded outwards",)
    yield "rounded-scaling", scaling_rounding(), 0, "", ("rounded outwards",)
    yield "short-rise", short_crossing(rising=True), 0, "", ("rounded outwards",)
    yield "short-return", short_crossing(), 0, "", ("rounded outwards",)
    yield "offset-below-zero", compression_offset(), 0, "", ("rounded outwards",)
    yield "only-compression", compression_offset(only=True), 0, "", ()
    many = [("0", "0"), ("0.0000123", "1.234567890123"), ("0.0000234", "-0.012345678901")]
    yield "twelve-decimals", write_trace(many), 0, "", ("rounded outwards",)
    yield "never-in-tension", write_trace([("0", "-1"), ("0.001", "-0.5"), ("0.002", "0")]), 0, "", ()
    draw = Random(8203)
    for i in range(16):
        yield f"random-{i:02}", write_trace(draw_samples(draw), draw_box(draw) if i % 4 else None), 0, "", ()
    lines_of = [("0", "-2"), ("0.002", "2"), ("0.005", "-1")]
    yield "gain-excludes-one", write_trace(lines_of, (CALIBRATED[0], "force_gain=2,2", *CALIBRATED[2:])), 2, UNDEFINED, ("1 is not between them",)
    yield "offset-hides-the-return", write_trace(lines_of, ("baseline_offset_n=-1.5,0", *CALIBRATED[1:])), 2, UNDEFINED, ("return to baseline",)
    yield "never-released", write_trace(lines_of[:2]), 2, UNDEFINED, ("return to baseline",)
    yield "going-back", write_trace([lines_of[0], lines_of[1], ("0.001", "2"), lines_of[2]]), 2, UNDEFINED, ("increase strictly",)
    yield "in-millimetres", write_trace([("0", "-2"), ("2", "2"), ("5", "-1")]), 2, UNDEFINED, ("Check the unit", "sample=")
    yield "tension-as-negative", write_trace([("0", "0"), ("0.002", "-2"), ("0.005", "0")]), 2, UNDEFINED, ("change the sign",)
    yield "powers-of-ten", write_trace([("0E+00", "-2"), ("2.0E-03", "0.2e1"), ("5e-3", "-1")], CALIBRATED), 0, "", ()
    yield "half-a-calibration", write_trace(lines_of, CALIBRATED[:3]), 2, MISSING, ("area_support_m2",)


def panel_questions():
    """(name, schedule, traces, exit, refusal code, words that the answer must show)"""
    plan, traces = example()
    events = ("first", "terminal", "persistent")
    # At equality an exact upper end would be clear. The upper bound rounded outwards leaves this visit open.
    changed = {**traces, "a-wet.tack": offset_rounding()}
    exact = read_trace(changed["a-wet.tack"]).range(WORK)[1]
    wet = swap(plan, ("horizon_s=20", "horizon_s=10"), ("threshold=20\n", f"threshold={exact}\n"))
    yield "rounded-offset-work", wet, changed, 0, "", ("rounded outwards", '"above":{"lo":1,"hi":2}')
    yield "rounded-offset-stress", stress(plan), changed, 0, "", ()
    yield "unrounded-bounds", plan, {**traces, "a-wet.tack": nominal_rounding()}, 0, "", ()
    scaling = {**traces, "a-wet.tack": scaling_rounding()}
    yield "rounded-scaling-work", plan, scaling, 0, "", ("rounded outwards", '"above":{"lo":1,"hi":2}')
    yield "rounded-scaling-stress", stress(plan), scaling, 0, "", ()
    short = {**traces, "a-wet.tack": short_crossing()}
    yield "short-return-work", plan, short, 0, "", ("rounded outwards",)
    yield "short-return-stress", stress(plan), short, 0, "", ()
    compressed = {**traces, "a-wet.tack": compression_offset()}
    yield "offset-below-zero-stress", stress(plan), compressed, 0, "", ()
    for name in events:
        yield f"{name}", event(plan, name), traces, 0, "", ()
        yield f"{name}-stress", event(stress(plan), name), traces, 0, "", ()
        # The first inspection alone is every event at once, except one that has to last.
        yield f"{name}-wet-only", swap(event(plan, name), ("horizon_s=20", "horizon_s=10")), traces, 0, "", ()
        for (gain, dry), counts in HISTORIES.items():
            whole, done = completed(gain, dry)
            count = counts[events.index(name)]
            words = (f'"above":{{"lo":{count},"hi":{count}}}', "Nothing is open")
            yield f"{name}-gain-{gain}-dry-{dry}", event(whole, name), done, 0, "", words
            yield f"{name}-gain-{gain}-dry-{dry}-stress", event(stress(whole), name), done, 0, "", words
    yield "a-longer-dwell", event(plan, "persistent", "11"), traces, 0, "", ('"above":{"lo":0,"hi":0}',)
    for limit in ("10", "30", "60", "40", "599999/10000"):
        yield f"limit-{limit.replace('/', '-')}", swap(plan, ("threshold=20\n", f"threshold={limit}\n")), traces, 0, "", ()
    for i, order in enumerate(permutations(traces)):
        yield f"order-{i}", plan, {name: traces[name] for name in order}, 0, "", ()
    draw = Random(8204)
    for i in range(24):
        yield (f"random-{i:02}", *draw_panel(draw), 0, "", ())

    def changed(file, *pairs):
        return {**traces, file: swap(traces[file], *pairs)}

    lost = re.sub(r"calibration_source=.*", "", traces["b-wet.tack"], flags=re.DOTALL)
    yield "lost-calibration", plan, {**traces, "b-wet.tack": lost}, 2, NO_SCHEDULE, ("bounds of the calibration",)
    yield ("the-same-site-twice", swap(plan, ("visit=A|dry|right", "visit=A|dry|left")),
           changed("a-dry.tack", ("probe_site=right", "probe_site=left")), 2, NO_SCHEDULE, ("the same place",))
    yield "another-site", plan, changed("a-dry.tack", ("probe_site=right", "probe_site=middle")), 2, NO_SCHEDULE, ("probe_site=middle",)
    yield "another-checkpoint", plan, changed("a-dry.tack", ("checkpoint=dry", "checkpoint=wet")), 2, NO_SCHEDULE, ("checkpoint=wet",)
    yield "swapped-labels", swap(plan, ("checkpoint=10|wet", "checkpoint=10|x"), ("checkpoint=20|dry", "checkpoint=20|wet"),
                                 ("checkpoint=10|x", "checkpoint=10|dry")), traces, 0, "", ()
    yield "without-b", swap(plan, ("specimen=B\n", "")), traces, 2, NO_SCHEDULE, ("no `specimen` line",)
    yield "b-never-mentioned", swap(plan, ("missing=B|dry|post-drying acquisition unavailable\n", "")), traces, 2, NO_SCHEDULE, ("no line about specimen `B`",)
    yield "independence", swap(plan, ("event=first", "event=first\nlaw=independent")), traces, 2, NO_SCHEDULE, ()
    yield "a-probability", swap(plan, ("event=first", "event=first\nprobabilities=0.1,0.1")), traces, 2, NO_SCHEDULE, ("probabilities",)
    yield "the-weighted-control", LAW.read_text(encoding="utf-8"), traces, 2, NO_SCHEDULE, ("probabilities",)
    yield "no-dwell", swap(plan, ("event=first", "event=persistent")), traces, 2, NO_SCHEDULE, ("no line for `dwell_s`",)
    yield "between-inspections", swap(plan, ("horizon_s=20", "horizon_s=15")), traces, 2, NO_SCHEDULE, ("no inspection is at 15 s",)


def save(path, text):
    with path.open("x", encoding="utf-8") as stream:
        stream.write(text)
    return str(path)


def panel_files(folder, plan, traces):
    folder.mkdir()
    return save(folder / "panel.exposure", plan), *(save(folder / name, text) for name, text in traces.items())


def tack_cases(folder):
    for name, text, code_exit, code, prints in trace_questions():
        path = save(folder / f"tack-{name}.tack", text)
        yield Case("tack-refusal" if code else "tack-control", (*TRACE, path), (code_exit,), code, claim="" if code else "NoClaim", prints=prints)
    for name, plan, traces, code_exit, code, prints in panel_questions():
        files = panel_files(folder / f"tack-{name}", plan, traces)
        yield Case("tack-refusal" if code else "tack-control", (*PANEL, *files), (code_exit,), code, claim="" if code else "NoClaim", prints=prints)
        if name.removesuffix("-stress") in COUNTS or name == "limit-40":
            yield Case("tack-control", (*PANEL, *files, "--shared-force-gain"), (0,), "", claim="NoClaim")
    plan, traces = example()
    traces["b-wet.tack"] = swap(traces["b-wet.tack"], ("force_gain=1,2", "force_gain=1,3/2"))
    files = panel_files(folder / "tack-divergent-gains", plan, traces)
    yield Case("tack-refusal", (*PANEL, "--shared-force-gain", *files), (2,), NO_SCHEDULE,
               prints=("different force gain",))
    yield from chain(folder)


COUNTS = {"first": (1, 2), "terminal": (0, 1), "persistent": (0, 1)}  # of the example, for either endpoint


def chain(folder):
    """For each event and endpoint: save an answer, repeat it, then change one thing after another. Each change must be noticed."""
    plan, traces = example()
    for name, counts in COUNTS.items():
        yield from one_chain(folder, f"tack-{name}-work", event(plan, name), traces, counts)
        yield from one_chain(folder, f"tack-{name}-stress", event(stress(plan), name), traces, counts)
    yield Case("tack-chain", ("replay", str(folder / "tack-absent.json")), (1,), USAGE)


def one_chain(folder, name, plan, traces, counts):
    files = panel_files(folder / f"{name}-saved", plan, traces)
    saved, altered = folder / f"{name}-saved.json", folder / f"{name}-altered.json"
    shown, other = (f'"above":{{"lo":{low},"hi":{high}}}' for low, high in (counts, (counts[0], counts[0])))

    def case(args, code="", prints=(), after=None):
        return Case("tack-chain", args, (2 if code else 0,), code, claim="" if code else "NoClaim", prints=prints, after=after)

    def change(source, target, *pairs):
        return lambda: target.write_text(swap(source.read_text(encoding="utf-8"), *pairs), encoding="utf-8")

    b_wet = Path(files[-1])
    yield case((*PANEL, *files, "--out-receipt", str(saved)), prints=(shown,))
    yield case(("explain", str(saved)), prints=('"refused":false',))
    yield case(("replay", str(saved)), prints=('"same":true',), after=change(saved, altered, (shown, other)))
    yield case(("replay", str(altered)), DIFFERS, prints=("above",))
    yield case(("replay", str(saved)), prints=('"same":true',), after=change(b_wet, b_wet, ("sample=0.001,2", "sample=0.001,2.5")))
    yield case(("replay", str(saved)), INCOMPLETE, prints=("b-wet.tack",))


def histories(panel, gain):
    """Enumerate complete histories for these small controls at one exact calibration."""
    gaps = [key for key, (kind, *_) in panel.visits.items() if kind == "missing"]
    if len(gaps) > 8:
        raise ValueError("the exhaustive shared-gain controls allow at most eight missing visits")
    times = [time for time, _ in panel.checkpoints]
    limit = F(panel.fields["threshold"])
    observed = {key: filed[2].at(force=gain)[panel.fields["endpoint"]] > limit
                for key in panel.visits if (filed := panel.filed(*key))}
    for filled in product((False, True), repeat=len(gaps)):
        state = {**observed, **dict(zip(gaps, filled))}
        paths = [[state[who, label] for _, label in panel.checkpoints] for who in panel.specimens]
        counts = {event: sum(happens(event, path, times, times[-1] - times[0]) for path in paths)
                  for event in COUNTS}
        yield filled, state, counts


def shared_gain(panel, gain, event):
    """Counts if all traces share this force gain, by the states of the missing visits."""
    return {filled: counts[event] for filled, _, counts in histories(panel, gain)}


def check_shared(panel, joint):
    """Test the cut itself and a point inside each band. A tie is clear, never over."""
    if len(panel.checkpoints) != 2 or not panel.traces:
        raise ValueError("the shared-gain controls need two checkpoints and observed traces")
    (start, _), (end, _) = panel.checkpoints
    same("joint horizon", F(panel.fields["horizon_s"]), end)
    if panel.fields["event"] == "persistent":
        same("joint dwell", F(panel.fields["dwell_s"]), end - start)
    limit = F(panel.fields["threshold"])
    common, cuts = None, set()
    for _, _, trace in panel.traces.values():
        if not trace.box:
            raise ValueError("a shared force gain needs a calibration")
        offset, gain, travel, area = trace.box
        same("fixed calibration axes", (offset, travel, area),
             ((0, 0), (1, 1), (F(trace.fields["original_area_m2"]),) * 2))
        calibration = gain, trace.fields["calibration_source"]
        common = common or calibration
        same("common gain and source", calibration, common)
        nominal = trace.at()[panel.fields["endpoint"]]
        if nominal and gain[0] <= limit / nominal < gain[1]:
            cuts.add(limit / nominal)

    lo, hi = common[0]
    order = ["ever", "final", "both"]
    same("joint order", joint["order"], order)
    same("joint gain", joint["force_gain"], [str(lo), str(hi)])
    same("joint scope", joint["scope"], "Assume one force gain for every pull. Count a specimen in ever if over "
         "at either visit, final if over at the second, both if over at both. Missing readings can fall on either "
         "side. The counts say nothing about the time between visits.")

    def triples(rows):
        return [list(t) for t in sorted({tuple(counts[key] for key in COUNTS) for _, _, counts in rows})]

    bands, all_rows, low = [], [], lo
    for high in sorted(cuts | {hi}):
        rows = list(histories(panel, high))
        middle = list(histories(panel, (low + high) / 2))
        same("history inside gain band", middle, rows)
        bands.append(dict(low=str(low), high=str(high), include_low=not bands, include_high=True,
                          triples=triples(rows)))
        all_rows.extend(rows)
        low = high
    same("joint triples", joint["triples"], triples(all_rows))
    same("gain bands", joint["by_gain"], bands)

    def bounds(rows):
        result = {}
        for name, event in zip(order, COUNTS):
            values = [counts[event] for counts in rows]
            result[name] = [min(values), max(values)]
        return result

    questions = []
    for who, (_, label) in product(panel.specimens, panel.checkpoints):
        key = who, label
        answers = [[counts for _, state, counts in all_rows if state[key] == flag] for flag in (False, True)]
        if not all(answers):
            continue
        clear, over = map(bounds, answers)
        decides = [name for name in order if clear[name][0] == clear[name][1] and over[name][0] == over[name][1]
                   and clear[name] != over[name]]
        action = "resolve gain" if panel.filed(*key) else "recover visit"
        questions.append(dict(specimen=who, checkpoint=label, action=action, if_clear=clear, if_over=over, decides=decides))
    same("joint questions", joint["questions"], questions)

"""Freeze an early foam forecast, then check the two third-contact heats. See PROBE_HEAT.md."""
import json
import re
import sys
from dataclasses import dataclass
from decimal import Decimal
from fractions import Fraction as F
from hashlib import sha256
from itertools import product
from math import isfinite
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import probe_replay as replay
from probe_segments import Segments, lerp

check = replay.check
ROLES = ("candidate", "uniform")
CHANNELS = (*ROLES, "difference")
FIX = "Check the paired 50 kPa protocol, thermometer calibration and both signed third-contact heat records."
SCOPE = ("Estimated linear interpolation between two simulated resistance knots. No bound on model or "
         "interpolation error. Total front heat alone cannot identify latent uptake or qualify a foam.")


def report(**fields):
    return dict(colour="Estimated", admitted=False, grants=[], source_documents_verified=False, scope=SCOPE, **fields)


def canonical(x):
    return json.dumps(x, sort_keys=True, allow_nan=False, separators=(",", ":")).encode()


def exact(s):
    check(isinstance(s, str) and re.fullmatch(r"-?[0-9]{1,12}(?:\.[0-9]{1,15})?", s),
          "use quoted signed decimals for flux, time and calibration values")
    return F(s)


def bounds(values):
    check(isinstance(values, list) and len(values) == 2, "supply two calibration limits")
    a, b = map(exact, values)
    check(a <= b, "reversed calibration limits")
    return a, b


def label(v):
    return isinstance(v, str) and 0 < len(v) <= 1024 and v == v.strip() and v.isprintable()


@dataclass(frozen=True)
class Calibration:
    gain: tuple
    zero: tuple  # Common true heat correction, integrated over the contact.
    errors: tuple

    @classmethod
    def read(cls, cal, seconds):
        check(isinstance(cal, dict) and cal.keys() == {
            "source", "gain", "shared_zero_W_m2", "candidate_error_J_m2", "uniform_error_J_m2"
        } and label(cal["source"]), "declare the common meter correction and both additive error budgets")
        gain = bounds(cal["gain"])
        check(gain[0] > 0, "require a positive common heat flux gain")
        return cls(gain, tuple(seconds * z for z in bounds(cal["shared_zero_W_m2"])),
                   tuple(bounds(cal[k + "_error_J_m2"]) for k in ROLES))

    def ranges(self, indicated):
        # Visit each assignment once. The zero cancels and one gain multiplies
        # both articles even if the readings have opposite signs.
        corners = []
        for g, z, a, b in product(self.gain, self.zero, *self.errors):
            left, right = g * indicated[0] + z + a, g * indicated[1] + z + b
            corners.append((left, right, left - right))
        return tuple((min(v), max(v)) for v in zip(*corners, strict=True))


def integrate(early, record, commitment):
    check(isinstance(record, dict) and record.keys() == {
        "origin", "source", "articles", "forecast_sha256", "pressure_Pa", "rest_s", "use",
        "direction", "interval_means_W_m2"
    }, "expected two complete mean heat flux records for the third contact")
    check(record["forecast_sha256"] == commitment, "heat records belong to a different forecast")
    check(record["origin"] == early["origin"] and record["articles"] == early["articles"]
          and label(record["source"]), "changed origin, role or specimen pair, or missing heat source")
    duty = early["readings"]
    check(type(record["use"]) is int and record["use"] == 3 and record["direction"] == "into-foam"
          and all(record[k] == duty[k] for k in ("pressure_Pa", "rest_s")), "different use, duty or flux direction")
    rows = record["interval_means_W_m2"]
    check(isinstance(rows, list) and 1 <= len(rows) <= 4096, "supply 1 to 4096 paired mean flux bins")
    previous = left = right = F(0)
    for row in rows:
        check(isinstance(row, list) and len(row) == 4, "give start, end, candidate and uniform mean flux")
        start, end, a, b = map(exact, row)
        check(previous == start < end, "heat flux bins must begin at zero and tile the contact without gaps")
        left += (end - start) * a
        right += (end - start) * b
        previous = end
    check(previous == duty["contact_s"], "incomplete or overlong third contact")
    return left, right


@dataclass(frozen=True)
class Segment:
    grid: int
    heat: int
    i: int
    j: int
    interval: tuple
    start: tuple
    end: tuple

    def at(self, t):
        return tuple(lerp(a, b, t) for a, b in zip(self.start, self.end, strict=True))

    def match(self, indicated, cal):
        """Existence of ONE interpolation fraction, gain and zero for both pulses."""
        # For Q(t) = q0 + slope*t, each channel permits a closed interval
        # Q(t) - g*I - [e_lo,e_hi] for z. This and the meter zero interval
        # intersect iff every lower endpoint is <= every upper endpoint.
        low, high = [(cal.zero[0], 0, 0)], [(cal.zero[1], 0, 0)]
        for a, b, obs, (lo, hi) in zip(self.start, self.end, indicated, cal.errors, strict=True):
            low.append((a - hi, b - a, -obs))
            high.append((a - lo, b - a, -obs))

        # Project out the common zero, then the gain, retaining equality.
        lower, upper, cuts = [(cal.gain[0], 0)], [(cal.gain[1], 0)], []
        for (a, b, c), (d, e, f) in product(low, high):
            # (a-d) + (b-e)*t + (c-f)*g <= 0.
            if c == f:
                cuts.append((a - d, b - e))
            else:
                (upper if c > f else lower).append(((d - a) / (c - f), (e - b) / (c - f)))
        cuts.extend((a - c, b - d) for (a, b), (c, d) in product(lower, upper))
        lo, hi = self.interval
        for a, b in cuts:
            if b > 0:
                hi = min(hi, -a / b)
            elif b < 0:
                lo = max(lo, -a / b)
            elif a > 0:
                return None
            if lo > hi:
                return None
        g = max(a + b * lo for a, b in lower)
        z = max(a + b * lo + c * g for a, b, c in low)
        return lo, hi, g, z


def channels(pair):
    return pair[0], pair[1], pair[0] - pair[1]


def intervals(limits):
    return {k: [str(lo), str(hi)] for k, (lo, hi) in zip(CHANNELS, limits, strict=True)}


def sign(bounds):
    a, b = bounds
    return "positive" if a > 0 else "nonpositive" if b <= 0 else "ambiguous"


def heats(run):
    rows = []
    for case in run["cases"]:
        uniform = run["uniform"][case["uniform_index"]]
        a, b = (item["contacts"][2]["front_J_m2"] for item in (case, uniform))
        check(case["gain_J_m2"][-1] == a - b, "heat contrast does not match the two front heats")
        rows.append((F(str(a)), F(str(b))))
    return rows


def forecast(model, rows, samples, offset, face):
    try:
        spans = model.fit(samples, offset)
        if face is not None:
            spans = model.constrain(spans, face)
    except model.NoFit as exc:
        return dict(status="no_fit", refusal="FCHEM-RUNG-OUT-OF-DOMAIN", cause=str(exc), fix=FIX), []
    lines = [Segment(fit, grid, i, j, (lo, hi), group[i], group[j])
             for fit, i, j, lo, hi in spans for grid, group in enumerate(rows)]
    points = (channels(line.at(t)) for line in lines for t in line.interval)
    limits = [(min(v), max(v)) for v in zip(*points, strict=True)]
    # The original replay stores a rounded floating point subtraction. Use
    # both raw decimal heats here. Never resolve a sign on a rounding difference.
    recorded = tuple(row[0] for row in model.limits(spans))
    prediction = sign(limits[2]) if sign(limits[2]) == sign(recorded) else "ambiguous"
    return dict(status=prediction, front_J_m2=intervals(limits),
                archived_difference_J_m2=list(map(str, recorded)),
                fitting_spans=len(spans), heat_segments=len(lines)), lines


def prepare(early):
    check(isinstance(early, dict) and early.keys() == {
        "origin", "articles", "readings", "fixed_offset_K", "thermometer_source", "calibration"
    }, "expected a pre-contact record without third-use outcomes")
    articles = early["articles"]
    check(early["origin"] in ("synthetic", "instrument") and label(early["thermometer_source"])
          and isinstance(articles, dict) and articles.keys() == set(ROLES)
          and all(label(v) for v in articles.values()) and articles["candidate"] != articles["uniform"],
          "declare two distinct articles, thermometer source and record origin")
    base, fine = replay.archive_runs()
    grids = replay.study["sensor_inputs"]([base, fine])
    model = Segments(base, grids)
    rows = heats(base), heats(fine)
    test = base["base_test"]
    readings = early["readings"]
    check(isinstance(readings, dict), "missing paired thermometry")
    readings = readings.copy()
    face = replay.face_range(readings.pop(replay.FACE), base) if replay.FACE in readings else None
    samples = replay.study["paired_samples"](readings, base["specimen"], base["study"]["profile"], test)
    check(len(samples) <= 16, "too many early readings")
    cal = Calibration.read(early["calibration"], test["times_s"][-1])
    forecasts, lines = {}, {}
    for key, offset in (("declared", early["fixed_offset_K"]), ("free", 0)):
        forecasts[key], lines[key] = forecast(model, rows, samples, offset, face)
    files = ("probe_heat.py", "probe_replay.py", "probe_study.py", "probe_segments.py", "probe_offsets.py")
    record = report(early=early, forecasts=forecasts, archive_sha256=replay.SHA256,
                    attribution=base["evidence"]["attribution"], total_error_K=model.error,
                    source_sha256={name: sha256((HERE / name).read_bytes()).hexdigest() for name in files})
    if forecasts["declared"]["status"] == "no_fit":
        record.update({k: forecasts["declared"][k] for k in ("refusal", "cause", "fix")})
    record["commitment"] = sha256(canonical(record)).hexdigest()
    return record, model, lines, cal


def compare(model, lines, status, indicated, cal):
    if not lines:
        return dict(sign_check="no_fit", joint_check="no_fit", next_measurement=FIX)
    observed = cal.ranges(indicated)
    measured = sign(observed[2])
    if status == "ambiguous":
        verdict = "ambiguous_forecast"
    elif measured == "ambiguous":
        verdict = "unresolved_measurement"
    else:
        verdict = "agrees" if status == measured else "wrong"
    # A marginal lying in a gap between histories does not fit. Neither
    # marginal membership nor a correct difference guarantees a joint fit.
    marginal = dict.fromkeys(CHANNELS, False)
    fits, witness, grid_pairs = 0, None, set()
    for line in lines:
        left, right = (channels(line.at(t)) for t in line.interval)
        for k, (lo, hi), a, b in zip(CHANNELS, observed, left, right, strict=True):
            if min(a, b) <= hi and lo <= max(a, b):
                marginal[k] = True
        answer = line.match(indicated, cal)
        if answer is None:
            continue
        fits += 1
        grid_pairs.add(((24, 48)[line.grid], (24, 48)[line.heat]))
        if witness is None:
            t, end, g, z = answer
            q = line.at(t)
            witness = dict(temperature_grid_cells=(24, 48)[line.grid], heat_grid_cells=(24, 48)[line.heat],
                           cases=[line.i, line.j], fraction=str(t), last_fraction_on_segment=str(end),
                           layered_face_m2K_W=str(model.resistance(line.i, line.j, t)),
                           front_J_m2=dict(zip(ROLES, map(str, q), strict=True)),
                           gain=str(g), common_correction_J_m2=str(z),
                           errors_J_m2={k: str(v - z - g * u) for k, v, u in zip(ROLES, q, indicated, strict=True)})
    if not fits:
        next_step = "Check the flux calibration and integrated blanks, then measure both interfaces under load."
    elif verdict in ("unresolved_measurement", "ambiguous_forecast"):
        next_step = "Narrow the differential heat error and measure layered face resistance independently."
    else:
        next_step = "Repeat on independently prepared pairs with calibrated thermometers and heat measurements."
    return dict(sign_check=verdict, compatible_separately=marginal,
                joint_check="compatible" if fits else "incompatible",
                matching_segments=fits, matching_temperature_and_heat_cells=sorted(map(list, grid_pairs)),
                witness=witness, next_measurement=next_step)


def freeze(early):
    return prepare(early)[0]


def _locked(saved):
    check(isinstance(saved, dict) and "early" in saved, "missing early forecast")
    expected, model, lines, cal = prepare(saved["early"])
    check(canonical(saved) == canonical(expected), "forecast, inputs, code or archive changed")
    return model, lines, cal


def score(saved, record):
    return _compare_release(saved, _locked(saved), record)


def _compare_release(saved, prepared, record):
    model, lines, cal = prepared
    indicated = integrate(saved["early"], record, saved["commitment"])
    measured = cal.ranges(indicated)
    results = {k: compare(model, v, saved["forecasts"][k]["status"], indicated, cal) for k, v in lines.items()}
    return dict(saved, heat_sha256=sha256(canonical(record)).hexdigest(), heat_source=record["source"],
                indicated_J_m2=dict(zip(ROLES, map(str, indicated), strict=True)),
                measured_J_m2=intervals(measured), measured_sign=sign(measured[2]), comparison=results)


def read(path):
    def unique(pairs):
        obj = dict(pairs)
        check(len(obj) == len(pairs), "duplicate JSON field")
        return obj

    def decimal(s):
        x = float(s)
        check(isfinite(x) and Decimal(str(x)) == Decimal(s), "use a finite number without rounding the sensor reading")
        return x

    limit = 512 * 1024
    if path == "-":
        data = sys.stdin.buffer.read(limit + 1)
    else:
        with Path(path).open("rb") as file:
            data = file.read(limit + 1)
    check(len(data) <= limit, "expected one JSON record up to 512 KiB")
    try:
        return json.loads(data, object_pairs_hook=unique, parse_float=decimal, parse_constant=decimal)
    except (json.JSONDecodeError, UnicodeError, RecursionError) as exc:
        raise ValueError("invalid or deeply nested probe record") from exc


def main(args):
    try:
        if len(args) == 2 and args[0] == "forecast":
            out = freeze(read(args[1]))
        else:
            check(len(args) == 3 and args[0] == "score" and args.count("-") <= 1,
                  "use forecast EARLY.json or score FORECAST.json FLUX.json")
            saved = read(args[1])
            prepared = _locked(saved)  # Verify before opening the held record.
            out = _compare_release(saved, prepared, read(args[2]))
        print(canonical(out).decode())
        return 2 if "refusal" in out else 0
    except (ArithmeticError, AttributeError, KeyError, OSError, RecursionError, TypeError, ValueError) as exc:
        print(canonical(report(refusal="FCHEM-RUNG-OUT-OF-DOMAIN", cause=str(exc), fix=FIX)).decode())
        return 2


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))

"""Check the 2° dry hold, a two-track force witness and a separate preloaded 0.2° transfer.

The transfer starts at rest with the weight supported. Neither the weight nor any
of the prescribed torque trajectories measures the capacity of the overlap.
"""
from fractions import Fraction
from functools import lru_cache
import hashlib
from math import cos, exp, inf, nextafter, pi, sin, sqrt
from pathlib import Path
import runpy
import sys

D = Path(__file__).resolve().parent
reader = runpy.run_path(str(D/"measurement.py"))
check, cycle, Refused = (reader[k] for k in ("check", "cycle", "Refused"))
interval, add, mul, minus = (reader[k] for k in ("interval", "add", "mul", "minus"))
SCHEMA = "quiet.overlap.v1"
ROOT = ("specimen", "state", "protocol", "bounds_source")
GEOMETRY = ("radius_um", "torque_mN_mm", "length_um", "each_EA_N", "strap_N_m", "normal_load_mN")
TIMES = ("unladen", "start", "held")
ROWS = {"left_nm", "right_nm", "span_nm"}
OBSERVATIONS = {"plus_pm", "minus_pm", "quadrature_error_pm", "mismatch_ppm", "swelling_pm",
                "unladen_pm", "slope_pm_N", "cell_mN"}
PRELOAD = {"when", "force_mN", "takeup_nm", "spring_N_m", "schedule"}
FIELDS = {*ROOT, *GEOMETRY, *TIMES, "schema", "source", "steering", "hold_ms", "tracks",
          "before_approach_nm", "approach_nm", "preload"}


def scaled(x, factor):
    return mul(x, (factor, factor))


def divide(x, y):
    return mul(x, (1/y[1], 1/y[0]))


def absolute(x):
    return (0 if x[0] <= 0 <= x[1] else min(map(abs, x)), max(map(abs, x)))


def within(margin):
    return "within" if margin[0] >= 0 else "exceeds" if margin[1] < 0 else "unresolved"


def overlaps(x, y):
    return max(x[0], y[0]) <= min(x[1], y[1])


@lru_cache(maxsize=32)
def pitch_tangent(ppm):
    """Bound tan(πδ) at a registered mismatch strictly inside half a pitch."""
    if ppm < 0:
        lo, hi = pitch_tangent(-ppm)
        return -hi, -lo
    if ppm in (0, 250000):
        value = Fraction(ppm, 250000)
        return value, value
    if ppm > 250000:
        lo, hi = pitch_tangent(500000-ppm)
        return 1/hi, 1/lo

    # On (0, π/4) tan is increasing and both alternating expansions
    # decrease in term magnitude. Odd partial sums bound from below,
    # even ones from above (first term indexed by zero).
    def bound(x, upper):
        sine = ds = x
        cosine = dc = Fraction(1)
        square = -x*x
        for i in range(2, 21, 2):
            ds *= square/(i*(i+1))
            dc *= square/(i*(i-1))
            sine += ds
            cosine += dc
        return sine/(cosine-dc) if upper else (sine-ds)/cosine

    # Consecutive decimal bounds on π. Keep the result rational through
    # the subtraction of the unladen height and the blind comparison.
    lower = 3_1415926535_8979323846_2643383279
    delta = Fraction(ppm, 10**6)
    return (bound(delta*Fraction(lower, 10**30), False),
            bound(delta*Fraction(lower+1, 10**30), True))


def outward(interval):
    """Convert rational endpoints to report numbers without narrowing the interval."""
    a, b = interval
    lo, hi = float(a), float(b)
    return (nextafter(lo, -inf) if lo > a else lo, nextafter(hi, inf) if hi < b else hi)


def tracks(t, external):
    """Estimate the load from the two tracks first. The separate cell is used only for comparison."""
    if t is None:
        return None
    def pair(k, lo=-10**9, hi=10**9):
        return interval(t[k], lo, hi, external=external)
    check(type(t) is dict and t.keys() == OBSERVATIONS and pair("mismatch_ppm", -499999, 499999)
          and pair("swelling_pm") and pair("unladen_pm") and pair("slope_pm_N", 1)
          and (t["cell_mN"] is None or pair("cell_mN"))
          and type(t["quadrature_error_pm"]) is int and int(external) <= t["quadrature_error_pm"] <= 10**8
          and all(type(z) is list and len(z) == 2 and all(type(x) is int and abs(x) <= 10**9 for x in z)
                  for z in (t["plus_pm"], t["minus_pm"])),
          "missing calibration, bounds or singular two-track pitch",
          "Use real and imaginary pm, pm/N slope, and registered mismatch strictly inside ±half a pitch.",
          cycle["UNCERTAIN"])
    error = t["quadrature_error_pm"]
    def band(x):
        return x-error, x+error
    # With S=(Z+ + Z-)/2 and H=(Z+ - Z-)/2, the first height plus swelling
    # is S + i tan(pi*mismatch) H. Its imaginary part must contain zero.
    plus, other = t["plus_pm"], t["minus_pm"]
    sr, si = (band(Fraction(a+b, 2)) for a, b in zip(plus, other, strict=True))
    hr, hi = (band(Fraction(a-b, 2)) for a, b in zip(plus, other, strict=True))
    lo_ppm, hi_ppm = t["mismatch_ppm"]
    tangent = pitch_tangent(lo_ppm)[0], pitch_tangent(hi_ppm)[1]
    imag = add(si, mul(tangent, hr))
    check(imag[0] <= 0 <= imag[1], "no common real signed height fits both tracks",
          "Check pitch mismatch, reference phase, swelling and the two local height maps.", cycle["EXTRACT"])
    # At balance H = 0, so both tracks must equal the same real S.
    # Overlapping imaginary bands alone can place their intersection away from zero.
    balanced = hr[0] <= 0 <= hr[1] and abs(plus[1]) <= error and abs(other[1]) <= error
    height = minus(sr, mul(tangent, hi))
    def force(x):
        low, high = t["slope_pm_N"]
        return mul(minus(t["unladen_pm"], minus(x, t["swelling_pm"])), (Fraction(1, high), Fraction(1, low)))
    inferred = force(height)
    cell = t["cell_mN"]
    delta = None if cell is None else minus(inferred, scaled(cell, Fraction(1, 1000)))
    return dict(estimated_N=outward(inferred), ignoring_mismatch_N=outward(force(sr)),
                one_track_N=outward(force(band(plus[0]))), blind_cell_mN=cell,
                estimated_minus_cell_N=None if delta is None else outward(delta),
                height_with_swelling_pm=outward(height),
                phase="unobservable" if balanced else "nonzero_modulo_sign",
                blind_check="missing" if delta is None else "compatible" if delta[0] <= 0 <= delta[1]
                else "contradiction")


def clearance(gaps, approach, external):
    if gaps is None and approach is None:
        return None
    check(type(gaps) is list and 1 <= len(gaps) <= 65536
          and all(interval(g, 0, 10**9, external=external) for g in gaps)
          and interval(approach, -10**9, 10**9, external=external),
          "an approach needs the registered gap map", "Measure both surfaces and normal approach independently.")
    current = [minus(g, approach) for g in gaps]
    lowest = tuple(min(g[i] for g in current) for i in (0, 1))
    highest = tuple(max(g[i] for g in current) for i in (0, 1))
    return dict(min_nm=lowest, max_nm=highest, sites=len(current),
                state="clear" if lowest[0] > 0 else "nominally_closed" if highest[1] <= 0 else "mixed_or_unresolved")


def held(doc, external):
    """Equal axial rigidity. The mean of the two relative end slips excludes bar extension."""
    for k in TIMES:
        row = doc[k]
        check(type(row) is dict and row.keys() == ROWS and all(
            (axis == "span_nm" and row[axis] is None) or interval(row[axis], -10**9, 10**9, external=external)
            for axis in ROWS), "invalid end measurements", "Read signed left and right slips on the same axes.",
            cycle["UNCERTAIN"])
    radius = doc["radius_um"]
    force = divide(scaled(doc["torque_mN_mm"], 1000), radius)
    allowance = scaled(radius, 1000*pi/90)
    strap = scaled(divide(force, doc["strap_N_m"]), 1.e6)
    axial = scaled(divide(mul(force, doc["length_um"]), doc["each_EA_N"]), .5)
    sign = doc["steering"]
    def difference(before, after, axis):
        return scaled(minus(doc[after][axis], doc[before][axis]), sign)
    def mean(before, after):
        return scaled(add(*(difference(before, after, k) for k in ("left_nm", "right_nm"))), .5)
    result = dict(required_mN=force, allowance_nm=allowance, separate_strap_nm=strap, lap_axial_nm=axial,
                  strap_alone=within(minus(allowance, strap)), creep_nm=mean("start", "held"))
    for time in ("start", "held"):
        slip = mean("unladen", time)
        end = [difference("unladen", time, k) for k in ("left_nm", "right_nm")]
        check(all(x[1] >= 0 for x in end), "slip opposes the declared steering",
              "Keep both faces in the same signed frame and subtract the unladen record.", cycle["EXTRACT"])
        lap = add(axial, slip)
        direct = None
        if doc[time]["span_nm"] is not None and doc["unladen"]["span_nm"] is not None:
            direct = difference("unladen", time, "span_nm")
            check(overlaps(lap, direct), "measured lap span disagrees with axial extension plus mean slip",
                  "Check slip signs, equality of axial rigidities and whether the span already includes a strap.",
                  cycle["EXTRACT"])
        # The directly measured lap span is an independent check, never a second series extension.
        travel = add(strap, lap)
        margin = minus(allowance, travel)
        result[time] = dict(mean_slip_nm=slip, edge_difference_nm=minus(*end), lap_nm=lap,
                            direct_lap_nm=direct, travel_nm=travel, margin_nm=margin, hold=within(margin))
    return result


def remaining_share(t, segments, reverse):
    """Fraction of the shortfall still carried by the outgoing support on this leg."""
    # Charge starts at one on release and at zero on the return.
    released = sum((a-b)*min(max((t-lo)/(hi-lo), 0.), 1.) for lo, hi, a, b in segments)
    return 1.-released**2 if reverse else (1.-released)**2


@lru_cache(maxsize=6)
def response(schedule, reverse):
    """Q19 dynamics with Q20 release, mirrored pickup or an independently scheduled pickup."""
    taper = runpy.run_path(str(D/"taper.py"))
    arm = taper["arm"]
    segments = taper["schedule"](**({"middle": 48., "tail": 0.} if schedule == "complete" else {}))
    end = segments[-1][1]
    if reverse and schedule == "paired":
        # Build up the receiving share early. Finite charge slopes on both legs.
        segments = [(0., .004, 0., sqrt(.52)), (.047, .049, sqrt(.52), sqrt(.952)),
                    (.098, .100, sqrt(.952), 1.)]
    elif reverse:
        # The fraction on the receiving support rises as q(T-t)^2 in the return.
        segments = [(end-b, end-a, qb, qa) for a, b, qa, qb in reversed(segments)]
    def normalized(t):
        return (-1. if reverse else 1.)*taper["response"](t, segments)
    after = 1.+arm["NATURAL"]/arm["W"]*exp(-arm["A"]*(1.-end))
    peak = arm["report_peak"](normalized, after=after)
    residual = remaining_share(.05, segments, reverse)
    return dict(peak_ms=float(peak["peak_ms"]), peak_factor=float(peak["peak_factor"]), finish_ms=end*1000,
                remaining_at_50ms=residual, remaining_at_100ms=remaining_share(.1, segments, reverse),
                deadline_50ms=residual <= .05,
                max_charge_rate_s_inv=max(abs(qa-qb)/(b-a) for a, b, qa, qb in segments),
                segments_s=segments, deg_per_Nm=float(peak["peak_factor"])*180/(arm["K"]*pi))


def transfer(record, hold, external):
    if record["preload"] is None:
        return None
    p = record["preload"]
    check(type(p) is dict and p.keys() == PRELOAD and p["when"] in ("before_hold", "at_transfer")
          and p["schedule"] in ("staged", "complete", "paired")
          and interval(p["force_mN"], 0, 10**9, external=external), "unknown preload, time or schedule",
          "Use the independent support force and specify when it was read.")
    initial = minus(hold["required_mN"], p["force_mN"])
    if p["when"] == "at_transfer":
        check(p["spring_N_m"] is None and p["takeup_nm"] is None, "preload now already includes creep",
              "For a readback at transfer set spring_N_m and takeup_nm to null.")
        extra = (0, 0)
    else:
        check(interval(p["spring_N_m"], 1, 10**10, external=external)
              and interval(p["takeup_nm"], -10**9, 10**9, external=external), "missing takeup or line rate",
              "Supply the separate support rate and measured creep compensation.", cycle["UNCERTAIN"])
        extra = scaled(mul(minus(hold["creep_nm"], p["takeup_nm"]), p["spring_N_m"]), 1.e-6)
        check(extra[1] <= p["force_mN"][0], "support may go slack", "Measure actual tension at transfer.",
              cycle["BOX"])
    deficit = add(initial, extra)
    result = dict(schedule=p["schedule"], preload_timing=p["when"], before_correction_mN=initial,
                  creep_debit_mN=extra, shortfall_mN=deficit)
    radius = record["radius_um"]
    # The torque fixes the required force at each radius. In mN um the residual
    # moment is 1000*T - R*(P - E), where P is preload and E is the creep debit.
    # Using independent radii for 1000*T/R and the moment would widen both ends.
    applied = scaled(record["torque_mN_mm"], 1000)
    delivered = minus(p["force_mN"], extra)
    torque = scaled(minus(applied, mul(radius, delivered)), 1.e-9)
    # Neither measured nor delivered tension can be negative. Apply this
    # floor to each leg before measuring spare, independently of the other leg.
    floor = max(0., extra[1])
    low, high = floor, float("inf")
    for key, reverse in (("out", False), ("back", True)):
        r = response(p["schedule"], reverse)
        peak = scaled(torque, (-1 if reverse else 1)*r["deg_per_Nm"])
        margin = minus((.2, .2), absolute(peak))
        # Require -C <= 1000*T - R*(P - E) <= C. Each bound on P
        # is monotone in positive R. Its direction depends on the numerator.
        cap = .2e9/r["deg_per_Nm"]
        least = max(floor, extra[1]+max((applied[1]-cap)/x for x in radius))
        most = extra[0]+min((applied[0]+cap)/x for x in radius)
        spare = min(p["force_mN"][0]-least, most-p["force_mN"][1])
        low, high = max(low, least), min(high, most)
        result[key] = dict(**r, signed_peak_deg=peak, margin_deg=margin, takeover=within(margin),
                           max_shortfall_mN=.2e9/(r["deg_per_Nm"]*radius[1]), spare_mN=spare)
    result["both_deadlines"] = all(result[k]["deadline_50ms"] and result[k]["finish_ms"] <= 100
                                   for k in ("out", "back"))
    result["limiting_spare_mN"] = min(result[k]["spare_mN"] for k in ("out", "back"))
    result["angular_preload_window_mN"] = [low, high] if low <= high else None
    return result


def analyze(raw):
    doc = reader["decode"](raw)
    check(type(doc) is dict and doc.keys() == FIELDS and doc["schema"] == SCHEMA
          and doc["source"] in ("external", "synthetic") and type(doc["steering"]) is int
          and doc["steering"] in (-1, 1) and type(doc["hold_ms"]) is int and 0 < doc["hold_ms"] <= 10**9,
          "wrong fields, dwell or direction", "Use --show-input. State dwell in ms and steering as +1 or -1.")
    external = doc["source"] == "external"
    check(all(type(doc[k]) is str and 0 < len(doc[k].strip()) <= 300 for k in ROOT)
          and all(interval(doc[k], 0 if k == "normal_load_mN" else 1, 10**10, external=external)
                  for k in GEOMETRY), "missing fixture, state, geometry or simultaneous bounds",
          "Specify the environmental state, mounting, gravity torque, equal bars and separate strap.", cycle["UNCERTAIN"])
    budget = held(doc, external)
    witness = tracks(doc["tracks"], external)
    handoff = transfer(doc, budget, external)
    if witness and handoff:
        # The load cell is deliberately withheld until after the inversion. It cannot tighten the track interval.
        delta = witness["estimated_minus_cell_N"]
        if delta is not None:
            worst = absolute(delta)[1]*1000
            for k in ("out", "back"):
                handoff[k]["spare_after_track_error_mN"] = handoff[k]["spare_mN"]-worst
            band = handoff["angular_preload_window_mN"]
            handoff["angular_window_with_track_error_mN"] = (
                [band[0]+worst, band[1]-worst] if band and band[0]+worst <= band[1]-worst else None)
    surface = clearance(doc["before_approach_nm"], doc["approach_nm"], external)
    return dict(schema="quiet.overlap.result.v1", status="Estimated", grants=[], admitted=False,
                input_sha256=hashlib.sha256(raw).hexdigest(),
                **{k: doc[k] for k in (*ROOT, *GEOMETRY, "source", "steering", "hold_ms")},
                budget=budget, witness=witness, clearance=surface, transfer=handoff,
                limits="Only the sampled hold states. Q19 angular increments from each supported equilibrium use a "
                       "prescribed load split and the same shortfall in both directions. No slip strength, "
                       "lift, retention or safety conclusion.",
                next="Compare real force histories in both directions, residual force at 50 and 100 ms, "
                     "normal closure, independent edge maps and creep against a held-out load.")


def example(kind):
    hold = runpy.run_path(str(D/"hold.py"))
    radius = 30000 if kind == "short" else 40000
    factor = 40000/radius
    sign = -1 if kind == "reverse" else 1
    def exact(x):
        return [x, x]
    def edges(t):
        row = hold["lap"](1.6, .5, t)
        slip = sign*round(row["end_slip_mm"]*1.e6*factor)
        span = slip+sign*round(hold["AXIAL"]*1.e9*factor)
        return dict(left_nm=exact(slip), right_nm=exact(slip), span_nm=[span-1, span+1])
    # Synthetic complex quadratures of Q15 with a registered pitch difference and swelling.
    split = .5 if kind == "balanced" else .9
    load = hold["LOAD"]*factor
    slope = 8.e6/hold["LOAD"]
    x = 4.e6-slope*load*split+250000
    y = 4.e6-slope*load*(1-split)
    def channel(angle, orientation):
        return [round(x-orientation*y*sin(angle)), round(orientation*y*cos(angle))]
    tracks = dict(plus_pm=channel(.1*pi, 1), minus_pm=channel(.14*pi, -1), quadrature_error_pm=1,
                  mismatch_ppm=exact(20000), swelling_pm=exact(250000), unladen_pm=exact(4000000),
                  slope_pm_N=[int(slope), int(slope)+1], cell_mN=exact(round(1000*split*load)))
    early = kind == "creep"
    preload = dict(force_mN=exact(round(load*1000)-10000), when="before_hold" if early else "at_transfer",
                   takeup_nm=exact(0) if early else None, spring_N_m=exact(100000) if early else None,
                   schedule={"fast": "complete", "paired": "paired"}.get(kind, "staged"))
    return dict(schema=SCHEMA, source="synthetic", specimen="Q4 fully engaged equal bars",
                state="illustrative dry hold", protocol="Q4, Q15 and Q20 controls", bounds_source="synthetic roundoff",
                steering=sign, radius_um=exact(radius), torque_mN_mm=exact(7063200), length_um=exact(20000),
                each_EA_N=exact(7129), strap_N_m=exact(200000), normal_load_mN=exact(1000), hold_ms=60000,
                unladen=dict(left_nm=exact(0), right_nm=exact(0), span_nm=exact(0)), start=edges(0.), held=edges(60.),
                before_approach_nm=[[866, 868], [898, 902]], approach_nm=exact(0), tracks=tracks, preload=preload)


def main(argv=None):
    return reader["run_cli"](argv, __doc__, ("long", "short", "balanced", "creep", "fast", "reverse", "paired"),
                             "synthetic dry lap and preloaded torque transfer", example, analyze)


if __name__ == "__main__":
    sys.exit(main())

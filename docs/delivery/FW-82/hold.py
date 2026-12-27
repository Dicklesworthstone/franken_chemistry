"""Does a coating keep a minimum relaxation modulus during a small step-strain hold?

  python3 -IB hold.py x05-dma.csv --floor 1250000 --seconds 10 4000 20000 --tau 1 10000
  python3 -IB hold.py instrument-shear.csv --floor 3000000 --seconds 0.1 0.2 --peaks-hz 1 --pair-bounds

The envelope covers arbitrary nonnegative Maxwell spectra. The grid only
constructs examples for the actual CSV rows. See DMA.md for the proof and limits.
"""
import argparse
import hashlib
import json
import runpy
import sys
from decimal import Decimal
from fractions import Fraction as F
from itertools import combinations
from pathlib import Path

dma = runpy.run_path(str(Path(__file__).resolve().with_name("dma.py")))
require, number, Refused = dma["require"], dma["number"], dma["Refused"]
dot = dma["LP"]["dot"]
PIVOTS, MAX_MODES = dma["PIVOTS"], dma["MAX_MODES"]
MAX_HOLDS = 8
CONDITIONAL = ("Isothermal step at the stated strain, within the linear regime. Nonnegative generalized "
               "Maxwell spectrum of finite total weight at arbitrary positive times, plus a nonnegative spring. "
               "Conditional on the simultaneous DMA intervals. No temperature shift, tack or service life.")


def decay(z):
    """Exact rational enclosure of exp(-z), z >= 0. Never use a rounded point to choose a verdict."""
    scale = 1 << 128
    if z >= 128:
        return F(0), F(1, scale)  # e > 2
    # On [0,1] odd and even Taylor sums bracket the answer. Round outward
    # before squaring to keep both the time and output size bounded.
    # Horner evaluation at p/q = z/128. The common denominator after
    # the last step is 40! q**40. Subtract p**40 to recover degree 39.
    p, q = z.numerator, z.denominator * 128
    num = den = 1
    for i in range(40, 0, -1):
        den *= i*q
        num = den - p*num
    lo = ((num - p**40)*scale) // den
    hi = -((-num*scale) // den)
    for _ in range(7):
        lo, hi = lo * lo // scale, -((-hi * hi) // scale)
    return F(lo, scale), F(hi, scale)


def envelope(rows, time):
    # For one mode put x=w*tau, s=w*time, y=time/tau. In loss units
    # (relaxation-storage)/loss = (x+1/x)exp(-y)-x.
    # 1-exp(-y) <= y gives -s as a lower bound. Using exp(y) >= 1+y²
    # gives (1-s²)y exp(-y)/s as an upper bound, and y exp(-y) <= 1/2.
    lo, hi = F(0), None
    source_lo = source_hi = None
    for w, s0, s1, _, loss in rows:
        s = w * time
        floor = s0 - s * loss
        ceiling = s1 + max(0, 1 - s*s) * loss / (2*s)
        if floor > lo:
            lo, source_lo = floor, str(w)
        if hi is None or ceiling < hi:
            hi, source_hi = ceiling, str(w)
    return lo, hi, source_lo, source_hi


def paired_limits(first, second, time, decays):
    """Bounds valid for every positive spectrum fitting both rows. Proof in DMA.md."""
    f, g = first[0]*time, second[0]*time
    a, b = f*f + g*g, f*f*g*g
    gap = g*g - f*f
    # With z = time/tau the measure z*gap/((z²+f²)(z²+g²)) dG has
    # moments Lf/f - Lg/g, Sg - Sf, g*Lg - f*Lf. Use the midpoint
    # ratio as an expansion point only. Any positive r is valid.
    mass = (first[3]+first[4])/f - (second[3]+second[4])/g
    moment = (second[1]+second[2]) - (first[1]+first[2])
    r = moment/mass if mass > 0 and moment > 0 else F(1)
    if r not in decays:
        decays[r] = decay(r)
    d = (r*r+f*f)*(r*r+g*g)
    derivative = 4*r**3 + 2*a*r
    readings = (first[1:3], second[1:3], first[3:5], second[3:5])

    def bound(e, curvature, upper):
        # h(z) = ((z²+f²)(z²+g²) exp(-z) - f²(z²+g²)) / z.
        # Add half the signed curvature bound times (z-r)² to its tangent.
        h = (d*e - f*f*(r*r+g*g))/r
        slope = ((derivative-d)*e - 2*r*f*f - h)/r
        c2 = curvature/2
        c1 = slope - curvature*r
        c0 = h - slope*r + c2*r*r
        # Expand gap*Sf + c0*m0 + c1*m1 + c2*m2 in the four readings.
        # Each uncertain reading occurs once, even when its terms cancel.
        weights = (gap-c1, c1, c0/f-c2*f, c2*g-c0/g)
        total = F(0)
        for weight, (low, high) in zip(weights, readings, strict=True):
            total += weight * (high if (weight > 0) == upper else low)
        return total/gap

    # Each expression is affine in exp(-r) at fixed readings. Bound
    # both endpoints, with independent reading extremes for each one.
    lower = min(bound(e, -F(27, 8)-2*a-b/3, False) for e in decays[r])
    upper = max(bound(e, 4+a/16, True) for e in decays[r])
    return lower, upper


def coupled(rows, time):
    """Intersect every pair with the single-row bounds and retain their sources."""
    # Repeats constrain the same two moduli. Equal frequencies give no
    # independent moment and a zero denominator in the two-row formula.
    distinct = dma["intersect_readings"](rows)
    require(distinct is not None, "Repeated readings have no common modulus",
            "FCHEM-PROT-EXTRACT-UNDEFINED", "Check repeated measurements at the same angular frequency.")
    # One repeat can supply a tighter storage bound, another a smaller
    # loss. Keep the original single-reading comparison visible too.
    lo, hi, w_lo, w_hi = envelope(distinct, time)
    original = (lo, hi) if len(distinct) == len(rows) else envelope(rows, time)[:2]
    left, right = ([] if w_lo is None else [w_lo]), [w_hi]
    decays = {}
    for first, second in combinations(distinct, 2):
        low, high = paired_limits(first, second, time, decays)
        if low > lo:
            lo, left = low, [str(first[0]), str(second[0])]
        if high < hi:
            hi, right = high, [str(first[0]), str(second[0])]
    return lo, hi, left, right, original


def hold_bounds(rows, early, late, *, pair_bounds, scale=F(1)):
    """The end of the longest reduced hold is weakest for every spectrum."""
    if not pair_bounds:
        lo, hi, w_lo, w_hi = envelope(rows, late)
        if early != late:
            _, hi, _, w_hi = envelope(rows, early)
        return lo, hi, w_lo, w_hi, {}
    low = coupled(rows, late)
    high = low if early == late else coupled(rows, early)
    left, right = low[2], high[3]
    details = dict(single_reading_Pa=[exact(scale*low[4][0]), exact(scale*high[4][1])],
                   bound_frequencies_rad_s=[left, right])
    return low[0], high[1], left[0] if len(left) == 1 else None, right[0] if len(right) == 1 else None, details


def guarantee(rows, floor, *, cyclic=False):
    """Where at least one lower bound still meets the floor. No optimal-duration claim."""
    if floor == 0 or any(s0 >= floor and loss == 0 for _, s0, _, _, loss in rows):
        return dict(all_positive_times=True, through_s=None, omega_rad_s=None)
    choices = [((s0 - floor) / (w * loss), w) for w, s0, _, _, loss in rows if s0 > floor]
    if not choices:
        return None
    seconds, w = max(choices)
    if cyclic:
        # Only promise a duration for which 2*pi*t is inside the proven bound.
        seconds /= dma["RAD_HI"]
    return dict(all_positive_times=False, through_s=str(seconds), omega_rad_s=str(w))


def duration_bounds(seconds, cyclic):
    """On a peak grid the decay argument is (2*pi*t)*p and the envelope uses (2*pi*t)*f."""
    if cyclic:
        return seconds*dma["RAD_LO"], seconds*dma["RAD_HI"]
    return seconds, seconds


def coefficients(time, times):
    bounds = [(F(1), F(1)), *(decay(time / tau) for tau in times)]
    return tuple(zip(*bounds, strict=True))


def costs_at(early, late, times):
    lo, hi = coefficients(late, times)
    if early != late:
        hi = coefficients(early, times)[1]
    return lo, hi


def exact(value):
    try:
        return str(value)
    except ValueError as exc:
        raise Refused("The exact witness exceeds the integer output limit.", dma["BUDGET"],
                      "Use fewer witness times or simpler exact inputs.") from exc


def witness(x, limits):
    return dict(equilibrium_Pa=exact(x[0]), weights_Pa=list(map(exact, x[1:])),
                relaxation_Pa=list(map(exact, limits)))


def assess(rows, time, floor, strain, costs, points, *, pair_bounds=False, cyclic=False):
    early, late = duration_bounds(time, cyclic)
    lo, hi, w_lo, w_hi, details = hold_bounds(rows, early, late, pair_bounds=pair_bounds)
    if cyclic:
        details["reciprocal_frequency_bounds_Hz"] = [str(1/late), str(1/early)]
    # Maximize a lower estimate, minimize an upper estimate. The LP checks
    # every displayed vector against the original sweep, not the outer bounds.
    strong, weak = points[0][1], points[1][0]
    high = tuple(dot(c, strong) for c in costs)
    low = tuple(dot(c, weak) for c in costs)
    require(lo <= hi and all(a <= hi and b >= lo and a <= b for a, b in (high, low)),
            "Witness contradicts the outer enclosure",
            "FCHEM-PROT-EXTRACT-UNDEFINED", "Preserve the sweep and inspect the modulus bounds.")
    split = None
    if lo >= floor:
        decision, action = "all_meet", "No extra reading needed for this conditional comparison."
    elif hi < floor:
        decision, action = "all_below", "No extra reading needed for this conditional comparison."
    elif low[1] < floor <= high[0]:
        decision = "opposite_fits"
        split = exact((high[0] - low[1]) / 2)
        action = ("Measure the relaxation modulus at this hold time. Absolute half-error strictly below "
                  "the reported limit separates these two fits only.")
    else:
        decision = "unresolved"
        action = ("Measure relaxation at this time on the same isotherm. Agreement on the proposed "
                  "grid cannot settle the other possible relaxation times.")
    return dict(seconds=str(time), decision=decision,
                reciprocal_outside_band=not rows[0][0] <= 1/late <= 1/early <= rows[-1][0],
                all_spectra_Pa=[str(lo), str(hi)], step_stress_Pa=[str(strain*lo), str(strain*hi)],
                lower_omega_rad_s=w_lo, upper_omega_rad_s=w_hi,
                min_upper_fit=witness(weak, low), max_lower_fit=witness(strong, high),
                separating_half_error_below_Pa=split,
                next_action=action, **details)


def analyze(raw, seconds, tau, floor, *, temperature=None, pivots=PIVOTS, pair_bounds=False, peaks_hz=None):
    settings, rows, instrument = dma["observations"](raw)
    cyclic = instrument is not None
    specimen, state, mode, t, strain, limit = settings
    dma["check_temperature"](temperature, t)
    require(1 <= len(seconds) <= MAX_HOLDS, f"Request one to {MAX_HOLDS} hold durations in seconds")
    holds = [number(v, "seconds", positive=True) for v in seconds]
    require(len(set(holds)) == len(holds), "List each duration only once")
    if cyclic:
        require(tau is None and peaks_hz is not None, "For Hz sweeps give --peaks-hz in Hz", dma["INVALID"],
                "Use the frequencies at which the individual modes peak. Give hold durations in seconds.")
        times, _ = dma["frequency_grid"](instrument, tau, peaks_hz)
    else:
        require(peaks_hz is None and tau is not None and 1 <= len(tau) <= MAX_MODES,
                f"Supply one to {MAX_MODES} witness times in seconds")
        times = sorted(number(v, "tau_s", positive=True) for v in tau)
        require(len(set(times)) == len(times), "List each witness time only once")
    minimum = number(floor, "floor_Pa")
    answer = dict(claim_class="Estimated", admitted=False, grants=[], product_verdict="Indeterminate",
                  product_threshold="ThresholdUnset (OPEN-OWN-11)", scope=CONDITIONAL,
                  input_sha256=hashlib.sha256(raw).hexdigest(), rows=len(rows), specimen=specimen, state=state,
                  mode=mode, temperature_K=str(t), strain_fraction=str(strain), linear_limit=str(limit),
                  band_rad_s=[str(rows[0][0]), str(rows[-1][0])], floor_Pa=str(minimum),
                  witness_tau_s=list(map(str, times)), requested_s=list(map(str, holds)))
    if pair_bounds:
        answer["pair_bounds"] = True
    a, b = dma["constraints"](rows, times)
    costs = [c for u in holds for c in costs_at(*duration_bounds(u, cyclic), times)]
    points = dma["project"](a, b, costs, iter(range(pivots)))
    if points is None:
        answer.update(status="incompatible_on_grid", holds=[], guarantee=None,
                      next_action="Check the sweep and try other relaxation times. No off-grid conclusion.")
    else:
        checks = [assess(rows, u, minimum, strain, costs[2*i:2*i+2], points[2*i:2*i+2],
                         pair_bounds=pair_bounds, cyclic=cyclic) for i, u in enumerate(holds)]
        answer.update(status="feasible", holds=checks, guarantee=guarantee(rows, minimum, cyclic=cyclic))
    return dma["EXPORT"]["publish"](answer, instrument, dma["RAD_LO"], dma["RAD_HI"])


def display(report):
    def unit(value):
        # All original inputs have at most 25 decimal digits.
        x = F(value)
        return format(Decimal(x.numerator) / Decimal(x.denominator), "f")

    def lower(value):
        n = (F(value) * 100) // 1
        return f"{n // 100:,}.{n % 100:02d}" if n or not F(value) else value

    def bounds(pair):
        hi = -((-F(pair[1]) * 100) // 1)
        return f"{lower(pair[0])} to {hi // 100:,}.{hi % 100:02d} Pa"

    print(f"{report['specimen']} · {report['state']} · {report['mode']} at {unit(report['temperature_K'])} K")
    print(f"Estimated step-strain modulus · floor {unit(report['floor_Pa'])} Pa · no tack or lifetime verdict")
    cyclic = "instrument" in report
    if cyclic:
        print("Witness loss peaks (Hz) ·", ", ".join(map(unit, report["witness_peak_Hz"])))
    if report["status"] != "feasible":
        print("No fit on the supplied grid.", report["next_action"])
        return
    limit = report["guarantee"]
    if limit:
        when = "at every positive time" if limit["all_positive_times"] else "through " + lower(limit["through_s"]) + " s"
        print("The lower bound meets the floor " + when + ".")
    print("The interval covers all compatible nonnegative Maxwell spectra. The grid supplies examples only.")
    meaning = {"all_meet": "All meet the floor", "all_below": "All fall below",
               "opposite_fits": "Opposite answers fit", "unresolved": "Unresolved"}
    for row in report["holds"]:
        print(f"{unit(row['seconds'])} s · {meaning[row['decision']]} · {bounds(row['all_spectra_Pa'])}")
        print(f"  Stress at strain {unit(report['strain_fraction'])} · {bounds(row['step_stress_Pa'])}")
        if "single_reading_Pa" in row:
            print("  Before combining frequencies ·", bounds(row["single_reading_Pa"]))
            key, suffix = ("bound_frequencies_Hz", " Hz") if cyclic else ("bound_frequencies_rad_s", " rad/s")
            for end, sources in zip(("Lower", "Upper"), row[key], strict=True):
                source = " and ".join(map(unit, sources)) + suffix if sources else "nonnegativity"
                print(f"  {end} bound from {source}")
        if row["reciprocal_outside_band"]:
            coordinate = "1/(2πt)" if cyclic else "The reciprocal duration"
            print(f"  Extrapolation in time. {coordinate} lies outside the frequency band.")
        if row["decision"] == "opposite_fits":
            print("  Two fits at this time ·", bounds(row["min_upper_fit"]["relaxation_Pa"]),
                  "and", bounds(row["max_lower_fit"]["relaxation_Pa"]))
            print("  Half-error limit ·", lower(row["separating_half_error_below_Pa"]), "Pa")
        print(" ", row["next_action"])


def main():
    cli = dma["Arguments"](description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter,
                           allow_abbrev=False)
    cli.add_argument("csv", help="isothermal DMA sweep, or - for stdin")
    cli.add_argument("--seconds", required=True, action=dma["Once"], nargs="+", help="hold durations in seconds")
    grid = cli.add_mutually_exclusive_group(required=True)
    grid.add_argument("--tau", action=dma["Once"], nargs="+", help="example times in s for rad/s sweeps")
    grid.add_argument("--peaks-hz", action=dma["Once"], nargs="+", help="example loss peaks in Hz for Hz sweeps")
    cli.add_argument("--floor", required=True, action=dma["Once"], help="required minimum relaxation modulus in Pa")
    cli.add_argument("--temperature", action=dma["Once"], help="require the specified isotherm in K")
    cli.add_argument("--pair-bounds", action="store_true", help="also bound unlisted modes with pairs of readings")
    cli.add_argument("--json", action="store_true", help="print exact bounds, source, settings and witness weights")
    try:
        args = cli.parse_args()
        if args.csv == "-":
            raw = sys.stdin.buffer.read(dma["LIMIT"] + 1)
        else:
            path = Path(args.csv)
            require(path.is_file(), "Supply a regular CSV file or - for stdin")
            with path.open("rb") as stream:
                raw = stream.read(dma["LIMIT"] + 1)
        report = analyze(raw, args.seconds, args.tau, args.floor, temperature=args.temperature,
                         pair_bounds=args.pair_bounds, peaks_hz=args.peaks_hz)
    except (Refused, OSError) as exc:
        if isinstance(exc, OSError):
            exc = Refused(f"Could not read the sweep ({exc.strerror})")
        if "--json" in sys.argv:
            print(json.dumps(dict(claim_class="Refused", admitted=False, grants=[], code=exc.code,
                                  reason=str(exc), next_actions=[exc.action]), sort_keys=True))
        else:
            print(f"{exc.code} · {exc}\n{exc.action}", file=sys.stderr)
        return 2
    if args.json:
        print(json.dumps(report, sort_keys=True))
    else:
        display(report)
    return 0


if __name__ == "__main__":
    sys.exit(main())

"""Does a coating keep a minimum relaxation modulus during a small step-strain hold?

  python3 -IB hold.py x05-dma.csv --floor 1250000 --seconds 10 4000 20000 --tau 1 10000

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
    term = total = F(1)
    for i in range(1, 41):
        term *= -z / (128 * i)
        total += term
    lo = int((total - term) * scale)
    hi = -((-total * scale) // 1)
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


def guarantee(rows, floor):
    """Where at least one lower bound still meets the floor. No optimal-duration claim."""
    if floor == 0 or any(s0 >= floor and loss == 0 for _, s0, _, _, loss in rows):
        return dict(all_positive_times=True, through_s=None, omega_rad_s=None)
    choices = [((s0 - floor) / (w * loss), w) for w, s0, _, _, loss in rows if s0 > floor]
    if not choices:
        return None
    seconds, w = max(choices)
    return dict(all_positive_times=False, through_s=str(seconds), omega_rad_s=str(w))


def coefficients(time, times):
    bounds = [(F(1), F(1)), *(decay(time / tau) for tau in times)]
    return tuple(zip(*bounds, strict=True))


def exact(value):
    try:
        return str(value)
    except ValueError as exc:
        raise Refused("The exact witness exceeds the integer output limit.", dma["BUDGET"],
                      "Use fewer witness times or simpler exact inputs.") from exc


def witness(x, limits):
    return dict(equilibrium_Pa=exact(x[0]), weights_Pa=list(map(exact, x[1:])),
                relaxation_Pa=list(map(exact, limits)))


def assess(rows, time, floor, strain, costs, points):
    lo, hi, w_lo, w_hi = envelope(rows, time)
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
                reciprocal_outside_band=not rows[0][0] <= 1/time <= rows[-1][0],
                all_spectra_Pa=[str(lo), str(hi)], step_stress_Pa=[str(strain*lo), str(strain*hi)],
                lower_omega_rad_s=w_lo, upper_omega_rad_s=w_hi,
                min_upper_fit=witness(weak, low), max_lower_fit=witness(strong, high),
                separating_half_error_below_Pa=split,
                next_action=action)


def analyze(raw, seconds, tau, floor, *, temperature=None, pivots=PIVOTS):
    settings, rows = dma["sweep"](raw)
    specimen, state, mode, t, strain, limit = settings
    if temperature is not None:
        require(number(temperature, "temperature_K", positive=True) == t,
                "The requested temperature differs from the sweep", dma["OUTSIDE"],
                "Measure a separate sweep at the requested temperature.")
    require(1 <= len(seconds) <= MAX_HOLDS, f"Request one to {MAX_HOLDS} hold durations in seconds")
    require(1 <= len(tau) <= MAX_MODES, f"Supply one to {MAX_MODES} witness times in seconds")
    holds = [number(v, "seconds", positive=True) for v in seconds]
    times = sorted(number(v, "tau_s", positive=True) for v in tau)
    require(len(set(holds)) == len(holds), "List each duration only once")
    require(len(set(times)) == len(times), "List each witness time only once")
    minimum = number(floor, "floor_Pa")
    answer = dict(claim_class="Estimated", admitted=False, grants=[], product_verdict="Indeterminate",
                  product_threshold="ThresholdUnset (OPEN-OWN-11)", scope=CONDITIONAL,
                  input_sha256=hashlib.sha256(raw).hexdigest(), rows=len(rows), specimen=specimen, state=state,
                  mode=mode, temperature_K=str(t), strain_fraction=str(strain), linear_limit=str(limit),
                  band_rad_s=[str(rows[0][0]), str(rows[-1][0])], floor_Pa=str(minimum),
                  witness_tau_s=list(map(str, times)), requested_s=list(map(str, holds)))
    a, b = dma["constraints"](rows, times)
    costs = [c for u in holds for c in coefficients(u, times)]
    points = dma["project"](a, b, costs, iter(range(pivots)))
    if points is None:
        return dict(answer, status="incompatible_on_grid", holds=[], guarantee=None,
                    next_action="Check the sweep and try other relaxation times. No off-grid conclusion.")
    checks = [assess(rows, u, minimum, strain, costs[2*i:2*i+2], points[2*i:2*i+2]) for i, u in enumerate(holds)]
    return dict(answer, status="feasible", holds=checks, guarantee=guarantee(rows, minimum))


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
        if row["reciprocal_outside_band"]:
            print("  Extrapolation in time. The reciprocal duration lies outside the frequency band.")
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
    cli.add_argument("--tau", required=True, action=dma["Once"], nargs="+", help="grid in seconds for examples only")
    cli.add_argument("--floor", required=True, action=dma["Once"], help="required minimum relaxation modulus in Pa")
    cli.add_argument("--temperature", action=dma["Once"], help="require the specified isotherm in K")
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
        report = analyze(raw, args.seconds, args.tau, args.floor, temperature=args.temperature)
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

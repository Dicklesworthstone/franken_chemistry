"""How tightly does one isothermal DMA sweep constrain stiffness and loss?

Example with angular frequency in rad/s, times in s and thresholds in Pa
  python3 -IB dma.py synthetic-dma.csv --omega 1 --tau 0.1 1 10 --target 5600000 4400000

Only the declared relaxation grid and input bounds are considered. No temperature
shifting, fitted relaxation times, tack inference or service life. See DMA.md.
"""
import argparse
import csv
import hashlib
import io
import json
import re
import runpy
import sys
from fractions import Fraction as F
from itertools import combinations
from pathlib import Path

HERE = Path(__file__).resolve().parent
# The solver checks every extremum and empty-region certificate on the original rows.
LP = runpy.run_path(str(HERE.parent / "BD-554" / "melt_window.py"))
HEADER = ("specimen,state,mode,temperature_K,strain_fraction,linear_limit,omega_rad_s,"
          "storage_min_Pa,storage_max_Pa,loss_min_Pa,loss_max_Pa").split(",")
LIMIT = 64 * 1024
MAX_ROWS = 32
MAX_MODES = 8
MIN_TEMPERATURE_K = F(100)
PIVOTS = 1500
INVALID = "FCHEM-IO-ANALYTICAL-CONVENTION"
OUTSIDE = "FCHEM-PROT-OUT-OF-BOX"
BUDGET = "FCHEM-RUNG-BUDGET"
RETRY = "Check the DMA.md CSV header and the units of the original isothermal sweep."


class Refused(ValueError):
    def __init__(self, reason, code=INVALID, action=RETRY):
        super().__init__(reason)
        self.code, self.action = code, action


def require(condition, *reason):
    if not condition:
        raise Refused(*reason)


def number(text, name, *, positive=False):
    require(re.fullmatch(r"[0-9]{1,13}(?:\.[0-9]{1,12})?", text),
            f"{name} needs an unsigned decimal with at most 13 integer and 12 fractional digits")
    value = F(text)
    require(not positive or value > 0, f"{name} must be positive")
    return value


def sweep(raw):
    require(0 < len(raw) <= LIMIT, "Expected a nonempty sweep of at most 64 KiB")
    try:
        records = csv.reader(io.StringIO(raw.decode("utf-8"), newline=""), strict=True)
        require(next(records, None) == HEADER, "Missing or changed column names, order or units")
        rows = list(records)
    except (UnicodeError, csv.Error) as exc:
        raise Refused("Malformed UTF-8 or CSV") from exc
    require(2 <= len(rows) <= MAX_ROWS, f"Supply 2 to {MAX_ROWS} isothermal readings")
    settings, observed = None, []
    for i, row in enumerate(rows, 2):
        require(len(row) == len(HEADER), f"Row {i} has the wrong number of fields")
        specimen, state, mode = row[:3]
        require(all(re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9_.-]{0,79}", key) for key in (specimen, state)),
                f"Row {i} needs explicit specimen and state keys")
        require(mode in ("tension", "shear"), f"Row {i} needs tension or shear")
        t, strain, limit, w = (number(row[j], HEADER[j], positive=True) for j in range(3, 7))
        require(t >= MIN_TEMPERATURE_K,
                f"Row {i} temperature_K ({t} K) is below this tool's minimum of {MIN_TEMPERATURE_K} K",
                INVALID, "Report the isotherm in kelvin; enter 25 °C as 298.15 K.")
        require(strain <= limit <= 1, f"Row {i} falls outside the declared linear strain range",
                "FCHEM-PROT-STRAIN-DOMAIN", "Check the amplitude sweep and measure within the linear regime.")
        conditions = specimen, state, mode, t, strain, limit
        if settings is None:
            settings = conditions
        require(settings[3] == t, "Temperature shifting is outside this single-temperature calculation",
                "FCHEM-PROT-TTS-INVALID", "Analyze each isotherm separately. Establish superposition before shifting.")
        require(settings == conditions, "The specimen, state, mode and strain limits must match",
                "FCHEM-ID-POOLED-METHOD", "Separate the specimens, histories, measurement modes and amplitudes.")
        require(all(row[7:]), f"Row {i} lacks an explicit storage or loss bound",
                "FCHEM-CLM-UNSTATED-UNCERTAINTY", "Supply both ends of each interval from the uncertainty budget.")
        s0, s1, l0, l1 = (number(row[j], HEADER[j]) for j in range(7, 11))
        require(s0 <= s1 and l0 <= l1, f"Row {i} has reversed bounds")
        observed.append((w, s0, s1, l0, l1))
    require(len({row[0] for row in observed}) >= 2, "Need at least two distinct angular frequencies")
    return settings, sorted(observed)


def response(w, times):
    """App. E.8. Coefficient zero is the equilibrium spring, followed by the modal weights."""
    x = [w * tau for tau in times]
    return ((F(1), *(u*u / (1 + u*u) for u in x)),
            (F(0), *(u / (1 + u*u) for u in x)))


def negative(row):
    return tuple(-x for x in row)


def constraints(rows, times):
    a, b = [], []
    for w, s0, s1, l0, l1 in rows:
        storage, loss = response(w, times)
        a.extend((storage, negative(storage), loss, negative(loss)))
        b.extend((s1, -s0, l1, -l0))
    return a, b


def project(a, b, costs, budget):
    try:
        return LP["region_projections"](a, b, costs, budget)
    except ValueError as exc:
        if str(exc) == "phase pivot limit exhausted":
            raise Refused("Shared pivot allowance exhausted. No bounds reported.", BUDGET,
                          "Use a smaller declared grid or a separate bounded calculation.") from exc
        raise Refused("Could not check the optimization result.", "FCHEM-PROT-EXTRACT-UNDEFINED",
                      "Retain this input and inspect the solver certificates.") from exc


def settings_for_resolution(probes, resolution, band):
    require(resolution is not None and len(resolution) == 2 and probes and len(probes) <= 4,
            "Give --resolution with storage and loss widths and one to four --probe settings",
            INVALID, "Supply both full width limits in Pa and a half-error for each channel of each new reading.")
    widths = tuple(number(v, "full width in Pa") for v in resolution)
    offered = {}
    for probe in probes:
        require(len(probe) == 3, "Give frequency and both half-errors per probe")
        w = number(probe[0], "probe frequency in rad/s", positive=True)
        require(band[0] <= w <= band[1], "Follow-up outside the observed band", "FCHEM-PROT-OUT-OF-BAND",
                "Choose a frequency within this sweep or extend the isothermal measurements first.")
        require(w not in offered, "Give one instrument setting per proposed frequency")
        offered[w] = tuple(number(v, "half-error in Pa") for v in probe[1:])
    return widths, dict(sorted(offered.items()))


def measurement_plan(request, times, a, b, objectives, points, budget, witness):
    """Largest response differences still compatible with identical future observations."""
    widths, offered = request
    dot = LP["dot"]
    n = len(times) + 1
    zeros = (F(0),) * n
    # Two spectra x and y must each fit the original sweep. A new indication can be
    # common to both iff |row.y - row.x| <= 2*error for each independent channel.
    base = [row + zeros for row in a] + [zeros + row for row in a]
    costs = [negative(row) + row for row in objectives]
    readings = {w: response(w, times) for w in offered}

    def worst_pairs(chosen):
        if not chosen:
            return points
        matrix, limits = base.copy(), b + b
        for w in chosen:
            for row, error in zip(readings[w], offered[w], strict=True):
                delta = negative(row) + row
                matrix.extend((delta, negative(delta)))
                limits.extend((2 * error, 2 * error))
        extrema = project(matrix, limits, costs, budget)
        # Identical spectra are always a feasible pair at this point.
        require(extrema is not None, "Inconsistent paired optimization", "FCHEM-PROT-EXTRACT-UNDEFINED",
                "Retain the sweep and examine the optimization certificates.")
        return [(high[:n], high[n:]) for _, high in extrema]

    def explain(pair, f, chosen):
        x, y = pair
        # The midpoint is one possible reading for either spectrum, not a forecast.
        common = []
        for w in chosen:
            s, l = readings[w]
            common.append(dict(omega_rad_s=str(w), storage_Pa=str((dot(s, x) + dot(s, y)) / 2),
                               loss_Pa=str((dot(l, x) + dot(l, y)) / 2)))
        return dict(width_Pa=str(dot(f, y) - dot(f, x)), lower=witness(x), upper=witness(y),
                    common_readings=common)

    trials, choices = [], []
    for size in range(len(offered) + 1):
        for chosen in combinations(offered, size):
            storage, loss = [explain(pair, f, chosen)
                             for pair, f in zip(worst_pairs(chosen), objectives, strict=True)]
            fits = F(storage["width_Pa"]) <= widths[0] and F(loss["width_Pa"]) <= widths[1]
            names = list(map(str, chosen))
            trials.append(dict(frequencies_rad_s=names, storage=storage, loss=loss, sufficient=fits))
            if fits:
                choices.append(names)
        if choices:
            break
    return dict(max_storage_width_Pa=str(widths[0]), max_loss_width_Pa=str(widths[1]),
                offered=[dict(omega_rad_s=str(w), storage_half_error_Pa=str(s), loss_half_error_Pa=str(l))
                         for w, (s, l) in offered.items()],
                minimum_count=len(choices[0]) if choices else None, choices_rad_s=choices, trials=trials,
                scope="Full widths after any compatible readings on the unchanged specimen. "
                      "Independent bounded errors. Only the number of offered readings is minimized. "
                      "A narrow range can still straddle a target.")


def check_temperature(requested, recorded):
    if requested is None:
        return
    q = number(requested, "temperature_K", positive=True)
    require(q >= MIN_TEMPERATURE_K,
            f"Requested temperature_K ({q} K) is below this tool's minimum of {MIN_TEMPERATURE_K} K",
            INVALID, "Supply --temperature in kelvin; enter 25 °C as 298.15 K.")
    require(q == recorded, "The requested temperature differs from the sweep", OUTSIDE,
            "Measure a separate sweep at the requested temperature.")


def analyze(raw, omega, tau, *, temperature=None, target=None, pivots=PIVOTS, probes=None, resolution=None):
    settings, rows = sweep(raw)
    specimen, state, mode, t, strain, limit = settings
    check_temperature(temperature, t)
    w = number(omega, "omega_rad_s", positive=True)
    band = (rows[0][0], rows[-1][0])
    require(band[0] <= w <= band[1], "Frequency outside the observed band",
            "FCHEM-PROT-OUT-OF-BAND", "Extend the isothermal sweep to cover the requested angular frequency.")
    require(1 <= len(tau) <= MAX_MODES, f"Declare 1 to {MAX_MODES} relaxation times in seconds")
    times = sorted(number(item, "tau_s", positive=True) for item in tau)
    require(len(set(times)) == len(times), "Combine duplicate relaxation times into a single weight")
    if target is not None:
        require(len(target) == 2, "Supply a storage ceiling and loss floor in Pa")
        ceiling, floor = (number(item, "target_Pa") for item in target)
    request = None
    if probes is not None or resolution is not None:
        request = settings_for_resolution(probes, resolution, band)
    s, l = response(w, times)
    a, b = constraints(rows, times)
    budget = iter(range(pivots))
    points = project(a, b, [s, l], budget)
    answer = dict(claim_class="Estimated", admitted=False, grants=[],
                  scope="Conditional on one linear isotherm, the listed times and simultaneous input boxes. "
                        "No off-grid coverage, confidence level, tack or service life.",
                  input_sha256=hashlib.sha256(raw).hexdigest(), rows=len(rows),
                  specimen=specimen, state=state, mode=mode, temperature_K=str(t),
                  strain_fraction=str(strain), linear_limit=str(limit),
                  band_rad_s=list(map(str, band)), omega_rad_s=str(w), tau_s=list(map(str, times)))
    if points is None:
        return dict(answer, status="incompatible_on_grid",
                    next_action="Check the raw bounds and linear regime. Other relaxation grids remain possible.")

    def witness(x):
        return dict(equilibrium_Pa=str(x[0]), weights_Pa=list(map(str, x[1:])),
                    storage_Pa=str(LP["dot"](s, x)), loss_Pa=str(LP["dot"](l, x)))

    answer.update(status="feasible", storage=dict(low=witness(points[0][0]), high=witness(points[0][1])),
                  loss=dict(low=witness(points[1][0]), high=witness(points[1][1])))
    if target is not None:
        # Marginal intervals alone cannot show that a single spectrum meets both criteria.
        # Maximize loss under the ceiling to show exactly how far the best case reaches.
        capped = project(a + [s], b + [ceiling], [l], budget)
        best = None if capped is None else capped[0][1]
        passes = best is not None and LP["dot"](l, best) >= floor
        failure = next((x for x in (points[0][1], points[1][0])
                        if LP["dot"](s, x) > ceiling or LP["dot"](l, x) < floor), None)
        verdict = "none" if not passes else "some" if failure is not None else "all"
        answer["target"] = dict(storage_max_Pa=str(ceiling), loss_min_Pa=str(floor),
                                satisfying_spectra=verdict,
                                best_loss_under_ceiling=None if best is None else witness(best),
                                passing=witness(best) if passes else None,
                                failing=None if failure is None else witness(failure))
        if verdict == "some":
            answer["next_action"] = ("Measure both moduli at the requested frequency under the same conditions "
                                     "with bounds tight enough to distinguish the two target sides.")
    if request:
        plan = measurement_plan(request, times, a, b, (s, l), points, budget, witness)
        answer["resolution"] = plan
        if plan["minimum_count"] is None:
            plan["next_action"] = ("Even all offered readings can leave too much uncertainty. Inspect the last "
                                   "trial in --json for a shared reading and try tighter instrument errors.")
        elif plan["minimum_count"]:
            plan["next_action"] = ("Acquire one sufficient set under the same conditions. Check the updated "
                                   "sweep against the grid before interpreting the narrowed ranges.")
        else:
            plan["next_action"] = "No new measurement is needed for the requested widths on this grid."
    return answer


def display(result):
    def label(fraction, lower):
        value = F(fraction)
        sign = 1 if lower else -1
        cents = sign * ((sign * value * 100) // 1)
        return f"{cents // 100:,}.{cents % 100:02d}"

    def unit_value(text):
        # Input quantities are terminating decimals. Preserve the user's temperature and rate.
        from decimal import Decimal
        x = F(text)
        return format(Decimal(x.numerator) / Decimal(x.denominator), "f")

    print(f"{result['specimen']} · {result['state']} · {result['mode']} at {unit_value(result['temperature_K'])} K")
    grid = ", ".join(map(unit_value, result["tau_s"]))
    print(f"Estimated at {unit_value(result['omega_rad_s'])} rad/s on the grid {grid} s")
    if result["status"] == "feasible":
        for name in ("storage", "loss"):
            pair = result[name]
            low = label(pair["low"][name + "_Pa"], True)
            high = label(pair["high"][name + "_Pa"], False)
            print(f"{name.capitalize()}    {low} to {high} Pa")
        if "target" in result:
            goal = result["target"]
            print(f"Storage ≤ {unit_value(goal['storage_max_Pa'])} Pa and loss ≥ {unit_value(goal['loss_min_Pa'])} Pa")
            best = goal["best_loss_under_ceiling"]
            if best is None:
                print("No spectrum meets the storage ceiling.")
            else:
                print(f"Under that ceiling, loss is at most {label(best['loss_Pa'], False)} Pa.")
            print("Feasible spectra meeting both · " + goal["satisfying_spectra"])
    else:
        print("No nonnegative spectrum on this grid fits all readings.")
    if "resolution" in result:
        plan = result["resolution"]
        print(f"Requested full widths · storage ≤ {unit_value(plan['max_storage_width_Pa'])} Pa, "
              f"loss ≤ {unit_value(plan['max_loss_width_Pa'])} Pa")
        print("Worst remaining widths in Pa · storage and loss rounded up. Decisions use exact values.")
        for trial in plan["trials"]:
            choice = ", ".join(map(unit_value, trial["frequencies_rad_s"]))
            setting = f"{choice} rad/s" if choice else "No new reading"
            marker = "within limits" if trial["sufficient"] else "too wide"
            print(f"  {setting} · {label(trial['storage']['width_Pa'], False)} and "
                  f"{label(trial['loss']['width_Pa'], False)} · {marker}")
        if plan["minimum_count"] is not None:
            print(f"Fewest new readings · {plan['minimum_count']}")
        else:
            last = plan["trials"][-1]
            for key in ("storage", "loss"):
                gap = last[key]
                if F(gap["width_Pa"]) > F(plan[f"max_{key}_width_Pa"]):
                    print(f"Two spectra can share all readings and still differ too much in {key}.")
        print(plan["next_action"], plan["scope"], sep="\n")
    if "next_action" in result:
        print(result["next_action"])
    print(result["scope"])


class Once(argparse.Action):
    def __call__(self, parser, namespace, values, option_string=None):
        require(getattr(namespace, self.dest) is None, f"Specify {option_string} only once")
        setattr(namespace, self.dest, values)


class Arguments(argparse.ArgumentParser):
    def error(self, message):
        raise Refused(message, INVALID, "Use --help to check the sweep, times and frequency arguments.")


def main():
    cli = Arguments(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter, allow_abbrev=False)
    cli.add_argument("csv", help="sweep CSV or - for standard input")
    cli.add_argument("--omega", action=Once, required=True, help="angular frequency in rad/s")
    cli.add_argument("--tau", action=Once, nargs="+", required=True, help="distinct relaxation times in seconds")
    cli.add_argument("--temperature", action=Once, help="query in K, defaults to the recorded isotherm")
    cli.add_argument("--target", action=Once, nargs=2, metavar=("MAX_STORAGE", "MIN_LOSS"),
                     help="simultaneous criteria in Pa")
    cli.add_argument("--resolution", action=Once, nargs=2, metavar=("STORAGE_WIDTH", "LOSS_WIDTH"),
                     help="maximum remaining full widths at --omega in Pa, inclusive")
    cli.add_argument("--probe", action="append", nargs=3, metavar=("RAD_S", "STORAGE_ERROR", "LOSS_ERROR"),
                     help="offered reading with absolute half-errors in Pa, up to four frequencies")
    cli.add_argument("--json", action="store_true", help="include rational endpoints and witness spectra")
    try:
        opts = cli.parse_args()
        if opts.csv == "-":
            raw = sys.stdin.buffer.read(LIMIT + 1)
        else:
            path = Path(opts.csv)
            require(path.is_file(), "Supply a regular CSV file or - for stdin")
            with path.open("rb") as source:
                raw = source.read(LIMIT + 1)
        answer = analyze(raw, opts.omega, opts.tau, temperature=opts.temperature, target=opts.target,
                         resolution=opts.resolution, probes=opts.probe)
    except (Refused, OSError) as exc:
        if isinstance(exc, OSError):
            exc = Refused(f"Could not read the sweep ({exc.strerror})")
        problem = dict(claim_class="Refused", admitted=False, grants=[], code=exc.code,
                       reason=str(exc), next_actions=[exc.action])
        if "--json" in sys.argv:
            print(json.dumps(problem, sort_keys=True))
        else:
            print(f"{exc.code} · {exc}\n{exc.action}", file=sys.stderr)
        return 2
    if opts.json:
        print(json.dumps(answer, sort_keys=True))
    else:
        display(answer)
    return 0


if __name__ == "__main__":
    sys.exit(main())

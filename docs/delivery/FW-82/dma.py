"""How tightly does one isothermal DMA sweep constrain stiffness and loss?

Example with angular frequency in rad/s, times in s and thresholds in Pa
  python3 -IB dma.py synthetic-dma.csv --omega 1 --tau 0.1 1 10 --target 5600000 4400000

Use --at-hz TEMP_C HZ instead of --omega for modulus ranges in laboratory units.
For the instrument-shear.csv profile, supply --peaks-hz instead of --tau.
Use --unlisted-times with or without a time grid to bound nonnegative spectra.
No temperature shifting, tack inference or service life. See DMA.md.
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
from functools import cache
from itertools import combinations
from pathlib import Path

HERE = Path(__file__).resolve().parent
EXPORT = runpy.run_path(str(HERE / "dma_export.py"))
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


def celsius(temp):
    c = number(temp.removeprefix("-"), "absolute value of temperature_C")
    if temp.startswith("-"):
        c = -c
    t = c + F("273.15")
    require(MIN_TEMPERATURE_K <= t < 10**13,
            "Temperature must convert to at least 100 K and have at most 13 integer digits in kelvin")
    return c, t


def sweep(raw):
    """Consumers using seconds must never interpret a cycles/s column as rad/s."""
    settings, rows, instrument = observations(raw)
    require(instrument is None, "This calculation needs the rad/s sweep profile", INVALID,
            "Supply a rad/s export or use dma.py --at-hz on the Hz export.")
    return settings, rows


def observations(raw, *, direct_hz=None):
    """Read a matched isotherm. Only an explicit direct reading can stand alone."""
    require(0 < len(raw) <= LIMIT, "Expected a nonempty sweep of at most 64 KiB")
    try:
        records = csv.reader(io.StringIO(raw.decode("utf-8"), newline=""), strict=True)
        header = next(records, None)
        require(header in (HEADER, EXPORT["HEADER"]), "Missing or changed column names, order or units")
        rows = list(records)
    except (UnicodeError, csv.Error) as exc:
        raise Refused("Malformed UTF-8 or CSV") from exc
    lab = header == EXPORT["HEADER"]
    direct = lab and direct_hz is not None
    minimum = 1 if direct else 2
    require(minimum <= len(rows) <= MAX_ROWS, f"Supply {minimum} to {MAX_ROWS} isothermal readings")
    settings, observed, dimensions = None, [], None
    for i, row in enumerate(rows, 2):
        require(len(row) == len(header), f"Row {i} has the wrong number of fields")
        specimen, state, mode = row[:3]
        require(all(re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9_.-]{0,79}", key) for key in (specimen, state)),
                f"Row {i} needs explicit specimen and state keys")
        require(mode in ("tension", "shear"), f"Row {i} needs tension or shear")
        strain, limit, w = (number(row[j], header[j], positive=True) for j in range(4, 7))
        if lab:
            _, t = celsius(row[3])
            strain, limit = strain/100, limit/100
            measured = tuple(number(row[j], header[j], positive=True) for j in range(11, 14))
            require(dimensions is None or measured == dimensions, f"Geometry changes in row {i}",
                    "FCHEM-ID-POOLED-METHOD", "Separate traces with different specimen dimensions.")
            dimensions = measured
        else:
            t = number(row[3], header[3], positive=True)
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
        require(all(row[7:11]), f"Row {i} lacks an explicit storage or loss bound",
                "FCHEM-CLM-UNSTATED-UNCERTAINTY", "Supply both ends of each interval from the uncertainty budget.")
        scale = 10**6 if lab else 1
        s0, s1, l0, l1 = (scale*number(row[j], header[j]) for j in range(7, 11))
        require(s0 <= s1 and l0 <= l1, f"Row {i} has reversed bounds")
        observed.append((w, s0, s1, l0, l1))
    frequencies = {row[0] for row in observed}
    if direct and len(frequencies) == 1:
        require(direct_hz in frequencies, f"The only frequency differs from {direct_hz} Hz",
                "FCHEM-PROT-OUT-OF-BAND", f"Measure directly at {direct_hz} Hz or bracket it with a sweep.")
    else:
        require(len(frequencies) >= 2, "Need at least two distinct frequencies")
    return settings, sorted(observed), EXPORT["profile"](dimensions) if lab else None


def intersect_readings(rows):
    """At repeated frequencies keep the intersection of all the reported intervals."""
    bins = {}
    for w, a, b, c, d in rows:
        if w in bins:
            e, f, g, h = bins[w]
            a, b, c, d = max(a, e), min(b, f), max(c, g), min(d, h)
            if a > b or c > d:
                return None
        bins[w] = a, b, c, d
    return [(w, *bins[w]) for w in sorted(bins)]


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


def active_lines(lines, lo, hi):
    """Lower envelope of intercept - k*W on [lo, hi], including each row index and takeover point."""
    active = []
    for k, intercept, i in sorted(lines):
        if active and k == active[-1][0]:
            continue
        while active:
            prev, height, _, start = active[-1]
            cross = (intercept - height)/(k - prev)
            if cross > start:
                break
            active.pop()
        start = cross if active else lo
        if not active or start < hi:
            active.append((k, intercept, i, start))
    return active


def one_mode_rows(a, b, costs):
    """Identify the exposed faces in spring modulus E and a single modal weight W."""
    # Each loss row bounds W alone. Keep the actual rows, including
    # both sides of a contradiction, so the solver checks the proof.
    lower = max((i for i, (u, v) in enumerate(a) if not u and v < 0), key=lambda i: b[i]/a[i][1])
    upper = min((i for i, (u, v) in enumerate(a) if not u and v > 0), key=lambda i: b[i]/a[i][1])
    lo = max(F(0), b[lower]/a[lower][1])
    hi = b[upper]/a[upper][1]
    keep = [lower, upper]
    if lo > hi:
        return keep

    # Each remaining inequality is ±E <= intercept - k*W, including
    # any storage ceiling. For each sign, trace the lowest line from
    # left to right. As k increases a line can only take over to the
    # right of its intersection. Keep just the tightest parallel line.
    for sign in (-1, 1):
        active = active_lines(((k, b[i], i) for i, (u, k) in enumerate(a) if u == sign), lo, hi)
        # For E+cW the extremum can occur at an endpoint or where
        # the active slope crosses ±c. A parallel face needs the two
        # adjoining faces too, so a tie cannot run past either end.
        slopes = {sign*w/e for e, w in costs if e}
        chosen = set() if slopes else {0, len(active)-1}
        for slope in slopes:
            if slope <= active[0][0]:
                chosen.add(0)
            if slope >= active[-1][0]:
                chosen.add(len(active)-1)
            for j in range(1, len(active)):
                if active[j-1][0] <= slope <= active[j][0]:
                    chosen.update((j-1, j))
        keep.extend(active[j][2] for j in sorted(chosen))
    return keep


def project(a, b, costs, budget):
    try:
        if len(costs[0]) != 2:
            return LP["region_projections"](a, b, costs, budget)
        keep = one_mode_rows(a, b, costs)
        # The solver minimizes then maximizes each direction. Visit
        # neighbouring upper faces together, then neighbouring lowers.
        directions = [negative(cost) if i % 2 else cost for i, cost in enumerate(costs)]
        pairs = LP["region_projections"]([a[i] for i in keep], [b[i] for i in keep], directions, budget)
        # A contradiction or dual optimum on a subset extends by zero
        # multipliers. Check every primal endpoint on the full system too.
        if pairs is not None:
            for cost, pair in zip(costs, pairs, strict=True):
                for point in pair:
                    if not cost[0]:
                        # Pure loss fixes W alone. If its spring lies
                        # outside the storage window, move E to the
                        # nearest allowed end. The objective is unchanged.
                        for (u, k), rhs in zip(a, b, strict=True):
                            if u and u*point[0] + k*point[1] > rhs:
                                point[0] = (rhs - k*point[1])/u
                    if point[0] < 0 or any(LP["dot"](row, point) > rhs for row, rhs in zip(a, b, strict=True)):
                        # A clipped corner (e.g. E = 0) can require a
                        # different face. Reuse the remaining allowance.
                        return LP["region_projections"](a, b, costs, budget)
            return [pair[::-1] if i % 2 else pair for i, pair in enumerate(pairs)]
        return None
    except ValueError as exc:
        if str(exc) == "phase pivot limit exhausted":
            raise Refused("Shared pivot allowance exhausted. No bounds reported.", BUDGET,
                          "Use a smaller declared grid or a separate bounded calculation.") from exc
        raise Refused("Could not check the optimization result.", "FCHEM-PROT-EXTRACT-UNDEFINED",
                      "Retain this input and inspect the solver certificates.") from exc


def settings_for_resolution(probes, resolution, band, *, hz=False):
    flag = "--probe-hz" if hz else "--probe"
    require(resolution is not None and len(resolution) == 2 and probes and len(probes) <= 4,
            f"Give --resolution with storage and loss widths and one to four {flag} settings",
            INVALID, "Supply both full width limits in Pa and a half-error for each channel of each new reading.")
    widths = tuple(number(v, "full width in Pa") for v in resolution)
    offered = {}
    for probe in probes:
        require(len(probe) == 3, "Give frequency and both half-errors per probe")
        w = number(probe[0], "probe frequency in Hz" if hz else "probe frequency in rad/s", positive=True)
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


def grid_and_target(tau, target):
    require(1 <= len(tau) <= MAX_MODES, f"Declare 1 to {MAX_MODES} relaxation times in seconds")
    times = sorted(number(item, "tau_s", positive=True) for item in tau)
    require(len(set(times)) == len(times), "Combine duplicate relaxation times into a single weight")
    return times, target_values(target)


def frequency_grid(instrument, tau, peaks_hz, target=None):
    """Use reciprocal peak frequencies internally for cycles/s, relaxation times for rad/s."""
    if instrument is None:
        require(peaks_hz is None, "--peaks-hz needs the Hz instrument profile", INVALID,
                "For rad/s readings give --tau in seconds.")
        return ([], target_values(target)) if tau is None else grid_and_target(tau, target)
    require(tau is None, "A time in seconds and a peak frequency are different inputs", INVALID,
            "For Hz readings give --peaks-hz in Hz. Omit that grid to ask about unrestricted relaxation times.")
    periods = []
    if peaks_hz is not None:
        require(1 <= len(peaks_hz) <= MAX_MODES, f"Declare 1 to {MAX_MODES} peak frequencies in Hz")
        periods = sorted(1/number(p, "peak_Hz", positive=True) for p in peaks_hz)
        require(len(set(periods)) == len(periods), "Combine duplicate peak frequencies into a single mode")
    return periods, target_values(target)


def target_values(target):
    if target is None:
        return None
    require(len(target) == 2, "Supply a storage ceiling and loss floor in Pa")
    return tuple(number(item, "target_Pa") for item in target)


# Adjacent decimals enclosing 2*pi. The Machin check in test_dma.py
# verifies both endpoints independently of libm.
RAD_LO = F("6.283185307179586476925286766559005768394338798750")
RAD_HI = RAD_LO + F(1, 10**48)


def lab_query(args):
    """Record a Celsius/Hz query and enclose the angular frequency in rad/s."""
    require(len(args) == 2, "Supply --at-hz TEMP_C HZ")
    temp, rate = args
    c, t = celsius(temp)
    hz = number(rate, "frequency_Hz", positive=True)
    return dict(temperature_C=str(c), temperature_K=str(t), frequency_Hz=str(hz),
                omega_bounds_rad_s=[str(hz*RAD_LO), str(hz*RAD_HI)])


def add_frequency_options(cli, *, required=True):
    group = cli.add_mutually_exclusive_group(required=required)
    group.add_argument("--omega", action=Once, help="angular frequency in rad/s")
    group.add_argument("--at-hz", action=Once, nargs=2, metavar=("TEMP_C", "HZ"),
                       help="bound both moduli at a temperature in °C and frequency in cycles/s")
    cli.add_argument("--unlisted-times", action="store_true",
                     help="also bound oscillatory readings for any nonnegative Maxwell spectrum at the retained shifts")


def frequency_objectives(bands, times):
    """Storage increases with frequency. Each loss term peaks at omega*tau=1."""
    low, high = min(a for a, _ in bands), max(b for _, b in bands)
    s_lo, l_left = response(low, times)
    s_hi, l_right = response(high, times)
    l_lo = tuple(min(a, b) for a, b in zip(l_left, l_right, strict=True))
    l_hi = [F(0)]
    for tau in times:
        def peak(lo, hi):
            x = min(hi*tau, max(F(1), lo*tau))
            return x/(1+x*x)
        l_hi.append(max(peak(a, b) for a, b in bands))
    return s_lo, s_hi, l_lo, tuple(l_hi)


def bound_reading(rows, intervals, times, scale, budget):
    """Enclose the moduli throughout the requested angular-frequency bands."""
    a, b = constraints(rows, times)
    costs = frequency_objectives(intervals, times)
    pairs = project(a, b, costs, budget)
    if pairs is None:
        return None
    endpoints = [str(scale*LP["dot"](cost, pair[i % 2]))
                 for i, (cost, pair) in enumerate(zip(costs, pairs, strict=True))]
    return dict(storage_Pa=endpoints[:2], loss_Pa=endpoints[2:])


@cache
def unrestricted():
    return runpy.run_path(str(HERE / "modulus_bounds.py"))


def evaluate_mode(rows, w, proposed):
    """Replay the proposed mode on every input before using it at the requested frequency."""
    tau, spring, weight = proposed
    if tau <= 0 or min(spring, weight) < 0:
        raise ValueError("invalid relaxation spectrum")

    def at(f):
        s, l = response(f, [tau])
        return LP["dot"](s, [spring, weight]), LP["dot"](l, [spring, weight])

    for f, a, b, c, d in rows:
        storage, loss = at(f)
        if not (a <= storage <= b and c <= loss <= d):
            raise ValueError("counterexample misses a reported interval")
    return at(w)


def verify_counterexample(rows, w, scale, target, proposed):
    tau, spring, weight = proposed
    storage, loss = (scale*x for x in evaluate_mode(rows, w, proposed))
    passes = storage <= F(target["storage_max_Pa"]) and loss >= F(target["loss_min_Pa"])
    if target["satisfying_spectra"] != ("none" if passes else "all"):
        raise ValueError("counterexample does not reverse the decision")
    return dict(tau_s=str(tau), equilibrium_Pa=str(spring), weights_Pa=[str(weight)],
                storage_Pa=str(storage), loss_Pa=str(loss), meets_both=passes)


def unlisted_bounds(rows, bands, scale=F(1), target=None):
    try:
        merged = intersect_readings(rows)
        if merged is None:
            raise ValueError("inconsistent readings")
        bounds = unrestricted()["ranges"](merged, bands, scale)
        if target is not None:
            bounds["decision"] = unrestricted()["decision"](bounds, target)
            if bounds["decision"] == "unresolved" and "satisfying_spectra" in target:
                w = bands[0][0]
                count, proposed = unrestricted()["challenge"](merged, w, scale, target)
                bounds["trial_count"] = count
                if proposed is not None:
                    bounds["counterexample"] = verify_counterexample(rows, w, scale, target, proposed)
                    bounds.update(box_decision="unresolved", decision="opposite_witnesses")
    except (ArithmeticError, ValueError) as exc:
        raise Refused("Could not check the unlisted-time bounds.", "FCHEM-PROT-EXTRACT-UNDEFINED",
                      "Retain this input. Check repeated readings and the declared grid separately.") from exc
    return bounds


def target_union(alternatives, limits):
    verdicts = {item["target"]["satisfying_spectra"] for item in alternatives}
    return dict(storage_max_Pa=str(limits[0]), loss_min_Pa=str(limits[1]),
                satisfying_spectra=next(iter(verdicts)) if len(verdicts) == 1 else "some")


def unlisted_union(alternatives, target=None):
    """Shifts and law families remain conditional on the original fit."""
    outer = [alt["arbitrary_times"] for alt in alternatives]
    bounds = {}
    for key in ("storage_Pa", "loss_Pa"):
        bounds[key] = [str(min(F(item[key][0]) for item in outer)), str(max(F(item[key][1]) for item in outer))]
    if target is not None:
        verdicts = {item["decision"] for item in outer}
        bounds["decision"] = "none" if verdicts == {"none"} else unrestricted()["decision"](bounds, target)
        for alt, item in zip(alternatives, outer, strict=True):
            if "counterexample" in item:
                bounds["counterexample"] = dict(item["counterexample"], a_T=alt["a_T"])
                bounds.update(box_decision="unresolved", decision="opposite_witnesses")
                break
    return bounds


def show_unlisted(bounds):
    print("Unlisted times allowed · outer bounds in Pa")
    for prop in ("storage", "loss"):
        lo, hi = bounds[prop+"_Pa"]
        print(f"  {prop}    {label(lo, True)} to {label(hi, False)}")
    if "decision" in bounds:
        cases = {"all": "All meet both limits.", "none": "No spectrum meets both limits.",
                 "opposite_witnesses": "Fitting examples give opposite answers.",
                 "unresolved": "Unresolved. Measure both moduli at the requested frequency."}
        print(cases[bounds["decision"]])
    if "counterexample" in bounds:
        opposite = bounds["counterexample"]
        result = "meets both" if opposite["meets_both"] else "fails the joint test"
        reference = "reference " if "a_T" in opposite else ""
        if "peak_Hz" in opposite:
            print(f"  Counterexample · one {reference}peak at {opposite['peak_Hz']} Hz · {result}")
        else:
            print(f"  Counterexample · one {reference}time of {opposite['tau_s']} s · {result}")
        for key in ("storage", "loss"):
            value = opposite[key+"_Pa"]
            print(f"    {key} (Pa)   {label(value, True)} to {label(value, False)}")
        print("  See --json for the exact spectrum and both moduli.")


def unlisted_fit(rows):
    """Without a grid witness, first establish that at least one spectrum fits all readings."""
    merged = intersect_readings(rows)
    if merged is None:
        return dict(status="inconsistent", reason="Disjoint readings at a repeated frequency.")
    api = unrestricted()
    check = api["SPRING"]["assess"](merged)
    if check["status"] == "inconsistent":
        return dict(status="inconsistent", reason=check.get("reason", "The readings contradict passive relaxation."),
                    spring=check)
    if "pure_spring_rad_s" in check:
        # Retain a directly replayable example alongside the complete interval.
        # A mode of weight zero contributes at no frequency, whatever its time.
        w = merged[0][0]
        spring = F(check["lower_Pa"])
        evaluate_mode(rows, w, (1/w, spring, F(0)))
        return dict(status="feasible", spring=check, tau_s=str(1/w), equilibrium_Pa=str(spring), weight_Pa="0")
    if check["status"] == "exact_projection" or "attainable" in check:
        return dict(status="feasible", spring=check)
    # A failed midpoint alone says nothing about the other values. Seek
    # an actual fit anywhere in the box and replay it on every original row.
    w = merged[0][0]
    for tau in api["trial_times"](merged, w):
        mode = api["one_mode"](merged, w, tau, merged[0][2], F(0), True)
        if mode is not None:
            evaluate_mode(rows, w, (tau, *mode))
            return dict(status="feasible", tau_s=str(tau), equilibrium_Pa=str(mode[0]), weight_Pa=str(mode[1]))
    return dict(status="unresolved", reason="No common spectrum established. Other fits may exist.")


def without_grid_fit(answer, rows, low, high, target):
    """Keep the result of any listed-time calculation separate from this feasibility check."""
    try:
        proof = unlisted_fit(rows)
    except (ArithmeticError, ValueError) as exc:
        raise Refused("Could not check the unlisted-time fit.", "FCHEM-PROT-EXTRACT-UNDEFINED",
                      "Retain the original frequency readings for inspection.") from exc
    answer["unlisted_fit"] = proof
    answer["scope"] = ("Estimated for nonnegative Maxwell spectra on this linear isotherm. "
                       "No confidence level, tack or service life.")
    if proof["status"] != "feasible":
        answer["next_action"] = proof["reason"] + " Recheck the sweep, uncertainty bounds and linear regime."
        return answer
    goal = None if target is None else dict(storage_max_Pa=str(target[0]), loss_min_Pa=str(target[1]))
    outer = unlisted_bounds(rows, [(low, high)], target=goal)
    if goal:
        outer["target"] = goal
    answer["arbitrary_times"] = outer
    if outer.get("decision") == "unresolved":
        answer["next_action"] = "Measure storage and loss together at the requested frequency on this same specimen."
    return answer


def analyze(raw, omega, tau=None, *, temperature=None, target=None, pivots=PIVOTS, probes=None, resolution=None,
            at_hz=None, unlisted_times=False, peaks_hz=None, probes_hz=None):
    settings, rows, instrument = observations(raw)
    specimen, state, mode, t, strain, limit = settings
    band = (rows[0][0], rows[-1][0])
    if instrument:
        require(at_hz is not None and omega is None and temperature is None and probes is None,
                "Match the Hz export with --at-hz TEMP_C HZ and use --probe-hz for follow-ups")
        probes = probes_hz
    else:
        require(probes_hz is None, "Use --probe in rad/s for a rad/s export")
    if at_hz is not None:
        require(instrument or all(v is None for v in (omega, temperature, target, probes, resolution)),
                "Use --at-hz alone for modulus ranges. Use --omega for a joint target or probes.")
        query = lab_query(at_hz)
        require(t == F(query["temperature_K"]), "The requested temperature differs from the sweep", OUTSIDE,
                "Measure a separate sweep at the requested temperature.")
        if instrument:
            low = high = F(query["frequency_Hz"])
        else:
            low, high = map(F, query["omega_bounds_rad_s"])
    else:
        require(omega is not None, "Specify --omega or --at-hz")
        check_temperature(temperature, t)
        low = high = number(omega, "omega_rad_s", positive=True)
        query = dict(omega_rad_s=str(low))
    require(band[0] <= low <= high <= band[1], "Frequency outside the observed band",
            "FCHEM-PROT-OUT-OF-BAND", "Extend the isothermal sweep to cover the requested frequency.")
    grid_flag = "--peaks-hz" if instrument else "--tau"
    times, target = frequency_grid(instrument, tau, peaks_hz, target)
    require(times or unlisted_times, f"Specify {grid_flag} or request --unlisted-times")
    request = None
    if probes is not None or resolution is not None:
        require(times, "Probe resolution requires a declared relaxation grid", INVALID,
                f"Supply {grid_flag} to compare the width of fits on that grid.")
        request = settings_for_resolution(probes, resolution, band, hz=bool(instrument))
    budget = iter(range(pivots))
    if not times:
        bounds = None
    elif low == high:
        bounds = solve(rows, times, low, budget, target, request=request)
    else:
        bounds = bound_reading(rows, [(low, high)], times, F(1), budget)
        if bounds is not None:
            bounds["status"] = "feasible"
    answer = dict(claim_class="Estimated", admitted=False, grants=[],
                  scope="Conditional on one linear isotherm, the listed times and simultaneous input boxes. "
                        "No off-grid coverage, confidence level, tack or service life.",
                  input_sha256=hashlib.sha256(raw).hexdigest(), rows=len(rows),
                  specimen=specimen, state=state, mode=mode, temperature_K=str(t),
                  strain_fraction=str(strain), linear_limit=str(limit),
                  band_rad_s=list(map(str, band)), tau_s=list(map(str, times)))
    answer.update(query)
    if bounds is None:
        answer["status"] = "incompatible_on_grid" if times else "unlisted_only"
        if unlisted_times:
            answer = without_grid_fit(answer, rows, low, high, target)
        else:
            answer["next_action"] = "Check the raw bounds and linear regime. Other relaxation grids remain possible."
    else:
        if unlisted_times:
            answer["arbitrary_times"] = unlisted_bounds(rows, [(low, high)], target=bounds.get("target"))
            answer["scope"] = ("One linear isotherm with simultaneous input boxes. Only arbitrary_times permits "
                               "unlisted nonnegative modes. No confidence level, tack or service life.")
        answer.update(bounds)
    return EXPORT["publish"](answer, instrument, RAD_LO, RAD_HI)


def solve(rows, times, w, budget, target, *, vertical=F(1), request=None):
    """Fit all rows in the reference frame. Report the query in its original modulus units."""
    s, l = (tuple(vertical*v for v in row) for row in response(w, times))
    a, b = constraints(rows, times)
    points = project(a, b, [s, l], budget)
    if points is None:
        return None
    answer = {}

    def witness(x):
        return dict(equilibrium_Pa=str(x[0]), weights_Pa=list(map(str, x[1:])),
                    storage_Pa=str(LP["dot"](s, x)), loss_Pa=str(LP["dot"](l, x)))

    answer.update(status="feasible", storage=dict(low=witness(points[0][0]), high=witness(points[0][1])),
                  loss=dict(low=witness(points[1][0]), high=witness(points[1][1])))
    if target is not None:
        ceiling, floor = target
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


def show_hertz(query, mode):
    symbol = "E" if mode == "tension" else "G"
    print(f"At {unit_value(query['temperature_C'])} °C ({unit_value(query['temperature_K'])} K) "
          f"and {unit_value(query['frequency_Hz'])} Hz")
    if "storage_Pa" in query:
        for name, mark in (("storage", "′"), ("loss", "″")):
            lo, hi = query[name+"_Pa"]
            print(f"  {symbol}{mark} {name} (Pa)   {label(lo, True)} to {label(hi, False)}")


def display(result):

    print(f"{result['specimen']} · {result['state']} · {result['mode']} at {unit_value(result['temperature_K'])} K")
    lab = "instrument" in result
    grid = ", ".join(map(unit_value, result["peak_Hz" if lab else "tau_s"]))
    basis = "without a prescribed time grid"
    if grid:
        basis = f"on the peak grid {grid} Hz" if lab else f"on the grid {grid} s"
    if "frequency_Hz" in result:
        print(f"Estimated {basis}")
        show_hertz(result, result["mode"])
    else:
        print(f"Estimated at {unit_value(result['omega_rad_s'])} rad/s {basis}")
    if result["status"] == "feasible" and (lab or "omega_rad_s" in result):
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
            prefix = "Declared times only · " if "arbitrary_times" in result else ""
            print(prefix + "Feasible spectra meeting both · " + goal["satisfying_spectra"])
    elif result["status"] == "incompatible_on_grid":
        print("No nonnegative spectrum on this grid fits all readings.")
    if "arbitrary_times" in result:
        goal = result["arbitrary_times"].get("target")
        if goal:
            print(f"Storage ≤ {unit_value(goal['storage_max_Pa'])} Pa and loss ≥ {unit_value(goal['loss_min_Pa'])} Pa")
        show_unlisted(result["arbitrary_times"])
    if "resolution" in result:
        plan = result["resolution"]
        print(f"Requested full widths · storage ≤ {unit_value(plan['max_storage_width_Pa'])} Pa, "
              f"loss ≤ {unit_value(plan['max_loss_width_Pa'])} Pa")
        print("Worst remaining widths in Pa · storage and loss rounded up. Decisions use exact values.")
        for trial in plan["trials"]:
            choice = ", ".join(map(unit_value, trial["frequencies_Hz" if lab else "frequencies_rad_s"]))
            unit = "Hz" if lab else "rad/s"
            setting = f"{choice} {unit}" if choice else "No new reading"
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


def read_sweep(file):
    if file == "-":
        return sys.stdin.buffer.read(LIMIT + 1)
    path = Path(file)
    require(path.is_file(), "Supply a regular CSV file or - for stdin")
    with path.open("rb") as source:
        return source.read(LIMIT + 1)


def main():
    cli = Arguments(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter, allow_abbrev=False)
    cli.add_argument("csv", help="sweep CSV or - for standard input")
    add_frequency_options(cli)
    cli.add_argument("--tau", action=Once, nargs="+", help="distinct times in s, optional with --unlisted-times")
    cli.add_argument("--peaks-hz", action=Once, nargs="+", help="mode loss peaks in Hz for a Hz export")
    cli.add_argument("--temperature", action=Once, help="query in K, defaults to the recorded isotherm")
    cli.add_argument("--target", action=Once, nargs=2, metavar=("MAX_STORAGE", "MIN_LOSS"),
                     help="simultaneous criteria in Pa")
    cli.add_argument("--resolution", action=Once, nargs=2, metavar=("STORAGE_WIDTH", "LOSS_WIDTH"),
                     help="maximum remaining full widths in Pa at the requested frequency, inclusive")
    cli.add_argument("--probe", action="append", nargs=3, metavar=("RAD_S", "STORAGE_ERROR", "LOSS_ERROR"),
                     help="offered reading with absolute half-errors in Pa, up to four frequencies")
    cli.add_argument("--probe-hz", action="append", nargs=3, metavar=("HZ", "STORAGE_ERROR", "LOSS_ERROR"),
                     help="follow-up in Hz with both half-errors in Pa, for a Hz export")
    cli.add_argument("--json", action="store_true", help="include rational endpoints and available witnesses")
    try:
        opts = cli.parse_args()
        raw = read_sweep(opts.csv)
        answer = analyze(raw, opts.omega, opts.tau, temperature=opts.temperature, target=opts.target,
                         resolution=opts.resolution, probes=opts.probe, at_hz=opts.at_hz,
                         unlisted_times=opts.unlisted_times, peaks_hz=opts.peaks_hz, probes_hz=opts.probe_hz)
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

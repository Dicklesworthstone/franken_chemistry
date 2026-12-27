"""Do several DMA sweeps fit a common nonnegative Maxwell spectrum?

Use a separate FW-82 CSV per temperature. Supply the glass-transition count,
first-order transition bands and vertical correction for this specimen.
Use one profile throughout. For kelvin, rad/s and Pa sweeps use --tau in s.
For °C, Hz and MPa sweeps use --peaks-hz and ask in °C and cycles/s with
--at-hz. Keep --reference and --first-order in K. With either profile use
--at-hz TEMP_C HZ. Between recorded temperatures this also needs --laws.
The horizontal factors and relaxation times are finite candidate sets.
Use --laws with a log10 tolerance and a minimum WLF pole clearance in K
to check temperature laws separately for each compatible set of shifts.
Use --predict-hold K SECONDS FLOOR_PA for a small step at an intermediate
temperature. The hold needs no separate oscillatory question.
For a storage window use --storage-grid MIN_PA MAX_PA with explicit
--temperatures-c and --frequencies-hz lists. Add --continuous to cover the
whole rectangle. Otherwise only the listed pairs count.
See DMA.md for the overlap design and limits of the comparison.
"""
import argparse
from fractions import Fraction as F
from hashlib import sha256
from itertools import combinations, product
import json
from pathlib import Path
import re
import runpy
import sys

dma = runpy.run_path(str(Path(__file__).with_name("dma.py")))
Refused, require, number = dma["Refused"], dma["require"], dma["number"]
units, label = dma["unit_value"], dma["label"]
TTS = "FCHEM-PROT-TTS-INVALID"
BAND = "FCHEM-PROT-OUT-OF-BAND"
SEPARATE = "Retain each sweep at its own temperature. Use dma.py to inspect them separately."
MAX_SWEEPS, MAX_ROWS, MAX_TRIALS = 6, 48, 64


def kelvin(value):
    t = number(value, "temperature_K", positive=True)
    require(t >= dma["MIN_TEMPERATURE_K"], "Supply temperatures in K, at least 100 K")
    return t


def window(glass_events, first_order, cold, hot):
    require(re.fullmatch(r"[0-9]{1,3}", glass_events), "Declare the number of glass transitions")
    require(int(glass_events) <= 1, "More than one glass transition", "FCHEM-PROT-TWO-TG", SEPARATE)
    if first_order == ["none"]:
        return []
    require(1 <= len(first_order) <= 16, "Declare first-order transition bands or none")
    intervals = []
    for entry in first_order:
        parts = entry.split(":")
        require(len(parts) == 2, "Give each first-order band as LOW:HIGH in kelvin, or none alone")
        lo, hi = map(kelvin, parts)
        require(lo <= hi, "Order the ends of each first-order band")
        require(hi < cold or lo > hot, f"first-order-in-window ({units(lo)} to {units(hi)} K)", TTS, SEPARATE)
        intervals.append([str(lo), str(hi)])
    return intervals


def vertical_factors(temperatures, reference, policy, density):
    require(policy in ("t", "rho_t", "none"), "Declare vertical correction t, rho_t or none")
    if policy == "rho_t":
        require(density is not None and len(density) == len(temperatures),
                "Supply one positive density in kg/m³ for each sweep in file order")
        rho = [number(d, "density_kg_m3", positive=True) for d in density]
        return [d*t for d, t in zip(rho, temperatures, strict=True)], rho
    require(density is None, "Use rho_t with densities")
    if policy == "t":
        return list(temperatures), [None]*len(temperatures)
    return [reference]*len(temperatures), [None]*len(temperatures)


def diagram(row, polar):
    """Rectangles enclosing the unshifted curves after vertical correction."""
    _, a, b, c, d = row
    if not polar:
        return a, b, c, d
    # Both coordinates are monotone transforms of |M*| and phase on the
    # positive quadrant. L/(S+L) is tan(delta)/(1+tan(delta)), including
    # the limit at pi/2. No angle convention or floating comparison enters.
    require(a+c > 0, "The phase at zero complex modulus is undefined", TTS,
            "Tighten the interval on storage or loss to exclude the origin.")
    return a*a+c*c, b*b+d*d, c/(b+c), d/(a+d)


def compare_curves(reference, sweep, polar):
    """Test the common amplitudes without using frequency ratios or fitting a horizontal shift."""
    x = [diagram(row, polar) for row in reference]
    y = [diagram(row, polar) for row in sweep]
    paired, compatible = set(), set()
    for i, j in product(range(len(x)), range(len(y))):
        a, b, c, d = x[i]
        e, f, g, h = y[j]
        if a <= f and e <= b:
            paired.add((i, j))
            if c <= h and g <= d:
                compatible.add((i, j))
    # Every point touching another horizontal interval needs at least one
    # compatible ordinate there. Unmatched frequencies are still used in
    # the common-spectrum fit. One broad box cannot supply both anchors.
    for axis in (0, 1):
        if {p[axis] for p in compatible} != {p[axis] for p in paired}:
            return "inconsistent ordinates"
    for (i, j), (k, q) in combinations(sorted(compatible), 2):
        if reference[i][0] == reference[k][0] or sweep[j][0] == sweep[q][0]:
            continue
        if (x[i][1] < x[k][0] and y[j][1] < y[q][0]) or (x[k][1] < x[i][0] and y[q][1] < y[j][0]):
            return "overlap"
    return "need two separated common amplitudes"


def prepare(raws, reference, temperature, vertical, density, glass_events, first_order):
    require(3 <= len(raws) <= MAX_SWEEPS, f"Supply 3 to {MAX_SWEEPS} isotherms")
    measured = [dma["observations"](raw) for raw in raws]
    instrument = measured[0][2]
    require(all(profile == instrument for _, _, profile in measured),
            "Keep the same sweep units and specimen dimensions at all temperatures",
            "FCHEM-ID-POOLED-METHOD", "Supply a single CSV profile and matched specimen geometry.")
    sweeps = [(settings, rows) for settings, rows, _ in measured]
    require(sum(len(rows) for _, rows in sweeps) <= MAX_ROWS, f"Supply at most {MAX_ROWS} readings in total")
    specimen, state, mode, _, strain, limit = sweeps[0][0]
    for settings, _ in sweeps:
        require(settings == (specimen, state, mode, settings[3], strain, limit),
                "Keep the same specimen, state, mode, strain and linear limit",
                "FCHEM-ID-POOLED-METHOD", "Compare sweeps from one specimen under a matched protocol.")
    temperatures = [s[3] for s, _ in sweeps]
    require(len(set(temperatures)) == len(temperatures), "Supply a single sweep for each temperature")
    require(reference in temperatures and temperature in temperatures, "Both temperatures need a recorded isotherm",
            dma["OUTSIDE"], "Choose a recorded reference and query temperature, or measure another isotherm.")
    bands = window(glass_events, first_order, min(temperatures), max(temperatures))
    scales, rho = vertical_factors(temperatures, reference, vertical, density)
    normalizer = scales[temperatures.index(reference)]
    inputs, corrected = [], {}
    for (_, rows), t, scale, d, raw in zip(sweeps, temperatures, scales, rho, raws, strict=True):
        b = scale/normalizer
        corrected[t] = [(w, *(v/b for v in values)) for w, *values in rows]
        inputs.append(dict(temperature_K=str(t), input_sha256=sha256(raw).hexdigest(), count=len(rows), b_T=str(b),
                           density_kg_m3=None if d is None else str(d)))
    issues = []
    for t in sorted(corrected):
        if t == reference:
            continue
        for name, polar in [("Cole-Cole", False), ("van Gurp-Palmen", True)]:
            status = compare_curves(corrected[reference], corrected[t], polar)
            if status != "overlap":
                issues.append(f"{units(t)} K {name} · {status}")
    require(not issues, " / ".join(issues), TTS,
            "Measure two separated common amplitudes against the reference in both diagrams. " + SEPARATE)
    correction = {"none": "No vertical correction. Temperature and density scaling omitted by declaration.",
                  "t": "Divide by T/Tr. Density changes omitted by assumption.",
                  "rho_t": "Divide by (rho T)/(rho_r Tr). Supplied densities treated as fixed."}
    record = dict(specimen=specimen, state=state, mode=mode, strain_fraction=str(strain), linear_limit=str(limit),
                  reference_K=str(reference), temperature_K=str(temperature), vertical_shift=vertical,
                  vertical_assumption=correction[vertical], glass_events=int(glass_events), first_order_bands_K=bands,
                  isotherms=sorted(inputs, key=lambda row: F(row["temperature_K"])),
                  overlap="Cole-Cole and van Gurp-Palmen intervals at two or more separated common amplitudes. "
                          "No tolerance beyond the input boxes.")
    if instrument:
        record["instrument"] = instrument
    return record, corrected, scales[temperatures.index(temperature)]/normalizer


master = dma["intersect_readings"]


def fit(curves, shifts, temperature, omega, times, target, scale, budget, *, unlisted_times=False):
    rows, bands = [], []
    for t, shift in shifts.items():
        sweep = curves[t]
        bands.append((shift*sweep[0][0], shift*sweep[-1][0]))
        rows.extend((shift*w, *box) for w, *box in sweep)
    rows = master(rows)
    if rows is None:
        return None
    # A direct Hz request has no separate point query. Establish the fit
    # before checking frequency coverage on every surviving master.
    q = None if omega is None else shifts[temperature]*omega
    if q is None or not any(lo <= q <= hi for lo, hi in bands):
        a, b = dma["constraints"](rows, times)
        if dma["project"](a, b, [(F(0),)*(len(times)+1)], budget) is None:
            return None
        if q is not None:
            raise Refused(f"Reduced frequency {q} rad/s is outside observed bands for a compatible shift",
                          BAND, "Choose a frequency measured on the query isotherm or extend the sweeps.")
        bounds = {}
    else:
        bounds = dma["solve"](rows, times, q, budget, target, vertical=scale)
        if bounds is None:
            return None
        bounds["reduced_omega_rad_s"] = str(q)
        if unlisted_times:
            bounds["arbitrary_times"] = dma["unlisted_bounds"](rows, [(q, q)], scale, bounds.get("target"))
    return dict(a_T=[str(a) for a in shifts.values()],
                reduced_bands_rad_s=[list(map(str, band)) for band in bands],
                master=[dict(omega_rad_s=str(w), storage_Pa=[str(a), str(b)], loss_Pa=[str(c), str(d)])
                        for w, a, b, c, d in rows], **bounds)


def analyze(raws, *, reference, vertical, glass_events, first_order, factors, tau=None, omega=None, at_hz=None,
            temperature=None, density=None, target=None, laws=None, predict=None, predict_density=None,
            predict_hold=None, pair_bounds=False, unlisted_times=False, peaks_hz=None,
            storage_grid=None, temperatures_c=None, frequencies_hz=None, grid_density=None,
            continuous=False, density_band=None, recovery=None, crossing_window=None,
            pivots=dma["PIVOTS"]):
    ref = kelvin(reference)
    t = ref if temperature is None else kelvin(temperature)
    record, curves, scale = prepare(raws, ref, t, vertical, density, glass_events, first_order)
    instrument = record.get("instrument")
    if instrument:
        require(omega is None and tau is None and predict is None,
                "Hz sweeps use --peaks-hz with --at-hz, --storage-grid or --predict-hold", dma["INVALID"],
                "Supply loss-peak frequencies at the reference temperature in Hz.")
    lab = w = study = None
    require((recovery is None) == (crossing_window is None)
            and (recovery is None or (storage_grid is not None and len(recovery) == 2)),
            "Use --recovery CSV FRACTION and --crossing-window EARLY_S LATE_S MAX_MM_S with --storage-grid")
    if continuous or any(x is not None for x in (storage_grid, temperatures_c, frequencies_hz, grid_density, density_band)):
        require(all(x is None for x in (omega, at_hz, temperature, target, predict, predict_hold, predict_density)),
                "Use --storage-grid separately from a single frequency, target or forecast")
        study = runpy.run_path(str(Path(__file__).with_name("storage_grid.py")))
        grid_request = study["prepare"](record, storage_grid, temperatures_c, frequencies_hz, grid_density, laws, dma,
                                         continuous=continuous, density_band=density_band)
        if recovery is not None:
            measured = study["measure_recovery"](record, recovery, crossing_window, dma)
    elif at_hz is not None:
        require(all(v is None for v in (omega, temperature, predict, predict_hold)) and
                (instrument is not None or target is None),
                "Use --at-hz alone for modulus ranges. Use --omega for a separate target or forecast." if not instrument
                else "Ask one question with --at-hz TEMP_C HZ or --predict-hold TEMP_K SECONDS FLOOR_PA.")
        lab = dma["lab_query"](at_hz)
    elif omega is not None:
        w = number(omega, "omega_rad_s", positive=True)
    else:
        require(predict_hold is not None and temperature is None and target is None,
                "Specify --omega, --at-hz or a separate --predict-hold request")
    times, limits = dma["frequency_grid"](instrument, tau, peaks_hz, target)
    require(times, "Specify --peaks-hz in Hz" if instrument else "Specify --tau in seconds")
    if laws is not None:
        require(len(laws) == 2, "Specify log10 tolerance and positive minimum WLF pole clearance in K")
        tolerance = number(laws[0], "maximum log10 error")
        gap = number(laws[1], "minimum WLF pole clearance in K", positive=True)
    require(predict is None or predict_hold is None, "Choose either --predict or --predict-hold per comparison")
    require(not pair_bounds or predict_hold is not None, "Use --pair-bounds with --predict-hold")
    require(not unlisted_times or predict_hold is None,
            "For a step hold use --pair-bounds. Use --unlisted-times for oscillatory moduli.")
    hold_floor = None
    if lab is not None:
        flag = "--at-hz"
        query_t = F(lab["temperature_K"])
        if query_t in curves:
            require(predict_density is None, "At a recorded temperature the sweep already determines the density")
        else:
            require(min(curves) < query_t < max(curves), "Temperature outside the recorded range", dma["OUTSIDE"],
                    "Measure a sweep at the requested temperature and frequency.")
            require(limits is None, "A joint target needs a recorded temperature", dma["OUTSIDE"],
                    "Measure a sweep at this temperature or omit --target to ask for conditional outer ranges.")
            require(laws is not None, "Use --laws for --at-hz between recorded temperatures")
            require((predict_density is not None) == (vertical == "rho_t"),
                    "Supply --predict-density for a new temperature with rho_t only.")
        rho = None if predict_density is None else number(predict_density, "prediction density", positive=True)
        request = query_t, None, rho
    elif predict is None and predict_hold is None:
        require(predict_density is None, "Use --predict-density only with --predict and --vertical rho_t")
    else:
        if predict_hold is None:
            require(laws is not None and len(predict) == 2, "Use --predict TEMP_K OMEGA_RAD_S with --laws")
        else:
            require(laws is not None and len(predict_hold) == 3,
                    "Use --predict-hold TEMP_K SECONDS FLOOR_PA with --laws")
        flag = "--predict" if predict_hold is None else "--predict-hold"
        require((predict_density is not None) == (vertical == "rho_t"),
                f"With {flag} supply --predict-density in kg/m³ for rho_t. Omit it for t or none.")
        rho = None if predict_density is None else number(predict_density, "prediction density", positive=True)
        if predict_hold is not None:
            seconds = number(predict_hold[1], "hold seconds", positive=True)
            hold_floor = number(predict_hold[2], "floor_Pa")
            request = kelvin(predict_hold[0]), 1/seconds, rho
        else:
            request = kelvin(predict[0]), number(predict[1], "prediction frequency", positive=True), rho
    trials = len(factors)**(len(curves)-1)
    require(1 <= trials <= MAX_TRIALS, f"Specify a grid with 1 to {MAX_TRIALS} shift combinations",
            dma["BUDGET"], "Reduce the number of candidate factors or isotherms in this comparison.")
    candidates = sorted(number(f, "a_T", positive=True) for f in factors)
    require(len(set(candidates)) == len(candidates), "Supply distinct candidate shift factors")
    budget = iter(range(pivots))
    temperatures = sorted(curves)
    choices = [[F(1)] if u == ref else candidates for u in temperatures]
    solutions = []
    for assignment in product(*choices):
        shifts = dict(zip(temperatures, assignment, strict=True))
        answer = fit(curves, shifts, t, w, times, limits, scale, budget, unlisted_times=unlisted_times)
        if answer is not None:
            solutions.append(answer)
    require(solutions, "No single nonnegative spectrum fits these sweeps on the declared grids", TTS,
            "Check the calibration, shifts and mode times. Other grids remain possible. " + SEPARATE)
    record.update(claim_class="Estimated", admitted=False, grants=[],
                  tau_s=list(map(str, times)), candidate_factors=list(map(str, candidates)),
                  tested=trials, alternatives=solutions,
                  scope="Finite time and shift grids. Simultaneous modulus boxes, fixed vertical corrections. "
                        "No prediction between temperatures, no tack, lifetime or validation.")
    if w is not None:
        record["omega_rad_s"] = str(w)
        for prop in ("storage", "loss"):
            field = prop+"_Pa"
            values = [F(s[prop][end][field]) for s in solutions for end in ("low", "high")]
            record[field] = [str(min(values)), str(max(values))]
    else:
        record.pop("temperature_K")
    if limits is not None and w is not None:
        record["target"] = dma["target_union"](solutions, limits)
    if unlisted_times and w is not None:
        record["arbitrary_times"] = dma["unlisted_union"](solutions, record.get("target"))
    if len(solutions) > 1:
        record["next_action"] = ("Several shifts still fit. Retain every alternative and measure additional "
                                 "storage and loss values on the same specimen.")
    models = None
    if laws is not None:
        models = runpy.run_path(str(Path(__file__).with_name("shift_laws.py")))
        record["law_check"] = dict(max_error_log10=str(tolerance), min_pole_gap_K=str(gap),
                                   window_K=[str(temperatures[0]), str(temperatures[-1])],
                                   scope="Positive coefficients, recorded shifts only. Examples are witnesses. "
                                         "All master alternatives and query bounds retained.")
        for alt in solutions:
            try:
                alt["laws"] = models["diagnose"](temperatures, list(map(F, alt["a_T"])), ref, tolerance, gap)
            except (ValueError, ArithmeticError) as exc:
                raise Refused("Could not reproduce the shift-law comparison.", "FCHEM-PROT-EXTRACT-UNDEFINED",
                              "Keep the sweeps. Check the discrete solutions without --laws.") from exc
    if study or lab is not None or predict is not None or predict_hold is not None:
        forecast = runpy.run_path(str(Path(__file__).with_name("dma_prediction.py")))
    if study:
        try:
            record["storage_grid"] = study["evaluate"](grid_request, record, models, dma, budget,
                                                       forecast, unlisted_times)
            if recovery is not None:
                study["pair"](record["storage_grid"], measured)
        except Refused:
            raise
        except (ValueError, ArithmeticError) as exc:
            raise Refused("Could not check every storage bound.", "FCHEM-PROT-EXTRACT-UNDEFINED",
                          "Recheck the readings and shift laws at each requested condition.") from exc
        record["scope"] = ("Conditional on the fitted shifts, declared vertical corrections and simultaneous boxes. "
                           "Between measured temperatures each retained law allows its full stated discrepancy.")
    elif lab is not None or predict is not None or predict_hold is not None:
        try:
            record["prediction"] = forecast["predict"](
                record, request, models, dma, budget, hold_floor=hold_floor, pair_bounds=pair_bounds, lab=lab,
                unlisted_times=unlisted_times, target=limits if instrument else None)
        except Refused:
            raise
        except (ValueError, ArithmeticError) as exc:
            raise Refused("Could not check the prediction bounds.", "FCHEM-PROT-EXTRACT-UNDEFINED",
                          f"Check the measured-temperature fit without {flag}.") from exc
        if w is None and record["prediction"]["claim_class"] == "Refused":
            # There was no independent --omega question. Do not label the
            # whole request Estimated just because the sweep fits survived.
            for key in ("claim_class", "code", "reason", "next_actions"):
                record[key] = record["prediction"][key]
        if lab is None or request[0] not in curves:
            record["scope"] = ("Finite time and shift grids. Only the separate prediction concerns an "
                               "unmeasured temperature. No tack, lifetime or validation.")
    if unlisted_times:
        record["scope"] += (" Only arbitrary_times allows unlisted nonnegative modes. "
                            "The shifts and law families still come from the grid fit.")
    return dma["EXPORT"]["publish"](record, instrument, dma["RAD_LO"], dma["RAD_HI"])


def show_laws(answer):
    check = answer["law_check"]
    print(f"Shift laws · maximum log10 error {units(check['max_error_log10'])} · minimum WLF pole clearance "
          f"{units(check['min_pole_gap_K'])} K")
    groups = [alt["laws"] for alt in answer["alternatives"]]
    for law, name in (("arrhenius", "Arrhenius"), ("wlf", "WLF"), ("constant", "Constant shift of one")):
        statuses = [g[law] if law == "constant" else g[law]["status"] for g in groups]
        print(f"  {name} · " + ", ".join(f"{statuses.count(s)} {s}" for s in sorted(set(statuses))))
    if len(groups) == 1:
        arr, wlf = groups[0]["arrhenius"], groups[0]["wlf"]
        print(f"  Arrhenius curvature · {arr['curvature'].replace('_', ' ')}")
        lo, hi = map(F, arr["minimum_log10_error"])
        print(f"  Minimum log10 error for one slope of either sign · {float((lo+hi)/2):.7g} (approx.)")
        if "example" in wlf:
            lo, hi = wlf["c2_outer_K"]
            end = "no finite upper bound" if hi is None else label(hi, False)+" K"
            print(f"  WLF C2 outer range · {label(lo, True)} K to {end}")
        elif wlf.get("code") == "FCHEM-PROT-WLF-POLE":
            print("  "+wlf["code"]+" · "+wlf["reason"])
    print("Use --json for each shift vector, log errors and example coefficients. No shift was discarded.")


def show_target(target):
    print(f"Storage ≤ {units(target['storage_max_Pa'])} Pa and loss ≥ {units(target['loss_min_Pa'])} Pa")
    print("Spectra meeting both limits ·", target["satisfying_spectra"])


def display(answer):
    count = len(answer["alternatives"])
    print(f"{answer['claim_class']} · {count} of {answer['tested']} candidate shifts fit on this relaxation grid")
    print(f"Specimen {answer['specimen']} · {answer['state']} · {answer['mode']}")
    print(f"Reference {units(answer['reference_K'])} K · {answer['vertical_assumption']}")
    print("Temperature (K)    Vertical b_T    Compatible horizontal a_T")
    for i, row in enumerate(answer["isotherms"]):
        factors = sorted({alt["a_T"][i] for alt in answer["alternatives"]}, key=F)
        print(f"{units(row['temperature_K']):17}  {row['b_T']:14}  {', '.join(map(units, factors))}")
    if count > 1:
        print("These lists are marginal. Use --json for the jointly compatible shifts.")
    cyclic = "peak_Hz" in answer
    grid = ", ".join(map(units, answer["peak_Hz" if cyclic else "tau_s"]))
    if "omega_rad_s" in answer:
        print(f"At {units(answer['temperature_K'])} K and {units(answer['omega_rad_s'])} rad/s "
              f"· reference times {grid} s")
        for prop in ("storage", "loss"):
            lo, hi = answer[prop+"_Pa"]
            print(f"  {prop} (Pa)   {label(lo, True)} to {label(hi, False)}")
    elif cyclic:
        print(f"Reference loss peaks {grid} Hz")
    else:
        print(f"Reference times {grid} s")
    if "target" in answer:
        show_target(answer["target"])
    if "arbitrary_times" in answer:
        dma["show_unlisted"](answer["arbitrary_times"])
    if "next_action" in answer:
        print(answer["next_action"])
    if "law_check" in answer:
        show_laws(answer)
    if "storage_grid" in answer:
        study = runpy.run_path(str(Path(__file__).with_name("storage_grid.py")))
        study["display"](answer["storage_grid"], dma)
    if "prediction" in answer:
        result = answer["prediction"]
        if "frequency_Hz" in result:
            dma["show_hertz"](result, answer["mode"])
        elif "seconds" in result:
            print(f"Step at {units(result['temperature_K'])} K for {units(result['seconds'])} s "
                  f"· relaxation floor {units(result['floor_Pa'])} Pa")
        else:
            print(f"Predicted reading at {units(result['temperature_K'])} K and {units(result['omega_rad_s'])} rad/s")
        if result["claim_class"] == "Refused":
            print(f"  Refused · {result['code']} · {result['reason']}")
            print(result["next_actions"][0])
        elif "frequency_Hz" in result:
            print(result["scope"])
        elif "seconds" in result:
            answers = {"all_meet": "All meet the floor through the hold", "all_below": "All below at the end",
                       "unresolved": "Unresolved"}
            if "single_reading" in result:
                lo, hi = result["single_reading"]["relaxation_Pa"]
                print(f"  Before combining frequencies (Pa)   {label(lo, True)} to {label(hi, False)}")
                print("  Applying paired storage and loss bounds. See --json for the supporting frequencies.")
            for key, name in (("arbitrary_times", "Unlisted modes allowed"), ("grid", "Declared times only")):
                entry = result[key]
                print(f"  {name} · {answers[entry['decision']]}")
                for field, title in (("relaxation_Pa", "Modulus"), ("step_stress_Pa", "Stress")):
                    lo, hi = entry[field]
                    print(f"    {title} (Pa)   {label(lo, True)} to {label(hi, False)}")
            print(result["scope"])
            print(result["next_action"])
        else:
            for prop in ("storage", "loss"):
                lo, hi = result[prop+"_Pa"]
                print(f"  {prop} (Pa)   {label(lo, True)} to {label(hi, False)}")
            print(result["scope"])
        if "target" in result:
            show_target(result["target"])
        if "arbitrary_times" in result and "seconds" not in result:
            dma["show_unlisted"](result["arbitrary_times"])
    print(answer["scope"])


def main():
    cli = dma["Arguments"](description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter,
                           allow_abbrev=False)
    once = dma["Once"]
    cli.add_argument("csv", nargs="+", help="one sweep per file, use - once for standard input")
    cli.add_argument("--reference", action=once, required=True, help="reference isotherm in K")
    cli.add_argument("--temperature", action=once, help="recorded isotherm in K to query, defaults to reference")
    cli.add_argument("--vertical", action=once, required=True, choices=("none", "t", "rho_t"),
                     help="divide both moduli by 1, T/Tr or (rho T)/(rho_r Tr)")
    cli.add_argument("--density", action=once, nargs="+", help="kg/m³ for each CSV in file order with rho_t")
    cli.add_argument("--glass-events", action=once, required=True, help="number of glass transitions")
    cli.add_argument("--first-order", action=once, nargs="+", required=True, help="bands in K as LO:HI, or none")
    cli.add_argument("--factors", action=once, nargs="+", required=True, help="allowed a_T on each other sweep")
    dma["add_frequency_options"](cli, required=False)
    cli.add_argument("--storage-grid", action=once, nargs=2, metavar=("MIN_PA", "MAX_PA"),
                     help="check storage at every named temperature and frequency")
    cli.add_argument("--recovery", action=once, nargs=2, metavar=("HEIGHTS_CSV", "FRACTION"),
                     help="also check this specimen at the reference temperature with --storage-grid")
    cli.add_argument("--crossing-window", action=once, nargs=3, metavar=("EARLY_S", "LATE_S", "MAX_MM_S"),
                     help="time limits and independent absolute speed bound for --recovery")
    cli.add_argument("--continuous", action="store_true",
                     help="with --storage-grid, include every temperature and frequency between the limits")
    cli.add_argument("--density-band", action=once, nargs=2, metavar=("MIN_RHO", "MAX_RHO"),
                     help="bounds in kg/m³ throughout the temperature range for --continuous with rho_t")
    cli.add_argument("--temperatures-c", action=once, nargs="+", metavar="DEG_C", help="grid temperatures in °C")
    cli.add_argument("--frequencies-hz", action=once, nargs="+", metavar="HZ", help="grid frequencies in Hz")
    cli.add_argument("--grid-density", action=once, nargs="+", metavar="RHO",
                     help="with rho_t, supply kg/m³ in the order of --temperatures-c")
    grid = cli.add_mutually_exclusive_group(required=True)
    grid.add_argument("--tau", action=once, nargs="+", help="reference relaxation times in s for rad/s sweeps")
    grid.add_argument("--peaks-hz", action=once, nargs="+", help="reference mode loss peaks in Hz for Hz sweeps")
    cli.add_argument("--target", action=once, nargs=2, metavar=("MAX_STORAGE", "MIN_LOSS"), help="joint limits in Pa")
    cli.add_argument("--laws", action=once, nargs=2, metavar=("MAX_LOG10_ERROR", "MIN_POLE_GAP_K"),
                     help="check Arrhenius and WLF shifts at a declared tolerance and positive pole clearance")
    cli.add_argument("--predict", action=once, nargs=2, metavar=("TEMP_K", "OMEGA_RAD_S"),
                     help="with --laws, bound a separate reading between recorded temperatures")
    cli.add_argument("--predict-hold", action=once, nargs=3, metavar=("TEMP_K", "SECONDS", "FLOOR_PA"),
                     help="with --laws, test a small step-strain hold at a new in-window temperature")
    cli.add_argument("--pair-bounds", action="store_true",
                     help="with --predict-hold, also bound unlisted modes with pairs of readings")
    cli.add_argument("--predict-density", action=once, help="density at the new temperature in kg/m³ for rho_t")
    cli.add_argument("--json", action="store_true", help="include every master curve and rational bounds")
    raws = []
    extra = {}
    try:
        opts = vars(cli.parse_args())
        files, as_json = opts.pop("csv"), opts.pop("json")
        require(3 <= len(files) <= MAX_SWEEPS and files.count("-") <= 1,
                f"Supply 3 to {MAX_SWEEPS} isotherms and use standard input at most once")
        if opts["recovery"] is not None:
            name, target = opts["recovery"]
            require(name != "-" or "-" not in files, "Only one input can come from stdin")
            heights = dma["read_sweep"](name)
            extra["recovery_sha256"] = sha256(heights).hexdigest() if len(heights) <= dma["LIMIT"] else None
            opts["recovery"] = heights, target
        raws = [dma["read_sweep"](file) for file in files]
        answer = analyze(raws, **opts)
    except (Refused, OSError) as exc:
        if isinstance(exc, OSError):
            exc = Refused(f"Could not read a sweep ({exc.strerror})")
        if "--json" in sys.argv:
            print(json.dumps(dict(claim_class="Refused", admitted=False, grants=[], code=exc.code,
                                  reason=str(exc), next_actions=[exc.action],
                                  input_sha256=[sha256(b).hexdigest() if len(b) <= dma["LIMIT"] else None
                                                for b in raws], **extra),
                             sort_keys=True))
        else:
            print(f"{exc.code} · {exc}\n{exc.action}", file=sys.stderr)
        return 2
    if as_json:
        print(json.dumps(answer, sort_keys=True))
    else:
        display(answer)
    return 2 if answer.get("prediction", {}).get("claim_class") == "Refused" else 0


if __name__ == "__main__":
    raise SystemExit(main())

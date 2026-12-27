"""Extract an isolated second-heating DSC half-step and compare it with one shear isotherm.

Add a matched probe withdrawal for a separate work comparison after exposure.
Python 3.11+. See SOFT_FEEL.md for assumptions and examples. All limits are
caller-supplied trials. No evidence admission or product decision.
"""
import argparse
import hashlib
import json
import re
import runpy
import sys
import tomllib
from fractions import Fraction as F
from pathlib import Path

HERE = Path(__file__).resolve().parent
STEP = runpy.run_path(str(HERE / "glass_step.py"))
DMA = runpy.run_path(str(HERE / "dma.py"))
Refused = DMA["Refused"]
INVALID = DMA["INVALID"]
UNDEFINED = "FCHEM-PROT-EXTRACT-UNDEFINED"
POOLED = "FCHEM-ID-POOLED-METHOD"
MISSING = "FCHEM-ID-MISSING-AXIS"
BUDGET = "FCHEM-WK-BUDGET"
GUIDE = "Check glass-step.toml and SOFT_FEEL.md for the required fields and units."
AGAIN = "Repeat the isolated second heating with tighter power bounds and two clear baselines."
MATCH = "Measure a shear strip with the same conditioning and identify the matching scan and strip."
PULL = ("Use a signed dry-strip.tack withdrawal at the same temperature and thickness on a fresh companion "
        "site. Match its exposure, checkpoint and acquisition in the [probe] table of the scan.")
CALIBRATE = ("Check the signed samples, force zero, force and travel gains and original area. "
             "Use ordered limits containing the indicated settings as in dry-strip-bounds.tack.")
SIGN = "Check the force sign and unloaded zero against a known pull, then repeat on a fresh site."
LIMIT = 64 * 1024
ROWS = 512
AXES = ("schema origin source specimen state method branch event baseline sign thermal_history mass_mg "
        "heating_rate_K_min cooling_rate_K_min start_K correction_K samples").split()
PAIR = "origin specimen state support matched_by temperature_C".split()
PROBE = ("origin specimen state matched_by exposure_protocol checkpoint probe_site trace_source site_history").split()


def check(condition, reason, code=INVALID, action=GUIDE):
    if not condition:
        raise Refused(reason, code, action)


def decimal(text, name, *, positive=False):
    check(isinstance(text, str) and re.fullmatch(r"-?[0-9]{1,13}(?:\.[0-9]{1,12})?", text),
          f"{name} needs a quoted decimal with up to 13 integer and 12 fractional digits")
    value = F(text)
    check(not positive or value > 0, f"{name} must be positive")
    return value


def pair(values, name):
    check(isinstance(values, list) and len(values) == 2, f"Give two ordered bounds for {name}")
    lo, hi = (decimal(v, name) for v in values)
    check(lo <= hi, f"Reversed bounds for {name}")
    return lo, hi


def fields(doc, keys, optional=()):
    check(isinstance(doc, dict), "Expected an input table")
    for key in keys:
        check(key in doc, f"Missing {key}", MISSING, f"Supply the recorded {key} in the input table.")
    check(set(doc) <= set(keys) | set(optional), "Unexpected fields in input table")
    for key in keys:
        if key in ("correction_K", "samples"):
            continue
        value = doc[key]
        check(isinstance(value, str) and 0 < len(value) <= 512 and value.isprintable() and value == value.strip(),
              f"{key} needs an explicit, single-line value")
    for key in ("specimen", "state"):
        check(re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9_.-]{0,79}", doc[key]), f"Invalid {key} identifier")
    check(doc["origin"] in ("synthetic", "instrument"), "Declare synthetic or instrument origin")


def parse(raw):
    check(0 < len(raw) <= LIMIT, "Expected a nonempty scan up to 64 KiB", BUDGET)
    try:
        doc = tomllib.loads(raw.decode("utf-8"))
    except (ValueError, RecursionError, OverflowError) as exc:
        raise Refused("Malformed UTF-8 or TOML scan", INVALID, GUIDE) from exc
    check(doc.get("mass_mg"), "Missing specimen mass", "FCHEM-PROT-MASS-MISSING",
          "Weigh the specimen in the DSC pan and report its mass in mg.")
    check(doc.get("baseline"), "Baseline not declared", "FCHEM-PROT-BASELINE-UNSTATED",
          "Choose two anchors before and two after the step for the linear baseline method.")
    fields(doc, AXES, ("dma", "probe"))
    check(doc["schema"] == "fchem.glass-step.v1", "Unknown scan schema")
    check(doc["method"] == "tg_dsc_midpoint" and doc["branch"] == "second-heating", "Wrong Tg key or branch",
          POOLED, "Use the midpoint of a heat-cool-heat second heating. Keep onset and DMA peaks separate.")
    check(doc["baseline"] == "linear-anchors", "Only the declared linear-anchor method is available", UNDEFINED,
          "Use a matching extractor for the stated baseline method.")
    check(doc["event"] != "two-glass-steps", "Two glass transitions", "FCHEM-PROT-TWO-TG",
          "Characterize the transitions separately and identify the phase of interest.")
    check(doc["event"] == "isolated-glass-step", "No isolated glass step declared", "FCHEM-PROT-OVERLAP",
          "Separate any other transitions or supply an independently established deconvolution.")
    check(doc["sign"] in ("endotherm-positive", "endotherm-negative"), "Declare the heat-flow sign convention")
    if "dma" in doc:
        fields(doc["dma"], PAIR)
        check(all(doc[key] == doc["dma"][key] for key in ("origin", "state")),
              "Different origins or states in the declared pair", POOLED, MATCH)
        t = decimal(doc["dma"]["temperature_C"], "temperature_C")
        check(32 <= t <= 37, "Select one isotherm between 32 and 37 °C", DMA["OUTSIDE"],
              "Measure the conditioned strip at the intended use temperature within 32–37 °C.")
    if "probe" in doc:
        plan = doc["probe"]
        fields(plan, PROBE)
        check("dma" in doc, "A probe needs a companion strip declaration", MISSING, MATCH)
        check(all(plan[k] == doc[k] for k in ("state", "origin")) and plan["site_history"] == "fresh",
              "Different origin or state, or previously tested probe site", POOLED, PULL)
        check(len({plan["specimen"], doc["specimen"], doc["dma"]["specimen"]}) == 3,
              "Name three distinct companion specimens", POOLED, PULL)
    return doc


def scan(doc):
    for key in ("mass_mg", "cooling_rate_K_min"):
        decimal(doc[key], key, positive=True)
    start = decimal(doc["start_K"], "start_K", positive=True)
    rate = decimal(doc["heating_rate_K_min"], "heating_rate_K_min", positive=True)
    correction = pair(doc["correction_K"], "correction_K")
    check(start + correction[0] > 0, "Nonpositive corrected temperature in K")
    rows = doc["samples"]
    check(isinstance(rows, list) and len(rows) >= 4, "Need at least four observations", UNDEFINED, AGAIN)
    check(len(rows) <= ROWS, f"At most {ROWS} observations per step", BUDGET)
    temperatures = []
    powers = []
    positive = doc["sign"] == "endotherm-positive"
    for i, row in enumerate(rows, 1):
        check(isinstance(row, list) and len(row) == 3, f"Sample {i} needs time and both power bounds")
        time = decimal(row[0], "elapsed_s")
        temp = start + rate * time / 60
        check((time == 0 if i == 1 else temp > temperatures[-1]),
              "Elapsed times must begin at zero and strictly increase")
        lo, hi = pair(row[1:], f"signed power in sample {i} (mW)")
        temperatures.append(temp)
        powers.append((lo, hi) if positive else (-hi, -lo))
    try:
        roots = STEP["half_step"](temperatures, powers)
    except STEP["Ambiguous"] as exc:
        raise Refused(str(exc), UNDEFINED, AGAIN) from exc
    witnesses = []
    bounds = []
    for (indicated, values), offset in zip(roots, correction, strict=True):
        signed = values if positive else [-v for v in values]
        witnesses.append(dict(indicated_K=str(indicated), correction_K=str(offset), power_mW=list(map(str, signed))))
        bounds.append(indicated + offset)
    return dict(rows=len(rows),
                axes={k: doc[k] for k in AXES if k != "samples"},
                anchors_one_based=[1, 2, len(rows)-1, len(rows)],
                indicated_K=[str(t) for t, _ in roots], midpoint_K=list(map(str, bounds)),
                witnesses=witnesses)


def shear(raw, match):
    settings, observations, instrument = DMA["observations"](raw, direct_hz=1)
    specimen, state, mode, t, strain, limit = settings
    check(instrument is not None and mode == "shear", "Need a shear export in Hz with strip dimensions",
          POOLED, MATCH)
    check((specimen, state, t) == (match["specimen"], match["state"], F(match["temperature_C"]) + F("273.15")),
          "Sweep and declared specimen, state or isotherm differ", POOLED, MATCH)
    rows = DMA["intersect_readings"](observations)
    check(rows is not None, "Disjoint repeated shear readings", UNDEFINED,
          "Recheck the repeated storage and loss readings with their uncertainty bounds.")
    direct = next((r for r in rows if r[0] == 1), None)
    if direct:
        storage, loss = direct[1:3], direct[3:]
        basis = "direct"
    else:
        report = DMA["analyze"](raw, None, at_hz=[match["temperature_C"], "1"], unlisted_times=True)
        fit = report["unlisted_fit"]
        check(fit["status"] == "feasible", fit.get("reason", "No common passive spectrum established"),
              UNDEFINED, "Measure storage and loss directly at 1 Hz on this strip.")
        outer = report["arbitrary_times"]
        storage, loss = outer["storage_Pa"], outer["loss_Pa"]
        basis = "passive-interpolation-outer"
    return dict(input_sha256=hashlib.sha256(raw).hexdigest(), rows=len(observations), axes=match,
                temperature_K=str(t), strain_fraction=str(strain), linear_limit=str(limit), mode=mode,
                dimensions_mm=instrument["dimensions_mm"], frequency_Hz="1", basis=basis,
                storage_MPa=[str(F(x) / 10**6) for x in storage], loss_MPa=[str(F(x) / 10**6) for x in loss])


def pull(raw, plan, reading, work_max, actions):
    """One independently acquired pull at the strip isotherm and film thickness."""
    check(0 < len(raw) <= LIMIT, "Expected a nonempty withdrawal up to 64 KiB", BUDGET, PULL)
    tack = runpy.run_path(str(HERE / "paired_tack.py"))
    trace = tack["PANEL"]
    try:
        sample = tack["read"](raw.decode("utf-8"), plan["trace_source"])
        origin = "synthetic-control" if plan["origin"] == "synthetic" else "declared-measurement"
        match = {k: plan[k] for k in ("specimen", "checkpoint", "exposure_protocol", "probe_site", "trace_source")}
        for k, value in dict(match, origin=origin).items():
            check(sample.identity[k] == value, f"Withdrawal and planned {k} differ", POOLED, PULL)
        measured = tack["individual"](sample)
    except Refused:
        raise
    except tack["Refused"] as exc:
        raise Refused(str(exc), exc.code, exc.fix) from exc
    except trace["TraceUnitError"] as exc:
        raise Refused(str(exc), UNDEFINED, exc.next_measurement) from exc
    except trace["ForceSignError"] as exc:
        raise Refused(str(exc), UNDEFINED, SIGN) from exc
    except KeyError as exc:
        raise Refused(f"Withdrawal is missing {exc.args[0]}", MISSING, PULL) from exc
    except ValueError as exc:
        raise Refused(f"Invalid withdrawal. {exc}", UNDEFINED, CALIBRATE) from exc
    method = sample.method
    check(method["temperature_k"] == F(reading["temperature_K"]),
          "Probe and shear temperatures differ", POOLED, PULL)
    check(method["film_thickness_m"] * 1000 == F(reading["dimensions_mm"]["thickness"]),
          "Probe film and shear strip thickness differ", POOLED, PULL)
    work, peak = measured["work_j_m2"], measured["max_stress_pa"]
    low, high = work["lo"], work["hi"]
    gain_only = all(lo == hi for key, (lo, hi) in sample.bounds.items() if key != "force_gain")
    result = dict(task="TASK-J-B-02-01", protocol="PROT-TACK-01", input_sha256=sample.identity["sha256"],
                  plan=plan, samples=sample.identity["samples"], origin=origin,
                  method={k: str(v) for k, v in method.items()}, setup=sample.setup,
                  work_J_m2=str(work["nominal"]), peak_Pa=str(peak["nominal"]),
                  work_range_J_m2=[str(low), str(high)], peak_range_Pa=[str(peak["lo"]), str(peak["hi"])],
                  positive_tension=peak["nominal"] > 0)
    if gain_only:
        result["scope"] = ("One withdrawal at one site and checkpoint. Straight segments, fixed area, zero baseline "
                           "and separation scale one. Only force gain varies. No skin or lifetime inference.")
    else:
        # Increasing the force zero clips tension from every segment. Both
        # extrema use the same settings for work and stress. Peak ignores travel.
        for i, end in enumerate(("minimum", "maximum")):
            result[end + "_settings"] = dict(baseline_offset_n=str(sample.bounds["baseline_offset_n"][1-i]),
                                             force_gain=str(sample.bounds["force_gain"][i]),
                                             separation_gain=str(sample.bounds["separation_gain"][i]),
                                             original_area_m2=str(sample.bounds["area_support_m2"][1-i]))
        result["scope"] = ("One withdrawal at one site and checkpoint. Straight segments. Positive tension is "
                           "reported at the indicated zero. Ranges allow all combinations of force zero, both "
                           "gains and original area. No skin or lifetime inference.")
    if peak["hi"] == 0:
        actions.append("No tensile sample recorded. " + SIGN)
    elif peak["lo"] == 0:
        actions.append("The force zero determines whether any tension remains. " + SIGN)
    if work_max is not None:
        limit = decimal(work_max, "maximum work")
        check(limit >= 0, "Maximum work must be nonnegative", INVALID, PULL)
        relation = "inside" if high <= limit else "outside" if low > limit else "unresolved"
        result["trial"] = dict(max_work_J_m2=str(limit), relation=relation)
        if relation == "unresolved" and gain_only:
            result["trial"]["last_gain_inside"] = str(limit / work["nominal"])
            actions.append("Calibrate the force gain more tightly around the value at the work limit.")
        elif relation == "unresolved":
            actions.append("Check the unloaded zero, force and travel gains and original contact area together "
                           "against the two limiting calibrations.")
    return result


def trial(values, requested, unit):
    a, b = map(F, values)
    lo, hi = pair(requested, unit)
    check(lo >= 0 and (unit != "K" or lo > 0), f"Invalid lower limit in {unit}")
    relation = "unresolved"
    if lo <= a and b <= hi:
        relation = "inside"
    elif b < lo or hi < a:
        relation = "outside"
    return dict(window=list(map(str, (lo, hi))), unit=unit, relation=relation)


def check_options(sweep, storage, margin, probe, work_max):
    check(work_max is None or probe is not None, "A work comparison requires --probe", MISSING, PULL)
    check(probe is None or sweep is not None, "A withdrawal needs the matched --sweep", MISSING, MATCH)
    check(sweep is not None or storage is None and margin is None, "Storage and margin need --sweep")


def evaluate(raw, sweep=None, window=None, storage=None, margin=None, *, probe=None, work_max=None):
    check_options(sweep, storage, margin, probe, work_max)
    doc = parse(raw)
    if probe is not None:
        check("probe" in doc, "No companion withdrawal declared", MISSING, PULL)
    dsc = scan(doc)
    dsc["input_sha256"] = hashlib.sha256(raw).hexdigest()
    actions = []
    output = dict(schema="fchem.soft-feel.v1", task="TASK-J-B-03-01", origin=doc["origin"], dsc=dsc,
                  claim_class="Estimated", admitted=False, grants=[], product_verdict="Indeterminate",
                  scope="Conditional on the declared isolated step, linear ramps and simultaneous reading bounds. "
                        "A single isotherm cannot establish performance over 32–37 °C. No tack or feel verdict.",
                  next_actions=actions)
    if window is not None:
        dsc["trial"] = trial(dsc["midpoint_K"], window, "K")
        if dsc["trial"]["relation"] == "unresolved":
            actions.append("Tighten the temperature correction and step readings near the DSC half-step.")
    if sweep is None:
        actions.append("Measure matched shear storage at 1 Hz at the intended use temperature within 32–37 °C.")
        return output
    check("dma" in doc, "No companion strip declared", MISSING, MATCH)
    reading = output["shear"] = shear(sweep, doc["dma"])
    if storage is not None:
        reading["trial"] = trial(reading["storage_MPa"], storage, "MPa")
        if reading["trial"]["relation"] == "unresolved":
            actions.append("Resolve storage and loss with a tighter direct reading at 1 Hz on this strip.")
        if window is not None:
            states = {dsc["trial"]["relation"], reading["trial"]["relation"]}
            output["both_trials"] = ("outside" if "outside" in states else
                                     "inside" if states == {"inside"} else "unresolved")
    if margin is not None:
        m = decimal(margin, "margin_K")
        check(m >= 0, "Temperature margin must be nonnegative")
        lower, upper = map(F, dsc["midpoint_K"])
        temp = F(reading["temperature_K"])
        relation = "above" if temp > upper + m else "not-above" if temp <= lower + m else "unresolved"
        output["temperature_check"] = dict(margin_K=str(m), relation=relation,
                                           condition="T_use > midpoint_K + margin_K",
                                           scope="A temperature prerequisite alone cannot establish a rubber plateau.")
        if relation == "unresolved":
            actions.append("Narrow the measured half-step around the use temperature minus the requested margin.")
    if probe is None:
        actions.append("For tack, measure probe work after the specified exposure on a matched coating.")
    else:
        output["probe"] = pull(probe, doc["probe"], reading, work_max, actions)
    return output


def summary(result):
    def bounds(pair, *limits):
        # Keep every decimal trial boundary on the display grid. Mark an
        # outward-rounded endpoint as open so it cannot imply equality.
        digits = max([4] + [len(DMA["unit_value"](x).partition(".")[2]) for x in limits])
        unit = 10**digits
        low, high = map(F, pair)
        a, b = (low*unit)//1, -((-high*unit)//1)

        def show(n):
            value = f"{abs(n)//unit}.{abs(n)%unit:0{digits}d}".rstrip("0").rstrip(".")
            return ("-" if n < 0 else "") + value

        if a == b:
            return show(a)
        left = "[" if a == low*unit else "("
        right = "]" if b == high*unit else ")"
        return f"{left}{show(a)}, {show(b)}{right}"

    def measured(part, key):
        return bounds(part[key], *part.get("trial", {}).get("window", ()))

    def relation(part):
        if "trial" not in part:
            return ""
        test = part["trial"]
        limits = "–".join(map(DMA["unit_value"], test["window"]))
        return f" · {test['relation']} trial window {limits} {test['unit']}"

    dsc = result["dsc"]
    lines = [f"Estimated · {result['origin']} · product Indeterminate",
             f"Second heating Tg midpoint {measured(dsc, 'midpoint_K')} K{relation(dsc)}"]
    if "shear" in result:
        s = result["shear"]
        lines.append(f"Shear G′ at 1 Hz, {s['axes']['temperature_C']} °C ({s['basis']}) "
                     f"{measured(s, 'storage_MPa')} MPa{relation(s)}")
    if "both_trials" in result:
        label = "Tg and G′ trials" if "probe" in result else "Joint trial window"
        lines.append(f"{label} · {result['both_trials']}")
    if "temperature_check" in result:
        margin = result["temperature_check"]
        lines.append(f"Temperature relative to Tg plus {DMA['unit_value'](margin['margin_K'])} K "
                     f"· {margin['relation']}. {margin['scope']}")
    if "probe" in result:
        p = result["probe"]
        plan = p["plan"]
        lines.append(f"Probe · {plan['specimen']} · {plan['checkpoint']} · {plan['probe_site']}")
        maximum = p.get("trial", {}).get("max_work_J_m2", "0")
        lines.append(f"  Work {bounds(p['work_range_J_m2'], maximum)} J/m² · "
                     f"peak stress {bounds(p['peak_range_Pa'])} Pa")
        if "trial" in p:
            test = p["trial"]
            lines.append(f"  Work ≤ {DMA['unit_value'](test['max_work_J_m2'])} J/m² · {test['relation']}")
            if "last_gain_inside" in test:
                lines.append(f"  Within the trial up to force gain {test['last_gain_inside']}, inclusive.")
        lines.append(p["scope"])
    return "\n".join(lines + [result["scope"]] + result["next_actions"])


def read(name, limit=LIMIT):
    if name == "-":
        return sys.stdin.buffer.read(limit + 1)
    path = Path(name)
    check(path.is_file(), "Expected a regular file or - for standard input")
    with path.open("rb") as source:
        return source.read(limit + 1)


def replay(raw, result):
    def unique(items):
        value = dict(items)
        check(len(value) == len(items), "Duplicate field in replay")
        return value

    check(len(raw) <= 4*LIMIT, "Replay exceeds 256 KiB", BUDGET)
    try:
        previous = json.loads(raw.decode("utf-8"), object_pairs_hook=unique)
        matches = json.dumps(previous, sort_keys=True, allow_nan=False) == json.dumps(result, sort_keys=True)
    except (ValueError, RecursionError) as exc:
        raise Refused("Invalid replay JSON", INVALID, GUIDE) from exc
    check(matches, "Report differs from the recomputed result", "FCHEM-GYM-REPLAY-DIFFERS",
          "Use the same scan, sweep and trial options with the original unedited JSON.")


class Parser(argparse.ArgumentParser):
    def error(self, message):
        raise Refused(message, INVALID, "Use --help for the scan, sweep and trial options.")


def main(argv):
    parser = Parser(description=__doc__, allow_abbrev=False)
    once = DMA["Once"]
    parser.add_argument("scan", help="second-heating TOML or - for stdin")
    parser.add_argument("--sweep", action=once, help="matched isothermal shear CSV in Hz and MPa or -")
    parser.add_argument("--window-k", nargs=2, action=once, metavar=("LOW", "HIGH"), help="trial Tg window in K")
    parser.add_argument("--storage-mpa", nargs=2, action=once, metavar=("LOW", "HIGH"), help="trial G′ in MPa")
    parser.add_argument("--margin-k", action=once, help="strict temperature margin above Tg in K")
    parser.add_argument("--probe", action=once, help="matched PROT-TACK-01 withdrawal with --sweep, or -")
    parser.add_argument("--work-max", action=once, metavar="J_PER_M2", help="trial maximum work with --probe")
    parser.add_argument("--replay", action=once, help="compare a saved JSON result with a fresh calculation")
    parser.add_argument("--json", action="store_true", help="include exact bounds, axes and power witnesses")
    try:
        args = parser.parse_args(argv)
        check((args.scan, args.sweep, args.probe, args.replay).count("-") <= 1, "Only one input can use stdin")
        check_options(args.sweep, args.storage_mpa, args.margin_k, args.probe, args.work_max)
        sweep = None if args.sweep is None else read(args.sweep)
        probe = None if args.probe is None else read(args.probe)
        result = evaluate(read(args.scan), sweep, args.window_k, args.storage_mpa, args.margin_k,
                          probe=probe, work_max=args.work_max)
        if args.replay is not None:
            replay(read(args.replay, 4*LIMIT), result)
            if not args.json:
                print("Replay matched.")
        print(json.dumps(result, sort_keys=True) if args.json else summary(result))
    except (Refused, OSError) as exc:
        if isinstance(exc, OSError):
            exc = Refused(f"Input read failed ({exc.strerror})", INVALID, GUIDE)
        if "--json" in argv:
            print(json.dumps(dict(claim_class="Refused", code=exc.code, reason=str(exc),
                                  next_actions=[exc.action], admitted=False, grants=[])))
        else:
            print(f"{exc.code} · {exc}\n{exc.action}", file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

"""How much permanent shear stiffness can coexist with all the storage and loss readings?

python3 -IB permanent.py synthetic-shear.csv --tau 0.1
Compare a network using --same-dry-reference PREMISE with either
  --recipe-for SPECIMEN RECIPE --network-args FILE  (fresh cure, see dry-network.args)
  --ledger FILE --query NAME                       (after a specified history)
Use --planes with a recipe, a --deformed-shear prestate and a labelled CSV to
check ordered small-strain sweeps on one film. See DMA.md.
"""
import argparse
from fractions import Fraction as F
from hashlib import sha256
import json
from pathlib import Path
import runpy
import sys

HERE = Path(__file__).resolve().parent
DMA = runpy.run_path(str(HERE / "dma.py"))
SPRING = runpy.run_path(str(HERE / "spring_bounds.py"))
DRY = runpy.run_path(str(HERE / "dry_reference.py"))
Refused, require = DMA["Refused"], DMA["require"]
MISMATCH = "FCHEM-ID-POOLED-METHOD"
REPEAT = "Check specimen identity, test mode, baseline and error bounds. Repeat the shear sweep."
SCOPE = ("Estimated under a passive generalized Maxwell model on one linear shear sweep. "
         "A possible fit neither demonstrates a plateau nor identifies network damage. "
         "No stiffness transfer to use, tack verdict, service life or admission.")


pair_cap, arbitrary_cap = SPRING["pair_cap"], SPRING["arbitrary_cap"]


def fit(point):
    return dict(equilibrium_Pa=str(point[0]), weights_Pa=list(map(str, point[1:])))


def intersection(left, right, interval):
    """A convex combination of the actual fits supplies any intermediate spring."""
    low, high = max(left[0], interval[0]), min(right[0], interval[1])
    if high < low:
        return None
    def at(x):
        t = (x - left[0])/(right[0] - left[0]) if right[0] != left[0] else F(0)
        return fit([a+(b-a)*t for a, b in zip(left, right, strict=True)])
    return dict(low=at(low), high=at(high))


def compare(extremes, limit, interval, *, requested=True):
    lo, hi = interval
    result = dict(permanent_shear_Pa=[str(lo), str(hi)])
    if limit["status"] == "inconsistent":
        return dict(**result, grid="inconsistent_sweep", arbitrary_times="inconsistent_sweep")
    general = SPRING["membership"](lo, hi, limit)
    if not requested:
        return dict(**result, grid="not_requested", arbitrary_times=general)
    if extremes is None:
        return dict(**result, grid="no_sweep_fit", arbitrary_times=general)
    overlap = intersection(*extremes, interval)
    if overlap is None:
        return dict(**result, grid="excluded", arbitrary_times=general)
    # The model intervals are numerical enclosures. Mere partial overlap
    # does not certify a fit at the unknown exact value in the enclosure.
    full = extremes[0][0] <= lo and hi <= extremes[1][0]
    status = "compatible" if full else "partial_overlap"
    if full:
        general = "compatible"
    elif SPRING["disjoint"](lo, lo, limit) or SPRING["disjoint"](hi, hi, limit):
        general = "partial_overlap"
    return dict(**result, grid=status, arbitrary_times=general, overlap=overlap)


def check_reference(*, ledger, query, recipe_for, network_args, premise, program, planes):
    """A complete reference request is knowable even before the first sweep byte."""
    fresh = "Use --recipe-for SPECIMEN RECIPE with --network-args FILE and --same-dry-reference PREMISE."
    history = "Use --ledger FILE with --query NAME and --same-dry-reference PREMISE."
    require(not planes or recipe_for is not None, "--planes requires --recipe-for", DMA["INVALID"], fresh)
    if recipe_for is not None:
        require(ledger is None and query is None, "Do not combine --recipe-for with --ledger or --query",
                DMA["INVALID"], fresh)
        require(network_args is not None and DRY["named"](premise) and DRY["named"](recipe_for[0]),
                "Match --recipe-for SPECIMEN FILE and give --network-args and --same-dry-reference", MISMATCH, fresh)
    else:
        require(network_args is None, "Supply --network-args only with --recipe-for", DMA["INVALID"], fresh)
        if ledger is not None:
            require(DRY["named"](query) and DRY["named"](premise),
                    "Specify --query and --same-dry-reference with --ledger", MISMATCH, history)
        else:
            require(query is None and premise is None and program is None,
                    "Use --query with --ledger. --same-dry-reference and --fchem need --recipe-for or --ledger",
                    DMA["INVALID"], fresh + " " + history)
    require(program is None or DRY["named"](program), "Specify a trusted executable with --fchem",
            DRY["BRIDGE"], "Pass the location of fchem or omit --fchem to use the default.")


def analyze(raw, tau=None, *, peaks_hz=None, ledger=None, query=None, recipe_for=None, network_args=None,
            premise=None, program=None, pivots=DMA["PIVOTS"], planes=False):
    check_reference(ledger=ledger, query=query, recipe_for=recipe_for, network_args=network_args,
                    premise=premise, program=program, planes=planes)
    if planes:
        module = runpy.run_path(str(HERE / "shear_planes.py"))
        return module["analyze"](DMA, analyze, raw, tau, peaks_hz, recipe_for, network_args, premise,
                                 "fchem" if program is None else program, pivots)
    settings, original, instrument = DMA["observations"](raw)
    specimen, state, mode, temperature, strain, linear = settings
    require(mode == "shear", "A permanent shear spring needs shear data", MISMATCH,
            "Supply a shear sweep. No Young-to-shear conversion is assumed.")
    rows = DMA["intersect_readings"](original)
    require(rows is not None, "Disjoint bounds at a repeated frequency", DMA["INVALID"], REPEAT)
    times, _ = DMA["frequency_grid"](instrument, tau, peaks_hz)
    reference = None
    binary = "fchem" if program is None else program
    if recipe_for is not None:
        recipe = runpy.run_path(str(HERE / "recipe_shear.py"))
        reference = recipe["read"](DMA, recipe_for, network_args, binary, premise, settings, rows,
                                   measured_hz=bool(instrument))
    elif ledger is not None:
        reference = DRY["read"](DMA, ledger, binary, query, premise, settings, rows, measured_hz=bool(instrument))
    limit = SPRING["assess"](rows, arbitrary_cap(rows))
    extremes = None
    if times:
        a, b = DMA["constraints"](rows, times)
        cost = (F(1),) + (F(0),)*len(times)
        points = DMA["project"](a, b, [cost], iter(range(pivots)))
        extremes = None if points is None else points[0]
    result = dict(claim_class="Estimated", admitted=False, grants=[], product_verdict="Indeterminate",
                  specimen=specimen, state=state, mode=mode, temperature_K=str(temperature),
                  strain_fraction=str(strain), linear_limit=str(linear), readings=len(original),
                  input_sha256=sha256(raw).hexdigest(), tau_s=list(map(str, times)),
                  arbitrary_times=limit, scope=SCOPE)
    result["next_action"] = REPEAT if limit["status"] == "inconsistent" else (
        "Measure longer shear relaxation and lower frequencies on this same dry state. "
        "Check reference volume, temperature and other permanent contributions.")
    if extremes is None:
        result["grid"] = dict(status="no_sweep_fit" if times else "not_requested")
    else:
        left, right = extremes
        require(limit["status"] != "inconsistent" and 0 <= left[0] <= right[0]
                and not any(SPRING["disjoint"](x, x, limit) for x in (left[0], right[0])),
                "The fitted spring contradicts a necessary moment inequality", "FCHEM-PROT-EXTRACT-UNDEFINED", REPEAT)
        result["grid"] = dict(status="feasible", low=fit(left), high=fit(right))
    if reference is not None:
        result["members"] = {k: compare(extremes, limit, v, requested=bool(times))
                             for k, v in reference.pop("members").items()}
        result["reference"] = reference
        if recipe_for is not None and limit["status"] != "inconsistent":
            volume = recipe["endpoints"](reference["conditions"]["reference_volume"]["quantity"])
            for key, member in result["members"].items():
                product = tuple(map(F, reference["strand_RT_Pa_m3"][key]))
                member["dry_volume_cm3"] = recipe["windows"](volume, product, extremes, limit)
            result["next_action"] = ("Measure the dry volume of this whole participating batch at the test temperature. "
                                     "Rerun with its uncertainty and check achieved conversion and other permanent terms.")
    return DMA["EXPORT"]["publish"](result, instrument, DMA["RAD_LO"], DMA["RAD_HI"])


def check(answer, path):
    def canonical(data):
        return json.dumps(data, sort_keys=True, allow_nan=False, separators=(",", ":"))

    try:
        if path == "-":
            payload = sys.stdin.buffer.read(1024*1024 + 1)
        else:
            require(Path(path).is_file(), "Use a regular file or - for --check")
            with Path(path).open("rb") as source:
                payload = source.read(1024*1024 + 1)
        if len(payload) <= 1024*1024:
            saved = json.loads(payload.decode("utf8"), object_pairs_hook=DMA["LP"]["unique"])
            if canonical(saved) == canonical(answer):
                return
    except (ValueError, RecursionError):
        pass
    raise Refused("The saved answer is invalid or differs from this calculation", "FCHEM-GYM-WITNESS-SCOPE",
                  "Use the original sweep, times, network inputs, state and premise with an unchanged JSON answer up to 1 MiB.")


def display(result):
    if "planes" in result:
        return runpy.run_path(str(HERE / "shear_planes.py"))["display"](DMA, result)
    temperature = DMA["unit_value"](result["temperature_K"])
    print(f"{result['specimen']} · {result['state']} · {temperature} K · shear · Estimated")
    grid, general = result["grid"], result["arbitrary_times"]
    label = DMA["label"]
    hz = "instrument" in result
    unit = "Hz" if hz else "rad/s"
    anchors = "anchors_Hz" if hz else "anchors_rad_s"
    pair = "pair_Hz" if hz else "pair_rad_s"
    if hz and result["peak_Hz"]:
        print("Mode loss peaks · " + ", ".join(map(DMA["unit_value"], result["peak_Hz"])) + " Hz")
    if grid["status"] == "feasible":
        low, high = label(grid["low"]["equilibrium_Pa"], True), label(grid["high"]["equilibrium_Pa"], False)
        print(f"Permanent spring on the stated grid · {low} to {high} Pa")
    elif grid["status"] == "no_sweep_fit":
        print("No fit on the stated time grid, even with a free spring.")
    if general["status"] == "inconsistent":
        band = ", ".join(general.get(pair) or general[anchors])
        print(f"Readings at {band} {unit} contradict passive relaxation at any times.")
        if "reason" in general:
            print(general["reason"])
    elif general["status"] == "exact_projection":
        lo, hi = general["lower_Pa"], general["upper_Pa"]
        if lo == hi:
            a, b = label(lo, True), label(hi, False)
            value = f"{a} Pa" if a == b else f"{a} to {b} Pa (rounded outward)"
            print(f"Any positive relaxation times · readings fix the spring at {value}.")
        else:
            reach = "through" if general["upper_included"] else "to strictly below"
            start = label(lo, True) if F(lo) else "0"
            print(f"Any positive relaxation times · spring from {start} {reach} {label(hi, False)} Pa "
                  "(limits rounded outward).")
    else:
        square = "peak_square_coefficients" if hz else "square_coefficients"
        source = general[anchors if square in general else pair]
        print(f"Any positive relaxation times · at most {label(general['upper_Pa'], False)} Pa "
              f"from {', '.join(source)} {unit}.")
    region = general.get("attainable", {})
    if "replacement_peak_Hz" in region:
        print(f"Zero permanent shear also fits. A mode peaking at {region['replacement_peak_Hz']} Hz "
              "can replace the spring in a fit to the central readings.")
    if "replacement_rate_per_s" in region:
        print(f"Zero permanent shear also fits. A {1/F(region['replacement_rate_per_s'])} s "
              "mode can replace the spring in a fit to the central readings.")
    if "zero_spring_move" in region:
        move = region["zero_spring_move"]
        direction = "above" if move["sign"] > 0 else "below"
        power = move["power_of_two_Pa"]
        step = str(F(2)**power) if abs(power) <= 32 else f"2^{power}"
        frequency = move["frequency_Hz" if hz else "omega_rad_s"]
        print(f"Zero permanent shear fits with {move['channel']} at {frequency} {unit} "
              f"{step} Pa {direction} its midpoint and all other readings at their midpoints.")
    if "recipe_input" in result.get("reference", {}):
        show_volumes = runpy.run_path(str(HERE / "recipe_shear.py"))["display_volumes"]
        ref = result["reference"]
        print(f"Fresh cure · {ref['batch_mass_g']} g batch · {ref['gel_regime']} · {ref['same_dry_reference']}")
    for member, row in result.get("members", {}).items():
        lo, hi = row["permanent_shear_Pa"]
        grid_status = row["grid"].replace("_", " ")
        general_status = row["arbitrary_times"].replace("_", " ")
        prefix = f"listed times {grid_status} · " if grid["status"] != "not_requested" else ""
        print(f"{member.capitalize()} {label(lo, True)} to {label(hi, False)} Pa · "
              f"{prefix}arbitrary times {general_status}")
        if "dry_volume_cm3" in row:
            show_volumes(row["dry_volume_cm3"])
    print(result["next_action"], result["scope"], sep="\n")


def main():
    cli = DMA["Arguments"](description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter,
                           allow_abbrev=False)
    once = DMA["Once"]
    cli.add_argument("csv", help="shear readings or - for stdin")
    cli.add_argument("--planes", action="store_true", help="labelled directions at one --deformed-shear prestate")
    grid = cli.add_mutually_exclusive_group()
    grid.add_argument("--tau", action=once, nargs="+", help="also fit this grid of relaxation times in seconds")
    grid.add_argument("--peaks-hz", action=once, nargs="+", help="mode loss peaks in Hz for a Hz export")
    cli.add_argument("--recipe-for", action=once, nargs=2, metavar=("SPECIMEN", "RECIPE"),
                     help="fresh network for a named specimen and its recipe TOML or - for stdin")
    cli.add_argument("--network-args", action=once, help="dry network options with --bound-pu --recipe -")
    cli.add_argument("--ledger", action=once, help="source ledger to evaluate with fchem or - for stdin")
    cli.add_argument("--query", action=once, help="name of one plateau query in the ledger")
    cli.add_argument("--same-dry-reference", action=once, help="basis for matching this sweep to that dry network")
    cli.add_argument("--fchem", action=once, help="trusted local fchem program for a network (default fchem)")
    cli.add_argument("--check", action=once, help="recompute and compare a saved JSON answer or - for stdin")
    cli.add_argument("--json", action="store_true")
    try:
        args = cli.parse_args()
        recipe_path = args.recipe_for[1] if args.recipe_for else None
        require((args.csv, args.ledger, args.check, recipe_path, args.network_args).count("-") <= 1,
                "Read only one input from stdin")
        reference = dict(ledger=args.ledger, query=args.query, recipe_for=args.recipe_for, network_args=args.network_args,
                         premise=args.same_dry_reference, program=args.fchem, planes=args.planes)
        check_reference(**reference)
        answer = analyze(DMA["read_sweep"](args.csv), args.tau, peaks_hz=args.peaks_hz, **reference)
        if args.check is not None:
            check(answer, args.check)
    except (OSError, Refused) as exc:
        if isinstance(exc, OSError):
            exc = Refused(f"Cannot read an input ({exc.strerror})")
        if "--json" in sys.argv:
            print(json.dumps(dict(claim_class="Refused", admitted=False, grants=[], code=exc.code,
                                  reason=str(exc), next_actions=[exc.action]), sort_keys=True))
        else:
            print(f"{exc.code} · {exc}\n{exc.action}", file=sys.stderr)
        return 2
    if args.json:
        print(json.dumps(answer, sort_keys=True, allow_nan=False))
    else:
        display(answer)
    return 0


if __name__ == "__main__":
    sys.exit(main())

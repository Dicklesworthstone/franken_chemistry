"""How much of the exposure change could have gone away during the dry hold?

Read direct shear sweeps for two strips at three visits in one FW-82 CSV.
Look for one fraction back toward baseline in storage and loss at every
recorded frequency. Subtract the matched dry arm before fitting a fraction.
See DRY_SHEAR.md. No mechanism, product verdict or service-life inference.
"""
import argparse
import csv
import hashlib
import io
import json
import runpy
import sys
from fractions import Fraction as F
from pathlib import Path
from typing import NamedTuple

HERE = Path(__file__).resolve().parent
DMA = runpy.run_path(str(HERE / "dma.py"))
TACK = runpy.run_path(str(HERE / "paired_tack.py"))
HEADER = DMA["EXPORT"]["HEADER"]
Refused = DMA["Refused"]
POOLED = "FCHEM-ID-POOLED-METHOD"
MISSING = "FCHEM-ID-MISSING-AXIS"
INVALID = "FCHEM-IO-SCHEMA-INVALID"
UNDEFINED = "FCHEM-PROT-EXTRACT-UNDEFINED"
GUIDE = "Use the instrument header and six shear sweeps in DRY_SHEAR.md. State both histories and the dry hold."
MATCH = ("Measure both strips at all three visits with matching geometry, strain, temperature and frequencies. "
         "Record the simultaneous uncertainty bounds for storage and loss.")
FILMS = ("Supply four withdrawals on matched supported films at the second and third visits. "
         "Check the origins, sites, temperature, thickness, pairing and common calibration.")
ZERO, ONE = F(0), F(1)


def check(condition, reason, code=INVALID, action=GUIDE):
    if not condition:
        raise Refused(reason, code, action)


def subtract(x, y):
    return x[0] - y[1], x[1] - y[0]


class Line(NamedTuple):
    """The mismatch on one side of a retest interval is at most the allowed slack."""
    slope: F
    intercept: F
    frequency_Hz: F
    channel: str
    side: str


def constraints(row):
    # d = (1-r)w + rb. The lower edge of the mixture must be <= d.high
    # and its upper edge >= d.low. Valid even for tiny or zero w-b.
    b, w, d = row["contrast_MPa"]
    key = row["frequency_Hz"], row["channel"]
    return (Line(b[0] - w[0], w[0] - d[1], *key, "above_retest"),
            Line(w[1] - b[1], d[0] - w[1], *key, "below_retest"))


def fractions(lines, slack=ZERO):
    lo, hi = ZERO, ONE
    for line in lines:
        if line.slope > 0:
            hi = min(hi, (slack - line.intercept) / line.slope)
        elif line.slope < 0:
            lo = max(lo, (slack - line.intercept) / line.slope)
        elif line.intercept > slack:
            return None
    return (lo, hi) if lo <= hi else None


def required_slack(lines):
    """Exact lower bound from an endpoint or a convex combination with zero slope.

    Every ascending line gives an upper bound on r and every descending
    line a lower bound. They are jointly feasible iff each bound meets
    [0,1] and no lower bound exceeds any upper bound.
    """
    best, terms = ZERO, []
    for line in lines:
        minimum = line.intercept + min(ZERO, line.slope)
        if minimum > best:
            best, terms = minimum, [(ONE, line)]
    rising = [line for line in lines if line.slope > 0]
    falling = [line for line in lines if line.slope < 0]
    for up in rising:
        for down in falling:
            weight = -down.slope / (up.slope - down.slope)
            minimum = weight * up.intercept + (1 - weight) * down.intercept
            if minimum > best:
                best, terms = minimum, [(weight, up), (1 - weight, down)]
    return best, [dict(weight=weight, **line._asdict()) for weight, line in terms]


def readings(row, r, slack):
    """Construct six actual readings, including for a closest incompatible retest."""
    b, w, d = row["contrast_MPa"]

    def blend(x, y, t):
        return x + (y - x) * t

    low, high = (blend(w[i], b[i], r) for i in (0, 1))
    target = max(low, d[0] - slack)
    check(target <= min(high, d[1] + slack), "Could not reconstruct the retest contrast", UNDEFINED, MATCH)
    # Interpolate the two lower corners toward the two upper corners
    # together. This fills the interval without dividing by the wet change.
    t = ZERO if low == high else (target - low) / (high - low)
    contrasts = (blend(*b, t), blend(*w, t), min(d[1], max(d[0], target)))
    exposed, dry = [], []
    for e, c, x in zip(row["exposed_MPa"], row["dry_MPa"], contrasts, strict=True):
        y = max(c[0], e[0] - x)
        check(c[0] <= y <= c[1] and e[0] <= y + x <= e[1],
              "Could not reconstruct the two strip readings", UNDEFINED, MATCH)
        exposed.append(y + x)
        dry.append(y)
    return dict(frequency_Hz=row["frequency_Hz"], channel=row["channel"],
                exposed_MPa=exposed, dry_MPa=dry, target_contrast_MPa=target,
                retest_gap_MPa=target - contrasts[2])


def solve(rows):
    lines = [line for row in rows for line in constraints(row)]
    allowed = fractions(lines)
    slack, proof = (ZERO, []) if allowed is not None else required_slack(lines)
    best = fractions(lines, slack)
    check(best is not None and (slack == 0) == (allowed is not None),
          "No consistent retest discrepancy bound", UNDEFINED, MATCH)
    examples = [dict(fraction=r, readings=[readings(row, r, slack) for row in rows]) for r in sorted(set(best))]
    no_change = all(max(x[0] for x in row["contrast_MPa"]) <= min(x[1] for x in row["contrast_MPa"])
                    for row in rows)
    return dict(common_fraction=allowed, unchanged_contrast_possible=no_change,
                minimum_retest_gap_MPa=slack, minimizing_fraction=best,
                lower_bound=proof, witnesses=examples)


def comparison(hz, channel, exposed, dry):
    contrasts = [subtract(e, c) for e, c in zip(exposed, dry, strict=True)]
    b, w, d = contrasts
    row = dict(frequency_Hz=hz, channel=channel, exposed_MPa=exposed, dry_MPa=dry,
               contrast_MPa=contrasts, exposure_change_MPa=subtract(w, b),
               retest_change_MPa=subtract(d, w), residual_MPa=subtract(d, b))
    row["fraction"] = fractions(constraints(row))
    return row


def sweeps(raw, arms, visits):
    """Group the single instrument export without discarding undeclared rows."""
    check(0 < len(raw) <= DMA["LIMIT"], "Use a nonempty panel of at most 64 KiB")
    check(len(arms) == len(set(arms)) == 2 and len(visits) == len(set(visits)) == 3,
          "Name two distinct strips and three distinct visits", MISSING, MATCH)
    groups = {(arm, visit): [] for arm in arms for visit in visits}
    try:
        records = csv.reader(io.StringIO(raw.decode("utf-8"), newline=""), strict=True)
        check(next(records, None) == HEADER, "Need the instrument CSV header in °C, Hz, percent, MPa and mm")
        for i, row in enumerate(records, 2):
            check(len(row) == len(HEADER), f"Wrong number of fields on row {i}")
            key = tuple(row[:2])
            check(key in groups, f"Undeclared strip or visit on row {i}", POOLED, MATCH)
            groups[key].append(row)
            check(len(groups[key]) <= DMA["MAX_ROWS"], "At most 32 readings per strip and visit")
    except (UnicodeError, csv.Error) as exc:
        raise Refused("Malformed UTF-8 or CSV", INVALID, GUIDE) from exc

    result, counts = {}, []
    method = grid = None
    for (arm, visit), rows in groups.items():
        tag = f"{arm} at {visit}"
        check(rows, f"Missing sweep for {tag}", MISSING, MATCH)
        buf = io.StringIO(newline="")
        csv.writer(buf).writerows([HEADER, *rows])
        try:
            # Require direct observations even if there is only one frequency.
            hz = DMA["number"](rows[0][6], "frequency_Hz", positive=True)
            info, data, profile = DMA["observations"](buf.getvalue().encode(), direct_hz=hz)
        except Refused as exc:
            raise Refused(f"{tag}: {exc}", exc.code, exc.action) from exc
        _, _, mode, temperature, strain, limit = info
        check(mode == "shear", f"Need a shear sweep for {tag}", POOLED, MATCH)
        axes = dict(mode=mode, temperature_K=temperature, strain_fraction=strain,
                    linear_limit=limit, dimensions_mm=profile["dimensions_mm"])
        if method is None:
            method = axes
        check(method == axes, f"Changed test conditions for {tag}", POOLED, MATCH)
        merged = DMA["intersect_readings"](data)
        check(merged is not None, f"Disjoint repeated readings for {tag}", UNDEFINED, MATCH)
        by_hz = {w: tuple(x / 10**6 for x in values) for w, *values in merged}
        if grid is None:
            grid = sorted(by_hz)
        check(sorted(by_hz) == grid, f"Measured frequencies differ for {tag}", MISSING, MATCH)
        result[arm, visit] = by_hz
        counts.append(dict(specimen=arm, state=visit, readings=len(rows)))
    return result, grid, method, counts


def analyze(raw, exposed, control, visits, origin, support, drying_plan):
    check(origin in ("synthetic", "instrument"), "Declare the panel origin as synthetic or instrument")
    label = TACK["PANEL"]["label"]
    support, plan = label(support), label(drying_plan)
    data, grid, axes, counts = sweeps(raw, (exposed, control), visits)
    rows = []
    for hz in grid:
        for i, channel in ((0, "storage"), (2, "loss")):
            arms = [[data[key, visit][hz][i:i+2] for visit in visits] for key in (exposed, control)]
            rows.append(comparison(hz, channel, *arms))
    result = solve(rows)
    next_step = "Repeat on independent matched strips. Check retained water separately by mass tracking."
    if result["unchanged_contrast_possible"]:
        next_step = "The entire contrast can stay fixed. Resolve a wet change before quoting a recovery fraction."
    elif result["common_fraction"] is None:
        next_step = "Repeat the limiting readings with their dry controls. Check the uncertainty bounds and histories."
    return dict(schema="fchem.dry-shear.v1", claim_class="NoClaim", product_verdict="Indeterminate",
                admitted=False, grants=[], source_documents_verified=False,
                origin=origin, input_sha256=hashlib.sha256(raw).hexdigest(),
                exposed=exposed, dry_control=control, visits=visits, support=support, drying_plan=plan,
                method=axes, counts=counts, rows=rows, **result, next_measurement=next_step,
                limitations=[
                    "Exposed minus dry at each visit. Direct observations only. No interpolation.",
                    "The histories and simultaneous rectangular bounds are caller declarations.",
                    "A common fraction is a consistency check. Its range is not a confidence interval.",
                    "The minimum retest gap measures disagreement, never an adjustment to recorded data.",
                    "No chemical cause, reversibility, perceived tack, population or service-life inference."])


def with_pulls(result, files, film_ids, matched_by, calibration):
    """Keep the four recorded withdrawals separate from the shear calculation."""
    basis = TACK["PANEL"]["label"](matched_by)
    check(len({result["exposed"], result["dry_control"], *film_ids}) == 4,
          "Use two separate strips and two distinct supported films", POOLED, FILMS)
    pulls = TACK["dry_contrast"](*files, calibration, result["drying_plan"])
    origin = {"synthetic": "synthetic-control", "instrument": "declared-measurement"}[result["origin"]]
    for arm, film in zip(("exposed", "dry_control"), film_ids, strict=True):
        pair = pulls[arm]
        check(pair["reference"]["origin"] == origin and pair["reference"]["specimen"] == film,
              f"Different origin or film for {arm}", POOLED, FILMS)
        checkpoints = pair["reference"]["checkpoint"], pair["second"]["checkpoint"]
        check(checkpoints == tuple(result["visits"][1:]), "Pull visits do not match the last two sweeps",
              POOLED, FILMS)
    method = result["method"]
    check(pulls["method"]["temperature_k"] == method["temperature_K"],
          "Pull and shear temperatures differ", POOLED, FILMS)
    check(pulls["method"]["film_thickness_m"] * 1000 == F(method["dimensions_mm"]["thickness"]),
          "Pull and shear thicknesses differ", POOLED, FILMS)
    return dict(result, matched_by=basis, withdrawals=pulls)


def span(bounds):
    if bounds is None:
        return "none"
    a, b = bounds
    return str(a) if a == b else f"[{a}, {b}]"


def display(result):
    print(f"Shear · {result['origin']} · exposed {result['exposed']} minus dry control {result['dry_control']}")
    print("Visits  " + " → ".join(result["visits"]))
    method = result["method"]
    temp = TACK["shown"](method["temperature_K"] - F("273.15"))
    strain = TACK["shown"](100 * method["strain_fraction"])
    print(f"Test  {temp} °C, strain {strain}%, {result['support']}")
    print("Drying plan  " + result["drying_plan"])
    print("\nChanges in MPa relative to the first visit after subtracting the dry control")
    for row in result["rows"]:
        print(f"  {row['frequency_Hz']} Hz {row['channel']:<7}   exposure {span(row['exposure_change_MPa'])}"
              f"   residual {span(row['residual_MPa'])}   fraction {span(row['fraction'])}")
    print("\nCommon fraction back toward baseline  " + span(result["common_fraction"]))
    if result["common_fraction"] is None:
        print(f"Smallest uniform retest gap  {result['minimum_retest_gap_MPa']} MPa "
              f"at fraction {span(result['minimizing_fraction'])}")
        for term in result["lower_bound"]:
            side = "above" if term["side"] == "above_retest" else "below"
            print(f"  {term['frequency_Hz']} Hz {term['channel']} would be {side} the retest interval.")
    if result["unchanged_contrast_possible"]:
        print("A fixed contrast fits all visits. The strips need not differ in their response.")
    if "withdrawals" in result:
        print("\nSeparate pull-off measurements  " + result["matched_by"])
        TACK["display_dry"](result["withdrawals"])
        print("The force curves do not enter the shear fit.")
    print("\n" + "\n".join(result["limitations"]))
    print(result["next_measurement"])
    print("Product verdict  Indeterminate")


def inputs(args):
    """Resolve roles and file errors before opening a measurement pipe."""
    paths = [args.panel]
    label = TACK["PANEL"]["label"]
    label(args.support)
    label(args.drying_plan)
    check(args.exposed != args.dry_control and len(set(args.visits)) == 3,
          "Name two distinct strips and three different visits", MISSING, MATCH)
    extra = (args.exposed_pulls, args.dry_pulls, args.matched_by, args.shared_calibration)
    if any(x is not None for x in extra):
        check(all(extra), "Use both pull pairs with --matched-by and --shared-calibration", MISSING, FILMS)
        label(args.matched_by)
        label(args.shared_calibration)
        check(len({args.exposed, args.dry_control, args.exposed_pulls[0], args.dry_pulls[0]}) == 4,
              "The strips and supported films must have distinct names", POOLED, FILMS)
        paths += args.exposed_pulls[1:] + args.dry_pulls[1:]
    check(len(paths) == len(set(paths)), "Use a distinct file for each acquisition and at most one -")
    for path in paths:
        check(path == "-" or Path(path).is_file(), f"Need a regular file or - for {path}")
    if args.panel == "-":
        raw = sys.stdin.buffer.read(DMA["LIMIT"] + 1)
    else:
        with open(args.panel, "rb") as fp:
            raw = fp.read(DMA["LIMIT"] + 1)
    result = analyze(raw, args.exposed, args.dry_control, args.visits,
                     args.origin, args.support, args.drying_plan)
    if args.exposed_pulls:
        files = TACK["PANEL"]["read_files"](paths[1:])
        films = args.exposed_pulls[0], args.dry_pulls[0]
        return with_pulls(result, files, films, args.matched_by, args.shared_calibration)
    return result


def main(argv):
    parser = TACK["PANEL"]["Parser"](description=__doc__, allow_abbrev=False,
                                     formatter_class=argparse.RawDescriptionHelpFormatter)
    once = DMA["Once"]
    parser.add_argument("panel", help="one instrument CSV in Hz and MPa, or -")
    parser.add_argument("--exposed", required=True, action=once, help="exposed shear specimen")
    parser.add_argument("--dry-control", required=True, action=once, help="dry-only shear specimen")
    parser.add_argument("--visits", required=True, action=once, nargs=3, metavar=("BASE", "EXPOSURE", "RETEST"),
                        help="three state labels in order, the same on both arms")
    parser.add_argument("--origin", required=True, action=once, choices=("synthetic", "instrument"))
    parser.add_argument("--support", required=True, action=once, help="common specimen support for shear")
    parser.add_argument("--drying-plan", required=True, action=once, help="both histories and shared dry hold")
    for arm in ("exposed", "dry"):
        parser.add_argument(f"--{arm}-pulls", action=once, nargs=3, metavar=("FILM", "BEFORE", "AFTER"),
                            help=f"matched {arm} film name and two .tack files at the last two visits")
    parser.add_argument("--matched-by", action=once, help="basis for pairing supported films to strips")
    parser.add_argument("--shared-calibration", action=once, help="basis for the one calibration over four pulls")
    parser.add_argument("--json", action="store_true")
    try:
        args = parser.parse_args(argv)
        result = inputs(args)
    except (ValueError, KeyError, OSError) as exc:
        code, reason, action = INVALID, str(exc), GUIDE
        if isinstance(exc, Refused):
            code, action = exc.code, exc.action
        elif isinstance(exc, TACK["Refused"]):
            code, action = exc.code, exc.fix
        elif isinstance(exc, TACK["PANEL"]["TraceUnitError"]):
            code, action = UNDEFINED, exc.next_measurement
        elif isinstance(exc, TACK["PANEL"]["ForceSignError"]):
            code, action = UNDEFINED, "Check positive tension against a known pull."
        elif isinstance(exc, KeyError):
            code, reason, action = MISSING, f"Missing withdrawal field {exc}", FILMS
        if "--json" in argv:
            print(json.dumps(dict(claim_class="Refused", code=code, reason=reason, next_actions=[action],
                                  admitted=False, grants=[], product_verdict="Indeterminate")))
        else:
            print(f"{code} · {reason}\n{action}", file=sys.stderr)
        return 2
    if args.json:
        print(json.dumps(result, default=str, allow_nan=False))
    else:
        display(result)
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))

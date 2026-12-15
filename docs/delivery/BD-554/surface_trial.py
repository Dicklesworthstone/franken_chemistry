"""Two-feed equilibrium study. Re-rank archived forecasts or score a separate, preassigned panel."""
import argparse
from collections import defaultdict
from fractions import Fraction as Q
from hashlib import sha256
import json
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
BOOK = HERE.parents[1] / "lab-notebook"
COMPONENTS = ("IPA", "PG", "water")
MODELS = ("ideal", "unifac", "mole", "volume", "fourth")
SURROGATES = ("linear", "pchip", "corrected")
TARGET = Q("298.15")


def check(ok, message):
    if not ok:
        raise ValueError(message)


def report(**fields):
    return dict(colour="Estimated", admitted=False, grants=[], independent_custody_verified=False, **fields)


def unique(pairs):
    result = dict(pairs)
    check(len(pairs) == len(result), "duplicate JSON key")
    return result


def decimal(token):
    # Compare the reported decimals exactly. Bound exponents before constructing the fraction.
    significand, sep, exponent = token.lower().partition("e")
    check(len(significand) <= 40 and (not sep or abs(int(exponent)) <= 50), "unbounded decimal")
    return Q(token)


def decode(raw):
    result = json.loads(raw, parse_float=decimal, parse_constant=decimal, object_pairs_hook=unique)
    check(type(result) is dict, "expected JSON object")
    return result


def load(path):
    with Path(path).open("rb") as f:
        raw = f.read(1_048_577)
    check(len(raw) <= 1_048_576, "input exceeds one MiB")
    return raw


def digest(data):
    return sha256(data).hexdigest()


def encode(value):
    return json.dumps(value, default=float, allow_nan=False, sort_keys=True, separators=(",", ":"))


def archive(name):
    path = "surface/" + name
    checks = [s for s in (BOOK/"SHA256SUMS").read_text().splitlines() if s.endswith("  " + path)]
    raw = load(BOOK/path)
    check(checks == [digest(raw) + "  " + path], "check notebook digest for " + path)
    return raw


def screen(values):
    """Uniform extra half-width per grid point that still fits the design limits.

    A negative margin is a violation at zero added error. These are sensitivities,
    not error estimates. Independent signs can widen a spread by twice the radius.
    """
    tension, density = zip(*values, strict=True)
    t, d = (min(tension), max(tension)), (min(density), max(density))
    dt = min(t[0]-28, 32-t[1], (2-(t[1]-t[0]))/2)
    dr = (10-(d[1]-d[0]))/2
    return dict(tension_mN_m=t, density_kg_m3=d, slack_mN_m=dt, slack_kg_m3=dr,
                nominal_within_limits=dt >= 0 and dr >= 0)


def design():
    raw = archive("design.json")
    path = decode(raw)["line"]
    check(len(path) == 41, "missing revised feed ratio")
    for i, row in enumerate(path):
        f = Q(i, 40)
        check(abs(row["f"] - f) < Q("1e-12"), "changed mass fraction grid")
        # Rebuild all compositions from the printed stock masses. Keep full precision at quarters.
        mass = [a + f*(b-a) for a, b in zip((207, 500, 293), (173, 811, 16), strict=True)]
        check(all(abs(x - m/1000) < Q("1e-12") for x, m in zip(row["wt"], mass, strict=True)),
              "revised feed composition differs from stocks")
        row["grams"] = dict(zip(COMPONENTS, (m/10 for m in mass), strict=True))
    return path, digest(raw)


def extrema(path):
    """Find the grid nodes that set the outer limits, including tied nodes."""
    points = defaultdict(list)
    for j, unit in enumerate(("tension_mN_m", "density_kg_m3")):
        grid = [r[m][j] for r in path for m in SURROGATES]
        for i, row in enumerate(path):
            for m in SURROGATES:
                y = row[m][j]
                if y == min(grid) or y == max(grid):
                    points[i].append(dict(metric=unit, method=m, value=y,
                                          side="minimum" if y == min(grid) else "maximum"))
    return {i: dict(fraction_B=Q(i, 40), grams=path[i]["grams"], reasons=points[i])
            for i in points if i % 10}


def compare():
    # Rank before opening the score table. Keep repeated selections and losing models.
    prediction = decode(archive("forecast.json"))
    segments = prediction["segments"]
    rows = {r["id"]: r for r in prediction["surface"] if r["group"] == "IPA/PG/water"}
    check(len(segments) == len({tuple(s["ids"]) for s in segments}) == 161 and len(rows) == 55,
          "incomplete archived design search")
    selected = {}
    for model in MODELS:
        def rank(s):
            values = [rows[key][model] for key in s["ids"]]
            return (max(abs(v-30) for v in values), max(values)-min(values), -s["span"],
                    -len(values), s["ids"][0], s["ids"][-1])
        winner = min(segments, key=rank)
        check(winner == prediction["selected"][model], "route does not reproduce: " + model)
        selected[model] = winner["ids"]
    scored = decode(archive("scores.json"))
    routes = {}
    for model, ids in selected.items():
        observed = scored["routes"][model]
        check(ids == observed["ids"], "score attached to the wrong route")
        values = [rows[key][model] for key in ids]
        routes[model] = dict(ids=ids, predicted_mN_m=[min(values), max(values)],
                             reported_pass=observed["passed"],
                             pooled_mae_mN_m=scored["surface"]["pooled"]["scores"][model]["mae"])
    path, _ = design()
    methods = (*SURROGATES, "uncalibrated")
    bounds = {m: screen([r[m] for r in path]) for m in methods}
    envelope = [[(min(r[m][i] for m in SURROGATES), max(r[m][i] for m in SURROGATES))
                 for i in (0, 1)] for r in path]
    return report(eligible_paths=len(segments), variants=routes, reported_passing_paths=scored["passing_paths"],
                  distinct_selections=len({tuple(ids) for ids in selected.values()}),
                  grid_screen_after_reveal=bounds, grid_points=len(path),
                  # Envelope endpoints must occur at distinct ratios for a spread.
                  joint_screen_after_reveal=interval_screen(envelope),
                  five_point_screen_after_reveal=interval_screen(envelope[::10]),
                  supplementary_points=list(extrema(path).values()),
                  scope="Historical selections and post-reveal estimates only. No new observations.")


def span(intervals):
    # Tight interval for max(x)-min(x) over a Cartesian product. The same
    # uncertain point cannot realize both extremes in the same sample.
    lo = max(0, max(a for a, b in intervals) - min(b for a, b in intervals))
    hi = max(b - a for i, (_, b) in enumerate(intervals)
             for j, (a, _) in enumerate(intervals) if i != j)
    return lo, hi


def interval_screen(rows):
    tension, density = zip(*rows, strict=True)
    dt, dr = span(tension), span(density)
    return dict(tension_mN_m=[min(a for a, b in tension), max(b for a, b in tension)],
                spread_mN_m=dt, spread_kg_m3=dr,
                slack_mN_m=min(min(a for a, b in tension)-28, 32-max(b for a, b in tension), (2-dt[1])/2),
                slack_kg_m3=(10-dr[1])/2)


def text(value):
    check(type(value) is str and 0 < len(value) <= 200 and value == value.strip(), "missing or padded identifier")
    return value


def number(value, *, positive=True):
    check(type(value) in (int, Q) and abs(value) <= 1_000_000 and (not positive or value > 0),
          "invalid or missing reading, bound or uncertainty")
    return Q(value)


def fields(obj, names):
    check(type(obj) is dict and set(obj) == set(names), "expected exactly " + ", ".join(names))


LIMITS = ("mass_closure_g", "component_error_g", "mass_change_g", "temperature_error_K")


def schedule(groups, settings_sha256, forecast_sha256, design_sha256):
    # The settings digest includes the custodian's seed. A change of study,
    # controls or tolerances must also change the labels on the physical samples.
    namespace = [settings_sha256, forecast_sha256, design_sha256]
    slots = []
    for key in groups:
        for rep in range(1, 4):
            code = digest(encode([namespace, key, rep]).encode())[:20]
            slots.append(dict(code=code, point=key, replicate=rep))
    slots.sort(key=lambda r: r["code"])
    check(len({r["code"] for r in slots}) == len(slots), "sample code collision")
    return slots


def plan(settings_raw, forecast_raw):
    settings = decode(settings_raw)
    fields(settings, ("study", "seed", "source", "extend_grid", *LIMITS))
    check(type(settings["extend_grid"]) is bool, "select the supplementary grid before reveal")
    for key in ("study", "seed", "source"):
        text(settings[key])
    for key in LIMITS:
        number(settings[key])
    freeze = archive("original/freeze.sha256").decode().splitlines()
    check([line for line in freeze if line.endswith("  forecast.json")] ==
          [digest(forecast_raw) + "  forecast.json"], "supply the original complete local surface forecast")
    original = decode(forecast_raw)
    points = {row["id"]: row for row in original["surface"]}
    path, design_hash = design()
    groups = {}
    for i in range(0, 41, 10):
        groups[f"blend-{i*5//2}"] = dict(route="revised", fraction_B=Q(i, 40), grams=path[i]["grams"])
    groups["direct-50"] = dict(route="direct", grams=path[20]["grams"])
    if settings["extend_grid"]:
        for i, point in extrema(path).items():
            groups[f"grid-{i}-of-40"] = dict(route="supplement", **point)
    for model in ("ideal", "unifac"):
        for key in original["selected"][model]["ids"]:
            p = points[key]
            check(p["group"] == "IPA/PG/water" and p["T"] == TARGET and
                  abs(sum(p["w"])-1) < Q("1e-12"), "unexpected original control state")
            groups[key] = dict(route=model, grams=dict(zip(COMPONENTS, (100*x for x in p["w"]), strict=True)))
    check(sum(g["route"] in ("ideal", "unifac") for g in groups.values()) == 8,
          "expected eight distinct archived controls")
    inputs = dict(settings_sha256=digest(settings_raw), forecast_sha256=digest(forecast_raw),
                  design_sha256=design_hash)
    result = report(settings=settings, **inputs, calculator_sha256=digest(load(__file__)),
                    groups=groups, schedule=schedule(groups, **inputs), temperature_K=TARGET,
                    method="equilibrium Wilhelmy plate",
                    tension_mN_m=[28, 32], spread_mN_m=2, revised_spread_kg_m3=10)
    result["commitment"] = digest(encode(result).encode())
    return result


def blank_observations(protocol):
    """The acquisition side sees only the randomized codes and required units."""
    fields = ("before_g", "after_g", "before_K", "after_K", "tension_mN_m", "density_kg_m3")
    rows = [dict(code=s["code"], batch=None, grams={k: [None, None] for k in COMPONENTS},
                 **{key: [None, None] for key in fields}) for s in protocol["schedule"]]
    return dict(commitment=protocol["commitment"], origin=None, source=None, rows=rows)


def interval(pair):
    check(type(pair) is list and len(pair) == 2, "supply [reading, positive absolute uncertainty]")
    center, radius = map(number, pair)
    check(center > radius, "uncertainty reaches nonpositive values")
    return center-radius, center+radius


def average(intervals):
    return tuple(sum(column)/len(intervals) for column in zip(*intervals, strict=True))


def distance(a, b):
    return max(abs(a[0]-b[1]), abs(a[1]-b[0]))


def inspect(row, target, limits):
    fields(row, ("code", "batch", "grams", "before_g", "after_g", "before_K", "after_K",
                 "tension_mN_m", "density_kg_m3"))
    fields(row["grams"], COMPONENTS)
    masses = {k: interval(row["grams"][k]) for k in COMPONENTS}
    total = tuple(map(sum, zip(*masses.values(), strict=True)))
    before, after = interval(row["before_g"]), interval(row["after_g"])
    deviations = dict(
        mass_closure_g=max(distance(before, total), distance(total, (100, 100))),
        component_error_g=max(distance(masses[k], (v, v)) for k, v in target.items()),
        mass_change_g=distance(before, after),
        temperature_error_K=max(distance(interval(row[k]), (TARGET, TARGET)) for k in ("before_K", "after_K")))
    return dict(code=row["code"], batch=text(row["batch"]), worst_deviations=deviations,
                unresolved=[k for k, v in deviations.items() if v > limits[k]],
                tension_mN_m=interval(row["tension_mN_m"]), density_kg_m3=interval(row["density_kg_m3"]))


def assess(groups, *, density_limit):
    all_rows = [r for group in groups for r in group]
    t = [r["tension_mN_m"] for r in all_rows]
    # All readings must be in band, and the extreme POINT MEANS must be close.
    # For the possibility test, intersect each batch with the band before averaging.
    means = [(average([r["tension_mN_m"] for r in g]), average([r["density_kg_m3"] for r in g]))
             for g in groups]
    bounds = interval_screen(means)
    possible = all(lo <= 32 and hi >= 28 for lo, hi in t)
    if possible:
        cropped = [average([(max(Q(28), lo), min(Q(32), hi)) for lo, hi in
                            (r["tension_mN_m"] for r in g)]) for g in groups]
        possible = span(cropped)[0] <= 2
    margins = dict(low_mN_m=min(lo for lo, hi in t) - 28, high_mN_m=32 - max(hi for lo, hi in t),
                   spread_mN_m=2 - bounds["spread_mN_m"][1])
    if density_limit:
        possible &= bounds["spread_kg_m3"][0] <= 10
        margins["spread_kg_m3"] = 10 - bounds["spread_kg_m3"][1]
    robust = min(margins.values()) >= 0
    # These are ranges over the reported uncertainty boxes, not sampling intervals.
    decision = "within" if robust else "outside" if not possible else "unresolved"
    issues = [r["code"] for r in all_rows if r["unresolved"]]
    # Only the revised route has a density threshold. Do not assign a density
    # margin to controls for which density was only a secondary readout.
    if not density_limit:
        del bounds["slack_kg_m3"]
    return dict(decision="unresolved" if issues else decision, unresolved_codes=issues,
                exact_worst_margins={key: str(value) for key, value in margins.items()},
                all_readings_mN_m=[min(lo for lo, hi in t), max(hi for lo, hi in t)],
                point_means=bounds, density_limit_applies=density_limit)


def score(protocol, commitment, raw):
    body = {k: v for k, v in protocol.items() if k != "commitment"}
    check(protocol["commitment"] == commitment == digest(encode(body).encode()),
          "plan differs from the externally retained commitment")
    data = decode(raw)
    fields(data, ("commitment", "source", "origin", "rows"))
    check(data["commitment"] == commitment, "observations refer to a different plan")
    check(data["origin"] in ("illustrative", "reported"), "declare illustrative or reported inputs")
    rows = data["rows"]
    check(type(rows) is list and len(rows) == len(protocol["schedule"]), "missing or extra observations")
    batches = set()
    grouped = defaultdict(list)
    for r, slot in zip(rows, protocol["schedule"], strict=True):
        check(r["code"] == slot["code"], "sample code does not match the frozen order")
        info = protocol["groups"][slot["point"]]
        result = inspect(r, info["grams"], protocol["settings"])
        check(result["batch"] not in batches, "repeated batch identifier")
        batches.add(result["batch"])
        grouped[slot["point"]].append(result)

    def route(*labels):
        return [grouped[k] for k, v in protocol["groups"].items() if v["route"] in labels]

    screens = {name: assess(route(name), density_limit=name == "revised")
               for name in ("ideal", "unifac", "revised")}
    screens["revised_with_direct_midpoint"] = assess(route("revised", "direct"), density_limit=True)
    if protocol["settings"]["extend_grid"]:
        screens["extended"] = assess(route("revised", "supplement"), density_limit=True)
    points = {}
    for key, group in grouped.items():
        points[key] = dict(**protocol["groups"][key], batches=group,
                           mean_mN_m=average([r["tension_mN_m"] for r in group]),
                           mean_kg_m3=average([r["density_kg_m3"] for r in group]))
    contrast = {}
    for unit in ("mean_mN_m", "mean_kg_m3"):
        lo, hi = points["direct-50"][unit]
        a, b = points["blend-50"][unit]
        contrast[unit] = [lo-b, hi-a]
    return report(commitment=commitment, observations_sha256=digest(raw), source=text(data["source"]),
                  origin=data["origin"], screens=screens, direct_minus_blended_midpoint=contrast, points=points,
                  scope="Conditional grid screen only. Batch independence, evaporation mechanism, intermediate "
                        "ratios, dynamic wetting and print performance are unverified.")


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    actions = cli.add_subparsers(dest="operation", required=True)
    actions.add_parser("compare")
    for name in ("plan", "sheet", "score"):
        command = actions.add_parser(name)
        command.add_argument("settings")
        command.add_argument("forecast", help="complete private surface forecast")
        if name == "score":
            command.add_argument("commitment", help="SHA-256 retained separately before the outcomes")
            command.add_argument("observations")
    args = cli.parse_args()
    try:
        if args.operation == "compare":
            result = compare()
        else:
            result = plan(load(args.settings), load(args.forecast))
            if args.operation == "sheet":
                result = blank_observations(result)
            if args.operation == "score":
                result = score(result, args.commitment, load(args.observations))
        print(encode(result))
        return 0
    except (ValueError, TypeError, LookupError, ArithmeticError, OSError, RecursionError) as exc:
        print(encode(report(refusal="FCHEM-RUNG-OUT-OF-DOMAIN", cause=str(exc)[:200],
                            fix="Check the archived design, original forecast, preassigned codes, units and uncertainty bounds.")))
        return 2


if __name__ == "__main__":
    raise SystemExit(main())

"""How much of one dry coating did repeated washes remove?

Use the same support, blank and collection recovery throughout. Optionally
check which mass differences an ideal network would need to explain.
See EXTRACTION.md for the measurement and model assumptions.
"""
import argparse
from decimal import Decimal, ROUND_CEILING, ROUND_FLOOR, localcontext
from fractions import Fraction as F
from io import StringIO
import json
from pathlib import Path
import re
import runpy
import subprocess
import sys

HERE = Path(__file__).resolve().parent
bridge = runpy.run_path(str(HERE / "dry_reference.py"))
dma = runpy.run_path(str(HERE / "dma.py"))
b3 = runpy.run_path(str(HERE.parent / "records" / "verify_index.py"))["b3_bytes"]
lp = dma["LP"]
Refused, require, named = dma["Refused"], dma["require"], bridge["named"]
dot, add, sub, scale = (lp[k] for k in ("dot", "combine", "difference", "scaled"))
SCHEMA = "FCHEM-IO-SCHEMA-INVALID"
AXIS = "FCHEM-ID-MISSING-AXIS"
DOMAIN = "FCHEM-PROT-EXTRACT-UNDEFINED"
GUIDE = "See EXTRACTION.md and extract.json. Give intervals as pairs of quoted decimals in the indicated units."
CHECK = "Check recipe bytes, group counts, water and conversion. Repeat fchem network formed on the same recipe."
BALANCE = ("Reweigh the support and dry film. Repeat the blank and the known spike with the same solvent, "
           "transfer and drying as each wash. Check for swelling, shedding and material left in the vial.")
SCOPE = ("Conditional on a stable support, no added dry mass and the same additive blank and recovery "
         "in every wash. The result is specific to this protocol. No chemical sol, gel, tack or lifetime claim.")


def fields(table, names, where):
    require(isinstance(table, dict), f"Expected an object for {where}", SCHEMA, GUIDE)
    missing = set(names.split()) - table.keys()
    require(not missing, f"Missing {', '.join(sorted(missing))} in {where}", AXIS, GUIDE)
    extra = table.keys() - set(names.split())
    require(not extra, f"Unknown field in {where}: {min(extra, default='')!r}", SCHEMA, GUIDE)


def quantity(text, key):
    require(isinstance(text, str) and re.fullmatch(r"[0-9]{1,12}(?:\.[0-9]{1,12})?", text),
            f"Use a nonnegative decimal for {key}", SCHEMA, GUIDE)
    return F(text)


def bounds(table, key):
    pair = table[key]
    require(isinstance(pair, list) and len(pair) == 2, f"Give both ends of {key}", SCHEMA, GUIDE)
    lo, hi = (quantity(t, key) for t in pair)
    require(lo <= hi, f"Reversed {key}", SCHEMA, GUIDE)
    return lo, hi


def network_options(record):
    if record is None:
        return None
    fields(record, "recipe_blake3 conversion functionality water same_batch other_mg_max missed_mg_max basis", "network")
    require(named(record["recipe_blake3"]) and re.fullmatch("b3:[0-9a-f]{64}", record["recipe_blake3"])
            and named(record["same_batch"]) and named(record["basis"]),
            "Bind the original recipe and describe the batch match and the mass allowances", AXIS, GUIDE)
    a, b = bounds(record, "conversion")
    require(0 < a <= b <= 1, "Conversion must lie above zero and at most one", DOMAIN, CHECK)
    # Issue only these options, in passport order, never an arbitrary command from the record.
    options = ["--conversion", f"{a},{b}"]
    groups = record["functionality"]
    require(isinstance(groups, dict) and 1 <= len(groups) <= 24, "Give reactive slot counts", AXIS, CHECK)
    for slot, n in sorted(groups.items(), key=lambda item: item[0]+"="):
        require(named(slot) and "=" not in slot and not slot.startswith(("-", "@"))
                and isinstance(n, str) and re.fullmatch("[1-9][0-9]?", n) and int(n) <= 64,
                "Use one count of 1 to 64 groups per reactive slot", SCHEMA, CHECK)
        options.extend(["--functionality", f"{slot}={n}"])
    require(record["water"] in ("absent", "bifunctional-linker"), "State the role of water", AXIS, CHECK)
    if record["water"] != "absent":
        options.extend(["--water-network", record["water"]])
    for key in ("other_mg_max", "missed_mg_max"):
        if record[key] is not None:
            quantity(record[key], key)
    return options


def protocol(doc):
    fields(doc, "schema origin coupon batch state protocol support_mg applied_gross_mg dry_gross_mg "
           "blank_gain_mg spike_mg spiked_gain_mg washes network", "record")
    require(doc["schema"] == "fchem.extraction.v1" and doc["origin"] in ("synthetic", "user-supplied"),
            "Expected fchem.extraction.v1 with an explicit origin", SCHEMA, GUIDE)
    p = doc["protocol"]
    fields(p, "method solvent time_s_per_wash temperature_K solvent_ml_per_g_initial_dry drying collection",
           "extraction protocol")
    for table, keys in [(doc, ("coupon", "batch", "state")), (p, ("method", "solvent", "drying", "collection"))]:
        for key in keys:
            require(named(table[key]), f"Describe {key}", AXIS, GUIDE)
    for key in ("time_s_per_wash", "temperature_K", "solvent_ml_per_g_initial_dry"):
        require(quantity(p[key], key) > 0, f"Expected positive {key}", DOMAIN, GUIDE)
    washes = doc["washes"]
    require(isinstance(washes, list) and 1 <= len(washes) <= 8, "Supply 1 to 8 consecutive washes", SCHEMA, GUIDE)
    for i, wash in enumerate(washes, 1):
        fields(wash, "dry_gross_mg vial_gain_mg", f"wash {i}")
    return network_options(doc["network"])


def project(rows, costs, pivots, denominator=None):
    """Exact endpoint witnesses for a linear or common-denominator fractional objective."""
    a, b = map(list, zip(*rows, strict=True))
    if denominator is not None:
        # y = t x, t = 1/(d x). Keep A y <= b t and d y = 1.
        a = [(*row, -rhs) for row, rhs in rows]
        a.extend([(*denominator, 0), (*scale(-1, denominator), 0)])
        b = [0]*len(rows) + [1, -1]
        costs = [(*cost, 0) for cost in costs]
    try:
        pairs = lp["region_projections"](a, b, costs, pivots)
        if pairs is None or denominator is None:
            return pairs

        def original(y):
            require(y[-1] > 0, "Unresolved dry mass or calibration scale", DOMAIN, BALANCE)
            x = scale(1/y[-1], y[:-1])
            require(all(dot(row, x) <= bound for row, bound in rows) and dot(denominator, x) > 0,
                    "Cannot reconstruct a mass history", DOMAIN, BALANCE)
            return x

        return [(original(lo), original(hi)) for lo, hi in pairs]
    except Refused:
        raise
    except ValueError as exc:
        if str(exc) == "phase pivot limit exhausted":
            raise Refused("Mass balance pivot budget exhausted", dma["BUDGET"],
                          "Resolve the support mass, blank and recovery with tighter control measurements.") from exc
        raise Refused("Unresolved mass balance", DOMAIN, BALANCE) from exc


def limits(direction, pair, divisor=None):
    return [dot(direction, x) / (dot(divisor, x) if divisor is not None else 1) for x in pair]


def history(x, applied, spike, gain):
    """A single set of values consistent with every weighing, in the original units."""
    support, dry, wet, a, k, _, *losses = x
    gross = support + dry
    after = []
    for loss in losses:
        gross -= loss
        after.append(dict(dry_gross_mg=gross, removed_mg=loss, vial_gain_mg=(loss+k)/a))
    dose = max(spike[0], a*gain[0]-k)
    return dict(support_mg=support, dry_gross_mg=dry+support, spike_mg=dose, spiked_gain_mg=(dose+k)/a,
                applied_gross_mg=support+wet if applied else None,
                blank_gain_mg=k/a, collection_recovery=1/a, washes=after)


def measurement(doc, ceiling, pivots):
    """Couple film mass and dried collections through one recovery and one blank."""
    n = len(doc["washes"]) + 6
    support, dry, wet, a, k, loose, *losses = [tuple(int(i == j) for i in range(n)) for j in range(n)]
    rows = []

    def restrict(row, pair):
        rows.extend([(row, pair[1]), (scale(-1, row), -pair[0])])

    restrict(support, bounds(doc, "support_mg"))
    restrict(add([support, dry]), bounds(doc, "dry_gross_mg"))
    applied = doc["applied_gross_mg"] is not None
    if applied:
        restrict(add([support, wet]), bounds(doc, "applied_gross_mg"))
        rows.append((sub(dry, wet), 0))

    # Gain y = b + r m, with blank b and 0 < recovery r <= 1.
    # Substitute a = 1/r, k = b/r so that a y_lo - k <= m <= a y_hi - k.
    blank = bounds(doc, "blank_gain_mg")
    spike = bounds(doc, "spike_mg")
    gain = bounds(doc, "spiked_gain_mg")
    require(spike[0] > 0 and gain[0] > blank[1], "Resolve the known spike above the blank", DOMAIN, BALANCE)
    rows.extend([(scale(-1, a), -1), (sub(scale(blank[0], a), k), 0), (sub(k, scale(blank[1], a)), 0),
                 (sub(scale(gain[0], a), k), spike[1]), (sub(k, scale(gain[1], a)), -spike[0])])
    residue = dry
    for amount, wash in zip(losses, doc["washes"], strict=True):
        residue = sub(residue, amount)
        restrict(add([support, residue]), bounds(wash, "dry_gross_mg"))
        lo, hi = bounds(wash, "vial_gain_mg")
        recovered = add([amount, k])
        rows.extend([(sub(scale(lo, a), recovered), 0), (sub(recovered, scale(hi, a)), 0)])
    rows.append((scale(-1, residue), 0))
    total = add(losses)
    quantities = [dry, residue, total, a, *losses]
    points = project(rows, quantities, pivots)
    require(points is not None, "No common support, blank and recovery reconcile the dry and collected masses",
            DOMAIN, BALANCE)
    initial, last, removed, inverse, *per_wash = [limits(cost, pair)
                                                for cost, pair in zip(quantities, points, strict=True)]
    require(initial[0] > 0, "The initial dry film mass can vanish", DOMAIN, BALANCE)
    ends, = project(rows, [total], pivots, dry)
    fraction = limits(total, ends, dry)
    decision = None
    if ceiling is not None:
        decision = "all" if fraction[1] <= ceiling else "none" if fraction[0] > ceiling else "mixed"
    report = dict(dry_mg=initial, residue_mg=last, removed_mg=removed, by_wash_mg=per_wash,
                  collection_recovery=[1/inverse[1], 1/inverse[0]], extractables_fraction=fraction,
                  max_extracted=ceiling, within_trial_limit=decision,
                  endpoints=[history(x, applied, spike, gain) for x in ends])
    return report, (rows, total, wet, loose)


def compare_mass(record, balance, reactive, predicted, pivots):
    """Challenge a model on its original precursor basis without equating wash loss to sol."""
    rows, total, wet, loose = balance
    precursor = scale(reactive, wet)
    lo, hi = predicted
    # Let M be mass removed, P the applied reactive mass and S the amount
    # initially loose on that basis. M = S - missed + other. Any feasible
    # difference can use the positive and negative parts as other and missed.
    # With no further evidence either contribution may remain completely open.
    costs = [precursor, sub(total, scale(hi, precursor)), sub(scale(lo, precursor), total)]
    observed = project(rows, costs, pivots)
    mass, other, missed = [limits(cost, pair) for cost, pair in zip(costs, observed, strict=True)]
    allowed = [*rows, (sub(loose, precursor), 0)]
    for key, direction in [("other_mg_max", sub(total, loose)), ("missed_mg_max", sub(loose, total))]:
        if record[key] is not None:
            allowed.append((direction, F(record[key])))
    possibilities = project(allowed, [loose], pivots, precursor)
    require(possibilities is not None, "Even all the reactive mass cannot account for this removal",
            DOMAIN, "Check the applied mass, formulation and bound on other material in the extract.")
    needed = limits(loose, possibilities[0], precursor)
    if needed[0] > hi:
        conflict = "excess_removed"
        action = "Assay the extract for additives and fragments released by network damage. Check conversion."
    elif needed[1] < lo:
        conflict = "shortfall"
        action = "Assay the residue, collect subsequent washes and measure losses before the first wash."
    else:
        conflict = "open"
        action = "Bound unrelated release, network damage and missed material with independent controls."
    return dict(reactive_share_applied=reactive, applied_reactive_mg=mass,
                ideal_sol_fraction=predicted, possible_initial_loose_share=needed,
                minimum_other_mg=max(F(0), other[0]), minimum_missed_mg=max(F(0), missed[0]),
                comparison=conflict, next_action=action)


def input_digest(raw, options):
    """Use the CLI input framing. The file part is the exact recipe passed to stdin."""
    parts = [(b"s", b"fchem.cli-inputs.v1"), (b"v", b"network"), (b"v", b"formed"), (b"f", raw)]
    parts.extend((b"a", word.encode()) for word in options)
    return b3(b"".join(kind + len(payload).to_bytes(8, "little") + payload for kind, payload in parts))


def network(record, balance, recipe, program, options, pivots):
    raw = bridge["source"](dma, recipe, "recipe", CHECK)
    require(record["recipe_blake3"] == b3(raw), "The recipe bytes differ from the extraction record",
            "FCHEM-ID-POOLED-METHOD", CHECK)
    args = ["network", "formed", "-", *options, "--format", "json"]
    native = bridge["native"](dma, program, args, raw, CHECK)
    bridge["envelope"](dma, native, args[:2], CHECK)
    p = native["payload"]
    require(native["inputs_blake3"] == input_digest(raw, options)
            and native["replay_handle"]["argv"] == ["fchem", *args]
            and p["schema"] == "fchem.network-formed.v1" and p["verdict"] == "bounds_only"
            and p["water"] == record["water"]
            and p["functionality"] == {k: int(n) for k, n in record["functionality"].items()}
            and tuple(F(p["conversion"][k]) for k in ("exact_lo", "exact_hi")) == bounds(record, "conversion"),
            "Different input or network settings in the result", bridge["BRIDGE"], CHECK)
    # Include water as weighed. All parts in amounts have the same basis,
    # so their ratio applies to the independently weighed wet deposit.
    amounts = {slot: F(v) for slot, v in p["amounts"].items()}
    excluded = p["excluded_slots"]
    total = sum(amounts.values(), F(0))
    require(total > 0 and min(amounts.values()) >= 0 and set(excluded) <= amounts.keys()
            and len(set(excluded)) == len(excluded) and not set(excluded).intersection(p["functionality"]),
            "Unusable mass inventory", bridge["BRIDGE"], CHECK)
    share = 1 - sum((amounts[k] for k in excluded), F(0))/total
    ideal = bridge["endpoints"](p["sol_fraction"])
    require(0 < share <= 1 and 0 <= ideal[0] <= ideal[1] <= 1, "Invalid model range", bridge["BRIDGE"], CHECK)
    comparison = compare_mass(record, balance, share, ideal, pivots)
    comparison.update(formulation_id=p["formulation_id"], inputs_blake3=native["inputs_blake3"],
                      argv=native["replay_handle"]["argv"], excluded_slots=excluded, water=p["water"],
                      scope="The allowances are assumptions. Overlap with the model enclosure leaves the question open.")
    return comparison


def evaluate(path, maximum=None, recipe=None, program="fchem", budget=1500):
    require(path != recipe, "Use separate inputs and read stdin at most once", SCHEMA, GUIDE)
    ceiling = None if maximum is None else quantity(maximum, "--max-extracted")
    require(ceiling is None or ceiling <= 1, "Give --max-extracted as a fraction in [0,1]", DOMAIN, GUIDE)
    try:
        info = bridge["source"](dma, path, "extraction record", GUIDE, 65536)
        doc = lp["document"](StringIO(info.decode("utf8")))
        options = protocol(doc)
        if recipe is not None:
            require(options is not None and doc["applied_gross_mg"] is not None,
                    "Supply a matched network and the applied mass before drying", AXIS, CHECK)
        pivots = iter(range(budget))
        report, balance = measurement(doc, ceiling, pivots)
        digest = b3(info)
    except Refused:
        raise
    except (OSError, subprocess.SubprocessError, ArithmeticError, ValueError, TypeError, RecursionError) as exc:
        raise Refused("Cannot read the extraction record: " + str(exc), SCHEMA, GUIDE) from exc
    comparison = None
    if recipe is not None:
        try:
            comparison = network(doc["network"], balance, recipe, program, options, pivots)
        except Refused:
            raise
        except (OSError, subprocess.SubprocessError, ArithmeticError, KeyError, TypeError, IndexError,
                RecursionError, ValueError, AttributeError) as exc:
            raise Refused("Cannot use the network result: " + str(exc), bridge["BRIDGE"], CHECK) from exc
    return dict(schema="fchem.extraction.result.v1", origin=doc["origin"], record=doc, record_blake3=digest,
                measurement=report, network=comparison, claim_class="Estimated", scope=SCOPE,
                product_verdict="Indeterminate",
                admitted=False, grants=[], writes_to_chemdb=False,
                next_actions=[comparison["next_action"] if comparison else
                              "Assay successive washes, the residue and a damage control before inferring chemical sol."])


def reading(value, rounding=ROUND_FLOOR, digits=6):
    # Accept both the exact solver output and its JSON fraction strings.
    x = F(value)
    with localcontext() as ctx:
        ctx.prec = digits
        ctx.rounding = rounding
        return str(Decimal(x.numerator) / Decimal(x.denominator))


def summary(out):
    def span(pair, unit):
        a, b = (F(x) * (100 if unit == "%" else 1) for x in pair)
        return f"{reading(a)} to {reading(b, ROUND_CEILING)} {unit}"
    m, model = out["measurement"], out["network"]
    p = out["record"]["protocol"]
    lines = [f'{out["record"]["coupon"]} · {out["origin"]} · Estimated · {p["solvent"]}, '
             f'{len(m["by_wash_mg"])} × {p["time_s_per_wash"]} s at {p["temperature_K"]} K',
             "Dry coating before extraction: " + span(m["dry_mg"], "mg"),
             "Removed in all washes: " + span(m["removed_mg"], "mg"),
             "Extractables on initial dry mass: " + span(m["extractables_fraction"], "%")]
    if m["max_extracted"] is not None:
        # The input fraction is at most one, with up to 12 decimal places.
        limit = reading(F(m["max_extracted"]) * 100, digits=12)
        comparison = {"none": "Every allowed history exceeds", "all": "Every allowed history meets",
                      "mixed": "Some allowed histories meet and others exceed"}[m["within_trial_limit"]]
        lines.append(f'{comparison} the trial limit of {limit}% of initial dry mass.')
    if model:
        lines.extend(["Ideal sol on applied reactive mass: " + span(model["ideal_sol_fraction"], "%"),
                      "Loose share allowed by the stated mass allowances: " +
                      span(model["possible_initial_loose_share"], "%"),
                      {"excess_removed": "Too much was removed for this model and these allowances.",
                       "shortfall": "Too little was removed for this model and these allowances.",
                       "open": "The comparison remains open."}[model["comparison"]],
                      f'Minimum other mass needed: {reading(model["minimum_other_mg"])} mg',
                      f'Minimum missed mass needed: {reading(model["minimum_missed_mg"])} mg'])
    lines.append("Ranges round outward and minimum masses round down. Use --json for exact values.")
    return "\n".join([*lines, SCOPE, *out["next_actions"]])


class Parser(argparse.ArgumentParser):
    def error(self, message):
        raise Refused(message, SCHEMA, GUIDE)


class Once(argparse.Action):
    def __call__(self, parser, namespace, values, option_string=None):
        if getattr(namespace, self.dest) is not None:
            parser.error(f"Repeat of {option_string}")
        setattr(namespace, self.dest, values)


def main(argv):
    cli = Parser(description=__doc__, allow_abbrev=False)
    cli.add_argument("record", help="extraction JSON or - for standard input")
    cli.add_argument("--max-extracted", action=Once, metavar="FRACTION", help="inclusive trial limit on dry mass loss")
    cli.add_argument("--recipe", action=Once, help="compare with the matched TOML recipe or -")
    cli.add_argument("--fchem", action=Once, help="trusted executable for --recipe (default fchem on PATH)")
    cli.add_argument("--request", action=Once, choices=("extraction", "chemical-sol", "product"))
    cli.add_argument("--json", action="store_true")
    try:
        args = cli.parse_args(argv)
        if args.request == "chemical-sol":
            raise Refused("A finite wash measures protocol-specific extractables", DOMAIN,
                          "Establish exhaustive extraction and exclude network damage with a registered mapping.")
        if args.request == "product":
            raise Refused("A trial limit gives no product verdict", "FCHEM-GYM-THRESHOLD-UNSET",
                          "Obtain product requirements and measured performance on the article.")
        require(args.fchem is None or (args.recipe is not None and named(args.fchem)),
                "Use --fchem with --recipe and give a trusted program name", SCHEMA, CHECK)
        out = evaluate(args.record, args.max_extracted, args.recipe, args.fchem or "fchem")
        print(json.dumps(out, default=str, sort_keys=True) if args.json else summary(out))
    except Refused as exc:
        if "--json" in argv:
            print(json.dumps(dict(claim_class="Refused", code=exc.code, reason=str(exc), next_actions=[exc.action],
                                  admitted=False, grants=[], writes_to_chemdb=False)))
        else:
            print(f"{exc.code} · {exc}\n{exc.action}", file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))

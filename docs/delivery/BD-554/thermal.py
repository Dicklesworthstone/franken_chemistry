"""Run one BD-554 phase-change calculation on a JSON request (file or -). Never issues grants."""
import argparse
from io import StringIO
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import thermal_estimates as model
import thermal_crystal as crystal
import thermal_history as history


def scan_cycle(heating_C, cooling_C, cold_C, hot_C, guard_K, source):
    """Compare a temperature excursion with observed DSC spans. No conversion of peak to induction."""
    model.check(isinstance(source, str) and source.strip() and len(heating_C) == len(cooling_C) == 3
                and all(model.bounded(t, -120, 200) for t in (*heating_C, *cooling_C, cold_C, hot_C))
                and model.bounded(guard_K, 0, 50) and cold_C < hot_C, "invalid DSC temperatures or guard")
    model.check(heating_C[0] <= heating_C[1] <= heating_C[2]
                and cooling_C[0] >= cooling_C[1] >= cooling_C[2], "invalid DSC scan order",
                "Enter onset, peak and end in acquisition order on each branch.")
    low, high = cooling_C[2] - cold_C, hot_C - heating_C[2]
    return model.report(peak_gap_K=heating_C[1]-cooling_C[1], cooling_margin_K=low,
                        heating_margin_K=high, covers_both_ends=min(low, high) >= guard_K,
                        source=source, basis="scan-specific end temperatures, no hold-time inference")


def recipe_feed(record, packages, pair):
    """Bind row/column order explicitly. A compiler report supplies commands, never measured weights."""
    def identifier(value, kind):
        prefix = f"fchem:{kind}:"
        return isinstance(value, str) and value.startswith(prefix) and model.mw["digest"](value[len(prefix):])

    model.check(isinstance(record, dict) and record.get("authority") == "unadmitted"
                and record.get("origin") == "computed" and isinstance(record.get("slots"), list)
                and len(record["slots"]) == 4, "need an unadmitted four-slot compiler report")
    amounts, groups, slots = model.mw["mass_feed"](record)
    model.check(len(groups) == 2 and all(len(row) == 2 for row in groups),
                "expected two separate binary premixes", "Use the split report before final pooling.")
    model.check(identifier(record["formulation_id"], "formulation")
                and identifier(record["candidate_design_id"], "candidate")
                and identifier(record["route"]["id"], "route"), "missing recipe or route identity")
    model.check(isinstance(packages, list) and len(packages) == 2 and len(set(packages)) == 2
                and isinstance(pair, list) and len(pair) == 2 and pair[0] != pair[1]
                and all(identifier(k, "ingredient") for k in pair),
                "specify both package names and both ingredient IDs in measurement order")
    cells, species = {}, {}
    for group in groups:
        row = {}
        for name in group:
            item = slots[name]["ingredient"]
            key, ref = item["id"], item["reference"]
            model.check(key in pair and key not in row and identifier(ref, "molecule")
                        and species.get(key, ref) == ref,
                        "the same two ingredients must occur once in each premix")
            species[key] = ref
            row[key] = float(amounts[name])
        cells[slots[group[0]]["package"]] = [row[k] for k in pair]
    model.check(cells.keys() == set(packages) and len(set(species.values())) == 2,
                "package or molecule mismatch")
    return dict(grams=[cells[k] for k in packages], packages=packages, pair=pair,
                formulation_id=record["formulation_id"], candidate_design_id=record["candidate_design_id"],
                route_id=record["route"]["id"], document_blake3=record["input"]["document_blake3"],
                basis="supplied compiler commands, identities not independently authenticated")


def estimate(request):
    model.check(isinstance(request, dict) and request.keys() == {"operation", "inputs"}
                and isinstance(request["inputs"], dict), "expected operation and inputs")
    op, args = request["operation"], dict(request["inputs"])
    if "recipe" in args:
        model.check(op in ("history", "exchange", "infer_exchange", "lamella", "rebalance", "assay_window")
                    and "grams" not in args,
                    "use either a two-cell recipe or explicit grams for a mixing calculation")
        command = recipe_feed(args.pop("recipe"), args.pop("packages"), args["pair"])
        if op != "history":
            args.pop("pair")
        result = calculate(op, dict(args, grams=command["grams"]))
        return dict(result, command=command)
    return calculate(op, args)


def melting(smiles, references_K):
    """Retain interpolation, damp the correction to the nearest fixed-offset estimate outside."""
    fit = crystal.melting(smiles, references_K)
    if len(references_K) == 1 or not fit["extrapolated"]:
        return fit
    n = fit["carbon"]
    i, j = fit["reference_carbons"]
    # Inverse L1 norm of the extrapolation weights. Both predictions increase
    # with the nearer T, so their extreme sensitivity corners coincide.
    weight = (j - i) / (abs(n - i) + abs(n - j))
    near = min(references_K, key=lambda k: abs(crystal.chain(k)[0] - n))
    base = crystal.melting(smiles, {near: references_K[near]})

    def blend(a, b):
        return a + weight * (b - a)

    bounds = [blend(a, b) for a, b in zip(base["reference_stress_K"], fit["reference_stress_K"])]
    return dict(fit, method="damped reciprocal gap", local_weight=weight,
                fixed_K=base["tm_K"], local_K=fit["tm_K"],
                tm_K=blend(base["tm_K"], fit["tm_K"]), reference_stress_K=bounds)


def fragment_pair(pair, target_x, *, anchors=None, melting_K=None, references_K=None):
    """First component mole fractions. Substitute measured T or estimate it from neighbors."""
    model.check(isinstance(pair, list) and len(pair) == 2 and pair[0] != pair[1]
                and isinstance(target_x, list) and 1 <= len(target_x) <= 1024
                and all(model.bounded(x, 0, 1) for x in target_x), "expected two chains and mole fractions")
    if anchors is None:
        anchors = [None, None]
    model.check(isinstance(anchors, list) and len(anchors) == 2
                and all(a is None or isinstance(a, dict) and a.get("smiles") not in pair for a in anchors),
                "use two reference slots and exclude both targets from calibration")
    model.check(melting_K is None or isinstance(melting_K, list) and len(melting_K) == 2
                and all(model.bounded(t, 150, 500) for t in melting_K), "expected two pure melting points in K")
    temperatures = None
    if references_K is not None:
        model.check(melting_K is None and isinstance(references_K, list) and len(references_K) == 2
                    and all(isinstance(ref, dict) and all(k not in pair for k in ref) for ref in references_K),
                    "use two reference maps excluding both targets, or supply measured melting points")
        temperatures = [melting(s, ref) for s, ref in zip(pair, references_K)]
    estimates = [model.fragments(s, ref) for s, ref in zip(pair, anchors)]
    cards = []
    for i, estimate in enumerate(estimates):
        fields = dict(estimate["card"])
        if melting_K is not None:
            fields["tm_K"] = melting_K[i]
        elif temperatures is not None:
            fields["tm_K"] = temperatures[i]["tm_K"]
        cards.append(model.Solid(**fields))
    te, xe = model.invariant(cards)
    return model.report(pair=pair, fragments=estimates, supplied_melting_K=melting_K,
                        **({"temperature_estimates": temperatures} if temperatures else {}),
                        liquidus_K=[model.binary(cards, x) for x in target_x],
                        eutectic_K=te, eutectic_x_first=xe,
                        basis="ideal liquid, pure crystals only, cannot resolve compound formation")


def compare_crystal(smiles, cards, result, partner=None):
    """Keep the H/S card and heat fixed for a paired comparison of the temperature models."""
    model.check(smiles not in cards, "remove the target from the comparison library")
    pure = result if partner is None else result["pure"]
    n, suffix = crystal.chain(smiles)
    nearby = sorted(pure["train"], key=lambda i: (abs(i-n), i))[:2]
    keys = ["C"*i + suffix for i in nearby]
    prediction = melting(smiles, {k: cards[k].tm_K for k in keys})
    pure["crystal_temperature"] = prediction
    pure["crystal"] = dict(pure["card"], tm_K=prediction["tm_K"])
    if partner is not None:
        pair = [model.Solid(**pure["crystal"]), partner]
        te, xe = model.invariant(pair)
        result["curves"]["crystal"] = dict(eutectic_K=te, eutectic_target_x=xe,
                                            liquidus_K=[model.binary(pair, x) for x in result["target_x"]])
    return result


def calculate(op, args):
    if op in ("chain", "mixture", "heat", "pressure", "history"):
        library = args.pop("library")
        model.check(isinstance(library, dict) and 1 <= len(library) <= 32
                    and all(isinstance(k, str) and k and k == k.strip() for k in library),
                    "expected 1–32 distinct, nonblank library identifiers without outer whitespace")
        cards = {k: model.Solid(**v) for k, v in library.items()}
        if op in ("chain", "mixture"):
            compare = args.pop("include_crystal", False)
            model.check(type(compare) is bool, "include_crystal must be boolean")
            if op == "chain":
                partner = None
                result = model.chain_card(library=cards, **args)
            else:
                partner = model.Solid(**args.pop("partner"))
                result = model.mixture(library=cards, partner=partner, **args)
            return compare_crystal(args["smiles"], cards, result, partner) if compare else result
        if op == "heat":
            target = model.Scan(**args.pop("target"))
            refs = args.pop("references", [])
            model.check(isinstance(refs, list) and len(refs) <= 64, "expected up to 64 reference scans")
            references = [model.Scan(**r) for r in refs]
            model.check(not args, "unexpected calorimetry option")
            return model.calorimetry(target, cards, references)
        pair = args.pop("pair")
        model.check(isinstance(pair, list) and len(pair) == 2 and pair[0] != pair[1], "expected two species")
        props = [cards[k] for k in pair]
        if op == "pressure":
            model.check(set(cards) == set(args["anchors"]), "pressure anchors and library must match")
            return model.pressure(props, pair, family_cards=cards, **args)
        return history.history(props, **args)
    supported = {"fragments": model.fragments, "fragment_pair": fragment_pair, "melting": melting,
                 "scan": scan_cycle, "transport": history.diffusion,
                 "lamella": history.lamella, "rebalance": history.rebalance, "assay_window": history.assay_window,
                 "induction": history.induction, "photos": history.read_photos,
                 "exchange": history.exchange, "infer_exchange": history.infer_exchange}
    model.check(op in supported, "unsupported thermal operation")
    return supported[op](**args)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("request")
    name = parser.parse_args().request
    try:
        if name == "-":
            raw = sys.stdin.buffer.read(1_048_577)
        else:
            with Path(name).open("rb") as f:
                raw = f.read(1_048_577)
        model.check(len(raw) <= 1_048_576, "request exceeds 1 MiB")
        # Use the same strict parser as the recipe reader, including in excluded
        # records. The standard JSON defaults accept NaN, Infinity and 1e999.
        result = estimate(model.mw["document"](StringIO(raw.decode("utf8"))))
        print(json.dumps(result, sort_keys=True, allow_nan=False))
        return 0
    except model.DomainError as exc:
        detail = exc.detail
    except (OSError, ValueError, TypeError, LookupError, ArithmeticError, AttributeError, RecursionError) as exc:
        detail = model.report(refusal="FCHEM-DATA-COMPOSITION-ENCLOSURE",
                              cause=str(exc)[:256], fix="Check the JSON fields, units and phase boundaries.")
    print(json.dumps(detail, sort_keys=True, allow_nan=False))
    return 2


if __name__ == "__main__":
    raise SystemExit(main())

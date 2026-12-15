"""Run one BD-554 phase-change calculation on a JSON request (file or -). Never issues grants."""
import argparse
from io import StringIO
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import thermal_estimates as model
import thermal_crystal as crystal
import thermal_equilibrium as equilibrium
import thermal_activity as activity
import thermal_history as history
import thermal_witness as witness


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
        model.check(op in ("history", "exchange", "infer_exchange", "lamella", "rebalance", "assay_window",
                           "phase_witness", "phase_design")
                    and "grams" not in args,
                    "use either a two-cell recipe or explicit grams for a mixing calculation")
        command = recipe_feed(args.pop("recipe"), args.pop("packages"), args["pair"])
        if op not in ("history", "phase_witness", "phase_design"):
            args.pop("pair")
        result = calculate(op, dict(args, grams=command["grams"]))
        return dict(result, command=command)
    return calculate(op, args)


def melting_request(smiles, *, liquidus_evidence=None, **options):
    """Keep phase calculations and the explicit empirical reference path disjoint."""
    if "phase_data" in options:
        phase_data = options.pop("phase_data")
        model.check(not options and equilibrium.valid_phase_data(phase_data),
                    "supply phase data alone, without homologs or a target melting point", equilibrium.REPAIR)
        estimate = equilibrium.fusion(smiles, **phase_data)
        pressure = phase_data["pressure_Pa"]
        upper = estimate["tm_interval_K"][1]
    else:
        model.check("references_K" in options, "molecular identity alone does not specify phase free energies",
                    equilibrium.REPAIR)
        pressure = options.pop("reference_pressure_Pa", None)
        model.check(pressure is None or model.bounded(pressure, 1e-9, 1e12), "invalid reference pressure")
        estimate = melting(smiles, **options)
        estimate["reference_pressure_Pa"] = pressure
        estimate["basis"] = "Empirical homolog comparison, no free-energy calculation or pressure correction."
        upper = estimate["tm_K"]
    if liquidus_evidence is not None:
        model.check(isinstance(liquidus_evidence, dict)
                    and liquidus_evidence.keys() == {"pressure_Pa", "observations"},
                    "supply a pressure and pure-crystal liquidus observations")
        constraint = equilibrium.liquidus_constraint(smiles, **liquidus_evidence)
        model.check(pressure == constraint["pressure_Pa"], "missing or mismatched pressure",
                    "Use phase calculations or explicit reference_pressure_Pa at the observation pressure.")
        model.check(upper >= constraint["conditional_floor_K"],
                    "melting result lies below the pure-crystal equilibrium constraint",
                    "Check crystal identity, pressure and equilibrium. Recalculate liquid and solid free energies.")
        estimate["liquidus_check"] = constraint
    return estimate


def melting(smiles, references_K, *, exploratory=False, reference_error_K=0.5, max_reference_shift_K=None):
    n, family = crystal.chain(smiles, exploratory=exploratory)
    model.check(not (n % 2 and family == "(=O)O"), "odd acids failed the held-out melting comparison",
                "Supply a measured fusion temperature for the exact acid and solid form in crystal_curve.")
    return _trial_melting(smiles, references_K, exploratory=exploratory, reference_error_K=reference_error_K,
                          max_reference_shift_K=max_reference_shift_K)


def _trial_melting(smiles, references_K, *, exploratory=False, reference_error_K=0.5, max_reference_shift_K=None):
    """Optionally refuse excessive input sensitivity. This does not bound model error."""
    fit = crystal.melting(smiles, references_K, exploratory=exploratory, reference_error_K=reference_error_K)
    if exploratory:
        n, suffix = crystal.chain(smiles, exploratory=True)
        fit.update(family={"": "alkane", "O": "alcohol", "(=O)O": "acid"}[suffix],
                   parity="odd" if n % 2 else "even", exploratory=True,
                   scope="Same-parity extrapolation is experimental. Measure the specific solid before use.")
        if n % 2 and suffix == "(=O)O":
            fit["scope"] = "Odd acids failed the held-out comparison. Use independent calorimetry."
    if len(references_K) == 2 and fit["extrapolated"]:
        fit = damped(smiles, references_K, fit, exploratory)
    if max_reference_shift_K is not None:
        model.check(model.bounded(max_reference_shift_K, 0, 250), "invalid reference shift limit")
        shift = max(abs(t - fit["tm_K"]) for t in fit["reference_stress_K"])
        model.check(shift <= max_reference_shift_K, "reference sensitivity exceeds the requested limit",
                    "Measure a closer same-parity neighbor, bracket the target or measure its own melting point.")
        fit.update(max_reference_shift_K=max_reference_shift_K, worst_reference_shift_K=shift)
    return fit


def damped(smiles, references_K, fit, exploratory):
    """Damp the correction to the nearest fixed-offset estimate outside the references."""
    n = fit["carbon"]
    i, j = fit["reference_carbons"]
    # Inverse L1 norm of the extrapolation weights. Both predictions increase
    # with the nearer T, so their extreme sensitivity corners coincide.
    weight = (j - i) / (abs(n - i) + abs(n - j))
    near = min(references_K, key=lambda k: abs(crystal.chain(k, exploratory=exploratory)[0] - n))
    base = crystal.melting(smiles, {near: references_K[near]}, exploratory=exploratory,
                           reference_error_K=fit["reference_error_K"])

    def blend(a, b):
        return a + weight * (b - a)

    bounds = [blend(a, b) for a, b in zip(base["reference_stress_K"], fit["reference_stress_K"])]
    return dict(fit, method="damped reciprocal gap", local_weight=weight, nearest_carbon_distance=min(abs(n-i), abs(n-j)),
                fixed_K=base["tm_K"], local_K=fit["tm_K"],
                tm_K=blend(base["tm_K"], fit["tm_K"]), reference_stress_K=bounds)


def crystal_curve(pair, temperatures, fusion_J_mol, target_x, parameters, *, exploratory=False,
                  solid_transitions=None):
    """Compare ideal and original UNIFAC liquidus temperatures at first-component mole fractions."""
    model.check(all(isinstance(v, list) and len(v) == 2 for v in (pair, temperatures, fusion_J_mol))
                and pair[0] != pair[1] and isinstance(exploratory, bool)
                and all(model.bounded(h, 1000, 500000) for h in fusion_J_mol),
                "expected two distinct species, two temperature inputs and two fusion heats in J/mol")
    model.check(isinstance(target_x, list) and 1 <= len(target_x) <= 1024
                and all(model.bounded(x, 0, 1) for x in target_x), "invalid first-component mole fractions")
    counts, pure = [], []
    for key, spec in zip(pair, temperatures):
        model.check(isinstance(spec, dict), "expected one temperature specification per component")
        if key == "c1ccccc1-c2ccccc2":
            counts.append({"ACH": 10, "AC": 2})
        else:
            n, suffix = crystal.chain(key, exploratory=exploratory)
            counts.append({"": {"CH3": 2, "CH2": n-2},
                           "O": {"CH3": 1, "CH2": n-1, "OH": 1},
                           "(=O)O": {"CH3": 1, "CH2": n-2, "COOH": 1}}[suffix])
        if spec.keys() == {"tm_K"}:
            model.check(model.bounded(spec["tm_K"], 150, 500), "invalid supplied melting point")
            pure.append(dict(tm_K=spec["tm_K"], origin="supplied"))
        else:
            refs = spec.get("references_K")
            model.check(isinstance(refs, dict) and all(s not in refs for s in pair)
                        and spec.keys() <= {"references_K", "reference_error_K", "max_reference_shift_K"},
                        "supply tm_K or a reference map excluding both targets")
            pure.append(melting(key, exploratory=exploratory, **spec))
    activity = crystal.activity(counts, parameters)
    tm = [p["tm_K"] for p in pure]
    alternate = (None if solid_transitions is None
                 else crystal.second_crystals(tm, fusion_J_mol, solid_transitions))
    ideal, corrected = [], []
    for x in target_x:
        if x in (0, 1):
            ideal.append(tm[1-int(x)])
            corrected.append(ideal[-1])
        else:
            try:
                out = model.forecast([x, 1-x], tm, fusion_J_mol, [150., 500.], activity=activity)
                if alternate:
                    other = model.forecast([x, 1-x], *alternate, [150., 500.], activity=activity)
                    for key in ("ideal_K", "unifac_K"):
                        out[key] = max(out[key], other[key])
            except (ValueError, ArithmeticError) as error:
                raise model.DomainError("unresolved liquidus", "Check the parameters and measure the phase boundary.") from error
            ideal.append(out["ideal_K"])
            corrected.append(out["unifac_K"])
    return model.report(pair=pair, temperatures=pure, target_x=target_x, ideal_K=ideal, unifac_K=corrected,
                        solid_transitions=solid_transitions, fusion_J_mol=fusion_J_mol,
                        basis="one homogeneous liquid, pure crystals and supplied constant fusion heats")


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
            model.check(isinstance(compare, bool), "include_crystal must be boolean")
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
    supported = {"fragments": model.fragments, "fragment_pair": fragment_pair, "melting": melting_request,
                 "phase_curve": equilibrium.phase_curve,
                 "phase_window": witness.phase_window,
                 "phase_witness": witness.phase_witness,
                 "phase_design": witness.phase_design,
                 "eutectic_requirements": activity.eutectic_requirements,
                 "eutectic_contrast": activity.eutectic_contrast,
                 "branch_consistency": activity.branch_consistency,
                 "liquid_support": activity.liquid_support,
                 "liquidus_from_gibbs": activity.liquidus_from_gibbs,
                 "group_phase_curve": activity.group_phase_curve,
                 "phase_activity": equilibrium.phase_activity,
                 "liquidus_constraint": equilibrium.liquidus_constraint,
                 "crystal_curve": crystal_curve,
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

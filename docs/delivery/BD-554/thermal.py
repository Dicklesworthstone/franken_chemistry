"""Run one BD-554 phase-change calculation on a JSON request (file or -). Never issues grants."""
import argparse
from copy import deepcopy
from io import StringIO
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import thermal_estimates as model
import thermal_crystal as crystal
from thermal_comparison import compare_estimate, melting_comparison
import thermal_history as history
import joint

# Library callers and run_path notebooks use these names directly, including
# thermal.activity and thermal.equilibrium. A one-request CLI only needs the
# phase solvers if the requested calculation reaches them.
if __name__ != "__main__":
    import thermal_equilibrium as equilibrium
    import thermal_pressure
    import thermal_panel
    import thermal_recheck
    import thermal_activity as activity
    import thermal_flash
    import thermal_cloud
    import thermal_layers
    import thermal_surface
    import thermal_response
    import thermal_entropy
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


def _matrix(layout, masses):
    return [[float(masses[name]) for name in row] for row in layout]


def _recipe_layout(record, packages, pair):
    """Bind both the command and any balance selection to the same package and ingredient axes."""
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
            row[key] = name
        cells[slots[group[0]]["package"]] = [row[k] for k in pair]
    model.check(cells.keys() == set(packages) and len(set(species.values())) == 2,
                "package or molecule mismatch")
    layout = [cells[k] for k in packages]
    command = dict(grams=_matrix(layout, amounts), packages=packages, pair=pair,
                   formulation_id=record["formulation_id"], candidate_design_id=record["candidate_design_id"],
                   route_id=record["route"]["id"], document_blake3=record["input"]["document_blake3"],
                   basis="supplied compiler commands, identities not independently authenticated")
    return command, amounts, layout


def recipe_feed(record, packages, pair):
    """Return only the commands, as used by the original notebook."""
    return _recipe_layout(record, packages, pair)[0]


def _selection(row, layout, amounts, masses):
    point = row["balance_point"]
    model.check(all(joint.identifier(s) for s in (row["source"], row["calibration"]["source"], point["source"])),
                "identify the weighing, calibration and balance point",
                "Supply the three source labels from the weighed-feed report.")
    return dict(grams=_matrix(layout, dict(zip(amounts, masses, strict=True))), conditional=True,
                source=point["source"], origin=row["origin"], weighing_source=row["source"],
                calibration_source=row["calibration"]["source"], recipe_blake3=row["recipe_blake3"],
                weighing_record_blake3=row["weighing_record_blake3"], scale=point["scale"],
                offset_g=point["offset_g"], corrected_total_g=point["corrected_total_g"],
                basis="conditional dispensed feed in command order, before any article losses")


def _counted(op, args, receipt, record, command, amounts, layout):
    """Keep cells paired through each nonlinear calculation, including the optical events."""
    import coexist

    model.check(op in ("exchange", "history", "phase_witness") and "recovery" not in args,
                "counted feeds require a forward calculation without a shared recovered assay",
                "Use exchange, history or phase_witness. Bind each assay to one selected feed separately.")
    law = joint.Empirical(receipt, record, amounts, vars(coexist))
    results = {}
    for row in law.sample["reports"]:
        label = row["balance_point"]["source"]
        selected = _selection(row, layout, amounts, law.draws[label])
        try:
            result = calculate(op, dict(args, grams=selected["grams"]))
        except model.DomainError as exc:
            raise model.DomainError(f"{label}: {exc}", exc.detail["fix"]) from exc
        results[label] = dict(result, selected=selected)

    def frequencies(statuses, categories):
        model.check(all(v in categories for v in statuses.values()), "unknown two-cell outcome")
        return {name: law.frequency({k: v == name for k, v in statuses.items()}) for name in categories}

    summary = dict(law.summary)
    if op == "phase_witness":
        for key in ("pooled", "partial"):
            statuses = {k: "refused" if "refusal" in v[key] else v[key]["status"] for k, v in results.items()}
            summary[key] = frequencies(statuses, ("meets", "misses", "unresolved", "refused"))
    elif args.get("acid_window") is not None:
        contacts = {k: (v["exchange"] if op == "history" else v)["contact"] for k, v in results.items()}
        summary["contact"] = frequencies({k: v["status"] for k, v in contacts.items()},
                                         ("inside", "outside", "unresolved"))
        # Entry is into an open interval. Equality at a crossing is insufficient.
        rates = [v["entry_g_s"] for v in contacts.values()]
        summary["all_already_inside"] = all(v["already_inside"] for v in contacts.values())
        summary["max_entry_g_s"] = None if None in rates else max(rates)
    if op == "history":
        if args.get("optics") is None:
            summary["readout"] = next(iter(results.values()))["readout"]
        else:
            # Average conditional bounds *after* intersecting cells and time points within a draw.
            summary["readout"] = {
                event: [law.mean({k: v["readout"][event][i] for k, v in results.items()}) for i in (0, 1)]
                for event in ("both_visible", "both_clear", "both_visible_then_clear")}
    return model.report(command=command, empirical=summary, observations=results)


def _bound_support(record, amounts, row):
    model.check(isinstance(row, dict) and "balance_point" not in row and "article" not in row
                and joint.identifier(row.get("source")) and isinstance(row.get("calibration"), dict)
                and joint.identifier(row["calibration"].get("source")),
                "expected identified feed support without a selection or final article",
                "Generate the unselected balance report for the dispensed stocks alone.")
    readings, scales, offsets = model.mw["bind"](record, row, amounts)
    provenance = {"origin": row["origin"], "weighing_source": row["source"],
                  "calibration_source": row["calibration"]["source"],
                  "weighing_record_blake3": row["weighing_record_blake3"]}
    return (dict(zip(amounts, readings, strict=True)), scales, offsets), provenance


def _series_support(record, amounts, layout, command, trials, acid_window=None, shared_calibration=False, **feeds):
    model.check(isinstance(trials, dict) and 1 <= len(trials) <= 256 and all(map(joint.identifier, trials)),
                "supply 1 to 256 assay records keyed by distinct source labels")
    if feeds.keys() == {"support"}:
        bounds, provenance = _bound_support(record, amounts, feeds["support"])
        model.check(len(trials) == 1 or provenance["origin"] == "illustrative",
                    "a single batch weighing cannot represent several preparations",
                    "Use support_by_trial with a distinct weighing report for each preparation.")
        supports = dict.fromkeys(trials, bounds)
        result = history.exchange_series_support(layout, supports, trials, acid_window,
                                                 shared_calibration=shared_calibration)
        return dict(result, command=command, **provenance)

    reports = feeds.get("support_by_trial")
    model.check(feeds.keys() == {"support_by_trial"} and isinstance(reports, dict) and reports.keys() == trials.keys(),
                "match the weighing reports exactly to the recovery trial codes")
    supports, sources = {}, {}
    for label in sorted(trials):
        supports[label], sources[label] = _bound_support(record, amounts, reports[label])
    origins = {v["origin"] for v in sources.values()}
    model.check(len(origins) == 1, "mixed weighing origins", "Keep illustrative and batch records separate.")
    model.check(len({v["weighing_record_blake3"] for v in sources.values()}) == len(trials),
                "weighing record reused across specimens", "Use one distinct balance record per trial.")
    model.check(not shared_calibration or len({v["calibration_source"] for v in sources.values()}) == 1,
                "different calibration sources", "Identify the common balance calibration in every report.")
    result = history.exchange_series_support(layout, supports, trials, acid_window,
                                             shared_calibration=shared_calibration)
    for label, source in sources.items():
        result["trials"][label].update(source)
    return dict(result, command=command, origin=origins.pop())


def estimate(request, *, fchem=None):
    """Keep a completed report independent of inputs reused for later calculations."""
    # Copy once at the public boundary, after validation and selection. Copying the
    # request first would also traverse withheld measurements and rejected inputs.
    if fchem is not None or (isinstance(request, dict) and isinstance(request.get("inputs"), dict)
                             and "structures" in request["inputs"]):
        import thermal_groups
        return deepcopy(thermal_groups.from_graphs(request, fchem, _estimate))
    return deepcopy(_estimate(request))


def _estimate(request):
    model.check(isinstance(request, dict) and request.keys() == {"operation", "inputs"}
                and isinstance(request["inputs"], dict), "expected operation and inputs")
    op, args = request["operation"], dict(request["inputs"])
    feeds = args.keys() & {"weighed", "empirical", "support", "support_by_trial"}
    model.check("shared_calibration" not in args or
                (op == "exchange_series" and feeds & {"support", "support_by_trial"}),
                "shared_calibration requires an exchange series with weighing support")
    model.check(not feeds or (len(feeds) == 1 and "recipe" in args),
                "supply a single feed input with its split recipe",
                "Supply the matching compiler report, package names and ingredient pair.")
    model.check("support_by_trial" not in args or op == "exchange_series",
                "per-trial weighing reports require exchange_series")
    model.check(op in ("assay_window", "exchange_series") or ("support" in args) == (op == "exchange_support"),
                "a feed tolerance range requires exchange_support, assay_window or exchange_series",
                "Use support for a tolerance range, weighed for one selection or empirical for counts.")
    if "recipe" in args:
        model.check(op in ("history", "exchange", "infer_exchange", "exchange_series", "lamella", "rebalance", "assay_window",
                           "phase_witness", "phase_design", "exchange_support")
                    and "grams" not in args,
                    "use either a two-cell recipe or explicit grams for a mixing calculation")
        record = args.pop("recipe")
        command, amounts, layout = _recipe_layout(record, args.pop("packages"), args["pair"])
        if op not in ("history", "phase_witness", "phase_design"):
            args.pop("pair")
        if op == "exchange_series" and feeds & {"support", "support_by_trial"}:
            return _series_support(record, amounts, layout, command, **args)
        if "support" in args:
            bounds, provenance = _bound_support(record, amounts, args.pop("support"))
            solve = history.assay_support if op == "assay_window" else history.exchange_support
            return dict(solve(layout, *bounds, **args), command=command, **provenance)
        if "empirical" in args:
            receipt = args.pop("empirical")
            return _counted(op, args, receipt, record, command, amounts, layout)
        if "weighed" in args:
            row = args.pop("weighed")
            model.check(isinstance(row, dict) and isinstance(row.get("balance_point"), dict),
                        "need one selected balance point",
                        "Supply a weighed-feed report with one shared calibration and all four readings.")
            masses = model.mw["selected_feed"](record, row, amounts)
            selected = _selection(row, layout, amounts, masses)
            result = calculate(op, dict(args, grams=selected["grams"]))
            return dict(result, command=command, selected=selected)
        result = calculate(op, dict(args, grams=command["grams"]))
        return dict(result, command=command)
    return calculate(op, args)


def melting_request(smiles, *, liquidus_evidence=None, **options):
    """Keep phase calculations and the explicit empirical reference path disjoint."""
    import thermal_equilibrium as equilibrium

    compare = "comparison" in options
    comparison = options.pop("comparison", None)
    constraint = floor = None
    if liquidus_evidence is not None:
        model.check(isinstance(liquidus_evidence, dict)
                    and liquidus_evidence.keys() == {"pressure_Pa", "observations"},
                    "supply a pressure and pure-crystal liquidus observations")
        constraint, floor = equilibrium.liquidus_bound(smiles, **liquidus_evidence)
    if "phase_data" in options:
        phase_data = options.pop("phase_data")
        model.check(not options and equilibrium.valid_phase_data(phase_data),
                    "supply phase data alone, without homologs or a target melting point", equilibrium.REPAIR)
        pressure = phase_data["pressure_Pa"]
    else:
        phase_data = None
        model.check(("references_K" in options) != ("library_K" in options),
                    "supply explicit references or a homolog library, or calculate phase free energies",
                    equilibrium.REPAIR)
        pressure = options.pop("reference_pressure_Pa", None)
        model.check(pressure is None or model.bounded(pressure, 1e-9, 1e12), "invalid reference pressure")
    if constraint is not None:
        model.check(pressure == constraint["pressure_Pa"], "missing or mismatched pressure",
                    "Use phase calculations or explicit reference_pressure_Pa at the observation pressure.")
    if phase_data is not None:
        estimate = equilibrium.fusion(smiles, **phase_data, minimum_K=floor)
    else:
        if "library_K" in options:
            estimate = _from_library(smiles, options)
        else:
            estimate = melting(smiles, **options)
        estimate["reference_pressure_Pa"] = pressure
        estimate.setdefault("basis", "Empirical homolog comparison, no free-energy calculation or pressure correction.")
        equilibrium.check_liquidus(estimate["tm_K"], floor)
    if constraint is not None:
        estimate["liquidus_check"] = constraint
    if compare:
        estimate["comparison"] = compare_estimate(smiles, estimate, comparison)
    return estimate


def melting(smiles, references_K, *, exploratory=False, reference_error_K=0.5, max_reference_shift_K=None):
    n, family = crystal.chain(smiles, exploratory=exploratory)
    model.check(not (n % 2 and family == "(=O)O"), "odd acids failed the held-out melting comparison",
                "Supply a measured fusion temperature for the exact acid and solid form in crystal_curve.")
    return _trial_melting(smiles, references_K, exploratory=exploratory, reference_error_K=reference_error_K,
                          max_reference_shift_K=max_reference_shift_K)


def melting_neighbors(smiles, library_K, **options):
    """The library-only shortcut also accepts pressure, liquidus and comparison inputs."""
    if options.keys() & {"reference_pressure_Pa", "liquidus_evidence", "comparison"}:
        return melting_request(smiles, library_K=library_K, **options)
    return _from_library(smiles, dict(options, library_K=library_K))


def _from_library(smiles, spec, pair=()):
    """Select by identity only. Neither mixture component may be used as a reference."""
    allowed = {"library_K", "supplement_K", "withheld", "reference_error_K", "max_reference_shift_K"}
    model.check(isinstance(spec, dict) and "library_K" in spec and spec.keys() <= allowed,
                "supply a single library specification without an explicit melting point or references")
    n, family = crystal.chain(smiles)
    library_K = spec["library_K"]
    supplement_K, withheld = spec.get("supplement_K"), spec.get("withheld")
    extra = {} if supplement_K is None else supplement_K
    blocked = [] if withheld is None else withheld
    fix = "Supply two measured homologs of the same family outside the held group, preferably on opposite sides."
    model.check(isinstance(blocked, list) and len(blocked) <= 20 and all(isinstance(k, str) for k in blocked)
                and len(set(blocked)) == len(blocked), "invalid withheld structures", fix)
    excluded = set(blocked) | {smiles}
    for k in excluded:
        crystal.chain(k)
    # A measured partner may be outside the chain domain (e.g. biphenyl).
    excluded.update(pair)
    candidates = {}
    for bank in (library_K, extra):
        model.check(isinstance(bank, dict) and len(bank) <= 20, "expected a map of even C6–C24 homologs", fix)
        for key in bank:
            i, group = crystal.chain(key)
            if key not in excluded and group == family:
                candidates[i] = key
    pair = crystal.nearest_pair(n, candidates)
    model.check(pair is not None, "no eligible pair after withholding", fix)
    selected = [candidates[i] for i in pair]
    refs = {k: library_K[k] if k in library_K else extra[k] for k in selected}
    result = melting(smiles, refs, reference_error_K=spec.get("reference_error_K", 0.5),
                     max_reference_shift_K=spec.get("max_reference_shift_K"))
    return dict(result, selected=[{"smiles": k, "tm_K": refs[k],
                                   "source": "library" if k in library_K else "supplement"}
                                  for k in selected], withheld=sorted(excluded),
                basis="Closest eligible pair of measured homologs. Shorter chain wins distance ties. "
                      "No prediction of a specific lot, polymorph or instrumental endpoint.")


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
        counts.append(crystal.groups(key, exploratory=exploratory))
        if spec.keys() == {"tm_K"}:
            model.check(model.bounded(spec["tm_K"], 150, 500), "invalid supplied melting point")
            pure.append(dict(tm_K=spec["tm_K"], origin="supplied"))
        elif "library_K" in spec:
            pure.append(_from_library(key, spec, pair))
        else:
            refs = spec.get("references_K")
            model.check(isinstance(refs, dict) and all(s not in refs for s in pair)
                        and spec.keys() <= {"references_K", "reference_error_K", "max_reference_shift_K"},
                        "supply tm_K or a reference map excluding both targets")
            pure.append(melting(key, exploratory=exploratory, **spec))
    activity = crystal.activity(counts, parameters)
    tm = [p["tm_K"] for p in pure]
    paths = crystal.solid_steps(tm, solid_transitions)
    model.check(all(t >= 150 and 1 <= h <= 500000 for path in paths for t, h in path),
                "solid transition outside temperature or enthalpy range")
    ideal, corrected = [], []
    for x in target_x:
        if x in (0, 1):
            ideal.append(tm[1-int(x)])
            corrected.append(ideal[-1])
        else:
            try:
                out = crystal.path_forecast([x, 1-x], tm, fusion_J_mol, [150., 500.], activity=activity,
                                            solid_transitions=solid_transitions)
            except model.DomainError:
                raise
            except (ValueError, ArithmeticError) as error:
                raise model.DomainError("unresolved liquidus", "Check the parameters and measure the phase boundary.") from error
            ideal.append(out["ideal_K"])
            corrected.append(out["unifac_K"])
    return model.report(pair=pair.copy(), temperatures=pure, target_x=target_x.copy(), ideal_K=ideal, unifac_K=corrected,
                        solid_transitions=deepcopy(solid_transitions), fusion_J_mol=fusion_J_mol.copy(),
                        basis="one homogeneous liquid, pure crystals and supplied constant fusion heats")


def fragment_pair(pair, target_x, *, anchors=None, melting_K=None, references_K=None, neighbors=None):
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
    if neighbors is not None:
        model.check(melting_K is None and references_K is None, "choose one source of melting temperatures")
        temperatures = [_from_library(s, neighbors, pair) for s in pair]
    elif references_K is not None:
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
    return model.report(pair=pair.copy(), fragments=estimates, supplied_melting_K=deepcopy(melting_K),
                        **({"temperature_estimates": temperatures} if temperatures else {}),
                        liquidus_K=[model.binary(cards, x) for x in target_x],
                        eutectic_K=te, eutectic_x_first=xe,
                        basis="ideal liquid, pure crystals only, cannot resolve compound formation")


def compare_crystal(smiles, cards, result, partner=None):
    """Keep the H/S card and heat fixed for a paired comparison of the temperature models."""
    model.check(smiles not in cards, "remove the target from the comparison library")
    pure = result if partner is None else result["pure"]
    n, suffix = crystal.chain(smiles)
    nearby = crystal.nearest_pair(n, pure["train"])
    model.check(nearby is not None, "no eligible pair for crystal comparison",
                "Supply two nearby measurements in the same family with at most four carbons between them.")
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


def liquid_contrast(pair, pressure_Pa, masses, ideal, group, error):
    """Require the same opposite last solids across both composition ranges."""
    import thermal_activity as activity

    low, high = sorted(((ideal, "ideal"), (group, "group")))
    try:
        # Avoid proposing an experiment on solver roundoff at the ideal
        # composition closure tolerance, even for a perfect balance.
        model.check(high[0][0] - low[0][1] > 1e-10, "overlapping or indistinguishable eutectic compositions",
                    "Resolve the liquid compositions with independent measurements.")
        design = activity.eutectic_contrast(pair, pressure_Pa, masses, low[0], high[0], error)
        return dict(design, low_model=low[1], high_model=high[1])
    except model.DomainError as exc:
        return exc.detail


def constant_phases(pair, cards, pressure_Pa):
    phases = {}
    for key, card in zip(pair, cards, strict=True):
        model.solid(card)
        # A common zero for the pure solid. With constant fusion heat,
        # G_liquid - G_crystal = H_fus (1 - T/T_m).
        h = card.fusion_J_mol
        g = h * (1 - 150/card.tm_K)
        phases[key] = dict(grid_K=[150, 500], pressure_Pa=pressure_Pa,
                           liquid=dict(g_ref_J_mol=[g, g], h_J_mol=[[h, h], [h, h]]),
                           crystals={"pure": dict(g_ref_J_mol=[0, 0], h_J_mol=[[0, 0], [0, 0]])})
    return phases


def group_mixture(result, partner, parameters, pressure_Pa, *, contrast_mass_fraction_error=None):
    """Propagate the selected pure estimates through the existing liquid stability checks."""
    import thermal_activity as activity

    pair = [result["target"], result["partner"]]
    counts = {s: crystal.groups(s, exploratory=True) for s in pair}
    pure = result["pure"]
    source = "crystal" if "crystal" in pure else "card"
    target = model.Solid(**pure[source])
    phases = constant_phases(pair, (target, partner), pressure_Pa)
    out = activity.group_phase_curve(pair, phases, result["target_x"], counts, parameters)
    if contrast_mass_fraction_error is not None:
        # Compare liquids with identical pure inputs. An unresolved weighing
        # design does not invalidate either independently usable phase curve.
        ideal = result["curves"][source]["eutectic_target_x"]
        group = out["eutectic"]["x_first_interval"]
        masses = {pair[0]: target.g_mol, pair[1]: partner.g_mol}
        out["contrast"] = liquid_contrast(pair, pressure_Pa, masses, [ideal, ideal], group,
                                           contrast_mass_fraction_error)
    return dict(out, counts=counts, temperature_input=source)


def calculate(op, args):
    if op in ("phase_inventory", "phase_heat"):
        import thermal_inventory
        solve = thermal_inventory.phase_heat if op == "phase_heat" else thermal_inventory.phase_inventory
        return solve(**args)
    if op == "solute_transfer":
        import thermal_transfer
        return thermal_transfer.solute_transfer(args)
    if op == "phase_composition":
        import thermal_composition
        return thermal_composition.phase_composition(args)
    if op == "readout":
        import thermal_readout
        return thermal_readout.score(args, estimate)
    if op in ("chain", "mixture", "heat", "pressure", "history"):
        library = args.pop("library")
        model.check(isinstance(library, dict) and 1 <= len(library) <= 32
                    and all(isinstance(k, str) and k and k == k.strip() for k in library),
                    "expected 1–32 distinct, nonblank library identifiers without outer whitespace")
        cards = {k: model.Solid(**v) for k, v in library.items()}
        if op in ("chain", "mixture"):
            compare = args.pop("include_crystal", False)
            model.check(isinstance(compare, bool), "include_crystal must be boolean")
            group = None
            if op == "chain":
                partner = None
                result = model.chain_card(library=cards, **args)
            else:
                if "group_liquid" in args:
                    group = args.pop("group_liquid")
                    required = {"parameters", "pressure_Pa"}
                    model.check(isinstance(group, dict) and required <= group.keys() <= required | {"contrast_mass_fraction_error"}
                                and model.bounded(group.get("contrast_mass_fraction_error", 0), 0, 1),
                                "supply group parameters, pressure in Pa and optional absolute mass fraction error")
                partner = model.Solid(**args.pop("partner"))
                result = model.mixture(library=cards, partner=partner, **args)
            if compare:
                result = compare_crystal(args["smiles"], cards, result, partner)
            if group is not None:
                result["group_liquid"] = group_mixture(result, partner, **group)
            return result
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
    direct = {"fragments": model.fragments, "fragment_pair": fragment_pair, "melting": melting_request,
              "melting_neighbors": melting_neighbors, "melting_comparison": melting_comparison,
              "crystal_curve": crystal_curve, "transition_liquidus": crystal.path_forecast,
              "transition_partition": crystal.transition_partition, "scan": scan_cycle,
              "transport": history.diffusion, "lamella": history.lamella, "rebalance": history.rebalance,
              "assay_window": history.assay_window, "induction": history.induction, "photos": history.read_photos,
              "exchange_series": history.exchange_series, "exchange": history.exchange,
              "infer_exchange": history.infer_exchange}
    if op in direct:
        return direct[op](**args)

    import thermal_equilibrium as equilibrium
    import thermal_pressure
    import thermal_panel
    import thermal_recheck
    import thermal_activity as activity
    import thermal_flash
    import thermal_cloud
    import thermal_layers
    import thermal_surface
    import thermal_response
    import thermal_entropy
    import thermal_witness as witness

    supported = {"phase_curve": equilibrium.phase_curve,
                 "pressure_consistency": thermal_pressure.pressure_consistency,
                 "pressure_interval": thermal_pressure.pressure_interval,
                 "pressure_branches": thermal_pressure.pressure_branches,
                 "pressure_drift": thermal_pressure.pressure_drift,
                 "pressure_panel": thermal_panel.pressure_panel,
                 "pressure_contrast": thermal_panel.pressure_contrast,
                 "pressure_projection": thermal_panel.pressure_projection,
                 "phase_contrast": activity.phase_contrast,
                 "phase_partition": activity.phase_partition,
                 "phase_readout": activity.phase_readout,
                 "phase_assay": activity.phase_assay,
                 "phase_window": witness.phase_window,
                 "phase_witness": witness.phase_witness,
                 "phase_design": witness.phase_design,
                 "eutectic_requirements": activity.eutectic_requirements,
                 "eutectic_bounds": activity.eutectic_bounds,
                 "invariant_check": activity.invariant_check,
                 "liquidus_shape": activity.liquidus_shape,
                 "liquidus_branches": activity.liquidus_branches,
                 "liquidus_transfer": activity.liquidus_transfer,
                 "liquidus_heat_contrast": activity.liquidus_heat_contrast,
                 "liquid_stability": activity.liquid_stability,
                 "transition_cycle": activity.transition_cycle,
                 "eutectic_contrast": activity.eutectic_contrast,
                 "branch_consistency": activity.branch_consistency,
                 "liquid_support": activity.liquid_support,
                 "solvent_contrast": activity.solvent_contrast,
                 "solute_saturation": activity.solute_saturation,
                 "solute_solubility": activity.solute_solubility,
                 "liquid_properties": activity.liquid_properties,
                 "binary_vapor": activity.binary_vapor,
                 "liquid_tie_line": activity.liquid_tie_line,
                 "liquid_flash": thermal_flash.liquid_flash,
                 "liquid_cloud": thermal_cloud.liquid_cloud,
                 "liquid_layer_test": thermal_layers.liquid_layer_test,
                 "surface_liquid": thermal_surface.surface_liquid,
                 "surface_cloud": thermal_surface.surface_cloud,
                 "surface_split": thermal_surface.surface_split,
                 "surface_equilibrium": thermal_surface.surface_equilibrium,
                 "surface_response": thermal_response.surface_response,
                 "surface_entropy": thermal_surface.surface_entropy,
                 "liquid_entropy": thermal_surface.liquid_entropy,
                 "vapor_entropy": thermal_entropy.vapor_entropy,
                 "entropy_chords": thermal_entropy.entropy_chords,
                 "tie_heat": thermal_entropy.tie_heat,
                 "tie_vapor": thermal_entropy.tie_vapor,
                 "tie_volume": thermal_pressure.tie_volume,
                 "tie_compression": thermal_entropy.tie_compression,
                 "tie_drift": thermal_response.tie_drift,
                 "pressure_calorimetry": thermal_pressure.pressure_calorimetry,
                 "calorimetry_average": thermal_pressure.calorimetry_average,
                 "mixture_calorimetry": thermal_pressure.mixture_calorimetry,
                 "pressure_contrasts": thermal_pressure.pressure_contrasts,
                 "calorimetry_design": thermal_panel.calorimetry_design,
                 "calorimetry_precision": thermal_panel.calorimetry_precision,
                 "calorimetry_recheck": thermal_recheck.calorimetry_recheck,
                 "calorimetry_envelope": thermal_recheck.calorimetry_envelope,
                 "pressure_closure": thermal_pressure.pressure_closure,
                 "vapor_reference_ceiling": thermal_entropy.vapor_reference_ceiling,
                 "capacity_shape": thermal_entropy.capacity_shape,
                 "solute_order": activity.solute_order,
                 "solute_bath": activity.solute_bath,
                 "solubility_order": activity.solubility_order,
                 "insertion_order": activity.insertion_order,
                 "liquidus_from_gibbs": activity.liquidus_from_gibbs,
                 "group_phase_curve": activity.group_phase_curve,
                 "phase_activity": equilibrium.phase_activity,
                 "liquidus_constraint": equilibrium.liquidus_constraint}
    model.check(op in supported, "unsupported thermal operation")
    return supported[op](**args)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("request")
    parser.add_argument("--fchem", type=Path, help="use this executable to assign liquid groups from structures")
    options = parser.parse_args()
    name = options.request
    try:
        if name == "-":
            raw = sys.stdin.buffer.read(1_048_577)
        else:
            with Path(name).open("rb") as f:
                raw = f.read(1_048_577)
        model.check(len(raw) <= 1_048_576, "request exceeds 1 MiB")
        # Use the same strict parser as the recipe reader, including in excluded
        # records. The standard JSON defaults accept NaN, Infinity and 1e999.
        result = estimate(model.mw["document"](StringIO(raw.decode("utf8"))), fchem=options.fchem)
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

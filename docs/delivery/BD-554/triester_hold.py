"""Finite-temperature follow-up to the exposed triester trial. No model fitting."""
import argparse
from collections import Counter
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import triester_score as study
from triester_score import trial
import thermal

SETTINGS = dict(mass_fraction_error=.001, minimum_solid_mass_fraction=.02, temperature_error_K=.25)
GRID = [i/100 for i in range(1, 100)]
PROPOSAL = .2658


def inputs(job, prediction, previous, row, parameters):
    pair = [job["smiles"], job["partner_smiles"]]
    partner = trial.model.Solid(**job["partner"])
    variants = dict(masked=trial.model.Solid(**prediction["pure"]["crystal"]), older=previous,
                    paper=trial.model.Solid(previous.g_mol, row[trial.MELT], row[trial.HEAT]*1000))
    assert all(a.g_mol == previous.g_mol for a in variants.values())
    return dict(pair=pair, parameters=parameters,
                molar_mass_g_mol={pair[0]: previous.g_mol, pair[1]: partner.g_mol},
                scenarios={k: thermal.constant_phases(pair, (a, partner), 94600) for k,a in variants.items()},
                counts={key: thermal.crystal.groups(key) for key in pair}, **SETTINGS)


def screen(args, feeds, **overrides):
    params = dict(args, mass_fractions_first=feeds, **overrides)
    return thermal.estimate(dict(operation="phase_contrast", inputs=params))


def expanded(group):
    prop, = group["Property"]
    budget = prop["CombinedUncertainty"]
    assert budget["nCombUncertLevOfConfid"] == 95
    for row in group["NumValues"]:
        value, = row["PropertyValue"]
        interval = value["CombinedUncertainty"]
        assert interval["nCombUncertAssessNum"] == budget["nCombUncertAssessNum"]
        yield interval["nCombExpandUncertValue"]


def compare(article, target, job, row, results):
    """At existing feeds only, check the *phase*, never infer an observed solid amount."""
    errors = {}
    eutectic = None
    for g in article["PureOrMixtureData"]:
        if trial.component_ids(g) != (1, target):
            continue
        if trial.property_name(g) == trial.SLE:
            errors.update(zip(trial.target_x(g, target), expanded(g), strict=True))
        if trial.property_name(g) == trial.EUTECTIC:
            eutectic, = expanded(g)
    assert eutectic is not None
    labels = {"target": job["smiles"], "partner": job["partner_smiles"]}
    votes = Counter()
    for x,y,feed in zip(job["target_fractions"], row[trial.SLE], results, strict=True):
        contrast = feed["one_liquid"]
        if not contrast or not contrast["resolved"]:
            votes["no_contrast"] += 1
            continue
        t = contrast["setpoint_K"]
        lo, hi = t-SETTINGS["temperature_error_K"], t+SETTINGS["temperature_error_K"]
        if lo > y+errors[x]:
            phase = None
        elif hi < y-errors[x] and lo > row[trial.EUTECTIC]+eutectic:
            phase = labels[row["last"][x]]
        else:
            votes["unresolved"] += 1
            continue
        if phase == contrast["ideal_solid"]:
            votes["ideal"] += 1
        elif phase == contrast["group_solid"]:
            votes["group"] += 1
        else:
            votes["neither"] += 1
    return votes, row[trial.EUTECTIC]+eutectic


def stress_temperature(feeds, measured_upper):
    """Separate post-hoc sensitivity. Keep the original window and its score untouched."""
    choices = []
    for feed in feeds:
        option = feed["one_liquid"]
        if not option or not option["resolved"]:
            continue
        lo = max(option["above_K"], measured_upper)
        hi = option["below_K"]
        t = (lo+hi)/2
        margin = min(t-lo, hi-t)-SETTINGS["temperature_error_K"]
        if margin > 1e-7:
            choices.append(dict(option, mass_fraction_first=feed["mass_fraction_first"],
                                above_K=lo, setpoint_K=t, margin_K=margin))
    return dict(resolved=len(choices), best=max(choices, key=lambda s: s["margin_K"], default=None))


def audit_amounts(args, best):
    """Recompute phase amounts from total Gibbs energy at interior points and all corners."""
    if best is None:
        return None
    common = {k: args[k] for k in ("pair", "counts", "parameters", "molar_mass_g_mol")}
    solids = []
    for phases in args["scenarios"].values():
        for dw in (-1, 0, 1):
            for dt in (-1, 0, 1):
                w = best["mass_fraction_first"] + dw*args["mass_fraction_error"]
                t = best["setpoint_K"] + dt*args["temperature_error_K"]
                inputs = dict(common, mass_fraction_first=w, temperature_K=t, phases=phases)
                partition = thermal.estimate(dict(operation="phase_partition", inputs=inputs))
                for name in ("ideal", "group"):
                    expected = best[name+"_solid"]
                    amounts = partition[name]
                    fraction = amounts["solid_mass_fractions"]
                    if expected is None:
                        assert amounts["liquid_mass_fraction"] == 1 and sum(fraction.values()) == 0
                    else:
                        assert sum(fraction.values()) == fraction[expected] > args["minimum_solid_mass_fraction"]
                        solids.append(fraction[expected])
                    x = amounts["liquid_x_first"]
                    a,b = (args["molar_mass_g_mol"][key] for key in args["pair"])
                    recovered = amounts["liquid_mass_fraction"]*a*x/(a*x+b*(1-x)) + fraction[args["pair"][0]]
                    assert abs(recovered-w) < 1e-10
    return dict(states=len(solids), min_solid=min(solids), max_solid=max(solids))


def rounded_inputs():
    """Check the stated 27% proposal at the rounded bath, independently of the design search."""
    _, design, frozen, _, observed = study.locked_trial()
    library, _ = trial.library()
    key = "triolein-6"
    job = design["jobs"][key]
    assert job["smiles"] == "C"*12 + "O"
    args = inputs(job, frozen["jobs"][key], library[job["smiles"]], observed[key], design["parameters"])
    # Reuse the study's 2% mass target as a fixed reporting cutoff for this sensitivity check.
    args.update(mass_fraction_first=.27, temperature_K=290.10,
                decision_mass_fraction=args.pop("minimum_solid_mass_fraction"))
    return args


def readout():
    args = rounded_inputs()
    cases = {}
    for name, error in (("one_percent", .01), ("touching", .02)):
        cases[name] = thermal.estimate(dict(operation="phase_readout", inputs=dict(args, assay_error=error)))
    return trial.model.report(forecast_sha256=study.FORECAST, independent_custody_verified=False,
                              cases=cases, basis="Retrospective assay sensitivity at the rounded setting. "
                                                 "Neither error is a measured instrument specification.")


def replay():
    docs, design, frozen, _, observed = study.locked_trial()
    library, _ = trial.library()
    pairs, held, comparisons = {}, {}, Counter()
    for k, row in observed.items():
        if trial.HEAT not in row:
            continue
        job = design["jobs"][k]
        args = inputs(job, frozen["jobs"][k], library[job["smiles"]], row, design["parameters"])
        a,b = (args["molar_mass_g_mol"][key] for key in args["pair"])
        actual = [a*x / (a*x+b*(1-x)) for x in job["target_fractions"]]
        result = screen(args, GRID)
        pairs[k] = dict(grid=result["screens"])
        if k == "triolein-5":
            held["requested"] = screen(args, [PROPOSAL])["feeds"][0]
            held["positive_only"] = screen(args, [PROPOSAL], minimum_solid_mass_fraction=0,
                                           temperature_error_K=0)["feeds"][0]
        existing = screen(args, actual)
        paper, identifier = k.split("-")
        votes, upper = compare(docs[paper], int(identifier), job, row, existing["feeds"])
        top = result["screens"]["one_liquid"]["best"]
        pairs[k]["partition"] = audit_amounts(args, top)
        if top:
            pairs[k]["original_clearance_K"] = top["setpoint_K"]-args["temperature_error_K"]-upper
        stress = stress_temperature(result["feeds"], upper)
        pairs[k]["above_published_eutectic"] = dict(stress, partition=audit_amounts(args, stress["best"]))
        pairs[k]["existing"] = dict(n=len(actual), phase_counts=votes,
                                    opposite=existing["screens"]["opposite"]["resolved"])
        comparisons.update(votes)
    assert len(pairs) == 10 and sum(comparisons.values()) == 91
    return trial.model.report(forecast_sha256=study.FORECAST, independent_custody_verified=False,
                              settings=SETTINGS, grid_count=len(GRID)*len(pairs), pairs=pairs,
                              proposal=held, existing_phase_counts=comparisons,
                              basis="Post-reveal sensitivity study. Only the temperature interval and assigned "
                                    "crystal of an existing feed are compared. No direct phase assay or mass readout.")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("Run with assertions enabled")
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--readout", action="store_true", help="test the rounded proposal at fixed assay errors")
    mode.add_argument("--assay", nargs="+", type=float, help="repeat solid mass fractions at the rounded setting")
    parser.add_argument("--assay-error", type=float, help="absolute error bound as a fraction of feed mass")
    parser.add_argument("--identified-solid", choices=["1-dodecanol", "triolein"],
                        help="only when a separate assay establishes the single residual crystal")
    args = parser.parse_args()
    if args.assay is None:
        if args.assay_error is not None or args.identified_solid:
            parser.error("assay options require --assay")
        result = readout() if args.readout else replay()
    else:
        if args.assay_error is None:
            parser.error("supply --assay-error with --assay")
        params = rounded_inputs()
        label = dict(zip(["1-dodecanol", "triolein"], params["pair"], strict=True)).get(args.identified_solid)
        params.update(assay_readings=args.assay, identified_solid=label, assay_error=args.assay_error)
        try:
            result = thermal.estimate(dict(operation="phase_assay", inputs=params))
        except thermal.model.DomainError as error:
            print(json.dumps(error.detail, sort_keys=True, allow_nan=False))
            raise SystemExit(2) from error
        result.update(forecast_sha256=study.FORECAST, independent_custody_verified=False)
    print(json.dumps(result, sort_keys=True, allow_nan=False))

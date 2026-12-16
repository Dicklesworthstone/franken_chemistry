"""Cross-paper test of pure wax transitions. Project and predict without mixture responses."""
from decimal import Decimal
from hashlib import sha256
import json
from math import fsum, log
from pathlib import Path
from statistics import mean
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import lipid_trial as trial
import lipid_score as score
import lipid_physics as physics
from thermal_activity import liquidus_transfer, solvent_contrast
from thermal_estimates import R, check, report

DOI = "10.1016/j.fluid.2004.10.021"
SOURCE = "2ba3ee4e57f57858a249f940d91c38f3e8954e98bcc9bb3b66d23e1c4f3b970b"
SOLVENT = "5d2a0c81b1b8bedda051b7290b8fd153c0461cf1e74cadb06f176cfebde3e7db"
PROJECTION = "f7e6a1856c671dfdc3b7d56f6bf2f17b245ab4afcbe63342cc2f8d28893c7a8f"
FORECAST = "f489b7c92a84adad71e488f65e006425f48872edfaaf04869dd03a54d152277f"
# Wax => source and one-based pure component index. All binary solvent IDs in the test paper.
WAXES = {1: ("10.1016/j.tca.2016.10.003", 3), 14: ("10.1016/j.tca.2006.03.011", 4)}
TOLUENE = 9


def document():
    raw = Path("quarantine/j.fluid.2004.10.021.json").read_bytes()
    check(sha256(raw).hexdigest() == SOURCE, "changed wax trial source")
    return json.loads(raw, parse_float=Decimal)


def coordinates(group, point, wax):
    pressures = []
    for c in group.get("Constraint", []):
        check(c["ConstraintID"]["ConstraintType"].get("ePressure") == "Pressure, kPa", "unexpected constraint")
        pressures.append(c["nConstraintValue"])
    variables = {v["nVarNumber"]: v for v in group["Variable"]}
    weights = []
    for field in point["VariableValue"]:
        v = variables.pop(field["nVarNumber"])
        kind = v["VariableID"]["VariableType"]
        if kind.get("ePressure") == "Pressure, kPa":
            pressures.append(field["nVarValue"])
        else:
            check(kind.get("eComponentComposition") == "Mass fraction"
                  and v["VariableID"]["RegNum"]["nOrgNum"] == wax
                  and v["VarPhaseID"]["eVarPhase"] == "Liquid", "expected wax mass fraction in liquid")
            weights.append(float(field["nVarValue"]))
    check(not variables and pressures == [Decimal("101.3")] and len(weights) == 1 and 0 < weights[0] < 1,
          "unexpected wax fraction or pressure")
    return weights[0]


def rows(doc):
    check(doc["Citation"]["sDOI"] == DOI, "different experiment")
    for g in doc["PureOrMixtureData"]:
        pair = trial.ids(g)
        waxes = WAXES.keys() & set(pair)
        if len(pair) != 2 or not waxes:
            continue
        check(trial.prop(g) == (trial.SLE, "VISOBS"), "unexpected equilibrium method")
        wax, = waxes
        solvent, = set(pair) - {wax}
        for pt in g["NumValues"]:
            yield (wax, solvent, coordinates(g, pt, wax)), g, pt


def project(doc):
    pure, _ = physics.project(score.mask(trial.documents()))
    raw = Path("quarantine/toluene.json").read_bytes()
    check(sha256(raw).hexdigest() == SOLVENT, "changed WebBook toluene control")
    toluene = json.loads(raw)
    species = {c["RegNum"]["nOrgNum"]: c for c in doc["Compound"]}
    data = []
    for wax, (doi, i) in WAXES.items():
        check(species[wax]["sStandardInChIKey"][:14] == trial.SOURCES[doi][3][i-1], "different pure wax")
    check(species[TOLUENE]["sStandardInChIKey"][:14] == "YXFVVABEGXRONW", "different primary solvent")
    for (wax, solvent, w), _, _ in sorted(rows(doc), key=lambda r: r[0]):
        data.append(dict(wax=wax, solvent=solvent, w=w, formula=species[solvent]["sFormulaMolec"]))
    return dict(cards={str(k): pure[d]["cards"][i-1] for k, (d, i) in WAXES.items()},
                toluene=toluene, conditions=data)


def composition(formula):
    import re
    atoms = re.findall(r"([CHS])(\d*)", formula)
    check(atoms and "".join(a+n for a, n in atoms) == formula, "unexpected solvent formula")
    masses = {"C": 12.011, "H": 1.008, "S": 32.06}
    return (sum(masses[a]*int(n or 1) for a, n in atoms), sum(int(n or 1) for a, n in atoms if a != "H"))


def predict(inputs):
    forecasts = []
    for row in inputs["conditions"]:
        card = inputs["cards"][str(row["wax"])]
        n, w = card["sites"], row["w"]
        mw, _ = composition(f"C{n}H{2*n+2}")
        ms, sites = composition(row["formula"])
        x = (w/mw)/(w/mw+(1-w)/ms)
        primary = row["solvent"] == TOLUENE
        prediction = dict(row, x=x)
        if primary:
            tm = inputs["toluene"]["tm"]
            prediction.update(high=max(card["tm"], tm), linear=x*card["tm"]+(1-x)*tm)
        for enabled in (False, True):
            solid = card if enabled else {k: v for k, v in card.items() if k != "transitions"}
            for model in trial.MODELS:
                gamma = trial.Sites([solid, dict(sites=sites)]).log_gamma([x, 1-x], None)[0] if model == "sites" else 0
                t = round(trial.saturation(solid, log(x)+gamma), 8)
                if primary:
                    last, _ = trial.predict([solid, inputs["toluene"]], [x, 1-x], model)
                    check(t == last, "solvent competition changes the primary wax prediction")
                prediction[model if enabled else "single_"+model] = t
        forecasts.append(prediction)
    return report(forecasts=forecasts, basis="One liquid at 101.3 kPa, pure-source pressure differences neglected. "
                  "Toluene includes competing solids. Other solvents test the wax branch only.")


def metrics(records, primary=False):
    arms = ["ideal", "single_ideal", "sites", "single_sites"]
    if primary:
        arms.extend(["linear", "high"])
    result = dict(rows=len(records))
    for arm in arms:
        errors = [p[arm]-v for p, v in records]
        result[arm] = dict(mae_K=mean(map(abs, errors)), worst_K=max(map(abs, errors)),
                           within_3_K=sum(abs(e) <= 3 for e in errors), bias_K=mean(errors))
    if primary:
        value = result["ideal"]
        result["passes"] = (value["mae_K"] <= 3 and 5*value["within_3_K"] >= 4*len(records)
                            and value["mae_K"] < min(result[k]["mae_K"] for k in ("linear", "high", "single_ideal")))
    return result


def replay():
    doc = document()
    inputs = project(score.mask({DOI: doc})[DOI])
    check(sha256(trial.encode(inputs)).hexdigest() == PROJECTION and project(doc) == inputs,
          "changed masked wax inputs")
    forecasts = predict(inputs)
    check(sha256(trial.encode(forecasts)).hexdigest() == FORECAST, "changed frozen wax predictions")
    points = sorted(rows(doc), key=lambda r: r[0])
    records, by_pair = [], {}
    for (key, group, pt), p in zip(points, forecasts["forecasts"], strict=True):
        check(key == (p["wax"], p["solvent"], p["w"]), "unmatched solvent or fraction")
        actual = trial.value(group, pt)
        check(0 < actual < 1e4, "invalid experimental temperature")
        records.append((p, actual))
        by_pair.setdefault(key[:2], []).append((p, actual))
    primary = [(p, v) for p, v in records if p["solvent"] == TOLUENE]
    check(len(primary) == 13 and len(records) == 52, "incomplete wax study")
    return report(doi=DOI, primary=metrics(primary, True), wax_branch=metrics(records),
                  pairs=[dict(pair=list(k), **metrics(v)) for k, v in sorted(by_pair.items())],
                  basis="Historical local mask. Primary toluene subset included in all wax-branch scores. "
                        "Secondary solvent or mixed crystals could preempt wax saturation.")


def _observations(doc):
    projection = project(score.mask({DOI: doc})[DOI])
    forecasts = predict(projection)
    check(sha256(trial.encode(forecasts)).hexdigest() == FORECAST, "changed wax coordinates")
    observations = []
    for (key, group, point), pred in zip(sorted(rows(doc), key=lambda r: r[0]), forecasts["forecasts"], strict=True):
        if key[0] == 14:
            x = Decimal(str(pred["x"]))
            xs = [physics.outward(x*Decimal(".95"), True), physics.outward(x*Decimal("1.05"), False)]
            observations.append(dict(pair=["C36", str(key[1])], pressure_Pa=101300,
                                     temperature_K=physics.band(group, point), x_first=xs))
    return observations


def contrast():
    """After reveal. Only coordinates and temperature bands enter the inequality."""
    observations = _observations(document())
    ideal = liquidus_transfer(101300, observations, error_floor=True)["ideal"]
    strongest = max(ideal["conflicts"], key=lambda c: c["blockers"]["C36"]["ln_activity_cold_over_warm_lower"])
    return report(rows=len(observations), conflicts=len(ideal["conflicts"]), witness=ideal["witness"],
                  extra_half_width_K_lower=ideal["additional_half_width_K_lower"],
                  conditional_on_warm_wax=strongest,
                  basis="Post-reveal. Nominal mole fractions stressed by ±5% relative. No pure data in the "
                        "inequality. Ideal liquid, separate pure crystals, positive fusion heats. "
                        "The activity coefficient ratio requires the warm wax assignment.")


def _lattice_probe(t, x, sizes):
    # Athermal molar mixing G = RT sum x_i ln(phi_i). Equal sizes
    # recover ideal mixing. Use secants, independently of Sites.log_gamma.
    samples = []
    for y in (x*.9999, x, x*1.0001):
        amounts = [y, 1-y]
        volumes = [n*s for n, s in zip(amounts, sizes, strict=True)]
        total = fsum(volumes)
        g = R*t*fsum(n*log(v/total) for n, v in zip(amounts, volumes, strict=True))
        samples.append(dict(x_first=y, mixing_G_J_mol=[g-1e-7, g+1e-7]))
    return dict(x_first=x, samples=samples)


def bath():
    """Retrospective common-temperature test of the two already published model arms."""
    doc = document()
    data = _observations(doc)
    groups = [g for (wax, _, _), g, _ in sorted(rows(doc), key=lambda r: r[0]) if wax == 14]
    for g in groups:
        crystals = [phase for phase in g["PhaseID"] if phase["ePhase"] == "Crystal"]
        check(len(crystals) == 1 and crystals[0]["RegNum"]["nOrgNum"] == 14, "changed C36 phase annotation")
    # Fixed indices from the earlier contrast. No search for a favorable pair.
    cold, warm = data[45], data[17]
    check(groups[45]["nPureOrMixtureDataNumber"] == 9 and groups[17]["nPureOrMixtureDataNumber"] == 13,
          "changed wax comparison")
    t = 310.25
    args = dict(pressure_Pa=101300, T_K=t, cold=cold, warm=dict(warm, last_solid="C36"))
    requirement = solvent_contrast(**args)
    sizes = {str(q["RegNum"]["nOrgNum"]): composition(q["sFormulaMolec"])[1] for q in doc["Compound"]}
    results = {}
    for arm in trial.MODELS:
        probes = {k: _lattice_probe(t, x, (sizes["14"], sizes[k]) if arm == "sites" else (1, 1))
                  for k, x in requirement["probe_x"].items()}
        decision = solvent_contrast(**args, probes=probes)
        results[arm] = {k: decision[k] for k in ("ordering", "delta_mu_J_mol")}
    return report(annotated_rows=len(groups), requirement=requirement, comparisons=results,
                  basis="Post-reveal C36 rows 45 and 17. ThermoML phase annotations are conditional. "
                        "VISOBS alone cannot identify the crystal. Same ±5% relative mole-fraction stress. "
                        "Secants at ±0.01% relative composition, ±1e-7 J/mol numerical input scenario.")


if __name__ == "__main__":
    mode, = sys.argv[1:]
    if mode == "project":
        output = project(score.mask({DOI: document()})[DOI])
    elif mode == "predict":
        projection = trial.melt_window.document(sys.stdin)
        check(sha256(trial.encode(projection)).hexdigest() == PROJECTION, "changed masked wax inputs")
        output = predict(projection)
    elif mode == "score":
        output = replay()
    elif mode == "contrast":
        output = contrast()
    elif mode == "bath":
        output = bath()
    else:
        raise SystemExit("expected project, predict, score, contrast or bath")
    sys.stdout.buffer.write(trial.encode(output))

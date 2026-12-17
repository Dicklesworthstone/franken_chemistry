"""Forecast liquid excess Cp from surface contacts before revealing flow calorimetry."""
from decimal import Decimal
from pathlib import Path
from statistics import mean
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import solvent_contact as study
from solvent_surfaces import FILES as BASE_FILES, profiles
from thermal_entropy import capacity_shape
from thermal_estimates import DomainError, check, report
from thermal_response import surface_response

SOURCE = ("10.1016/j.jct.2012.07.018", "7f6552105a70fcc91295d535551277d8eec77fb27925c1eedbfcf75425de9dfc")
NAMES = {1: "ethanol", 2: "1-hexene", 3: "cyclohexane"}
KEYS = ["LFQSCWFLJHTTHZ", "LIKMAJRDDDTEIG", "XDTMQSROBMDMFD"]
# Set number, component defining x, second component, count including pure endpoints.
PANELS = [(8, 2, 1, 10), (10, 3, 1, 11), (12, 3, 2, 11)]
INPUTS = "0b9fbde9d27e8316de6048563dcf67fb30c8bd619f6c7079b09bdd4024c32e91"
FORECAST = "ea2a400a186b544b454889802d20d7dd6897117da90edd30957c4f8c8eb2591c"


def records(doc):
    check(len(doc["Compound"]) == 3 and study.identities(doc) ==
          {i: k+"-UHFFFAOYSA-N" for i, k in enumerate(KEYS, 1)}, "wrong capacity study compounds")
    result = {}
    for number, i, j, count in PANELS:
        g, = (g for g in doc["PureOrMixtureData"] if g["nPureOrMixtureDataNumber"] == number)
        prop, = g["Property"]
        method = prop["Property-MethodID"]["PropertyGroup"]["HeatCapacityAndDerivedProp"]
        check(study.trial.ids(g) == tuple(sorted((i, j))) and prop["nPropNumber"] == 1
              and prop["PropPhaseID"]["ePropPhase"] == "Liquid" and prop["ePresentation"] == "Direct value, X"
              and method["ePropName"] == "Molar heat capacity at constant pressure, J/K/mol"
              and method["eMethodName"] == "Flow calorimetry", "different measurement")
        bath, = g["Constraint"]
        p, x = (v["VariableID"] for v in g["Variable"])
        check(bath["ConstraintID"]["ConstraintType"]["eTemperature"] == "Temperature, K"
              and bath["ConstraintPhaseID"]["eConstraintPhase"] == "Liquid"
              and bath["nConstraintValue"] == Decimal("313.15")
              and p["VariableType"]["ePressure"] == "Pressure, kPa"
              and x["VariableType"]["eComponentComposition"] == "Mole fraction" and x["RegNum"]["nOrgNum"] == i
              and all(v["VarPhaseID"]["eVarPhase"] == "Liquid" and v["nVarNumber"] == k
                      for k, v in enumerate(g["Variable"], 1)), "wrong capacity study conditions")
        rows = {}
        for row in g["NumValues"]:
            pressure, fraction = row["VariableValue"]
            check((pressure["nVarNumber"], fraction["nVarNumber"]) == (1, 2), "wrong coordinate order")
            if pressure["nVarValue"] == 100:
                z = Decimal(fraction["nVarValue"])
                check(0 <= z <= 1 and z not in rows, "invalid or duplicate composition")
                rows[z] = row
        check(len(rows) == count and 0 in rows and 1 in rows, "incomplete capacity panel")
        settings = dict(pair=[NAMES[i], NAMES[j]], T_K=313.15, pressure_Pa=100000,
                        fractions=[float(z) for z in sorted(rows) if 0 < z < 1])
        result[str(number)] = settings, rows, prop
    return result


def project(doc):
    return dict(panels={k: v[0] for k, v in records(doc).items()}, profiles=profiles(names=NAMES.values()))


def predict(inputs):
    result = {}
    for key, settings in inputs["panels"].items():
        rows = result[key] = []
        pair = settings["pair"]
        for x in settings["fractions"]:
            try:
                out = surface_response(pair, x, settings["pressure_Pa"], settings["T_K"],
                                       study.select(inputs["profiles"], pair))
            except DomainError as exc:
                rows.append(dict(x=x, refusal=exc.detail["cause"]))
            else:
                rows.append(dict(x=x, liquids=len(out["liquids"]),
                                 equilibrium=round(out["excess_Cp_J_mol_K"], 6),
                                 homogeneous=round(out["homogeneous"]["excess_Cp_J_mol_K"], 6)))
    return report(predictions=result, basis="Excess Cp in J/mol/K. Fixed pure surface profiles and contact "
                  "energies. Overall liquid feed. No pure or mixture heat capacities supplied.")


def errors(rows, prop, predictions):
    # x is the first component. The pure x=0 reference is the second.
    (b, db), *mixtures, (a, da) = study.measure(rows, prop, 1)
    result = []
    for x, (v, u), pred in zip(sorted(rows)[1:-1], mixtures, predictions, strict=True):
        check(float(x) == pred["x"], "misaligned feed")
        obs = v-x*a-(1-x)*b
        width = u+x*da+(1-x)*db
        residuals = {"zero": -obs}
        if "refusal" not in pred:
            for name in ("equilibrium", "homogeneous"):
                residuals[name] = Decimal(str(pred[name]))-obs
        result.append((residuals, width))
    return result


def summarize(panels):
    result = {}
    for name in ("equilibrium", "homogeneous", "zero"):
        groups = [[(d[name], u) for d, u in rows if name in d] for rows in panels.values()]
        all_errors = [e for group in groups for e, _ in group]
        result[name] = dict(returned=len(all_errors), hits=sum(abs(e) <= 3 for e in all_errors),
                            in_band=sum(abs(e) <= u for group in groups for e, u in group),
                            mae=float(mean(map(abs, all_errors))) if all_errors else None,
                            bias=float(mean(all_errors)) if all_errors else None,
                            equal_pair_mae=float(mean(mean(abs(e) for e, _ in group) for group in groups))
                            if all(groups) else None)
    return result


def passes(pooled):
    target, zero = pooled["equilibrium"], pooled["zero"]
    return (target["returned"] == zero["returned"] == 26 and target["hits"] >= 21
            and target["mae"] < zero["mae"] and target["equal_pair_mae"] < zero["equal_pair_mae"])


def score():
    doc = study.nap.paper(*SOURCE)
    inputs = study.locked(project(doc), INPUTS)
    predictions = study.locked(predict(inputs), FORECAST)["predictions"]
    panels = {k: errors(rows, prop, predictions[k]) for k, (_, rows, prop) in records(doc).items()}
    pooled = summarize(panels)
    return report(passed=passes(pooled), n=26, tolerance_J_mol_K=3, pooled=pooled,
                  panels={k: dict(pair=inputs["panels"][k]["pair"], n=len(rows),
                                  splits=sum(r.get("liquids") == 2 for r in predictions[k]),
                                  models=summarize({k: rows})) for k, rows in panels.items()},
                  basis="Excess Cp in J/mol/K relative to same-panel pure endpoints. Bias is forecast minus "
                        "observation. Compiler half-widths added by interval arithmetic at printed x. "
                        "Shared endpoints, no independence or joint confidence claim.")


def shape(settings, rows, prop, forecasts, tie):
    def band(v, u):
        return [float(v-u), float(v+u)]

    b, *mixtures, a = study.measure(rows, prop, 1)
    pair = settings["pair"]
    pure = {pair[0]: band(*a), pair[1]: band(*b)}
    check(all("equilibrium" in r for r in forecasts), "incomplete shape diagnostic")
    readings = [dict(x_first=x, Cp_J_mol_K=band(*value), excess_Cp_J_mol_K=r["equilibrium"])
                for x, value, r in zip(settings["fractions"], mixtures, forecasts, strict=True)]
    return capacity_shape(pair, settings["T_K"], settings["pressure_Pa"], pure, readings, tie_x_first=tie)


def diagnostic():
    doc = study.nap.paper(*SOURCE)
    inputs = study.locked(project(doc), INPUTS)
    frozen = study.locked(predict(inputs), FORECAST)["predictions"]
    results = {}
    for spacing in (.001, .0005):
        surfaces = profiles(spacing, names=BASE_FILES.keys() | set(NAMES.values()))
        split_terms, capacities = {}, {}
        for key, _, _, a, b, _ in study.PANELS["alcohol"]:
            pair = [a, b]
            state = surface_response(pair, .5, 101000, 323.15, study.select(surfaces, pair))
            terms = state["split_minus_uniform_J_mol"]
            split_terms[str(key)] = dict(pair=pair, terms_J_mol={k: round(v, 6) for k, v in terms.items()},
                                         delta_G_J_mol=round(sum(terms.values()), 6))
        forecasts = frozen if spacing == .001 else predict(dict(inputs, profiles=surfaces))["predictions"]
        for key, (s, rows, prop) in records(doc).items():
            pair = s["pair"]
            mid = surface_response(pair, .5, s["pressure_Pa"], s["T_K"], study.select(surfaces, pair))
            tie = [p["x_first"] for p in mid["liquids"]] if len(mid["liquids"]) == 2 else None
            predictions = forecasts[key]
            fit = shape(s, rows, prop, predictions, tie)
            metrics = summarize({key: errors(rows, prop, predictions)})["equilibrium"]
            capacities[key] = dict(pair=pair, hits=metrics["hits"], mae=metrics["mae"],
                                   shared=fit["shared_references"], free=fit["unrestricted_references"],
                                   midpoint_Cp_J_mol_K=round(mid["excess_Cp_J_mol_K"], 6),
                                   relaxation_J_mol_K=round(mid["relaxation_J_mol_K"], 6))
            if tie:
                capacities[key]["affine_inside_tie"] = dict(fit["tie"], x_first=[round(x, 6) for x in tie])
        results[str(spacing)] = dict(equimolar_323_K=split_terms, capacity_313_K=capacities)
    return report(spacing_e_A2=results, basis="Exposed diagnostic. Split minus uniform at x=0.5, 323.15 K "
                  "and 101 kPa. Capacity tests use the masked feeds at 313.15 K and 100 kPa. Fixed x, "
                  "absolute Cp intervals, shared pure endpoints or any affine reference. No phase inference.")


if __name__ == "__main__":
    mode, = sys.argv[1:]
    if mode == "predict":
        output = predict(study.trial.melt_window.document(sys.stdin))
    elif mode == "project":
        output = project(study.nap.paper(*SOURCE))
    elif mode == "score":
        output = score()
    elif mode == "diagnostic":
        output = diagnostic()
    else:
        raise SystemExit("expected project, predict, score or diagnostic")
    sys.stdout.buffer.write(study.trial.encode(output))

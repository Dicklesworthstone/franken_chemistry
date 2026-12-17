"""Separate charge-surface forecasts from exposed liquid diagnostics and response scoring."""
from decimal import Decimal
from math import log
from pathlib import Path
from statistics import mean
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import solvent_bath as bath
import solvent_cloud as prior
import solvent_ties as ties
from solvent_score import locked
from solvent_surfaces import ARCHIVE, profiles
from solvent_ties import CYCLO, METHANOL, identities, nap, tables, trial
from thermal_activity import _solute_models
from thermal_cloud import liquid_cloud
from thermal_estimates import DomainError, R, check, report
from thermal_surface import liquid_entropy, surface_cloud, surface_entropy, surface_liquid, surface_split

SOURCES = {
    "aromatic": ("10.1016/j.jct.2014.05.020", "f9ddd9324d4bb2c647f38f7dad788da341d890e0b3a6980b5dae6c4cb990eceb"),
    "alcohol": ("10.1021/je020149l", "ef47588ce402ae63eaab078c723154a35a9d03b8608ae98520ded8f55999c902"),
    "cloud": ("10.1016/j.fluid.2014.10.013", "e1cb7bd11eb16032618633d786a9958cbbf169987b972f572fb0578813961eac")}
IDS = {"aromatic": ["XLYOFNOQVPJJNP", "LFQSCWFLJHTTHZ", "UHOVQNZJYSORNB", "XDTMQSROBMDMFD"],
       "alcohol": ["LFQSCWFLJHTTHZ", "CSCPPACGZOOCGX", "TVMXDCGIABBOFY", "XDTMQSROBMDMFD",
                   "BDERNNFJNOPAEC", "IMNFDUFMRHMDMM"],
       "cloud": ["XDTMQSROBMDMFD", "OKKJLVBELUTLKV"]}
# ThermoML panel, first/second compound numbers, requested liquid members, row count.
PANELS = {"aromatic": [(2, 3, 4, "benzene", CYCLO, 15)],
          "alcohol": [(8, 1, 3, "ethanol", "octane", 20), (9, 1, 4, "ethanol", CYCLO, 20),
                      (11, 5, 3, "1-propanol", "octane", 20), (12, 5, 6, "1-propanol", "heptane", 22)],
          "cloud": [(5, 2, 1, METHANOL, CYCLO, 41)]}
INPUTS = "658e0c8fb215b8a78eb8261463c5cde051c5a7f360bfe127376d7d1d170f15b9"
FORECAST = "d00697b56d06c3e1abd1125e38c0d98cf6009a4ee6de05fb15868b6b257d1347"


def documents():
    return {name: nap.paper(*args) for name, args in SOURCES.items()}


def records(name, doc):
    check(len(doc["Compound"]) == len(IDS[name]) and identities(doc) == {
        i: c+"-UHFFFAOYSA-N" for i, c in enumerate(IDS[name], 1)}, "wrong contact study identities")
    result = {}
    for n, i, j, a, b, count in PANELS[name]:
        g, = (g for g in doc["PureOrMixtureData"] if g["nPureOrMixtureDataNumber"] == n)
        prop, = g["Property"]
        method = prop["Property-MethodID"]["PropertyGroup"]
        phase = "Liquid mixture 1" if name == "cloud" else "Liquid"
        check(trial.ids(g) == tuple(sorted((i, j))) and prop["nPropNumber"] == 1
              and prop["PropPhaseID"]["ePropPhase"] == phase, "wrong liquid pair or phase")
        if name == "cloud":
            check(trial.prop(g) == ("Liquid-liquid equilibrium temperature, K", "VISOBS"),
                  "different visual transition")
        else:
            check(trial.prop(g)[0] == "Excess molar enthalpy (molar enthalpy of mixing), kJ/mol"
                  and method["ExcessPartialApparentEnergyProp"]["eMethodName"] == "Flow calorimetry",
                  "different enthalpy operator")
        conditions = g.get("Constraint", [])
        variables = g["Variable"]
        if name == "aromatic":
            check(not conditions and len(variables) == 3 and len(g["NumValues"]) == 219
                  and variables[0]["VariableID"]["VariableType"]["eTemperature"] == "Temperature, K"
                  and variables[1]["VariableID"]["VariableType"]["ePressure"] == "Pressure, kPa",
                  "wrong aromatic grid")
            t, p = 298.2, 100000
        else:
            bath_values = {next(k for k in c["ConstraintID"]["ConstraintType"] if k.startswith("e")):
                           float(c["nConstraintValue"]) for c in conditions}
            expected = {"ePressure": 101.32} if name == "cloud" else {"eTemperature": 323.15, "ePressure": 101.}
            check(len(variables) == 1 and len(conditions) == len(expected) and bath_values == expected
                  and all(c["ConstraintID"]["ConstraintType"].get("ePressure", "Pressure, kPa") == "Pressure, kPa"
                          and c["ConstraintID"]["ConstraintType"].get("eTemperature", "Temperature, K")
                          == "Temperature, K" for c in conditions), "different pressure or temperature")
            t, p = expected.get("eTemperature"), round(expected["ePressure"]*1000)
        key = variables[-1]["VariableID"]
        check(key["RegNum"]["nOrgNum"] == i and key["VariableType"]["eComponentComposition"] == "Mole fraction"
              and all(v["VarPhaseID"]["eVarPhase"] == phase and v["nVarNumber"] == k
                      for k, v in enumerate(variables, 1)), "wrong composition coordinate")
        by_x = {}
        for row in g["NumValues"]:
            vals = row["VariableValue"]
            check([v["nVarNumber"] for v in vals] == list(range(1, len(variables)+1)), "variable order changed")
            if name == "aromatic" and [float(v["nVarValue"]) for v in vals[:2]] != [t, p/1000]:
                continue
            x = float(vals[-1]["nVarValue"])
            check(0 < x < 1 and x not in by_x, "duplicate or pure composition")
            by_x[x] = row
        check(len(by_x) == count, "missing temperature or heat rows")
        result[str(n)] = (dict(pair=[a, b], T_K=t, pressure_Pa=p, fractions=sorted(by_x)), by_x, prop)
    return result


def project(docs):
    panels = {name: {k: v[0] for k, v in records(name, doc).items()} for name, doc in docs.items()}
    return dict(panels=panels, profiles=profiles(), parameters=tables(), bracket_K=[180, 420])


def select(data, pair):
    return {k: data[k] for k in pair}


def predict(inputs):
    result = {}
    for name, panels in inputs["panels"].items():
        result[name] = {}
        for panel, settings in panels.items():
            pair, t, p = (settings[k] for k in ("pair", "T_K", "pressure_Pa"))
            surfaces = select(inputs["profiles"], pair)
            arms = result[name][panel] = {}
            for arm in (("surface", "dortmund", "lle") if name == "cloud" else
                        ("surface", "ideal", "original", "dortmund")):
                rows = arms[arm] = []
                if arm in ties.ARMS:
                    inv = prior.assignments(arm) if name == "cloud" else bath.counts(arm)
                    params, inv = inputs["parameters"][arm], select(inv, pair)
                    if name != "cloud":
                        _, bulk = _solute_models(pair, inv, params)
                        energy = bulk.at(t)
                for x in settings["fractions"]:
                    try:
                        if name == "cloud":
                            args = (pair, p, x, inputs["bracket_K"])
                            out = (surface_cloud(pair, x, p, inputs["bracket_K"], surfaces) if arm == "surface"
                                   else liquid_cloud(*args, inv, params))
                            value = out["cloud_K"]
                        elif arm == "surface":
                            value = surface_liquid(dict(zip(pair, [x, 1-x], strict=True)), p, t,
                                                   surfaces)["excess_H_J_mol"]
                        else:
                            value = 0. if arm == "ideal" else energy([x, 1-x])[1]
                        rows.append(dict(estimate=round(value, 6)))
                    except DomainError as error:
                        rows.append(dict(refusal=error.detail["cause"]))
    return report(predictions=result, basis="Homogeneous excess heat in J/mol or liquid onset in K. "
                  "No visible detection model or pressure correction. No outcome values supplied.")


def measure(rows, prop, scale):
    uncertainty = prop["CombinedUncertainty"]
    check(uncertainty["nCombUncertLevOfConfid"] == 95, "different uncertainty level")
    observed = []
    for x in sorted(rows):
        field, = rows[x]["PropertyValue"]
        u = field["CombinedUncertainty"]
        v, d = (Decimal(q)*scale for q in (field["nPropValue"], u["nCombExpandUncertValue"]))
        check(field["nPropNumber"] == 1 and v.is_finite() and d.is_finite() and d > 0
              and u["nCombUncertAssessNum"] == uncertainty["nCombUncertAssessNum"], "wrong observation or band")
        observed.append((v, d))
    return observed


def compare(observed, predictions, tolerance):
    shared = set(range(len(observed)))
    values = {}
    for arm, rows in predictions.items():
        errors = {i: Decimal(str(r["estimate"]))-v for i, ((v, _), r) in
                  enumerate(zip(observed, rows, strict=True)) if "refusal" not in r}
        shared.intersection_update(errors)
        values[arm] = errors
    check(observed and len(values) > 1 and "surface" in values, "missing forecast or control")
    results = {}
    for arm, errors in values.items():
        results[arm] = dict(n=len(observed), returned=len(errors),
                            hits=sum(abs(e) <= tolerance for e in errors.values()),
                            in_band=sum(abs(e) <= observed[i][1] for i, e in errors.items()),
                            mae=float(mean(map(abs, errors.values()))) if errors else None,
                            bias=float(mean(errors.values())) if errors else None,
                            shared_mae=float(mean(abs(errors[i]) for i in shared)) if shared else None)
    target = results["surface"]
    passed = (target["returned"] == len(observed) and 5*target["hits"] >= 4*len(observed)
              and len(shared) > 0 and all(target["shared_mae"] < r["shared_mae"]
                                         for arm, r in results.items() if arm != "surface"))
    return dict(models=results, common=len(shared), tolerance=tolerance, passed=passed)


def score():
    docs = documents()
    inputs = locked(project(docs), INPUTS)
    forecasts = locked(predict(inputs), FORECAST)["predictions"]
    results = {}
    for name, doc in docs.items():
        panels, measured, pooled = {}, [], {}
        threshold = 5 if name == "cloud" else 200
        for panel, (settings, rows, prop) in records(name, doc).items():
            obs = measure(rows, prop, 1 if name == "cloud" else 1000)
            forecasts_here = forecasts[name][panel]
            panels[panel] = dict(pair=settings["pair"], **compare(obs, forecasts_here, threshold))
            measured.extend(obs)
            for arm, pts in forecasts_here.items():
                pooled.setdefault(arm, []).extend(pts)
        results[name] = dict(panels=panels, pooled=compare(measured, pooled, threshold))
    return report(sources=SOURCES, surface_archive_sha256=ARCHIVE, inputs_sha256=INPUTS,
                  forecast_sha256=FORECAST, studies=results,
                  basis="Heat in J/mol, cloud temperature in K. Signed bias is forecast minus observation. "
                        "Refusals miss. MAE uses returned estimates. Locally masked, no independent custody. "
                        "Secondary alcohol abstract exposed sign and maximum range. Some molecules shared "
                        "with the published infinite-dilution fit. No training exclusion or admission.")


def split_summary(points, pair, p, surfaces):
    witnesses = []
    for x, t in points:
        w = surface_split(pair, x, p, t, surfaces)["witness"]
        if w:
            witnesses.append(w)
    return dict(n=len(points), lower=len(witnesses),
                largest_gain_J_mol=round(max((-w["delta_G_J_mol"] for w in witnesses), default=0.), 4),
                enthalpy_favors_split=sum(w["delta_H_J_mol"] < 0 for w in witnesses),
                entropy_opposes_split=sum(w["delta_S_J_mol_K"] < 0 for w in witnesses))


def layer_errors(inputs):
    """Nominal chemical potential errors. Keep the earlier uncertainty analysis separate."""
    panels, _ = ties.observations(nap.paper(ties.DOI, ties.SOURCE))
    results = {}
    for n, rows in panels.items():
        t = (ties.CONTRAST | ties.BATHS)[n][0]
        alkane, aromatic = (CYCLO, ties.TOLUENE) if n == 1 else (ties.ISO, ties.XYLENE)
        keys = [alkane, aromatic, METHANOL]
        surfaces = select(inputs["profiles"], keys)
        result = results[str(n)] = {}
        for arm in ("surface", *ties.ARMS):
            if arm != "surface":
                at, _ = _solute_models(keys, ties.counts(arm, contrast=n == 1), inputs["parameters"][arm])
                groups = at(t)
            gaps = []
            for u, (x, y, v), _ in rows:
                if not x:
                    continue
                mu = []
                for a, b in [(u, x), (v, y)]:
                    fractions = list(map(float, [a, b, 1-a-b]))
                    if arm == "surface":
                        z = dict(zip(keys, fractions, strict=True))
                        out = surface_liquid(z, 101300, t, surfaces)
                        ln = [out["ln_gamma"][key] for key in keys]
                    else:
                        ln = groups.log_gamma(fractions, t)
                    mu.append([R*t*(log(f)+l) for f, l in zip(fractions, ln, strict=True)])
                gaps.append([abs(a-b) for a, b in zip(*mu, strict=True)])
            result[arm] = dict(n=len(gaps), mean_abs_gap_J_mol=round(mean(map(mean, gaps)), 4),
                               mean_by_species={k: round(mean(column), 4)
                                                for k, column in zip(keys, zip(*gaps, strict=True), strict=True)})
    return results


def diagnostic():
    docs = documents()
    inputs = locked(project(docs), INPUTS)
    old = nap.paper(prior.DOI, prior.SOURCE)
    feeds = locked(prior.project(old), prior.INPUTS)
    obs = prior.observations(old, feeds)
    contrasts, combined = {}, []
    for name, xs in feeds["methanol_fractions"].items():
        pair = [METHANOL, name]
        q = select(inputs["profiles"], pair)
        forecasts = []
        for x in xs:
            try:
                out = surface_cloud(pair, x, 100000, [180, 420], q)
                forecasts.append(dict(cloud_K=round(out["cloud_K"], 6)))
            except DomainError as error:
                forecasts.append(dict(refusal=error.detail["cause"]))
        pairs = list(zip(obs[name], forecasts, strict=True))
        combined.extend(pairs)
        contrasts[name] = prior.metrics(pairs)
    contrasts["all"] = prior.metrics(combined)
    splits, entropy, controls = {}, {}, {}
    for name, doc in docs.items():
        for panel, (settings, rows, prop) in records(name, doc).items():
            p, pair, t = (settings[k] for k in ("pressure_Pa", "pair", "T_K"))
            q = select(inputs["profiles"], pair)
            xs = settings["fractions"]
            if name == "cloud":
                readings = measure(rows, prop, 1)
                for label, sign in (("reported", 0), ("upper", 1)):
                    points = [(x, float(v+sign*d)) for x, (v, d) in zip(xs, readings, strict=True)]
                    splits[label] = split_summary(points, pair, p, q)
            else:
                splits[panel] = split_summary([(x, t) for x in xs], pair, p, q)
                bands = measure(rows, prop, 1000)
                tests = {}
                controls[panel] = {}
                for scale in (1, 2):
                    readings = [dict(x_first=x, excess_H_J_mol=[float(v-scale*d), float(v+scale*d)])
                                for x, (v, d) in zip(xs, bands, strict=True)]
                    out = surface_entropy(pair, p, t, q, readings)
                    tests[str(scale)] = dict(blocked=out["blocked_feeds"],
                        radius_J_mol_K=round(out["minimum_entropy_radius_J_mol_K"], 6))
                    comparison = controls[panel][str(scale)] = {}
                    for arm in ("ideal", "original", "dortmund"):
                        args = {} if arm == "ideal" else dict(counts=select(bath.counts(arm), pair),
                                                               parameters=inputs["parameters"][arm])
                        control = liquid_entropy(pair, p, t, readings, **args)
                        comparison[arm] = dict(blocked=control["blocked_feeds"],
                            radius_J_mol_K=round(control["minimum_entropy_radius_J_mol_K"], 6))
                entropy[panel] = tests
    return report(trejo=contrasts, dechambre=layer_errors(inputs), splits=splits, entropy=entropy,
                  entropy_controls=controls,
                  basis="Post-reveal diagnostics. Nominal layer gaps give equal weight to each species "
                        "and each interior tie line. Grid splits are feasible alternatives within the model. "
                        "Cloud upper uses each reported expanded uncertainty. No calibration or optical model.")


if __name__ == "__main__":
    mode, = sys.argv[1:]
    if mode == "project":
        result = project(documents())
    elif mode == "predict":
        result = predict(trial.melt_window.document(sys.stdin))
    elif mode == "score":
        result = score()
    elif mode == "diagnostic":
        result = diagnostic()
    else:
        raise SystemExit("expected project, predict, score or diagnostic")
    sys.stdout.buffer.write(trial.encode(result))

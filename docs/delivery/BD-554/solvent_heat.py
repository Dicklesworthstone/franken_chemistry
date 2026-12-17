"""Local historical test of crystal-free solvent transfer heats at fixed T and P."""
from collections import defaultdict
from decimal import Decimal
from pathlib import Path
from statistics import mean
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import solvent_trial as plan
from solvent_score import locked
from solvent_trial import activity, trial
from thermal_estimates import check, report

DOI = "10.1016/j.jct.2009.06.001"
SOURCE = "c06414eefc8c8413694bb4a6c644f1a4286328136b9264f722f7f295aa0f80a2"
SOLUTES = {4: ("biphenyl", "ZUOUZKKEUPVFJK", 2), 5: ("o-terphenyl", "OIAQMFOKAXHPNH", 3),
           6: ("m-terphenyl", "YJTKZCDBKVTVBY", 3)}
SOLVENTS = {9: ("heptane", "IMNFDUFMRHMDMM", 7*12.011+16*1.008, {"CH3": 2, "CH2": 5}),
            1: ("benzene", "UHOVQNZJYSORNB", 6*12.011+6*1.008, {"ACH": 6})}
GROUPS = {17: (4, 9), 21: (5, 9), 25: (6, 9), 29: (4, 1), 31: (5, 1), 33: (6, 1)}
ARMS = ("ideal", "integral", "partial")
T = 298.15


def records(doc):
    """Only molality is read from numerical rows here. Never take derived mixing heats."""
    ids = {c["RegNum"]["nOrgNum"]: c["sStandardInChIKey"] for c in doc["Compound"]}
    check(len(ids) == len(doc["Compound"]) and all(ids[i] == row[1]+"-UHFFFAOYSA-N"
          for i, row in (SOLVENTS | SOLUTES).items()), "different transfer molecules")
    rows = {}
    for g in doc["PureOrMixtureData"]:
        n = g["nPureOrMixtureDataNumber"]
        if n not in GROUPS:
            continue
        i, j = GROUPS[n]
        field, = g["Property"]
        variable, = g["Variable"]
        conditions = {next(v for k, v in c["ConstraintID"]["ConstraintType"].items() if k.startswith("e")):
                      c["nConstraintValue"] for c in g["Constraint"]}
        check(trial.ids(g) == tuple(sorted((i, j))) and len(g["Constraint"]) == 2
              and conditions == {"Pressure, kPa": 101, "Temperature, K": Decimal("298.15")}
              and trial.prop(g)[0] == "Molar enthalpy of solution, kJ/mol"
              and field["RefPhaseID"]["eRefPhase"] == "Crystal"
              and field["eRefStateType"] == "Pure solute at the same temperature and pressure"
              and field["PropPhaseID"]["ePropPhase"] == "Liquid"
              and [r["nOrgNum"] for r in field["Solvent"]["RegNum"]] == [j]
              and variable["VariableID"]["VariableType"]["eComponentComposition"] == "Molality, mol/kg"
              and variable["VariableID"]["RegNum"]["nOrgNum"] == i
              and variable["VarPhaseID"]["eVarPhase"] == "Liquid", "different solution heat convention")
        points = {}
        for p in g["NumValues"]:
            item, = p["VariableValue"]
            b = float(item["nVarValue"])
            check(item["nVarNumber"] == variable["nVarNumber"] and 0 < b < 1 and b not in points,
                  "ambiguous molality")
            points[b] = (g, p)
        check(len(points) == 3 and (i, j) not in rows, "expected three solution heat rows")
        rows[i, j] = sorted(points.items())
    check(rows.keys() == set(GROUPS.values()), "missing solution heat series")
    return {(i, j, rank): row for (i, j), series in sorted(rows.items()) for rank, row in enumerate(series, 1)}


def project(doc):
    check(__debug__, "keep the published parameter checks enabled")
    sys.path.insert(0, str(HERE.parents[1] / "lab-notebook/thermal-memory/extension"))
    from crystal_score import activity_inputs

    params = activity_inputs(dict(CH3="[1]CH2", CH2="[1]CH2", ACH="[3]ACH", AC="[3]ACH"))
    return dict(conditions=[[*key, b] for key, (b, _) in records(doc).items()], parameters=params)


def heats(i, j, b, parameters):
    """Heat of mixing per mole of solute vs adding another infinitesimal amount."""
    solute, _, rings = SOLUTES[i]
    solvent, _, mass, groups = SOLVENTS[j]
    # Each link between two rings replaces two aromatic hydrogens.
    links = 2*(rings-1)
    counts = {solute: {"ACH": 6*rings-links, "AC": links}, solvent: groups}
    model, bulk = activity.group_models([solute, solvent], counts, parameters)
    x = b/(b+1000/mass)
    z = [x, 1-x]
    profile = bulk.at(T)
    activity.check_binary_tangent(x, model, T, profile)
    return dict(ideal=0., integral=profile(z)[1]/(1000*x),
                partial=activity._partial_excess_heat(model, z, T)/1000)


def predict(inputs):
    raw = {(i, j, rank): heats(i, j, b, inputs["parameters"]) for i, j, rank, b in inputs["conditions"]}
    check(len(raw) == len(inputs["conditions"]) == 18, "incomplete solution heat panel")
    predictions = []
    for i in SOLUTES:
        for rank in (1, 2, 3):
            a, b = raw[i, 9, rank], raw[i, 1, rank]
            predictions.append(dict(key=[i, rank], kJ_mol={k: round(a[k]-b[k], 9) for k in ARMS}))
    return report(predictions=predictions, basis="Heptane minus benzene at each solvent's stated molality. "
                  "Per mole solute. The same initial crystal at the same pressure and temperature cancels.")


INPUTS = "cb54c05babfb78a2477097df8bb3a53f32fac16c897f581ed7c3ee4b3932bdb8"
FORECAST = "fd867ad96d829cd5ac76b0fe351a9a3c78604f46a5af11518c68723a712c0ea1"


def observation(row):
    g, p = row
    field, = p["PropertyValue"]
    check(g["Property"][0]["CombinedUncertainty"]["nCombUncertLevOfConfid"] == 95,
          "unexpected heat uncertainty convention")
    error = field["CombinedUncertainty"]["nCombExpandUncertValue"]
    check(error >= 0, "negative expanded uncertainty")
    trial.value(g, p)  # Check the property index before taking the decimal difference.
    return Decimal(field["nPropValue"]), Decimal(error)


def metrics(predictions, records_by_key):
    errors, signs = defaultdict(list), {}
    for pred in predictions:
        i, rank = pred["key"]
        a, da = observation(records_by_key[i, 9, rank][1])
        b, db = observation(records_by_key[i, 1, rank][1])
        target = a-b
        for arm, estimate in pred["kJ_mol"].items():
            error = Decimal(str(estimate))-target
            errors[arm].append((i, float(error), abs(error) <= da+db))
            signs.setdefault((arm, i), []).append((estimate, target))
    result = {}
    for arm in ARMS:
        rows = errors[arm]
        miss = {name: mean(e for k, e, _ in rows if k == i) for i, (name, _, _) in SOLUTES.items()}
        correct = sum(sum(a for a, _ in signs[arm, i])*float(sum(b for _, b in signs[arm, i])) > 0
                      for i in SOLUTES)
        within = sum(abs(e) <= 1 for _, e, _ in rows)
        mae = mean(abs(e) for _, e, _ in rows)
        result[arm] = dict(n=len(rows), within_1_kJ_mol=within, in_difference_band=sum(ok for _, _, ok in rows),
                           MAE_kJ_mol=mae, worst_kJ_mol=max(abs(e) for _, e, _ in rows),
                           mean_signed_error_kJ_mol=miss, correct_mean_signs=correct)
        if arm == "integral":
            result[arm]["passed"] = (len(rows) == 9 and within >= 8 and correct == 3
                                     and mae <= 1 and mae < result["ideal"]["MAE_kJ_mol"])
    return result


def score():
    doc = plan.paper(DOI, SOURCE)
    inputs = locked(project(doc), INPUTS)
    forecast = locked(predict(inputs), FORECAST)
    return report(source=DOI, projection_sha256=INPUTS, forecast_sha256=FORECAST,
                  scores=metrics(forecast["predictions"], records(doc)),
                  basis="Local test. Rank within solvent pairs nearby measurements for bookkeeping only. "
                        "Difference bands sum expanded widths. No independent custody or simultaneous confidence.")


if __name__ == "__main__":
    mode, = sys.argv[1:]
    if mode == "project":
        out = project(plan.paper(DOI, SOURCE))
    elif mode == "predict":
        out = predict(trial.melt_window.document(sys.stdin))
    elif mode == "score":
        out = score()
    else:
        raise SystemExit("expected project, predict or score")
    sys.stdout.buffer.write(trial.encode(out))

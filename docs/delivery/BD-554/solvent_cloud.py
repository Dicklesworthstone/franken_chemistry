"""Trejo et al. binary liquid coexistence. Keep every measured temperature outside the projection."""
from decimal import Decimal
from itertools import accumulate
from pathlib import Path
from statistics import mean
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from solvent_score import locked
from solvent_ties import ARMS, CYCLO, METHANOL, counts, identities, nap, tables, trial
from thermal_cloud import liquid_cloud
from thermal_estimates import DomainError, check, report

DOI = "10.1021/je0505321"
SOURCE = "a4bce9fe3307736e7d315fdf38022390eb932cfe8510871b21dd57bcff3517ba"
INPUTS = "0812aa5612a1f882ec29628b1c192dff58eaa7a153c287ff4cf5bd1dcb1b3fa0"
FORECAST = "06c697a2a03ac7bbc69277ae5ac6e965e246e221264763b1b78e1ebd5d3f2f5a"
IDS = ["OKKJLVBELUTLKV", "VLKZOEOYAKHREP", "AFABGHUZZDYHJO", "HNRMPXKDFBEGFZ",
       "ZFFMLCVRJBZUDZ", "XDTMQSROBMDMFD", "PFEOZHBOMNWTJB"]
SOLVENTS = ["hexane", "2-methylpentane", "2,2-dimethylbutane", "2,3-dimethylbutane", CYCLO, "3-methylpentane"]
SIZES = [14, 11, 12, 12, 11, 11]


def assignments(arm):
    base = counts(arm, contrast=True)
    methylpentane = {"CH3": 3, "CH2": 2, "CH": 1}
    return {METHANOL: base[METHANOL], CYCLO: base[CYCLO],
            "hexane": {"CH3": 2, "CH2": 4},
            "2-methylpentane": methylpentane, "3-methylpentane": methylpentane,
            "2,2-dimethylbutane": {"CH3": 4, "CH2": 1, "C": 1},
            "2,3-dimethylbutane": {"CH3": 4, "CH": 2}}


def project(doc):
    check(len(doc["Compound"]) == len(IDS) and identities(doc) == {
        i: k+"-UHFFFAOYSA-N" for i, k in enumerate(IDS, 1)}, "wrong cloud species")
    feeds = {}
    for group, name, count in zip(doc["PureOrMixtureData"], SOLVENTS, SIZES, strict=True):
        i = len(feeds)+1
        check(group["nPureOrMixtureDataNumber"] == i and trial.ids(group) == (1, i+1),
              "wrong cloud pair")
        var, = group["Variable"]
        prop, = group["Property"]
        bath, = group["Constraint"]
        method = prop["Property-MethodID"]["PropertyGroup"]["PhaseTransition"]
        check(var["VariableID"]["RegNum"]["nOrgNum"] == 1
              and var["VariableID"]["VariableType"]["eComponentComposition"] == "Mole fraction"
              and var["VarPhaseID"]["eVarPhase"] == prop["PropPhaseID"]["ePropPhase"] == "Liquid mixture 1"
              and method["ePropName"] == "Liquid-liquid equilibrium temperature, K"
              and method["sMethodName"].startswith("VISOBS:") and prop["nPropNumber"] == 1
              and bath["ConstraintID"]["ConstraintType"]["ePressure"] == "Pressure, kPa"
              and bath["nConstraintValue"] == 100, "wrong cloud method, layer, units or pressure")
        points = []
        for row in group["NumValues"]:
            value, = row["VariableValue"]
            x = float(value["nVarValue"])
            check(value["nVarNumber"] == var["nVarNumber"] and 0 < x < 1 and x not in points,
                  "invalid or duplicate methanol fraction")
            points.append(x)
        check(len(points) == count, "incomplete coexistence curve")
        feeds[name] = sorted(points)
    return dict(methanol_fractions=feeds, pressure_Pa=100000, bracket_K=[180, 420], parameters=tables())


def predict(inputs):
    forecasts = {}
    for arm in ARMS:
        inventory = assignments(arm)
        curves = forecasts[arm] = {}
        for name in SOLVENTS:
            pair = [METHANOL, name]
            curve = curves[name] = []
            for x in inputs["methanol_fractions"][name]:
                try:
                    out = liquid_cloud(pair, inputs["pressure_Pa"], x, inputs["bracket_K"],
                                       {k: inventory[k] for k in pair}, inputs["parameters"][arm])
                    curve.append(dict(cloud_K=round(out["cloud_K"], 6)))
                except DomainError as error:
                    curve.append(dict(refusal=error.detail["cause"]))
    return report(predictions=forecasts,
                  basis="Methanol mole fractions in ascending order by solvent. Cooling onset at 100 kPa. "
                        "Liquid equilibrium only. No visible cloud or kinetic model.")


def observations(doc, inputs):
    result = {}
    for group, name in zip(doc["PureOrMixtureData"], SOLVENTS, strict=True):
        u = group["Property"][0]["CombinedUncertainty"]
        check(u["nCombUncertLevOfConfid"] == 95 and u["nCombUncertAssessNum"] == 1,
              "wrong cloud uncertainty convention")
        rows = {}
        for row in group["NumValues"]:
            value, = row["PropertyValue"]
            t = Decimal(value["nPropValue"])
            unc = value["CombinedUncertainty"]
            width = Decimal(unc["nCombExpandUncertValue"])
            x = float(row["VariableValue"][0]["nVarValue"])
            check(value["nPropNumber"] == 1 and unc["nCombUncertAssessNum"] == 1
                  and t.is_finite() and 0 < width < t and x not in rows, "invalid cloud reading")
            rows[x] = (t, width)
        check(sorted(rows) == inputs["methanol_fractions"][name], "cloud compositions changed")
        result[name] = [rows[x] for x in sorted(rows)]
    return result


def metrics(rows):
    errors = []
    hits = bands = 0
    for (t, width), point in rows:
        if "refusal" in point:
            continue
        error = Decimal(str(point["cloud_K"]))-t
        errors.append(error)
        hits += abs(error) <= 5
        bands += abs(error) <= width
    return dict(n=len(rows), covered=len(errors), refused=len(rows)-len(errors),
                within_5_K=hits, in_band=bands,
                covered_mae_K=float(mean(map(abs, errors))) if errors else None,
                covered_bias_K=float(mean(errors)) if errors else None)


def score():
    doc = nap.paper(DOI, SOURCE)
    inputs = locked(project(doc), INPUTS)
    preds = locked(predict(inputs), FORECAST)["predictions"]
    observed = observations(doc, inputs)
    result = {}
    for arm in ARMS:
        pairs, shared, total = {}, [], []
        for name in SOLVENTS:
            rows = list(zip(observed[name], preds[arm][name], strict=True))
            pairs[name] = metrics(rows)
            total.extend(rows)
            shared.extend(row for i, row in enumerate(rows)
                          if all("cloud_K" in preds[m][name][i] for m in ARMS))
        result[arm] = dict(metrics(total), shared=metrics(shared), pairs=pairs)
    primary = result["lle"]
    passed = (primary["covered"] == 71 and primary["within_5_K"] >= 57
              and primary["shared"]["n"] > 0
              and all(primary["shared"]["covered_mae_K"] < result[k]["shared"]["covered_mae_K"]
                      for k in ("original", "dortmund")))
    return report(source=DOI, source_sha256=SOURCE, inputs_sha256=INPUTS, forecast_sha256=FORECAST,
                  models=result, passed=passed,
                  basis="All 71 observations. Refusals miss. Error and prediction minus measurement bias "
                        "on returned rows only. Methanol compositions supplied. No evidence of independent "
                        "custody or training exclusion. Positional isomers have different measurement grids.")


def common_curve(intervals):
    """Exact hit ceiling for one unimodal temperature curve on the given x grid."""
    groups = {}
    for x, low, high in intervals:
        check(low <= high, "reversed cloud interval")
        groups.setdefault(x, []).append((low, high))
    check(groups, "empty cloud curve")
    batches = [groups[x] for x in sorted(groups)]
    # The smallest unimodal majorant of the lower bounds is the lesser
    # of the two running maxima. A uniform expansion lowers this envelope
    # and raises the upper bounds by the very same amount.
    lows = [max(a for a, _ in batch) for batch in batches]
    highs = [min(b for _, b in batch) for batch in batches]
    rise = list(accumulate(lows, max))
    fall = list(accumulate(reversed(lows), max))[::-1]
    extra = max(0, max(min(a, b)-c for a, b, c in zip(rise, fall, highs, strict=True)))/2
    # Rounding every chosen height down to the nearest interval endpoint
    # preserves order and every hit. Tied x values get a single height.
    grid = sorted({v for batch in batches for pair in batch for v in pair})
    up = down = [0]*len(grid)
    for batch in batches:
        counts = [sum(a <= v <= b for a, b in batch) for v in grid]
        rising = accumulate(up, max)
        falling = list(accumulate((max(a, b) for a, b in zip(reversed(up), reversed(down), strict=True)), max))
        up = [p+n for p, n in zip(rising, counts, strict=True)]
        down = [p+n for p, n in zip(reversed(falling), counts, strict=True)]
    return dict(n=len(intervals), unique_x=len(groups), ceiling=max(max(up), max(down)),
                extra_half_width_K=float(extra))


def shape():
    doc = nap.paper(DOI, SOURCE)
    inputs = locked(project(doc), INPUTS)
    obs = observations(doc, inputs)
    isomers = [k for k in SOLVENTS if k != CYCLO]
    methyl = [k for k in isomers if k.endswith("methylpentane")]
    a, b = methyl
    for arm in ARMS:
        inventory = assignments(arm)
        check(inventory[a] == inventory[b], "the methylpentane group identity has changed")

    def limits(names):
        rows = [(z, t, u) for k in names for z, (t, u) in zip(inputs["methanol_fractions"][k], obs[k], strict=True)]
        return dict(printed=common_curve([(x, t-u, t+u) for x, t, u in rows]),
                    five_K=common_curve([(x, t-5, t+5) for x, t, _ in rows]),
                    minimum_uniform_error_K=common_curve([(x, t, t) for x, t, _ in rows])["extra_half_width_K"])

    return report(source=DOI, source_sha256=SOURCE, methylpentanes=limits(methyl), all_acyclic=limits(isomers),
                  separate={k: limits([k]) for k in SOLVENTS},
                  basis="Post-reveal ceiling. At each temperature a single miscibility gap is an interval "
                        "of feeds, so a single cooling onset curve must be unimodal. The two methylpentanes "
                        "have identical group counts. Pooling all acyclic isomers tests a stronger formula-only "
                        "assumption. Exact feed coordinates. No identity-specific parameters inferred.")


if __name__ == "__main__":
    mode, = sys.argv[1:]
    if mode == "project":
        result = project(nap.paper(DOI, SOURCE))
    elif mode == "predict":
        result = predict(trial.melt_window.document(sys.stdin))
    elif mode == "score":
        result = score()
    elif mode == "shape":
        result = shape()
    else:
        raise SystemExit("expected project, predict, score or shape")
    sys.stdout.buffer.write(trial.encode(result))

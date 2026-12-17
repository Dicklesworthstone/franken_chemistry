"""Locked liquid Cp transfers from 100 kPa and 5 MPa, with and without pure calorimetry."""
from decimal import Decimal
from pathlib import Path
from statistics import mean
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import solvent_capacity as capacity
import solvent_phase as phase
from solvent_capacity import NAMES, SOURCE, study
from thermal_entropy import tie_compression
from thermal_estimates import check, report
from thermal_pressure import calorimetry_average, mixture_calorimetry, pressure_calorimetry, pressure_closure, tie_volume

TEMPS = [293.15, 313.15, 333.15]
PRESSURES = (100, 1000, 2000, 5000, 10000, 15000, 20000)  # kPa
TARGETS = PRESSURES[3:]
MASSES = {"ethanol": 46.069, "cyclohexane": 84.162, "1-hexene": 84.162}
PANELS = {"10": (3, 1, 3), "12": (3, 2, 5)}
ARMS = ("density", "additive", "constant")
SECOND_ARMS = ("excess", "pure", "density", "constant")
INPUTS = "21d3df15bf9a17215f06dceeaf160c86714b1f445e553596453958abab8e474b"
FORECAST = "548ebce5c79ef9f8ce0e23fa0314550bd8e3975bb893355ce076cd09c0ff9269"
SECOND_INPUTS = "745c6bf4bd3fbf889c22551e33fae16b298362b82ba40b68a1bcb4d4aa215b0a"
SECOND_FORECAST = "be4c1c595a2af2a7e1ed6a625f564831682e9600088070e19aba0e42193c331c"
TEMPERATURES = tuple(Decimal(str(t)) for t in TEMPS)


def source():
    return study.nap.paper(*SOURCE)


def density(doc, number, i, j=None, *, levels=PRESSURES):
    g, = (r for r in doc["PureOrMixtureData"] if r["nPureOrMixtureDataNumber"] == number)
    prop, = g["Property"]
    method = prop["Property-MethodID"]["PropertyGroup"]["VolumetricProp"]
    axes = [("eTemperature", "Temperature, K"), ("ePressure", "Pressure, kPa")]
    if j is not None:
        axes.append(("eComponentComposition", "Mole fraction"))
        check(g["Variable"][-1]["VariableID"]["RegNum"]["nOrgNum"] == i, "reversed density coordinate")
    check(study.trial.ids(g) == ((i,) if j is None else tuple(sorted([i, j])))
          and method["ePropName"] == "Mass density, kg/m3" and method["sMethodName"] == "by calculation"
          and prop["nPropNumber"] == 1 and prop["ePresentation"] == "Direct value, X"
          and prop["PropPhaseID"]["ePropPhase"] == "Liquid" and not g.get("Constraint")
          and len(g["Variable"]) == len(axes), "different density observable or components")
    for k, (v, (key, name)) in enumerate(zip(g["Variable"], axes, strict=True), 1):
        check(v["VariableID"]["VariableType"][key] == name and v["nVarNumber"] == k
              and v["VarPhaseID"]["eVarPhase"] == "Liquid", "invalid density axis")
    rows = {}
    for r in g["NumValues"]:
        fields = r["VariableValue"]
        check([v["nVarNumber"] for v in fields] == list(range(1, 1+len(axes))), "density coordinate order")
        t, p = (v["nVarValue"] for v in fields[:2])
        if t in TEMPERATURES and p in levels:
            x = None if j is None else fields[2]["nVarValue"]
            key = (x, p, t)
            check(key not in rows and (j is None or 0 < x < 1), "ambiguous density row")
            rows[key] = r
    by_x = {}
    for (x, p, t), (v, u) in zip(sorted(rows), study.measure(rows, prop, 1), strict=True):
        check(v > u, "nonpositive density band")
        by_x.setdefault(x, {})[p, t] = [float(v-u), float(v+u)]
    check(by_x and all(len(values) == len(levels)*len(TEMPS) for values in by_x.values()),
          "incomplete pressure or temperature grid")
    return {x: [dict(pressure_Pa=1000*p, density_kg_m3=[values[p, t] for t in TEMPERATURES])
                for p in levels] for x, values in by_x.items()}


def mixture(doc, key, p):
    """Use capacity.records to verify the panel identity and the shared variable definitions."""
    g, = (r for r in doc["PureOrMixtureData"] if r["nPureOrMixtureDataNumber"] == int(key))
    rows = {}
    for r in g["NumValues"]:
        pressure, fraction = r["VariableValue"]
        if pressure["nVarValue"] == p:
            x = Decimal(fraction["nVarValue"])
            check(0 <= x <= 1 and x not in rows, "ambiguous Cp coordinate")
            rows[x] = r
    check(len(rows) == 11 and 0 in rows and 1 in rows, "incomplete high pressure Cp panel")
    return rows


def pure_readings(doc, i, levels, temperature):
    g, = (r for r in doc["PureOrMixtureData"] if r["nPureOrMixtureDataNumber"] == 2*i)
    prop, = g["Property"]
    method = prop["Property-MethodID"]["PropertyGroup"]["HeatCapacityAndDerivedProp"]
    check(study.trial.ids(g) == (i,) and prop["nPropNumber"] == 1 and prop["ePresentation"] == "Direct value, X"
          and prop["PropPhaseID"]["ePropPhase"] == "Liquid"
          and method["ePropName"] == "Molar heat capacity at constant pressure, J/K/mol"
          and method["eMethodName"] == "Flow calorimetry", "wrong pure calorimetry")
    axes = [("ePressure", "Pressure, kPa")]
    if i == 1:
        temp, = g["Constraint"]
        check(temp["ConstraintID"]["ConstraintType"]["eTemperature"] == "Temperature, K"
              and temp["ConstraintPhaseID"]["eConstraintPhase"] == "Liquid"
              and temp["nConstraintValue"] == temperature, "wrong pure temperature")
    else:
        check(not g.get("Constraint"), "unexpected pure constraint")
        axes.append(("eTemperature", "Temperature, K"))
    check(len(g["Variable"]) == len(axes), "wrong pure Cp axes")
    for k, (v, (axis, name)) in enumerate(zip(g["Variable"], axes, strict=True), 1):
        check(v["VariableID"]["VariableType"][axis] == name and v["nVarNumber"] == k
              and v["VarPhaseID"]["eVarPhase"] == "Liquid", "wrong pure Cp units")
    rows = {}
    for row in g["NumValues"]:
        fields = row["VariableValue"]
        check([v["nVarNumber"] for v in fields] == list(range(1, len(axes)+1)), "wrong pure Cp order")
        p = fields[0]["nVarValue"]
        if p in levels and (i == 1 or fields[1]["nVarValue"] == temperature):
            check(p not in rows, "duplicate pure Cp")
            rows[p] = row
    check(set(rows) == set(levels), "missing pure Cp")
    return dict(zip(sorted(rows), study.measure(rows, prop, 1), strict=True))


def pure_cp(doc, i, levels):
    values = pure_readings(doc, i, levels, TEMPERATURES[1])
    return [float(values[p][0]) for p in levels]


def project(doc, *, second=False):
    records = capacity.records(doc)
    groups = {"8": (2, 1, 7)} if second else PANELS
    levels = TARGETS if second else PRESSURES
    species = {n for a, b, _ in groups.values() for n in (a, b)}
    pure = {i: density(doc, 2*i-1, i, levels=levels)[None] for i in species}
    panels = {}
    for key, (i, j, n) in groups.items():
        settings, rows, prop = records[key]
        if second:
            rows = mixture(doc, key, levels[0])
        knots = density(doc, int(key)-1, i, j, levels=levels)
        check(len(knots) == n and settings["pair"] == [NAMES[i], NAMES[j]], "different pressure panel")
        knots.update({Decimal(0): pure[j], Decimal(1): pure[i]})
        measured = study.measure(rows, prop, 1)
        feeds = [dict(x_first=float(x), initial_Cp=float(c)) for x, (c, _) in zip(sorted(rows), measured, strict=True)
                 if 0 < x < 1]
        check(len(feeds) == 9, "incomplete initial calorimetry")
        panels[key] = dict(pair=settings["pair"], feeds=feeds,
                           profiles=[dict(x_first=float(x), isobars=knots[x]) for x in sorted(knots)])
        if second:
            panels[key]["pure_Cp"] = [pure_cp(doc, n, levels) for n in (i, j)]
    return dict(T_K=TEMPS, molar_mass_g_mol=MASSES, panels=panels)


def transfer(inputs, panel, levels):
    pair = panel["pair"]
    pure = None
    if "pure_Cp" in panel:
        pure = [dict(pressure_Pa=p*1000, values=dict(zip(pair, values, strict=True)))
                for p, values in zip(levels, zip(*panel["pure_Cp"], strict=True), strict=True)]
    targets = {p*1000 for p in levels[1:]}
    rows = []
    for feed in panel["feeds"]:
        x, start = feed["x_first"], feed["initial_Cp"]
        out = mixture_calorimetry(pair, x, study.select(inputs["molar_mass_g_mol"], pair), inputs["T_K"],
                                  panel["profiles"], start, pure_Cp_J_mol_K=pure)
        check(out["reference_Pa"] == levels[0]*1000, "wrong pressure reference")
        for r in out["path"]:
            if r["pressure_Pa"] in targets:
                estimates = {k: round(r[k], 9) for k in (SECOND_ARMS if pure else ARMS) if k != "constant"}
                rows.append(dict(x_first=x, pressure_Pa=r["pressure_Pa"], matched=out["matched"],
                                 constant=start, **estimates))
    return rows


def predict(inputs):
    study.locked(inputs, INPUTS)
    predictions = {k: transfer(inputs, panel, (100, *TARGETS)) for k, panel in inputs["panels"].items()}
    return report(predictions=predictions, T_K=TEMPS[1],
                  basis="Molar Cp in J/mol/K from measured 100 kPa Cp and density tables. Three-temperature "
                        "curvature, trapezoids in pressure, linear molar volume between composition nodes. "
                        "Additive uses pure volumes alone. Constant carries the initial Cp forward.")


def second_predict(inputs):
    study.locked(inputs, SECOND_INPUTS)
    panel = inputs["panels"]["8"]
    return report(predictions={"8": transfer(inputs, panel, TARGETS)}, T_K=TEMPS[1],
                  basis="Mixture Cp in J/mol/K referenced to 5 MPa. Pure calorimetry supplies pure pressure "
                        "changes. Only excess molar volume curvature supplies the mixing correction.")


def compare(doc, key, predictions, arms, levels):
    _, _, prop = capacity.records(doc)[key]
    readings = {}
    for p in levels:
        rows = mixture(doc, key, p)
        for x, (value, _) in zip(sorted(rows), study.measure(rows, prop, 1), strict=True):
            if 0 < x < 1:
                readings[float(x), p*1000] = value
    errors = []
    for row in predictions:
        coord = row["x_first"], row["pressure_Pa"]
        check(coord in readings, "missing or duplicate target coordinate")
        measured = readings.pop(coord)
        errors.append((row["matched"], {k: Decimal(str(row[k]))-measured for k in arms}))
    check(not readings, "unscored calorimetry")
    return errors


def summarize(errors, arms):
    check(errors, "empty pressure score")
    result = {}
    for k in arms:
        values = [r[k] for _, r in errors]
        result[k] = dict(total=len(values), hits=sum(abs(e) <= 1 for e in values),
                         mae=float(mean(map(abs, values))), high=sum(e > 0 for e in values))
    return result


def passes(overall, panels, arms, count, hits):
    primary, *controls = arms
    return (all(overall[k]["total"] == count for k in arms) and overall[primary]["hits"] >= hits
            and all(data[primary]["mae"] < data[k]["mae"] for data in [overall, *panels.values()] for k in controls))


def score(second=False):
    doc = source()
    inputs = project(doc, second=second)
    if second:
        forecast = study.locked(second_predict(inputs), SECOND_FORECAST)
        levels, arms, n, hits = TARGETS[1:], SECOND_ARMS, 27, 22
    else:
        forecast = study.locked(predict(inputs), FORECAST)
        levels, arms, n, hits = TARGETS, ARMS, 72, 58
    errors, panels = [], {}
    for key, rows in forecast["predictions"].items():
        group = compare(doc, key, rows, arms, levels)
        errors.extend(group)
        panels[key] = summarize(group, arms)
    overall = summarize(errors, arms)
    matched = [row for row in errors if row[0]]
    check(len(matched) == (9 if second else 12), "wrong matched subset")
    return report(panels=panels, overall=overall, passed=passes(overall, panels, arms, n, hits),
                  matched=summarize(matched, arms),
                  inputs=SECOND_INPUTS if second else INPUTS, forecast=SECOND_FORECAST if second else FORECAST,
                  basis="Local column holdout in a reused archive. Hits within 1 J/mol/K inclusive. "
                        "High counts predictions above the reported value. No independent custody.")


def retrospective(doc, inputs):
    levels = (100, *TARGETS)
    results = {}
    for key, panel in inputs["panels"].items():
        i, j, _ = PANELS[key]
        updated = dict(panel, pure_Cp=[pure_cp(doc, n, levels) for n in (i, j)])
        predictions = transfer(inputs, updated, levels)
        results[key] = summarize(compare(doc, key, predictions, SECOND_ARMS, TARGETS), SECOND_ARMS)
    return results


def closure(doc, inputs, key):
    panel = inputs["panels"][key]
    pair = panel["pair"]
    _, _, prop = capacity.records(doc)[key]
    levels = TARGETS if key == "8" else (100, *TARGETS)
    measured = {}
    for p in levels:
        rows = mixture(doc, key, p)
        for x, (v, _) in zip(sorted(rows), study.measure(rows, prop, 1), strict=True):
            measured.setdefault(float(x), []).append(dict(pressure_Pa=p*1000, Cp_J_mol_K=float(v)))
    comparisons = []
    for r in panel["profiles"]:
        x = r["x_first"]
        if x not in measured:
            continue
        out = pressure_closure(pair, x, study.select(MASSES, pair), TEMPS, r["isobars"], measured[x])
        limits = out["pressure_errors"]
        fraction = out["independent_fraction"]
        comparisons.append(dict(x_first=x, fraction=round(fraction, 6) if fraction is not None else None,
                                max_error=round(max(abs(v["error_J_mol_K"]) for v in limits), 6),
                                max_shift=round(max(v["max_shift_J_mol_K"] for v in limits), 6),
                                offset_excluded=any(abs(v["error_J_mol_K"]) > v["max_shift_J_mol_K"]
                                                    for v in limits)))
    return comparisons


def compression(t, p, tie, xs, measured, scales):
    results = {}
    for k in scales:
        dx = k*Decimal(".002") if t == phase.T else Decimal(".005")
        boxes = phase.bands(xs, measured, dx, k)
        case = tie_compression(phase.PAIR, t, p, tie, boxes, 200, .05)
        results[str(k)] = dict(status=case["status"], inside=len(case["included_indices"]),
                               min_span=round(case["minimum_volume_span_cm3_mol"], 6),
                               min_log_ratio=round(case["minimum_log_correction_span"], 8),
                               volume_witness=case["volume_witness"])
    return results


def volume_panel(panel, tie):
    pair = panel["pair"]
    check(pair == phase.PAIR, "reversed vapor and density axes")
    masses = study.select(MASSES, pair)
    profiles = panel["profiles"]
    curves = [pressure_calorimetry(pair, r["x_first"], masses, TEMPS, r["isobars"])["path"] for r in profiles]
    a, x, b = (r["x_first"] for r in profiles[1:-1])
    check(tie[0] < a < x < b < tie[1], "wrong interior density triplet")
    weights = [(b-x)/(b-a), -1., (x-a)/(b-a)]
    data = []
    for j, p in enumerate(PRESSURES):
        def test(width, dx, j=j, p=p):
            samples = []
            for r in profiles[1:-1]:
                lo, hi = r["isobars"][j]["density_kg_m3"][1]
                mid, half = (lo+hi)/2, width*(hi-lo)/2
                z = r["x_first"]
                samples.append(dict(x_first=[z-dx, z+dx], density_kg_m3=[mid-half, mid+half]))
            check_volume = tie_volume(pair, phase.T, p*1000, masses, tie, samples)
            check(len(check_volume["included_indices"]) == 3, "missing interior volume")
            return round(check_volume["extra_half_width_cm3_g"], 10)

        volumes = [c[j]["volume_cm3_mol"] for c in curves]
        changes = [c[j]["delta_G_J_mol"] for c in curves[1:-1]]
        delta = sum(w*r["estimate"] for w, r in zip(weights, changes, strict=True))
        limits = [sum(w*r["interval"][i if w > 0 else 1-i] for w, r in zip(weights, changes, strict=True))
                  for i in (0, 1)]
        data.append(dict(pressure_kPa=p, sampled_span=round(max(volumes)-min(volumes), 6),
                         chord_volume=round(sum(w*v for w, v in zip(weights, volumes[1:-1], strict=True)), 6),
                         delta_chord_G=round(delta, 6), delta_chord_band=[round(v, 6) for v in limits],
                         extra_cm3_g=dict(nominal=test(0, 0), reported=test(1, 0), wider_x=test(1, .005))))
    return data


def cyclohexane(doc):
    check(phase.PAIR[0] == NAMES[3], "wrong pure volume component")
    levels = (100, *TARGETS)
    heat = [pure_readings(doc, 3, levels, t) for t in TEMPERATURES]
    isobars = density(doc, 5, 3)[None]

    def triplet(p):
        return [[float(v-u), float(v+u)] for v, u in (row[p] for row in heat)]

    results = []
    for p in TARGETS:
        rows = [r for r in isobars if r["pressure_Pa"] <= p*1000]
        out = calorimetry_average(phase.PAIR, 1, study.select(MASSES, phase.PAIR), TEMPS, rows,
                                  triplet(100), triplet(p))
        results.append(dict(pressure_kPa=p, average=round(out["weighted_average"]["estimate"], 6),
                            sampled=[round(sum(b)/2, 6) for b in out["scaled_Cp_changes"]],
                            linear=round(out["nominal"]["piecewise_linear_average"][0], 6),
                            overshoot=round(out["nominal"]["minimum_overshoot"], 6),
                            curvature=round(out["nominal"]["peak_abs_second_derivative_lower_bound"], 8),
                            band_overshoot=round(out["independent"]["minimum_overshoot"], 6),
                            band_curvature=round(out["independent"]["peak_abs_second_derivative_lower_bound"], 8)))
    return results


def diagnostic():
    doc = source()
    first, second = project(doc), project(doc, second=True)
    study.locked(predict(first), FORECAST)
    study.locked(second_predict(second), SECOND_FORECAST)
    checks = {k: closure(doc, first, k) for k in PANELS}
    checks["8"] = closure(doc, second, "8")
    new, forecast, measured, _ = phase.reveal()
    nominal, = (r for r in forecast["midpoint"] if r["T_K"] == phase.T)
    tie = nominal["liquids"]
    avoseh = compression(phase.T, phase.P, tie, new["fractions"], measured, phase.SCALES)
    old, _, observations = phase.prior.reveal()
    state = phase.surface_equilibrium(phase.PAIR, .5, phase.prior.P, phase.prior.T, old["profiles"])
    old_tie = [round(r["x_first"], 9) for r in state["liquids"]]
    reddy = compression(phase.prior.T, phase.prior.P, old_tie, old["fractions"], observations, (1, 2))
    return report(exposed_pure_transfer=retrospective(doc, first), closure=checks, cyclohexane=cyclohexane(doc),
                  density=volume_panel(first["panels"]["10"], tie), avoseh=avoseh, reddy=reddy,
                  basis="Exposed comparisons only. Cp in J/mol/K taken at reported points. Volume in cm3/mol, "
                        "Gibbs chord minus middle in J/mol relative to 100 kPa. Pressure transfer scenarios "
                        "allow 200 cm3/mol molar volume span and 0.05 log correction span at common T. "
                        "These assumptions are unverified. Neither a fitted model nor phase identification.")


if __name__ == "__main__":
    mode, = sys.argv[1:]
    if mode == "project":
        out = project(source())
    elif mode == "predict":
        out = predict(study.trial.melt_window.document(sys.stdin))
    elif mode == "second-inputs":
        out = project(source(), second=True)
    elif mode == "second-predict":
        out = second_predict(study.trial.melt_window.document(sys.stdin))
    elif mode in ("score", "second-score"):
        out = score(second=mode == "second-score")
    elif mode == "diagnostic":
        out = diagnostic()
    else:
        raise SystemExit("expected project, predict, score, second-inputs, second-predict, second-score or diagnostic")
    sys.stdout.buffer.write(study.trial.encode(out))

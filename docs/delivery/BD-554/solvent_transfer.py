"""Compare liquid models without fitting a solute's fusion properties to solvent data."""
from decimal import Decimal
from fractions import Fraction
from hashlib import sha256
from html import unescape
from math import log
from pathlib import Path
import re
from statistics import mean
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import solvent_heat as heat
import solvent_score as score
import solvent_trial as nap
from solvent_trial import trial
from thermal_activity import _out, _solute_models, liquid_properties, solute_order, solute_saturation
from thermal_estimates import DomainError, check, report

DORTMUND = "a98af35e11f95298065890aef88af36d24b05950427ff16492774a69dd271f70"
SOLUTES = {**heat.SOLUTES, 7: ("p-terphenyl", "XJKSTNDFUHDPQJ", 3)}
SOLVENTS = {
    1: heat.SOLVENTS[1], 9: heat.SOLVENTS[9],
    8: ("cyclohexane", "XDTMQSROBMDMFD", 6*12.011+12*1.008, {"CH2": 6}),
    10: ("1,4-dioxane", "RYHBNJHYFVUHQT", 4*12.011+8*1.008+2*15.999, {"CH2": 2, "CH2O": 2}),
    11: ("chloroform", "HEDRZPFGACZZDS", 12.011+1.008+3*35.45, {"CHCL3": 1})}
CYCLIC = {8: {"CY-CH2": 6}, 10: {"CY-CH2": 2, "CY-CH2O": 2}}
TARGETS = {5: (4, 8), 9: (5, 8), 13: (6, 8), 37: (4, 10), 55: (5, 10), 57: (6, 10),
           59: (7, 10), 39: (4, 11), 41: (5, 11), 43: (6, 11), 45: (7, 11)}
PANEL = {**TARGETS, 29: (4, 1), 31: (5, 1), 33: (6, 1), 35: (7, 1)}
MODELS = ("ideal", "original", "dortmund")


def tables(*, branched=False):
    """Use the archived Original and Dortmund tables with distinct group assignments."""
    check(__debug__, "enable the archived parameter checks")
    sys.path.insert(0, str(HERE.parents[1] / "lab-notebook/thermal-memory/extension"))
    from crystal_score import activity_inputs

    # Only request interaction pairs used by a molecule or mixture. In
    # particular, no coefficient between two alternative solvents is needed.
    original = {"subgroups": {}, "interaction_K": {}}
    for extra in [dict(CH3="[1]CH2", CH2="[1]CH2", CH2O="[13]CH2O"), dict(CHCL3="[23]CCL3")]:
        data = activity_inputs(dict(ACH="[3]ACH", AC="[3]ACH", **extra))
        original["subgroups"].update(data["subgroups"])
        for name, row in data["interaction_K"].items():
            original["interaction_K"].setdefault(name, {}).update(row)

    raw = Path("quarantine/dortmund.html").read_bytes()
    check(sha256(raw).hexdigest() == DORTMUND, "Dortmund source digest mismatch")
    expected = {"CH3": "1", "CH2": "1", "ACH": "3", "AC": "3", "ACCH3": "4", "OH (P)": "5",
                "CH3CO": "9", "CY-CH2": "42", "CY-CH2O": "43", "CHCL3": "45"}
    if branched:
        expected.update({"CH": "1", "C": "1", "CH3OH": "6", "OH (S)": "5"})
    groups = {}
    interactions = {k: {} for k in sorted(set(expected.values()))}
    for row in re.findall(r"<tr\b[^>]*>(.*?)</tr>", raw.decode("utf-8"), re.S):
        c = [unescape(cell).strip() for cell in re.findall(r"<td\b[^>]*>(.*?)</td>", row, re.S)]
        if len(c) == 6 and c[1] in expected:
            _, name, main, _, r, q = c
            check(main == expected[name] and name not in groups, "ambiguous Dortmund subgroup")
            groups[name] = [main, float(r), float(q)]
        if len(c) == 8 and c[0] in interactions and c[1] in interactions:
            i, j = c[:2]
            check(i != j and j not in interactions[i], "duplicate Dortmund pair")
            for a, b, values in ((i, j, c[2:5]), (j, i, c[5:8])):
                # A blank higher-order term on a published row denotes a
                # lower polynomial degree. Never invent an absent pair.
                check(values[0] and (values[1] or not values[2]), "incomplete Dortmund polynomial")
                interactions[a][b] = [float(v or 0) for v in values]
    check(groups.keys() == expected.keys(), "missing Dortmund groups")
    return dict(original=original, dortmund=dict(model="dortmund", subgroups=groups, interaction_K=interactions))


def series(doc):
    """Preserve repeated concentrations. No property values are used to identify a row."""
    ids = {c["RegNum"]["nOrgNum"]: c["sStandardInChIKey"] for c in doc["Compound"]}
    check(len(ids) == len(doc["Compound"]) and all(ids[k] == v[1]+"-UHFFFAOYSA-N"
          for k, v in (SOLUTES | SOLVENTS).items()), "different transfer panel")
    result = {}
    for g in doc["PureOrMixtureData"]:
        n = g["nPureOrMixtureDataNumber"]
        if n not in PANEL:
            continue
        i, j = PANEL[n]
        field, = g["Property"]
        var, = g["Variable"]
        constraints = [(c["ConstraintID"]["ConstraintType"], c["nConstraintValue"]) for c in g["Constraint"]]
        check(n not in result and trial.ids(g) == tuple(sorted((i, j))) and len(constraints) == 2
              and any(k.get("eTemperature") == "Temperature, K" and v == Decimal("298.15") for k, v in constraints)
              and any(k.get("ePressure") == "Pressure, kPa" and v == 101 for k, v in constraints)
              and trial.prop(g)[0] == "Molar enthalpy of solution, kJ/mol"
              and field["ePresentation"] == "Difference with the reference state, X-X(REF)"
              and field["eRefStateType"] == "Pure solute at the same temperature and pressure"
              and field["RefPhaseID"]["eRefPhase"] == "Crystal" and field["PropPhaseID"]["ePropPhase"] == "Liquid"
              and [r["nOrgNum"] for r in field["Solvent"]["RegNum"]] == [j]
              and var["VariableID"]["RegNum"]["nOrgNum"] == i and var["VarPhaseID"]["eVarPhase"] == "Liquid"
              and var["VariableID"]["VariableType"]["eComponentComposition"] == "Molality, mol/kg"
              and len(g["NumValues"]) == 3, "different heat, reference, conditions or solvent")
        rows = []
        for p in g["NumValues"]:
            item, = p["VariableValue"]
            b = float(item["nVarValue"])
            check(item["nVarNumber"] == var["nVarNumber"] and 0 < b < 1, "invalid solution molality")
            rows.append((b, (g, p)))
        result[n] = rows
    check(result.keys() == PANEL.keys(), "missing solution series")
    return result


def project(doc):
    return dict(conditions=[[n, sorted(b for b, _ in rows)] for n, rows in sorted(series(doc).items())],
                parameters=tables())


def solution(i, j, molality, params):
    solute, _, rings = SOLUTES[i]
    solvent, _, mass, groups = SOLVENTS[j]
    if params.get("model") == "dortmund":
        groups = CYCLIC.get(j, groups)
    links = 2*(rings-1)
    counts = {solute: {"ACH": 6*rings-links, "AC": links}, solvent: groups}
    x = molality/(molality+1000/mass)
    out = liquid_properties([solute, solvent], 101000, x, heat.T, counts, params)
    return out["integral_excess_H_per_mol_first"]/1000


def predict(inputs):
    raw = {k: {} for k in MODELS[1:]}
    check([n for n, _ in inputs["conditions"]] == sorted(PANEL), "incomplete transfer projection")
    for n, concentrations in inputs["conditions"]:
        check(len(concentrations) == 3, "missing solution reading")
        for name, estimates in raw.items():
            try:
                params = inputs["parameters"][name]
                estimates[PANEL[n]] = mean(solution(*PANEL[n], b, params) for b in concentrations)
            except DomainError as exc:
                estimates[PANEL[n]] = exc.detail
    forecast = []
    for n, (i, j) in sorted(TARGETS.items()):
        values, refusals = dict(ideal=0.), {}
        for arm, estimates in raw.items():
            a, b = estimates[i, j], estimates[i, 1]
            if isinstance(a, dict) or isinstance(b, dict):
                refusals[arm] = a if isinstance(a, dict) else b
            else:
                values[arm] = round(a-b, 9)
        forecast.append(dict(group=n, kJ_mol=values, refusals=refusals))
    return report(predictions=forecast, basis="Per mole of added solute. Mean of three integral heats "
                  "in the named solvent minus the same solute's benzene mean. Same initial crystal assumed.")


INPUTS = "e03dc1b41cb02727284aa9c3ca47b862cab1d8c326a3da6c44fe022ff0161c52"
FORECAST = "b05863aad71d2c82d34cacb999a8abae9ae9c2df0b23008d4ac7767a854e59c4"


def measure(rows):
    # Work with sums of three so exact decimal threshold ties survive.
    out = {}
    for n, samples in rows.items():
        values = [heat.observation(reading) for _, reading in samples]
        out[PANEL[n]] = tuple(map(sum, zip(*values, strict=True)))
    return out


def contrasts(records, predictions):
    result = {}
    check([p["group"] for p in predictions] == sorted(TARGETS), "changed solvent panel")
    for pred in predictions:
        i, j = TARGETS[pred["group"]]
        a, da = records[i, j]
        b, db = records[i, 1]
        values = {arm: 3*Decimal(str(v)) for arm, v in pred["kJ_mol"].items()}
        check(values.keys().isdisjoint(pred["refusals"]) and values.keys() | pred["refusals"].keys()
              == set(MODELS), "incomplete heat predictions")
        result[i, j] = a-b, da+db, values
    return result


def metrics(rows, arm):
    values = [(key[-1], v[arm]-target, w, v[arm]*target > 0)
              for key, (target, w, v) in rows.items() if arm in v]
    errors = [float(abs(e)/3) for _, e, _, _ in values]
    bias = {}
    for j in sorted({key[-1] for key in rows}):
        subset = [float(e/3) for k, e, _, _ in values if k == j]
        bias[SOLVENTS[j][0]] = mean(subset) if subset else None
    return dict(n=len(rows), predicted=len(values), correct_signs=sum(ok for _, _, _, ok in values),
                within_1_kJ_mol=sum(abs(e) <= 3 for _, e, _, _ in values),
                in_difference_band=sum(abs(e) <= w for _, e, w, _ in values),
                covered_MAE_kJ_mol=mean(errors) if errors else None,
                covered_worst_kJ_mol=max(errors, default=None), covered_bias_kJ_mol=bias)


def summarize(rows):
    scores = {arm: metrics(rows, arm) for arm in MODELS}
    primary = scores["dortmund"]
    primary["passed"] = (all(s["predicted"] == 11 for s in scores.values())
                         and primary["correct_signs"] >= 10 and primary["within_1_kJ_mol"] >= 9
                         and primary["covered_MAE_kJ_mol"] <= 1
                         and all(primary["covered_MAE_kJ_mol"] < scores[k]["covered_MAE_kJ_mol"]
                                 for k in ("ideal", "original")))
    # Compare isomers in the same solvent. Different concentrations can
    # still change a prediction even when subgroup inventories coincide.
    isomers = {}
    for j in (8, 10, 11):
        for a, b in ((5, 6), (5, 7), (6, 7)):
            if (b, j) in rows:
                x, dx, left = rows[a, j]
                y, dy, right = rows[b, j]
                isomers[a, b, j] = x-y, dx+dy, {k: left[k]-right[k] for k in left.keys() & right.keys()}
    return dict(scores=scores, isomer_differences={arm: metrics(isomers, arm) for arm in MODELS})


def evaluate():
    doc = nap.paper(heat.DOI, heat.SOURCE)
    inputs = score.locked(project(doc), INPUTS)
    forecast = score.locked(predict(inputs), FORECAST)
    rows = contrasts(measure(series(doc)), forecast["predictions"])
    return report(source=heat.DOI, projection_sha256=INPUTS, forecast_sha256=FORECAST,
                  **summarize(rows), basis="Same-paper extension. Three exposed benzene series. "
                  "Sum the mean expanded widths. Shared references, no simultaneous coverage or independent custody.")


def exposed_heats(params):
    doc = nap.paper(heat.DOI, heat.SOURCE)
    inputs = score.locked(heat.project(doc), heat.INPUTS)
    score.locked(heat.predict(inputs), heat.FORECAST)
    rows = heat.records(doc)
    predictions = []
    for i in heat.SOLUTES:
        for rank in (1, 2, 3):
            a, b = [solution(i, j, rows[i, j, rank][0], params) for j in (9, 1)]
            predictions.append(dict(key=[i, rank], kJ_mol={"dortmund": round(a-b, 9)}))
    errors, correct = [], 0
    for i in heat.SOLUTES:
        estimates, targets = [], []
        for pred in predictions:
            k, rank = pred["key"]
            if i != k:
                continue
            a, da = heat.observation(rows[i, 9, rank][1])
            b, db = heat.observation(rows[i, 1, rank][1])
            target = a-b
            guess = Decimal(str(pred["kJ_mol"]["dortmund"]))
            estimates.append(guess)
            targets.append(target)
            errors.append((guess-target, da+db))
        correct += int(sum(estimates)*sum(targets) > 0)
    return dict(n=len(errors), MAE_kJ_mol=float(mean(abs(e) for e, _ in errors)),
                worst_kJ_mol=float(max(abs(e) for e, _ in errors)), correct_mean_signs=correct,
                in_difference_band=sum(abs(e) <= w for e, w in errors),
                within_1_kJ_mol=sum(abs(e) <= 1 for e, _ in errors))


def primary_alcohol(groups):
    # The only OH-bearing molecules on the naphthalene panel are ethanol and 1-butanol.
    return {("OH (P)" if name == "OH" else name): v for name, v in groups.items()}


def exposed_temperatures(params):
    doc = nap.paper(nap.DOI, nap.SOURCE)
    inputs = score.locked(nap.project(nap.mask(doc)), score.INPUTS)
    primary = score.locked(nap.predict(inputs), score.PRIMARY)
    second = score.locked(score.secondary(inputs), score.SECONDARY)
    tm, h = inputs["card"]["tm"], inputs["card"]["h"]
    rows = []
    for ((n, x), (g, p)), first, extra in zip(nap.rows(doc).items(), primary["predictions"],
                                              second["predictions"], strict=True):
        check(first["key"] == extra["key"] == [n, x], "changed exposure axis")
        pair, original = nap.system(n)
        modified = {k: primary_alcohol(groups) for k, groups in original.items()}
        values, refusals = {}, {}
        for name, counts, coefficients, low, scope in (
                ("dortmund_whole", modified, params, 150, "whole_binary"),
                ("dortmund", modified, params, 150, "at_saturation"),
                ("dortmund_260", modified, params, 260, "at_saturation"),
                ("original_260", original, inputs["parameters"], 260, "at_saturation")):
            try:
                out = solute_saturation(pair, 101000, x, tm, h, [low, tm], counts=counts,
                                        parameters=coefficients, liquid_scope=scope)
                values[name] = round(out["saturation_K"], 8)
            except DomainError as exc:
                refusals[name] = exc.detail
        try:
            # Freeze only the activity at the pure melting point. This
            # comparator makes no assertion about the colder liquid.
            groups = _solute_models(pair, modified, params)[0](tm)
            shift = groups.log_gamma([x, 1-x], tm)[0]
            values["dortmund_frozen"] = round(trial.saturation(inputs["card"], log(x)+shift), 8)
        except DomainError as exc:
            refusals["dortmund_frozen"] = exc.detail
        rows.append(dict(group=n, x=x, K=values, refusals=refusals, target=trial.value(g, p),
                         band=nap.physics.band(g, p)))
    scores = {}
    for name in ("dortmund_whole", "dortmund", "dortmund_260", "original_260", "dortmund_frozen"):
        overall = score.metrics(rows, name)
        by = {nap.SPECIES[n-1][0]: score.metrics([row for row in rows if row["group"] == n], name)
              for n in nap.SIZES}
        complete = overall["predicted"] == overall["n"]
        scores[name] = dict(overall, by_solvent=by, equal_solvent_MAE_K=mean(
            part["covered_MAE_K"] for part in by.values()) if complete else None)
    return scores


def recheck():
    params = tables()["dortmund"]
    return report(heats=exposed_heats(params), temperatures=exposed_temperatures(params),
                  basis="Post-reveal diagnostic on the 9 heptane transfers and 87 naphthalene "
                        "temperatures. Same source rows. No replacement of the earlier results.")


def order_panel(doc, stress):
    """Same temperature and composition allowances as the prior order diagnostic."""
    rows = []
    for (n, x), (g, p) in nap.rows(doc).items():
        variable, = g["Variable"]
        item, = p["VariableValue"]
        check(variable["VariableID"]["RegNum"]["nOrgNum"] == 1 and float(item["nVarValue"]) == x,
              "wrong solute in transfer panel")
        value, = p["PropertyValue"]
        temp = value["nPropValue"]
        lo, hi = nap.physics.band(g, p) if stress else (temp, temp)
        fraction = Fraction(item["nVarValue"])
        error = Fraction(int(stress), 1000)
        rows.append(dict(solvent=nap.SPECIES[n-1][0], x_solute=_out((fraction-error, fraction+error)),
                         temperature_K=_out((Fraction(lo)-3, Fraction(hi)+3))))
    return rows


def order(*, anchored=False):
    doc = nap.paper(nap.DOI, nap.SOURCE)
    inputs = score.locked(nap.project(nap.mask(doc)), score.INPUTS)
    counts = {name: primary_alcohol(groups) for name, _, _, groups in nap.SPECIES.values()}
    params = tables()["dortmund"]

    def scenario(stress, reference=None):
        result = solute_order("naphthalene", 101000, order_panel(doc, stress), counts, params,
                              temperature_slices=12, required_hits=70, fusion_reference=reference)
        if reference is not None:
            limits = result["anchored_heat_limits"]
            return {k: v for k, v in limits.items() if k != "mean_heat_J_mol"}
        return {k: result[k] for k in ("rows", "maximum_possible_hits_upper_bound",
                                      "minimum_misses_lower_bound", "conflicting_chains",
                                      "temperature_slices", "heat_limits")}

    if anchored:
        pure = nap.paper(nap.PURE, trial.SOURCES[nap.PURE][0])
        fusion, steps, bands = nap.physics.pure_path(
            [g for g in pure["PureOrMixtureData"] if trial.ids(g) == (1,)])
        card = inputs["card"]
        check(not steps and fusion == dict(transition_K=card["tm"], transition_J_mol=card["h"]),
              "different pure fusion reference")
        point = dict(tm_K=[card["tm"]]*2, fusion_J_mol=[card["h"]]*2)
        return report(source=nap.DOI, pure_source=nap.PURE, projection_sha256=score.INPUTS,
                      rows=sum(nap.SIZES.values()), required_hits=70, temperature_slices=12,
                      nominal=scenario(False, point), pure_bands=scenario(False, bands),
                      all_bands=scenario(True, bands),
                      basis="Post-reveal Dortmund bounds. Hold the pure melting reference fixed, "
                            "then widen the pure card, then also the solution windows. Heat order "
                            "is in increasing temperature. Neglect the pressure difference.")

    return report(source=nap.DOI, projection_sha256=score.INPUTS, nominal=scenario(False), stress=scenario(True),
                  basis="Dortmund, post-reveal. Allow any common positive-heat pure crystal. Same windows "
                        "and zero-based projection indices as the Original UNIFAC order test.")


if __name__ == "__main__":
    mode, = sys.argv[1:]
    if mode == "project":
        out = project(nap.paper(heat.DOI, heat.SOURCE))
    elif mode == "predict":
        out = predict(trial.melt_window.document(sys.stdin))
    elif mode == "score":
        out = evaluate()
    elif mode == "recheck":
        out = recheck()
    elif mode == "order":
        out = order()
    elif mode == "anchor":
        out = order(anchored=True)
    else:
        raise SystemExit("expected project, predict, score, recheck, order or anchor")
    sys.stdout.buffer.write(trial.encode(out))

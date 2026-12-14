"""Exposed development panels. Score pressure response and DSC residual transfer with grouped exclusions."""
from collections import defaultdict
from fractions import Fraction
import json
from pathlib import Path
from statistics import mean
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from cold_start import digest, library, model, molar_mass, save


def panel(study):
    file = Path("quarantine", study + ".json")
    doc = json.loads(file.read_bytes())
    assert doc["Citation"]["sDOI"].split("/")[1] == study
    compounds = {c["RegNum"]["nOrgNum"]: c for c in doc["Compound"]}
    pure = defaultdict(dict)
    heats = {}
    traces = defaultdict(dict)
    for r in doc["PureOrMixtureData"]:
        kind = r["Property"][0]["Property-MethodID"]["PropertyGroup"]["PhaseTransition"]["ePropName"]
        ids = tuple(sorted(c["RegNum"]["nOrgNum"] for c in r["Component"]))
        if kind == "Molar enthalpy of transition or fusion, kJ/mol":
            assert len(ids) == 1
            heats[ids[0]] = 1000 * r["NumValues"][0]["PropertyValue"][0]["nPropValue"]
            continue
        if kind != "Solid-liquid equilibrium temperature, K":
            continue
        fields = {v["nVarNumber"]: v for v in r["Variable"]}
        if not any("ePressure" in v["VariableID"]["VariableType"] for v in fields.values()):
            continue
        for pt in r["NumValues"]:
            p, x = None, None
            for v in pt["VariableValue"]:
                field = fields[v["nVarNumber"]]
                form = field["VariableID"]
                if form["VariableType"].get("ePressure") == "Pressure, kPa":
                    p = v["nVarValue"]
                else:
                    assert form["VariableType"]["eComponentComposition"] == "Mole fraction"
                    assert field["VarPhaseID"]["eVarPhase"] == "Liquid"
                    comp = form["RegNum"]["nOrgNum"]
                    assert comp in ids and x is None
                    f = Fraction(str(v["nVarValue"]))
                    x = float(f if comp == ids[0] else 1-f)
            assert p in (100, 20000, 40000, 60000, 80000)
            t = pt["PropertyValue"][0]["nPropValue"]
            if len(ids) == 1:
                if p in (100, 20000):
                    pure[ids[0]][p] = t
            elif x not in (0, 1):
                assert x is not None and p not in traces[ids, x]
                traces[ids, x][p] = t
    refs, keys = library()
    known = {keys[key]: c for key, c in refs.items()}
    cards = {}
    anchors = {k: (v[100], v[20000]) for k, v in pure.items()}
    for i, c in compounds.items():
        if i in heats:
            cards[i] = model.Solid(molar_mass(c["sFormulaMolec"]), pure[i][100], heats[i])
        else:
            cards[i] = known[c["sStandardInChIKey"]]
    return digest(file), cards, anchors, traces


def pressure_panel(name):
    stamp, cards, anchors, traces = panel(name)
    reporters = [(i, j, x, obs[100], obs[20000]) for ((i, j), x), obs in traces.items()]
    errors = defaultdict(list)
    weights = {}
    for (pair, x), observed in traces.items():
        for p in (40000, 60000, 80000):
            # Do not pass any pressure observations from the query pair to calibration.
            other = [v for v in reporters if v[:2] != pair]
            family = "fatty_alcohol" if name == "acs.jced.5b00330" else "ethyl_ester"
            r = model.pressure([cards[k] for k in pair], pair, x, p/1000, anchors,
                               family=family, reporters=other, family_cards=cards)
            weights["-".join(map(str, pair))] = r["component_weight"]
            for method in ("component_K", "pooled_K", "reporter_K", "estimate_K", "challenger_K"):
                error = r[method] - observed[p]
                errors[method, "absolute"].append(error)
                errors[method, "shift"].append(error - (r["ambient_K"] - observed[100]))
    scores = {}
    for (method, task), e in errors.items():
        scores[method + "/" + task] = dict(n=len(e), mae_K=mean(map(abs, e)), worst_K=max(map(abs, e)),
                                           bias_K=mean(e), within_3=sum(abs(v) <= 3 for v in e))
    return dict(sha256=stamp, pairs=len(set(k[0] for k in traces)), scores=scores, component_weight=weights)


def heat_panel():
    # Unfilled scans in Materials 2013, 6, 4758, Tables 2 and 5. Same paper, different acid each fold.
    refs, _ = library()
    td = "C"*14+"O"
    protocol = "10.3390/ma6104758/T5/unfilled"
    scans = [model.Scan("C"*n+"(=O)O", td, w, protocol, y)
             for n, w, y in [(10, .62, 153.4), (12, .464, 162.7), (14, .2816, 208.)]]
    cases = {}
    for i, sample in enumerate(scans):
        target = model.Scan(sample.acid, td, sample.acid_mass_fraction, protocol)
        result = model.calorimetry(target, refs, scans[:i] + scans[i+1:])
        cases[sample.acid] = dict(**result,
                                  raw_error_J_g=result["ideal_J_g"] - sample.J_g,
                                  error_J_g=result["estimate_J_g"] - sample.J_g,
                                  error_pct=100 * (result["estimate_J_g"] / sample.J_g - 1))
    return dict(cases=cases, raw_mae_J_g=mean(abs(r["raw_error_J_g"]) for r in cases.values()),
                mae_J_g=mean(abs(r["error_J_g"]) for r in cases.values()))


def evaluate():
    if not __debug__:
        raise ValueError("Keep source and regression assertions enabled")
    alcohol = pressure_panel("acs.jced.5b00330")
    ester = pressure_panel("j.fluid.2014.09.007")
    assert abs(alcohol["scores"]["component_K/shift"]["mae_K"] - 1.4228247899268052) < 1e-9
    assert abs(alcohol["scores"]["pooled_K/shift"]["mae_K"] - 1.018545720053227) < 1e-9
    return model.report(alcohol=alcohol, ester=ester, heat=heat_panel())


if __name__ == "__main__":
    save(Path("comparisons.json"), evaluate())

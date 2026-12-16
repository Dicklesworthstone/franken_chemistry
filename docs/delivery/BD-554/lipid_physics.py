"""Post-reveal physics tests. Predict from pure transitions before scoring any binary."""
from collections import defaultdict
from decimal import Decimal
from hashlib import sha256
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import lipid_score as score
import lipid_trial as trial
import thermal
from thermal_equilibrium import outward
from thermal_estimates import check, report


def band(group, point, scale=1):
    """Expand the original decimal center and uncertainty before conversion to float."""
    item, = point["PropertyValue"]
    check(group["Property"][0]["CombinedUncertainty"]["nCombUncertLevOfConfid"] == 95,
          "unexpected uncertainty level")
    v = Decimal(item["nPropValue"])
    w = Decimal(item["CombinedUncertainty"]["nCombExpandUncertValue"])
    check(v > w >= 0, "invalid expanded measurement band")
    return [outward((v-w)*scale, True), outward((v+w)*scale, False)]


def pure_path(groups):
    """Join heat and temperature by directed phase edge, starting at liquid."""
    edges, ranges = {}, {}
    for group in groups:
        name, _ = trial.prop(group)
        check(name in (trial.HEAT, "Triple point temperature, K", "Normal melting temperature, K"),
              "unrecognized pure transition property")
        phases = {p["ePhase"] for p in group["PhaseID"]}
        cold = group["Property"][0]["PropPhaseID"]["ePropPhase"]
        air = "Air at 1 atmosphere"
        check(len(phases) == len(group["PhaseID"]) == 3 and air in phases and cold in phases
              and cold.startswith("Crystal"), "ambiguous pure phases")
        warm, = phases - {cold, air}
        check(warm == "Liquid" or warm.startswith("Crystal"), "unknown warm phase")
        edge = edges.setdefault(warm, dict(cold=cold))
        key, scale = ("transition_J_mol", 1000) if name == trial.HEAT else ("transition_K", 1)
        check(edge["cold"] == cold and key not in edge and len(group["NumValues"]) == 1,
              "duplicate or branching pure transition")
        point, = group["NumValues"]
        edge[key] = trial.value(group, point)*scale
        if warm == "Liquid":
            ranges["fusion_J_mol" if scale == 1000 else "tm_K"] = band(group, point, scale)
    warm, visited, path = "Liquid", set(), []
    while warm in edges:
        check(warm not in visited, "cycle in pure transition path")
        visited.add(warm)
        edge = edges[warm]
        check(edge.keys() == {"cold", "transition_K", "transition_J_mol"}, "unpaired transition heat or temperature")
        path.append({k: v for k, v in edge.items() if k != "cold"})
        warm = edge["cold"]
    check(path and visited == edges.keys(), "disconnected pure transition path")
    fusion, *steps = path
    thermal.crystal.solid_steps([fusion["transition_K"]], [steps] if steps else None)
    return fusion, steps, ranges


def project(masked):
    inputs = score.locked(trial.project(masked), score.PROJECTION)
    intervals = {}
    for doi, doc in masked.items():
        groups = defaultdict(list)
        for group in doc["PureOrMixtureData"]:
            ids = trial.ids(group)
            if len(ids) == 1:
                groups[ids[0]].append(group)
        intervals[doi] = {}
        for i, card in enumerate(inputs[doi]["cards"], 1):
            fusion, steps, ranges = pure_path(groups[i])
            check(fusion == dict(transition_K=card["tm"], transition_J_mol=card["h"]),
                  "fusion event changed")
            if steps:
                card["transitions"] = steps
            intervals[doi][i] = ranges
    return inputs, intervals


def stability(doi, doc, intervals):
    pressure = trial.SOURCES[doi][1]
    curves = defaultdict(list)
    for group in doc["PureOrMixtureData"]:
        if trial.prop(group)[0] != trial.SLE:
            continue
        for point in group["NumValues"]:
            x = trial.conditions(group, point, pressure)
            if 0 < x < 1:
                curves[trial.ids(group)].append((Decimal(str(x)), band(group, point)))
    conflicts, transfer = [], []
    for pair, rows in sorted(curves.items()):
        # Even choosing the warmest possible value of the coldest liquid,
        # H must remain positive down to at least this temperature.
        limit = min(t[1] for _, t in rows)
        keys = [str(i) for i in pair]
        cards = {str(i): dict(intervals[i], pressure_Pa=1000*pressure, positive_fusion_to_K=limit)
                 for i in pair}
        for x, ts in sorted(rows):
            stress_x = [max(0, outward(x-Decimal(".01"), True)), min(1, outward(x+Decimal(".01"), False))]
            transfer.append(dict(pair=keys, pressure_Pa=1000*pressure, temperature_K=ts, x_first=stress_x))

            condition = dict(pair=keys, pressure_Pa=1000*pressure, cards=cards, temperature_interval_K=ts)

            def screen(xs, condition=condition):
                return thermal.estimate(dict(operation="liquid_stability", inputs=dict(condition, x_first_interval=xs)))

            base = screen([outward(x, True), outward(x, False)])
            if base["ideal_excluded"]:
                stress = screen(stress_x)
                conflicts.append(dict(pair=list(pair), x_first=float(x), heat_floor_K=limit,
                                      limits=base["component_limits"], stress_limits=stress["component_limits"],
                                      persists_at_001=stress["ideal_excluded"]))
    ideal = thermal.activity.liquidus_transfer(1000*pressure, transfer, error_floor=True)["ideal"]
    return dict(rows=len(transfer), excluded=conflicts, ideal_floor_at_001_K=ideal["additional_half_width_K_lower"],
                witness=ideal["witness"])


def replay():
    docs = trial.documents()
    masked = score.mask(docs)
    old = score.locked(trial.forecast(score.locked(trial.project(masked), score.PROJECTION)), score.FORECAST)
    inputs, intervals = project(masked)
    predicted = trial.forecast(inputs)
    check(project(docs) == (inputs, intervals), "outcome leakage into pure transitions")
    studies = {}
    for doi in trial.SOURCES:
        curves = predicted["studies"][doi]
        doc = docs[doi]
        _, results = score.observed(doc["PureOrMixtureData"], curves, doi)
        changed = []
        for before, after in zip(old["studies"][doi], curves, strict=True):
            check(before["pair"] == after["pair"], "different curve identity")
            for a, b in zip(before["temperatures"], after["temperatures"], strict=True):
                check(a["x"] == b["x"] and all(b[m] >= a[m] for m in trial.MODELS),
                      "additional crystal lowered the last-solid temperature")
                if any(a[m] != b[m] for m in trial.MODELS):
                    changed.append(dict(pair=after["pair"], x=a["x"],
                                        **{m+"_shift_K": round(b[m]-a[m], 8) for m in trial.MODELS}))
        test = stability(doi, doc, intervals[doi])
        check(results["unique"] == results["rows"] == test["rows"], "different scoring population")
        studies[doi] = dict(**results, changed=changed, stability=test,
                            steps=sum(len(c.get("transitions", [])) for c in inputs[doi]["cards"]))
    return report(studies=studies, forecast_sha256=sha256(trial.encode(predicted)).hexdigest(),
                  basis="Retrospective. Pure calorimetry at nominal pressure, zero heat capacity changes for "
                        "predictions. Separate stress test of any constant heat capacity change with positive "
                        "fusion heat for each high-temperature pure form across its curve. Simultaneous bands "
                        "as a scenario. No mixture parameter fitted or equilibrium or phase identity established.")


if __name__ == "__main__":
    sys.stdout.buffer.write(trial.encode(replay()))

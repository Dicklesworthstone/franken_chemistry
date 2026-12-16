"""Replay fc-bd-001-x3qpx, including the pre-reveal input and prediction locks."""
from copy import deepcopy
from hashlib import sha256
from math import isfinite
from pathlib import Path
from statistics import mean
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
import lipid_route
import lipid_trial as trial
from thermal_estimates import check, report

PROJECTION = "32a061cdcbef409cfe1c1d2ac81270e13839412124dfad77cae3557c323e370d"
FORECAST = "e64c582136055c4e891827eeaca5a561474d9f1b5a68f7c19a8e43a3df0decbc"
ROUTE = "64db3377ae946b56b31db703a8f21b45a6cb48e5db9800932e45715224a8e9e1"
ARMS = (*trial.MODELS, "linear", "high")


def mask(docs):
    redacted = deepcopy(docs)
    for doc in redacted.values():
        doc["Citation"] = {"sDOI": doc["Citation"]["sDOI"]}
        doc["PureOrMixtureData"].reverse()
        for group in doc["PureOrMixtureData"]:
            if len(group["Component"]) > 1:
                group.pop("PhaseID", None)
                group["NumValues"].reverse()
                for point in group["NumValues"]:
                    point.pop("PropertyValue", None)
    return redacted


def locked(data, fingerprint):
    check(sha256(trial.encode(data)).hexdigest() == fingerprint, "frozen calculation changed",
          "Compare with the pre-reveal projection and forecast in Bead fc-bd-001-x3qpx.")
    return data


def summarize(records):
    scores = {}
    for arm in ARMS:
        errors = [prediction[arm]-observed for prediction, observed, _ in records]
        scores[arm] = dict(mae_K=mean(map(abs, errors)), bias_K=mean(errors),
                           worst_K=max(map(abs, errors)), within_3_K=sum(abs(e) <= 3 for e in errors))
    for arm in trial.MODELS:
        score = scores[arm]
        score["passes"] = (score["mae_K"] <= 3 and 5*score["within_3_K"] >= 4*len(records)
                           and score["mae_K"] < min(scores[k]["mae_K"] for k in ("linear", "high")))
        score["label_hits"] = sum(pred[arm+"_last"] == label for pred, _, label in records if label is not None)
    return dict(rows=len(records), labels=sum(k is not None for _, _, k in records), scores=scores)


def check_design(pairs, dose):
    target = dose/(1+dose)
    selected = []
    for key, readings in sorted(pairs.items()):
        distance = min(abs(pred["x"]-target) for pred, _, _ in readings)
        nearest = [(pred, t) for pred, t, _ in readings if abs(pred["x"]-target) == distance]
        check(len(nearest) == 1, "ambiguous nearest measurement")
        pred, actual = nearest[0]
        margin = trial.margin(actual, key[1]-2)
        selected.append(dict(pair=list(key), x=pred["x"], distance=round(distance, 9),
                             observed_margin_K=round(margin, 8),
                             errors_K={m: round(pred[m]-actual, 8) for m in trial.MODELS}))
    return dict(dose=dose, selected=selected,
                passes={m: all(r["observed_margin_K"] >= 1 and abs(r["errors_K"][m]) <= 3
                               for r in selected) for m in trial.MODELS})


def observed(rows, curves, doi):
    index = {tuple(c["pair"]): {r["x"]: r for r in c["temperatures"]} for c in curves}
    crossings = {tuple(c["pair"]): c["crossing"] for c in curves}
    pairs = {key: [] for key in index}
    eutectic = []
    endpoints = 0
    for group in rows:
        pair = trial.ids(group)
        name, method = trial.prop(group)
        if len(pair) != 2 or name not in (trial.SLE, trial.EUT):
            continue
        if name == trial.EUT:
            if doi == trial.LIPID:
                for pt in group["NumValues"]:
                    actual = trial.value(group, pt)
                    eutectic.append({m: crossings[pair][m]["K"]-actual for m in trial.MODELS})
            continue
        check(method == "DTA" and pair in pairs, "unrecognized liquidus series")
        crystals = [phase.get("RegNum", {}).get("nOrgNum") for phase in group.get("PhaseID", [])
                    if "crystal" in phase["ePhase"].lower()]
        label = crystals[0] if len(crystals) == 1 and crystals[0] in pair else None
        for pt in group["NumValues"]:
            x = trial.conditions(group, pt, trial.SOURCES[doi][1])
            if x in (0, 1):
                endpoints += 1
                continue
            actual = trial.value(group, pt)
            check(isfinite(actual) and actual > 0, "invalid temperature")
            pairs[pair].append((index[pair][x], actual, label))
    for key, grid in index.items():
        check({r["x"] for r, _, _ in pairs[key]} == grid.keys(), "missing forecast or reading")
    result = dict(pure_endpoints=endpoints, unique=sum(map(len, index.values())),
                  pairs=[dict(pair=list(k), **summarize(rs)) for k, rs in sorted(pairs.items())],
                  **summarize([r for rs in pairs.values() for r in rs]))
    if doi == trial.LIPID:
        check(eutectic, "expected explicit eutectic measurements")
        result["eutectic"] = {m: dict(n=len(eutectic), mae_K=mean(abs(e[m]) for e in eutectic),
                                     within_3_K=sum(abs(e[m]) <= 3 for e in eutectic)) for m in trial.MODELS}
    return pairs, result


def score(docs, forecast, route):
    studies = {}
    for doi in trial.SOURCES:
        data = docs[doi]["PureOrMixtureData"]
        pairs, studies[doi] = observed(data, forecast["studies"][doi], doi)
        if doi == trial.LIPID:
            primary = check_design(pairs, 4.)
            secondary = check_design(pairs, route["dose"])
            (t1,), (t2,) = ([t for r, t, _ in pairs[i, 4] if r["x"] == .8] for i in (1, 2))
            swap = dict(thymol_minus_menthol_K=round(t2-t1, 8), passes=abs(t2-t1) <= 1.)
    return report(studies=studies, original=primary, secondary=secondary, swap=swap,
                  basis="Historical masked binary observations, pure inputs measured. "
                        "Ternary design, preparation, kinetics and readout untested.")


def replay():
    docs = trial.documents()
    inputs = locked(trial.project(mask(docs)), PROJECTION)
    check(trial.project(docs) == inputs, "response leakage into input")
    forecast = locked(trial.forecast(inputs), FORECAST)
    route = locked(lipid_route.optimize(inputs), ROUTE)
    return score(docs, forecast, route)


if __name__ == "__main__":
    sys.stdout.buffer.write(trial.encode(replay()))

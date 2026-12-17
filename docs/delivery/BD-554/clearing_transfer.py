"""An independent challenge. Predict three eutectics without any mixture coordinates."""

import json
import sys
from decimal import Decimal
from hashlib import sha256
from pathlib import Path
from statistics import mean

sys.path.insert(0, str(Path(__file__).resolve().parent))
import clearing_trial
import lipid_trial as model
from clearing_score import locked
from thermal_estimates import check, report

SOURCE = "35127485b415537a2f020b8ac46a7127882c5bb33caa5fd6594480b3be61a7da"
PURE = "78868019270283059477ccc5735de7176b5e45a237369753a64f5f9b585379e3"
MINIMA = "5bb64e7e6ad94affb726f8a40637f843cc8e67ccc0590e22e22ebb60120cf34f"
INPUT = "1259f2757bf6bea6f1bbe5a059fc78942c3efb7e67e5d86af99c3d6804e14069"
CURVES = "a49ec4bec13455d75013456a7d6fd4339bd4dac9edfab506b7f72eca5724da2f"
DOI = "10.1016/j.tca.2012.09.024"
KEYS = [
    "RZVAJINKPMORJF-UHFFFAOYSA-N",
    "RYYVLZVUVIJVGH-UHFFFAOYSA-N",
    "CIWBSHSKHKDKBQ-JLAZNSOCSA-N",
    "KRKNYBCHXYNGOX-UHFFFAOYSA-N",
]
SITES = [11, 14, 12, 13]
PARTNERS = (2, 3, 4)
RULE = {
    "primary": "ideal",
    "all_minima_within_K": 3,
    "lowest_correct": True,
    "max_mae_K": 3,
    "min_within_5K": 0.8,
    "beat": "linear",
}


def study():
    raw = Path("quarantine/j.tca.2012.09.024.json").read_bytes()
    check(sha256(raw).hexdigest() == SOURCE, "changed transfer study", "Restore the original ThermoML file.")
    doc = json.loads(raw, parse_float=Decimal)
    keys = {c["RegNum"]["nOrgNum"]: c["sStandardInChIKey"] for c in doc["Compound"]}
    check(keys == dict(enumerate(KEYS, 1)) and doc["Citation"]["sDOI"] == DOI, "wrong compounds or study")
    return doc["PureOrMixtureData"]


def pure(groups):
    cards = [{"sites": n} for n in SITES]
    for g in groups:
        if len(model.ids(g)) != 1:
            continue
        (i,) = model.ids(g)
        (p,) = g["NumValues"]
        key = {("Normal melting temperature, K", "DTA:corrimp"): "tm", (model.HEAT, "DSC"): "h"}[model.prop(g)]
        check(key not in cards[i - 1], "ambiguous pure record")
        cards[i - 1][key] = model.value(g, p) * (1000 if key == "h" else 1)
    return cards


def minima(cards):
    check(len(cards) == 4 and all(set(p) == {"sites", "tm", "h"} for p in cards), "expected four pure records")
    return report(
        rule=RULE,
        minima=[{arm: model.minimum([cards[0], cards[j - 1]], arm) for arm in model.MODELS} for j in PARTNERS],
    )


def coordinates(groups):
    return sorted(
        [model.ids(g)[1], model.conditions(g, p, 101)]
        for g in groups
        if len(model.ids(g)) == 2 and model.prop(g) == (model.SLE, "DTA")
        for p in g["NumValues"]
    )


def curves(inputs):
    cards, grid = inputs
    points = []
    for j, x in grid:
        check(j in PARTNERS and 0 < x < 1, "expected interior binary composition")
        pair = [cards[0], cards[j - 1]]
        point = {"partner": j, "x": x, "linear": round(x * pair[0]["tm"] + (1 - x) * pair[1]["tm"], 8)}
        for arm in model.MODELS:
            temp, (a, b) = model.predict(pair, [x, 1 - x], arm)
            point[arm] = temp
            point[arm + "_last"] = 1 if a >= b else j
        points.append(point)
    return report(rule=RULE, points=points)


def replay():
    groups = study()
    cards = locked(pure([g for g in groups if len(model.ids(g)) == 1]), PURE)
    predicted = locked(minima(cards), MINIMA)["minima"]
    points = locked(curves(locked([cards, coordinates(groups)], INPUT)), CURVES)["points"]
    eutectics, labels = {}, []
    for g in groups:
        if len(model.ids(g)) == 1:
            continue
        i, j = model.ids(g)
        check(i == 1 and j in PARTNERS, "unexpected partner")
        if model.prop(g) == (model.EUT, "DTA"):
            (p,) = g["NumValues"]
            check(j not in eutectics, "duplicate invariant")
            eutectics[j] = model.value(g, p)
        else:
            check(model.prop(g) == (model.SLE, "DTA"), "unexpected endpoint")
            (last,) = [h["RegNum"]["nOrgNum"] for h in g["PhaseID"] if h["ePhase"] == "Crystal"]
            check(last in (i, j), "wrong crystal")
            labels.extend((j, model.conditions(g, p, 101), model.value(g, p), last) for p in g["NumValues"])
    labels.sort()
    check(
        len(points) == len(labels) == 28
        and sorted(eutectics) == list(PARTNERS)
        and all((p["partner"], p["x"]) == row[:2] for p, row in zip(points, labels, strict=True)),
        "incomplete or misaligned transfer challenge",
    )
    scores = {}
    for arm in (*model.MODELS, "linear"):
        errors = [abs(p[arm] - row[2]) for p, row in zip(points, labels, strict=True)]
        entry = {"mae": mean(errors), "within_5K": sum(e <= 5 for e in errors), "worst": max(errors)}
        scores[arm] = entry
        if arm in model.MODELS:
            temps = {j: p[arm]["K"] for j, p in zip(PARTNERS, predicted, strict=True)}
            entry["minimum_errors_K"] = [temps[j] - eutectics[j] for j in PARTNERS]
            entry["lowest_correct"] = min(temps, key=temps.get) == min(eutectics, key=eutectics.get)
            entry["last_correct"] = sum(
                p[arm + "_last"] == row[3] for p, row in zip(points, labels, strict=True)
            )
            entry["by_partner"] = [
                mean(e for e, row in zip(errors, labels, strict=True) if row[0] == j) for j in PARTNERS
            ]
    primary = scores[RULE["primary"]]
    minima_pass = (
        primary["lowest_correct"] and max(map(abs, primary["minimum_errors_K"])) <= RULE["all_minima_within_K"]
    )
    curves_pass = (
        primary["mae"] <= RULE["max_mae_K"]
        and primary["within_5K"] / 28 >= RULE["min_within_5K"]
        and primary["mae"] < scores[RULE["beat"]]["mae"]
    )

    # Retrospective check of how much identifying the last crystal actually tested.
    def more_abundant(j, x):
        if x == 0.5:
            return 1 if cards[0]["tm"] > cards[j - 1]["tm"] else j
        return 1 if x > 0.5 else j

    return report(
        source=SOURCE,
        minima_lock=MINIMA,
        curve_lock=CURVES,
        n=len(points),
        scores=scores,
        minima_pass=minima_pass,
        curves_pass=curves_pass,
        distinct_coordinates=len({(j, x) for j, x, _, _ in labels}),
        post_reveal_abundance_hits=sum(more_abundant(j, x) == last for j, x, _, last in labels),
    )


def main():
    if sys.argv[1:] in ([], ["score"]):
        return replay()
    (action,) = sys.argv[1:]
    if action == "pure":
        return pure(study())
    if action == "minima":
        return minima(json.load(sys.stdin))
    if action == "project":
        groups = study()
        return [pure(groups), coordinates(groups)]
    if action == "curves":
        return curves(json.load(sys.stdin))
    check(False, "expected pure, minima, project, curves or score")


if __name__ == "__main__":
    clearing_trial.run(main)

"""Score the pinned holdout. Save residuals only outside Git with quarantined data."""
import json
import sys
from collections import defaultdict
from pathlib import Path
from statistics import mean

sys.path.insert(0, str(Path(__file__).resolve().parent))
import trial
from trial import ARMS, KEYS, TARGET, digest, model, require

LOCK = "907361c6096769b1a032515f9071f05df7341436c0da86fc49920e3c60392a47"
OUTCOMES = {"je200800f": "dd803cb15da672fdf3bc71cc6814d3098da1de2b24ab44f8c6acf81aff53eba3",
            **{p: trial.DONORS[p] for p in ("je400686f", "je200681k")}}
PAIRS = {TARGET: 6, "je400686f": 6, "je200681k": 3}


def check_lock(curves):
    path = trial.HERE/"manifest.sha256"
    require(digest(path) == LOCK, "changed manifest")
    for line in path.read_text().splitlines():
        expected, name = line.split()
        item = trial.HERE/name if name in ("trial.py", "PROTOCOL.md") else trial.HERE.parent/name
        require(digest(curves if name == "curves.json" else item) == expected, "changed lock input "+name)


def observations(directory, paper):
    path = directory/(paper+".json")
    require(digest(path) == OUTCOMES[paper], "changed outcome source")
    doc = json.loads(path.read_bytes())
    require(doc["Citation"]["sDOI"] == "10.1021/"+paper, "wrong DOI")
    names = {c["RegNum"]["nOrgNum"]: KEYS[c["sStandardInChIKey"]] for c in doc["Compound"]}
    groups = defaultdict(list)
    for g in doc["PureOrMixtureData"]:
        if len(g["Component"]) == 2:
            groups["".join(sorted(names[k] for k in model.ids(g)))].append(g)
    require(len(groups) == PAIRS[paper], "unaccounted binary system")
    result = {}
    for pair, blocks in groups.items():
        rows, crystals, eut = [], [], []
        for g in blocks:
            prop, method = model.prop(g)
            solid = [names[p["RegNum"]["nOrgNum"]] for p in g["PhaseID"]
                     if p["ePhase"] in ("Crystal", "Crystal 1")]
            if prop == "Eutectic composition: mole fraction":
                continue
            if prop == model.EUT:
                require(sorted(solid) == list(pair) and any(p["ePhase"] == "Air at 1 atmosphere"
                                                           for p in g["PhaseID"]), "eutectic state")
                pt, = g["NumValues"]
                uncertainty = pt["PropertyValue"][0]["CombinedUncertainty"]["nCombExpandUncertValue"]
                eut.append((model.value(g, pt), uncertainty))
                continue
            require(prop == model.SLE and method.startswith("DTA"), "unknown endpoint")
            phase, = solid
            crystals.append(phase)
            require(g["Property"][0]["PropPhaseID"]["ePropPhase"] == "Liquid", "phase")
            for pt in g["NumValues"]:
                x = model.conditions(g, pt, 101)
                if names[model.ids(g)[0]] != pair[0]:
                    x = 1-x
                rows.append((x, model.value(g, pt), phase))
        require(sorted(crystals) == list(pair) and len(eut) == 1, "incomplete crystal assignment")
        result[pair] = (rows, *eut[0])
    return result


def metrics(rows):
    require(rows, "no scored interior temperatures")
    n = len(rows)
    return {"n": n, "correct_last": sum(r["correct"] for r in rows),
            "within_3K": sum(abs(r["ideal"]) <= 3 for r in rows),
            "mae_K": {k: mean(abs(r[k]) for r in rows) for k in ARMS},
            "signed_mean_K": mean(r["ideal"] for r in rows), "max_K": max(abs(r["ideal"]) for r in rows)}


def panel(directory, paper, cards, grid):
    pairs, excluded, rows, endpoints = {}, {}, [], 0
    for pair, (points, eut, uncertainty) in observations(directory, paper).items():
        interior = [p for p in points if 0 < p[0] < 1]
        endpoints += len(points)-len(interior)
        if pair not in grid:
            excluded[pair] = len(interior)
            continue
        subset = [cards[k] for k in pair]
        local = []
        for x, obs, phase in interior:
            predicted = trial.at(subset, x)
            correct = predicted["last"] == pair.index(phase)
            local.append({"x": x, "correct": correct, **{k: predicted[k]-obs for k in ARMS}})
        rows.extend(local)
        pairs[pair] = {**metrics(local), "errors": local, "eut_error_K": grid[pair]["crossing"]["K"]-eut,
                       "eut_expanded_K": uncertainty}
    m = metrics(rows)
    denominator = len(rows)+sum(excluded.values())
    n_eut = sum(abs(p["eut_error_K"]) <= 3 for p in pairs.values())
    mae = m["mae_K"]
    gates = {"coverage": not excluded and len(pairs) == PAIRS[paper], "mean": mae["ideal"] <= 3,
             "within": 5*m["within_3K"] >= 4*denominator, "crystal": 10*m["correct_last"] >= 9*denominator,
             "controls": mae["ideal"] < min(mae["linear"], mae["fixed_heat"]), "eutectics": n_eut == PAIRS[paper]}
    return {**m, "all_interior": denominator, "endpoints": endpoints, "excluded": excluded, "pairs": pairs,
            "eut_within_3K": n_eut, "eut_mae_K": mean(abs(p["eut_error_K"]) for p in pairs.values()),
            "mean_pair_mae_K": mean(p["mae_K"]["ideal"] for p in pairs.values()), "gates": gates,
            "pass": all(gates.values())}


def score(directory, curves):
    check_lock(curves)
    frozen = json.loads(curves.read_bytes())
    data = trial.pure_inputs(directory)
    # Reproduce the entire sealed grid before accepting any score.
    require(json.loads(json.dumps(trial.freeze(data))) == frozen, "forecast drift")
    scored = {paper: panel(directory, paper, trial.library(data) if paper == TARGET else data[paper], grid)
              for paper, grid in frozen["panels"].items()}
    return {"colour": "Estimated", "admitted": False, "grants": [], "panels": scored}


if __name__ == "__main__":
    root, predictions, output = map(Path, sys.argv[1:])
    trial.dump(output, score(root, predictions))

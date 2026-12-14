"""Exploratory search using revealed binary measurements. No ternary data for these candidates."""
from collections import defaultdict
from contextlib import chdir
from itertools import combinations, product
from math import fsum, isclose
from pathlib import Path
import json
import runpy


def search():
    scorer = runpy.run_path("transfer_score.py")
    mask = runpy.run_path("transfer_mask.py")
    with chdir("isolated"):
        engine = runpy.run_path("transfer_predict.py")
    doc = mask["lactates"]()
    source, digest = mask["m"]["source"](doc["doi"])
    lock = json.loads(Path("isolated/transfer_predictions.json").read_bytes())
    assert digest == lock["studies"][doc["doi"]]["sha256"]
    blocks = {r["nPureOrMixtureDataNumber"]: r for r in source["PureOrMixtureData"]}
    rows = doc["rows"]
    y, u = defaultdict(dict), defaultdict(dict)
    for i, row in enumerate(rows):
        for k, (block, j, _) in row["locators"].items():
            y[i][k], u[i][k] = scorer["read"](blocks[block], j)
    winners, eligible = [], 0
    for i, j in combinations(range(len(rows)), 2):
        if 3 in rows[i]["pair"]+rows[j]["pair"] or rows[i]["pair"] == rows[j]["pair"]:
            continue
        eligible += 1
        a, b = sorted((i, j), key=lambda s: -y[s]["c"])
        test = scorer["impedance"](y, u, a, b)
        if test["worst_case_pass"]:
            count = len(set(rows[a]["pair"]+rows[b]["pair"]))
            winners.append(dict(components=count, fast_slow=[a, b], **test))
    winners.sort(key=lambda r: (r["components"], r["worst_mismatch"], -r["min_speed_gap"]))
    fast, slow = winners[0]["fast_slow"]
    assert rows[fast]["pair"] == [2, 6] and rows[slow]["pair"] == [2, 4]

    def recipe(i):
        row = rows[i]
        masses = {c["name"]: x*c["molar_mass"]
                  for x, c in zip([row["x"], 1-row["x"]], row["cards"], strict=True)}
        return {k: v/fsum(masses.values()) for k, v in masses.items()}

    def stocks(signs):
        return [{k: float(y[i][k]+u[i][k]*s) for k, s in zip(("rho", "c"), pair, strict=True)}
                for i, pair in zip((fast, slow), (signs[:2], signs[2:]), strict=True)]

    def measure(w, inputs, model):
        a, b = inputs
        d = engine["p"]["optics"]([w, 1-w], [a["rho"], b["rho"]], None)["additive"]
        v = w*d/a["rho"]
        speed = [a["c"], b["c"]]
        if model == "Wood":
            beta = fsum(t/(s["rho"]*s["c"]**2) for t, s in zip((v, 1-v), inputs, strict=True))
            c = (beta*d)**-.5
        elif model == "Nomoto":
            c = (v*speed[0]**(1/3)+(1-v)*speed[1]**(1/3))**3
        else:
            assert model == "volume"
            c = v*speed[0]+(1-v)*speed[1]
        return assess(d, c, inputs)

    def assess(d, c, inputs):
        z = [s["rho"]*s["c"] for s in inputs] + [d*c]
        mid = sum(5000/s["c"] for s in inputs)
        return dict(rho=d, c=c, delay_us=1e4/c, offset_us=1e4/c-mid,
                    span=2*(max(z)-min(z))/(max(z)+min(z)))

    nominal = stocks([0]*4)
    models = ("volume", "Nomoto", "Wood")
    # Minimax over all three stock-mixing laws. Retain the original midpoint and impedance targets.
    def loss(i):
        return max(abs(measure(i/10000, nominal, k)["offset_us"]) for k in models)

    w = min(range(1, 10000), key=loss)/10000
    feeds = [recipe(i) for i in (fast, slow)]
    cards = {c["name"]: c for i in (fast, slow) for c in rows[i]["cards"]}
    mass = {k: w*feeds[0].get(k, 0)+(1-w)*feeds[1].get(k, 0) for k in cards}
    assert isclose(fsum(mass.values()), 1., rel_tol=1e-12)
    mole = [v/cards[k]["molar_mass"] for k, v in mass.items()]
    pure = engine["acoustic"](list(cards.values()), [v/fsum(mole) for v in mole])
    direct = {k: assess(pure["rho"]["additive"], pure["c"][k], nominal) for k in models}
    midpoint = {k: measure(w, nominal, k) for k in models}
    extremes = [measure(w, stocks(signs), k) for signs in product((-1, 1), repeat=4) for k in models]
    return dict(colour="Estimated", admitted=False, grants=[], selection="after reveal",
                eligible=eligible, survivors=winners, fast_mass=w, feed_mass=feeds, composition_mass=mass,
                stock=midpoint, pure=direct, corner_cases=len(extremes),
                max_corner_offset_us=max(abs(v["offset_us"]) for v in extremes),
                max_corner_span=max(v["span"] for v in extremes))


if __name__ == "__main__":
    with Path("redesign.json").open("x") as fp:
        json.dump(search(), fp, sort_keys=True, allow_nan=False, indent=2)
        fp.write("\n")

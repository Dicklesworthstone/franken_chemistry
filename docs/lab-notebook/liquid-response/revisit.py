"""Retrospective transfer to the old studies and an inverse test for the missing binary."""
from collections import defaultdict
from hashlib import sha256
from itertools import groupby
from math import fsum, isclose
from pathlib import Path
import json
import runpy

Liquid = runpy.run_path("sparse/liquid_response.py")["LiquidResponse"]
scorer = runpy.run_path("score.py")
old = runpy.run_path("split.py")


def measured(doc):
    source, digest = old["source"](doc["doi"])
    assert digest == doc["sha256"]
    blocks = {b["nPureOrMixtureDataNumber"]: b for b in source["PureOrMixtureData"]}
    obs = []
    for row in doc["rows"]:
        values = {}
        for k, (block, index, _) in row["locators"].items():
            v, = blocks[block]["NumValues"][index]["PropertyValue"]
            values[k] = float(v["nPropValue"])
        obs.append(values)
    return obs


def pure(row):
    return {a["name"]: dict(kg_mol=a["molar_mass"]/1000, **{k: a[k] for k in row["locators"]})
            for a in row["cards"]}


def retrospective(docs, use_three=False):
    flags = {(doi, tuple(names)) for doi, names in json.loads(Path("prior/audit.json").read_bytes())["flagged"]}
    cases = defaultdict(list)
    for d in docs:
        obs = measured(d)
        for _, indices in groupby(range(len(obs)), key=lambda i: d["rows"][i]["pair"]):
            indices = list(indices)
            choice = min(indices, key=lambda i: (abs(d["rows"][i]["T"]-298.15),
                                                 abs(d["rows"][i]["x"]-.5), d["rows"][i]["T"], d["rows"][i]["x"]))
            ref = d["rows"][choice]
            cards = pure(ref)
            a, b = cards
            if (d["doi"], (a, b)) in flags:
                continue
            chosen = {choice}
            if use_three:
                eligible = [i for i in indices if d["rows"][i]["T"] == ref["T"]]
                for goal in (.2, .8):
                    chosen.add(min(eligible, key=lambda i: (abs(d["rows"][i]["x"]-goal), d["rows"][i]["x"])))
                assert len(chosen) == 3
            pair = dict(ids=[a, b], samples=[dict(x=d["rows"][i]["x"], **obs[i]) for i in sorted(chosen)])
            model = Liquid(ref["T"], ref["p"], cards, [pair], ref["locators"]["c"][2], "reduced")
            one = Liquid(ref["T"], ref["p"], cards,
                         [dict(ids=[a, b], samples=[dict(x=ref["x"], **obs[choice])])], ref["locators"]["c"][2], "reduced")
            for i in indices:
                if i in chosen:
                    continue
                r = d["rows"][i]
                target = model.at_temperature(r["T"], pure(r))
                x = {a: r["x"], b: 1-r["x"]}
                estimates = dict(reduced=target.estimate(x), additive=target.estimate(x, "additive"))
                if use_three:
                    estimates["one"] = one.at_temperature(r["T"], pure(r)).estimate(x)
                phi = x[a]*target.q[a]["rho"]/(x[a]*target.q[a]["rho"]+x[b]*target.q[b]["rho"])
                estimates["volume"] = {k: phi*target.pure[a][k]+(1-phi)*target.pure[b][k] for k in obs[i]}
                cases[d["doi"]].append(((d["doi"], i), obs[i], estimates))
    return {doi: scorer["evaluate"](v) for doi, v in cases.items()}


def inverse(lactates):
    design = json.loads(Path("prior/redesign.json").read_bytes())
    mass = design["composition_mass"]
    obs = measured(lactates)
    ref = design["survivors"][0]["fast_slow"]
    endpoints = [obs[i] for i in ref]
    middle = fsum(5000/y["c"] for y in endpoints)
    z = [y["rho"]*y["c"] for y in endpoints]
    ratio = 1.99/2.01
    assert max(z)*ratio <= min(z) and endpoints[0]["c"]-endpoints[1]["c"] >= 40
    cards, pairs = {}, []
    for idx in ref:
        r = lactates["rows"][idx]
        assert r["T"] == 298.15 and r["p"] == 100 and r["locators"]["c"][2] == 3
        controls = pure(r)
        cards.update(controls)
        points = [dict(x=v["x"], **obs[i]) for i, v in enumerate(lactates["rows"]) if v["pair"] == r["pair"]]
        pairs.append(dict(ids=list(controls), samples=points))
    total = fsum(mass[i]/cards[i]["kg_mol"] for i in cards)
    x = {i: mass[i]/cards[i]["kg_mol"]/total for i in cards}
    a, b = "ethanol", "butan-1-ol"
    partial = Liquid(298.15, 100, cards, pairs, 3)
    try:
        partial.estimate(x)
    except ValueError as exc:
        assert a in str(exc) and b in str(exc)
    else:
        raise AssertionError("Missing alcohol pair was silently imputed")
    fraction = x[a]/(x[a]+x[b])
    ideal = partial.estimate({k: fraction if k == a else 1-fraction if k == b else 0 for k in x}, "additive")

    def candidate(density, speed):
        sample = dict(x=fraction, rho=density, c=speed)
        model = Liquid(298.15, 100, cards, pairs+[dict(ids=[a, b], samples=[sample])], 3)
        return model.estimate(x)

    def window(density):
        rho = candidate(density, ideal["c"])["rho"]
        lower = max(1e4/(middle+.02), ratio*max(z)/rho)
        upper = min(1e4/(middle-.02), min(z)/(ratio*rho))
        # At fixed binary density the ternary speed is increasing in binary speed.
        def boundary(goal):
            lo, hi = 500., 2500.
            assert candidate(density, lo)["c"] < goal < candidate(density, hi)["c"]
            for _ in range(60):
                mid = (lo+hi)/2
                if candidate(density, mid)["c"] < goal:
                    lo = mid
                else:
                    hi = mid
            assert isclose(candidate(density, hi)["c"], goal, rel_tol=1e-12)
            return hi
        return dict(assumed_binary_rho=density, estimated_middle_rho=rho,
                    binary_speed_interval=[boundary(lower), boundary(upper)] if lower <= upper else None)

    return dict(missing=[a, b], ethanol_mole_fraction=fraction, ethanol_mass_fraction=mass[a]/(mass[a]+mass[b]),
                assumptions="Kohler, linear interpolation on two published pairs, nominal endpoints",
                windows=[window(ideal["rho"]+d) for d in (-5, 0, 5)])


if __name__ == "__main__":
    archives = ("pure", "transfer")
    docs = []
    for name in archives:
        raw = Path(f"prior/{name}.json").read_bytes()
        manifest = Path("prior/frozen.sha256" if name == "pure" else "prior/transfer.sha256").read_text()
        assert f"{sha256(raw).hexdigest()}  isolated/inputs/{name}.json" in manifest.splitlines()
        docs.extend(json.loads(raw))
    scores = retrospective(docs)
    result = dict(colour="Estimated", admitted=False, grants=[], assessment="exposed data",
                  by_paper=scores, three_controls=retrospective(docs, True), candidate=inverse(docs[6]))
    with Path("revisit.json").open("x") as fp:
        json.dump(result, fp, allow_nan=False, indent=2, sort_keys=True)
        fp.write("\n")
    print(result["candidate"])
    for doi, study in scores.items():
        print(doi, study["n"], study["joint"])

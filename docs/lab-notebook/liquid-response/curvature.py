"""Binary stress test. Run mask, forecast and score separately, with only controls in the forecast directory."""
from collections import defaultdict
from hashlib import sha256
from pathlib import Path
import json
import runpy
import sys

if not __debug__:
    raise RuntimeError("Assertions must be enabled")
PAPERS = ["10.1021/je5009334"]+["10.1016/j.jct."+k for k in
                                ("2006.03.010", "2006.06.008", "2007.05.016", "2008.02.005")]


def parse(doi, strip=False):
    m = runpy.run_path("mask.py")
    doc, digest = m["read"](doi)
    ids = {c["RegNum"]["nOrgNum"]: c for c in doc["Compound"]}
    pure = defaultdict(dict)
    indices = defaultdict(lambda: defaultdict(dict))
    blocks = {b["nPureOrMixtureDataNumber"]: b for b in doc["PureOrMixtureData"]}
    assert len(blocks) == len(doc["PureOrMixtureData"])
    for block, b in blocks.items():
        prop, = b["Property"]
        spec, = [v for v in prop["Property-MethodID"]["PropertyGroup"].values() if isinstance(v, dict)]
        k = m["PROPS"].get(spec["ePropName"])
        if k not in ("rho", "c"):
            continue
        assert [a["ePhase"] for a in b["PhaseID"]] == ["Liquid"]
        pair = tuple(sorted(v["RegNum"]["nOrgNum"] for v in b["Component"]))
        assert len(pair) in (1, 2)
        for j, row in enumerate(b["NumValues"]):
            state, x = m["conditions"](b, row, pair)
            t = state["Temperature, K"]
            assert state["Pressure, kPa"] == 101 and "Frequency, MHz" not in state
            if len(pair) == 1:
                v, = row["PropertyValue"]
                card = pure[pair[0], t]
                assert v["nPropNumber"] == prop["nPropNumber"]
                card.setdefault(k, []).append(float(v["nPropValue"]))
            elif min(x.values()) > 0:
                loc = indices[pair][t, float(x[pair[0]])]
                assert k not in loc
                loc[k] = [block, j]
            elif strip:
                del row["PropertyValue"]
    for card in pure.values():
        for k, values in card.items():
            assert max(values)-min(values) <= {"rho": .101, "c": 1}[k]
            card[k] = sum(values)/len(values)
    systems = []
    for pair, table in sorted(indices.items()):
        assert all(set(v) == {"rho", "c"} for v in table.values())
        points = [x for t, x in table if t == 298.15]
        chosen = [min(points, key=lambda x: (abs(x-goal), x)) for goal in (.2, .5, .8)]
        assert len(set(chosen)) == 3
        samples = []
        for x in chosen:
            sample = dict(x=x)
            for k, (b, j) in table.pop((298.15, x)).items():
                v, = blocks[b]["NumValues"][j]["PropertyValue"]
                assert v["nPropNumber"] == blocks[b]["Property"][0]["nPropNumber"]
                sample[k] = float(v["nPropValue"])
            samples.append(sample)
        if strip:
            for loc in table.values():
                for b, j in loc.values():
                    del blocks[b]["NumValues"][j]["PropertyValue"]
        names = [ids[i]["sStandardInChIKey"] for i in pair]
        controls = {}
        for t in sorted({t for t, x in table}):
            assert all(set(pure[i, t]) == {"rho", "c"} for i in pair)
            controls[str(t)] = {ids[i]["sStandardInChIKey"]: dict(kg_mol=m["molar_mass"](ids[i]["sFormulaMolec"]),
                                                                   **pure[i, t]) for i in pair}
        targets = [dict(t=t, x=x, loc=loc) for (t, x), loc in sorted(table.items())]
        systems.append(dict(ids=names, components=controls, samples=samples, targets=targets))
    return dict(doi=doi, source_sha256=digest, systems=systems)


def predict(system):
    liquid = runpy.run_path("liquid_response.py")["LiquidResponse"]
    ids, samples = system["ids"], system["samples"]
    models = {name: liquid(298.15, 101., system["components"]["298.15"],
                           [dict(ids=ids, samples=points)], interpolation=mode)
              for name, points, mode in (("one", samples[1:2], "reduced"),
                                         ("linear", samples, "linear"), ("three", samples, "reduced"))}
    out = []
    for r in system["targets"]:
        t, x = r["t"], r["x"]
        assert set(r) == {"t", "x", "loc"}
        pure = system["components"][str(t)]
        fractions = {ids[0]: x, ids[1]: 1-x}
        result = {name: model.at_temperature(t, pure).estimate(fractions) for name, model in models.items()}
        result["additive"] = models["one"].at_temperature(t, pure).estimate(fractions, "additive")
        a, b = [pure[i] for i in ids]
        v = x*a["kg_mol"]/a["rho"]
        phi = v/(v+(1-x)*b["kg_mol"]/b["rho"])
        result["volume"] = dict(rho=result["additive"]["rho"], c=phi*a["c"]+(1-phi)*b["c"])
        out.append(result)
    return out


def write(path, obj):
    with Path(path).open("x") as fp:
        json.dump(obj, fp, sort_keys=True, allow_nan=False, separators=(",", ":"))


if __name__ == "__main__":
    if sys.argv[1:] == ["mask"]:
        docs = [parse(doi) for doi in PAPERS]
        assert docs == [parse(doi, True) for doi in PAPERS]
        assert len({tuple(sorted(s["ids"])) for d in docs for s in d["systems"]}) == 20
        print([sum(len(s["targets"]) for s in d["systems"]) for d in docs])
        write("stress/controls.json", docs)
    elif sys.argv[1:] == ["forecast"]:
        raw = Path("controls.json").read_bytes()
        studies = {d["doi"]: dict(source_sha256=d["source_sha256"], systems=[predict(s) for s in d["systems"]])
                   for d in json.loads(raw)}
        write("forecast.json", dict(colour="Estimated", admitted=False, grants=[], studies=studies,
                                    input_sha256=sha256(raw).hexdigest()))
    else:
        raise SystemExit("expected mask or forecast")

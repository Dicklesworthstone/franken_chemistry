"""One three-property mixture control per binary system across all temperatures."""
from collections import defaultdict
from decimal import Decimal
from pathlib import Path
import json
import runpy

mask = runpy.run_path("mask.py")
PAPERS = ["10.1016/j.jct.2007.02.008", "10.1021/je901020a", "10.1016/j.jct.2009.08.016", "10.1021/je8009336"]


def extract(doi, strip=False):
    doc, digest = mask["read"](doi)
    compounds = {c["RegNum"]["nOrgNum"]: c for c in doc["Compound"]}
    name = {i: c["sStandardInChIKey"] for i, c in compounds.items()}
    assert len(set(name.values())) == len(compounds)
    pure, groups = defaultdict(dict), defaultdict(lambda: defaultdict(dict))
    blocks = {b["nPureOrMixtureDataNumber"]: b for b in doc["PureOrMixtureData"]}
    assert len(blocks) == len(doc["PureOrMixtureData"])

    def value(block, j):
        b = blocks[block]
        obs, = b["NumValues"][j]["PropertyValue"]
        assert b["Property"][0]["nPropNumber"] == obs["nPropNumber"]
        return float(obs["nPropValue"])

    for block, b in blocks.items():
        prop, = b["Property"]
        spec, = [v for v in prop["Property-MethodID"]["PropertyGroup"].values() if isinstance(v, dict)]
        k = mask["PROPS"].get(spec["ePropName"])
        if k is None:
            continue
        assert [a["ePhase"] for a in b["PhaseID"]] == ["Liquid"]
        ids = tuple(sorted(c["RegNum"]["nOrgNum"] for c in b["Component"]))
        assert len(ids) in (1, 2)
        for j, row in enumerate(b["NumValues"]):
            state, x = mask["conditions"](b, row, ids)
            t = state["Temperature, K"]
            assert state["Pressure, kPa"] in (101, 101.325) and "Frequency, MHz" not in state
            if len(ids) == 1:
                card = pure[ids[0], t]
                card.setdefault(k, []).append(value(block, j))
            elif min(x.values()) > 0:
                loc = groups[ids][t, x[ids[0]]]
                assert k not in loc
                loc[k] = [block, j]
            elif strip:
                del row["PropertyValue"]

    for card in pure.values():
        for k, values in card.items():
            assert max(values)-min(values) <= {"rho": .101, "n": .00001, "c": 1}[k]
            card[k] = sum(values)/len(values)
    systems = []
    for (i, j), locs in sorted(groups.items()):
        assert all(set(v) == {"rho", "c", "n"} for v in locs.values())
        t0, x0 = min(locs, key=lambda key: (abs(key[0]-298.15), abs(key[1]-Decimal(".5")), key))
        if strip:
            for key, loc in locs.items():
                if key != (t0, x0):
                    for b, index in loc.values():
                        del blocks[b]["NumValues"][index]["PropertyValue"]
        anchor = {k: value(*ref) for k, ref in locs[t0, x0].items()}
        controls = {}
        for t in sorted({t for t, x in locs}):
            assert all(set(pure[s, t]) == {"rho", "c", "n"} for s in (i, j))
            controls[str(t)] = {name[s]: dict(kg_mol=mask["molar_mass"](compounds[s]["sFormulaMolec"]),
                                              **pure[s, t]) for s in (i, j)}
        targets = [dict(t=t, x=float(x), loc=loc) for (t, x), loc in sorted(locs.items()) if (t, x) != (t0, x0)]
        systems.append(dict(ids=[name[i], name[j]], reference=t0, anchor=dict(x=float(x0), **anchor),
                            components=controls, targets=targets))
    return dict(doi=doi, source_sha256=digest, systems=systems)


if __name__ == "__main__":
    docs = [extract(d) for d in PAPERS]
    assert docs == [extract(d, strip=True) for d in PAPERS]
    assert len({tuple(sorted(s["ids"])) for d in docs for s in d["systems"]}) == 35
    for d in docs:
        print(d["doi"], len(d["systems"]), sum(len(s["targets"]) for s in d["systems"]))
    with Path("sparse/controls.json").open("x") as fp:
        json.dump(docs, fp, sort_keys=True, allow_nan=False)

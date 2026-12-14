"""Prepare binary controls. Select calibration data by temperature and fraction only."""
from collections import defaultdict
from decimal import Decimal
import json
from pathlib import Path
import runpy

if not __debug__:
    raise RuntimeError("Enable assertions")
m = runpy.run_path("mask.py")
PAPERS = ["10.1016/j."+s for s in ("jct.2003.12.005", "jct.2016.09.007", "jct.2018.02.018",
                                   "jct.2018.06.007", "tca.2014.11.009")]
EXPOSED = "10.1016/j.jct.2018.08.029"


def value(blocks, block, j):
    b = blocks[block]
    obs, = b["NumValues"][j]["PropertyValue"]
    assert obs["nPropNumber"] == b["Property"][0]["nPropNumber"]
    return float(obs["nPropValue"])


def prepare(doi, strip=False):
    doc, digest = m["read"](doi)
    ids = {c["RegNum"]["nOrgNum"]: c["sStandardInChIKey"] for c in doc["Compound"]}
    assert len(set(ids.values())) == len(doc["Compound"])
    masses = {c["RegNum"]["nOrgNum"]: m["molar_mass"](c["sFormulaMolec"]) for c in doc["Compound"]}
    blocks = {b["nPureOrMixtureDataNumber"]: b for b in doc["PureOrMixtureData"]}
    assert len(blocks) == len(doc["PureOrMixtureData"])
    pure = defaultdict(dict)
    series = defaultdict(lambda: defaultdict(dict))
    pressures, frequencies = set(), set()
    for block, b in blocks.items():
        prop, = b["Property"]
        spec, = [v for v in prop["Property-MethodID"]["PropertyGroup"].values() if isinstance(v, dict)]
        k = m["PROPS"].get(spec["ePropName"])
        if k not in ("rho", "c"):
            continue
        assert [p["ePhase"] for p in b["PhaseID"]] == ["Liquid"]
        pair = tuple(sorted(c["RegNum"]["nOrgNum"] for c in b["Component"]))
        assert len(pair) in (1, 2) and len(set(pair)) == len(pair)
        for j, row in enumerate(b["NumValues"]):
            state, x = m["conditions"](b, row, pair)
            pressures.add(state["Pressure, kPa"])
            if k == "c":
                frequencies.add(state.get("Frequency, MHz"))
            temp = state["Temperature, K"]
            if len(pair) == 1:
                card = pure[pair[0], temp]
                assert k not in card
                card[k] = value(blocks, block, j)
            elif min(x.values()) > 0:
                loc = series[pair][temp, x[pair[0]]]
                assert k not in loc
                loc[k] = [block, j]
    pressure, = pressures
    frequency, = frequencies
    systems = []
    for pair, grid in sorted(series.items()):
        assert all(set(loc) == {"rho", "c"} for loc in grid.values())
        times = sorted({t for t, _ in grid})
        ref = min(times, key=lambda t: (abs(Decimal(str(t))-Decimal("298.15")), t))
        eligible = [x for t, x in grid if t == ref]
        controls = [min(eligible, key=lambda x: (abs(x-Decimal(goal)), x)) for goal in ("0.2", "0.5", "0.8")]
        assert len(set(controls)) == 3
        if strip:
            for (t, x), loc in grid.items():
                if t != ref or x not in controls:
                    for b, j in loc.values():
                        del blocks[b]["NumValues"][j]["PropertyValue"]
        samples = [dict(x=float(x), **{k: value(blocks, *p) for k, p in grid.pop((ref, x)).items()})
                   for x in controls]
        assert all(set(pure[i, t]) == {"rho", "c"} for i in pair for t in times)
        cards = {str(t): {ids[i]: dict(kg_mol=masses[i], **pure[i, t]) for i in pair} for t in times}
        rows = [dict(t=t, x=float(x), loc=loc) for (t, x), loc in sorted(grid.items())]
        assert len(times) > 1 and rows
        systems.append(dict(ids=[ids[i] for i in pair], ref=ref, samples=samples, cards=cards, rows=rows,
                            pressure=pressure, frequency=frequency))
    return dict(doi=doi, source_sha256=digest, systems=systems)


if __name__ == "__main__":
    data = [prepare(doi) for doi in PAPERS]
    assert data == [prepare(doi, True) for doi in PAPERS]
    systems = [p for d in data for p in d["systems"]]
    assert len(systems) == 17 and sum(len(s["rows"]) for s in systems) == 905
    print("Changed temperature", sum(r["t"] != p["ref"] for p in systems for r in p["rows"]))
    with Path("thermal/inputs.json").open("x") as fp:
        json.dump(data, fp, sort_keys=True, allow_nan=False)

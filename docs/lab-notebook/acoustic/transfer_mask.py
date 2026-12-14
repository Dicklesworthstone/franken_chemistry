"""Fresh studies. Check expected identities from titles without consulting any mixed values."""
import json
import runpy
from decimal import Decimal
from pathlib import Path

if not __debug__:
    raise RuntimeError("Run with assertions enabled")
m = runpy.run_path("split.py")
LACTATES = "10.1016/j.jct.2018.07.013"
ETHERS = "10.1021/je900274n"
NAMES = {
    LACTATES: ["methyl 2-hydroxypropanoate", "DL-ethyl lactate", "methanol", "ethanol", "propan-1-ol", "butan-1-ol"],
    ETHERS: ["propan-1-ol", "2-methoxy-2-methylpropane", "diisopropyl ether", "2-methoxy-2-methylbutane"],
}


def lactates():
    d, digest = m["source"](LACTATES)
    pure, series, blocks = {}, {}, {}
    for r in d["PureOrMixtureData"]:
        prop, = r["Property"]
        spec, = [v for v in prop["Property-MethodID"]["PropertyGroup"].values() if isinstance(v, dict)]
        k = m["PROPS"].get(spec["ePropName"])
        if k not in ("rho", "c"):
            continue
        block = r["nPureOrMixtureDataNumber"]
        blocks[block] = k
        assert [v["ePhase"] for v in r["PhaseID"]] == ["Liquid"]
        ids = tuple(sorted(a["RegNum"]["nOrgNum"] for a in r["Component"]))
        for i, v in enumerate(r["NumValues"]):
            f = m["conditions"](r, v)
            assert f.pop("Temperature, K") == Decimal("298.15") and f.pop("Pressure, kPa") == 100
            freq = f.pop("Frequency, MHz", None)
            assert freq == (3 if k == "c" else None)
            if len(ids) == 1:
                assert not f and (ids[0], k) not in pure
                y, = v["PropertyValue"]
                pure[ids[0], k] = float(y["nPropValue"])
            else:
                assert len(ids) == 2 and f["id"] == ids[0] and set(f) == {"Mole fraction", "id"}
                x = Decimal(f["Mole fraction"])
                assert 0 <= x <= 1
                if 0 < x < 1:
                    loc = series.setdefault((ids, x), {})
                    assert k not in loc
                    loc[k] = [block, i, freq]
    cards = {c["RegNum"]["nOrgNum"]: c for c in d["Compound"]}
    rows = []
    for (ids, x), loc in sorted(series.items()):
        assert set(loc) == {"rho", "c"}
        material = [dict(name=cards[i]["sCommonName"][0], identity=cards[i]["sStandardInChIKey"],
                         molar_mass=m["mass"](cards[i]["sFormulaMolec"]), rho=pure[i, "rho"], c=pure[i, "c"])
                    for i in ids]
        rows.append(dict(pair=list(ids), x=float(x), cards=material, locators=loc, T=298.15, p=100))
    return dict(doi=LACTATES, sha256=digest, blocks=blocks, rows=rows)


def prepare():
    docs = [lactates(), m["mask"](ETHERS)]
    for doc in docs:
        doi = doc["doi"]
        expected = ({(i, j) for i in (1, 2) for j in range(3, 7)} if doi == LACTATES else
                    {(1, j) for j in range(2, 5)})
        assert {tuple(r["pair"]) for r in doc["rows"]} == expected
        for pair in expected:
            rows = [r for r in doc["rows"] if tuple(r["pair"]) == pair]
            assert len(rows) == (11 if doi == LACTATES else 19)
            assert all(r["T"] == 298.15 and [c["name"] for c in r["cards"]] ==
                       [NAMES[doi][j-1] for j in pair] for r in rows)
    return docs


if __name__ == "__main__":
    data = prepare()
    print([(d["doi"], len(d["rows"])) for d in data])
    with Path("isolated/inputs/transfer.json").open("x") as fp:
        json.dump(data, fp, allow_nan=False, sort_keys=True)

"""Second exercise. Do not expose any new mixture or high-pressure outcome."""
from decimal import Decimal
from hashlib import sha256
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from predict import save

TEST = dict(alcohol="10.1016/j.tca.2014.05.022", pressure="10.1021/acs.jced.5b00330",
            acid="10.1016/j.tca.2017.03.015")


def source(name):
    doi = TEST[name]
    raw = Path("quarantine", doi.split("/")[-1] + ".json").read_bytes()
    d = json.loads(raw)
    assert d["Citation"]["sDOI"] == doi
    return d, sha256(raw).hexdigest()


def extract(name):
    d, stamp = source(name)
    keys = {c["RegNum"]["nOrgNum"]: c["sStandardInChIKey"] for c in d["Compound"]}
    points = []
    anchor = {}
    for r in d["PureOrMixtureData"]:
        ids = sorted(c["RegNum"]["nOrgNum"] for c in r["Component"])
        prop, = r["Property"]
        what = prop["Property-MethodID"]["PropertyGroup"]["PhaseTransition"]["ePropName"]
        if len(ids) == 1 and (name != "pressure" or not what.startswith("Solid-liquid")):
            continue
        assert what in ("Solid-liquid equilibrium temperature, K", "Eutectic temperature, K")
        variables = {v["nVarNumber"]: v for v in r.get("Variable", [])}
        for index, pt in enumerate(r["NumValues"]):
            x = None
            pressures = [v["nConstraintValue"] for v in r.get("Constraint", [])
                         if "ePressure" in v["ConstraintID"]["ConstraintType"]]
            for pair in pt.get("VariableValue", []):
                v = variables[pair["nVarNumber"]]
                kind = v["VariableID"]["VariableType"]
                if kind.get("ePressure") == "Pressure, kPa":
                    pressures.append(pair["nVarValue"])
                    continue
                assert v["VarPhaseID"]["eVarPhase"] == "Liquid" and kind["eComponentComposition"] == "Mole fraction"
                i = v["VariableID"]["RegNum"]["nOrgNum"]
                f = Decimal(str(pair["nVarValue"]))
                assert 0 <= f <= 1 and i in ids and x is None
                x = float(f if i == ids[0] else 1 - f)
            if what.startswith("Eutectic"):
                assert x is None and len(ids) == 2
                pressure = None
            else:
                pressure, = pressures
                assert (len(ids) == 1) == (x is None)
            if len(ids) == 1 and pressure in (100, 20000):
                card = anchor.setdefault(keys[ids[0]], {})
                assert str(pressure) not in card
                card[str(pressure)] = pt["PropertyValue"][0]["nPropValue"]
                continue
            points.append(dict(group=r["nPureOrMixtureDataNumber"], row=index,
                               ids=ids, keys=[keys[i] for i in ids], p=pressure, x=x))
    return dict(sha256=stamp, points=points, anchor=anchor)


if __name__ == "__main__":
    data = {name: extract(name) for name in TEST}
    for name, study in data.items():
        rows = study["points"]
        print(name, len(rows), "pure withheld", sum(len(r["keys"]) == 1 for r in rows),
              "endpoints", sum(r["x"] in (0, 1) for r in rows), "anchors", len(study["anchor"]))
    save(Path("quarantine/transfer.json"), data)

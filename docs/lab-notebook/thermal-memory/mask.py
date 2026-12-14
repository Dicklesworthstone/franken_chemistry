"""Run inside a scratch directory with an existing quarantine/ from pressure/intake.py."""
from decimal import Decimal
from hashlib import sha256
import json
from pathlib import Path

STUDIES = {"2014": "j.fluid.2014.01.004", "2016": "j.tca.2016.02.008", "2019": "j.fluid.2019.05.020"}


def read(year):
    raw = Path("quarantine", STUDIES[year] + ".json").read_bytes()
    doc = json.loads(raw)
    assert doc["Citation"]["sDOI"] == "10.1016/" + STUDIES[year]
    return doc, sha256(raw).hexdigest()


def extract(year):
    doc, digest = read(year)
    pure = {c["RegNum"]["nOrgNum"]: dict(formula=c["sFormulaMolec"], key=c["sStandardInChIKey"])
            for c in doc["Compound"]}
    points = []
    for r in doc["PureOrMixtureData"]:
        ids = sorted(c["RegNum"]["nOrgNum"] for c in r["Component"])
        prop, = r["Property"]
        name = prop["Property-MethodID"]["PropertyGroup"]["PhaseTransition"]["ePropName"]
        if len(ids) == 1:
            if "Liquid" not in [a["ePhase"] for a in r["PhaseID"]]:
                continue
            kind, scale = {"Normal melting temperature, K": ("tm_K", 1),
                           "Triple point temperature, K": ("tm_K", 1),
                           "Molar enthalpy of transition or fusion, kJ/mol": ("fusion_J_mol", 1000)}[name]
            point, = r["NumValues"]
            value, = point["PropertyValue"]
            card = pure[ids[0]]
            assert kind not in card
            card[kind] = value["nPropValue"] * scale
            continue
        assert len(ids) == 2 and name in ("Eutectic temperature, K", "Solid-liquid equilibrium temperature, K")
        variables = {v["nVarNumber"]: v for v in r.get("Variable", [])}
        for index, point in enumerate(r["NumValues"]):
            # No mixture phase identity, temperature, uncertainty, or method crosses this boundary.
            x = None
            for pair in point.get("VariableValue", []):
                v = variables[pair["nVarNumber"]]
                kind = v["VariableID"]["VariableType"]
                if kind.get("ePressure") == "Pressure, kPa":
                    continue
                assert kind["eComponentComposition"] == "Mole fraction"
                assert v["VarPhaseID"]["eVarPhase"] == "Liquid" and x is None
                slot = v["VariableID"]["RegNum"]["nOrgNum"]
                assert slot in ids
                f = Decimal(str(pair["nVarValue"]))
                assert 0 <= f <= 1
                x = float(f if slot == ids[0] else 1 - f)
            assert (x is None) == name.startswith("Eutectic")
            points.append(dict(group=r["nPureOrMixtureDataNumber"], row=index, ids=ids, x=x))
    assert all(len(p) == 4 for p in pure.values())
    return dict(sha256=digest, pure=pure, points=points)


if __name__ == "__main__":
    data = {k: extract(k) for k in STUDIES}
    for year, study in data.items():
        rows = study["points"]
        print(year, len(rows), "eutectics", sum(r["x"] is None for r in rows),
              "pure endpoints", sum(r["x"] in (0, 1) for r in rows))
    with Path("quarantine/masked.json").open("x") as f:
        json.dump(data, f, sort_keys=True, allow_nan=False)

"""Compute the molecular holdout. Only the co-component's pure constants may pass from new publications."""
import json
from pathlib import Path
import sys

HERE = Path(__file__).resolve().parent
OLD = HERE.parent
BD = OLD.parents[1] / "delivery" / "BD-554"
sys.path[:0] = [str(OLD), str(BD)]
import thermal_estimates as model
from predict import digest, molar_mass, save
from mask import extract

STUDIES = {"alkane": "j.fluid.2014.04.020", "ester": "j.tca.2017.07.006",
           "acid": "j.tca.2017.12.019", "recovery": "j.tca.2014.05.022"}
PARTNERS = {"alkane": ("C18H38", "RZJRJXONCZWCBN-UHFFFAOYSA-N"),
            "ester": ("C22H44O2", "ULBTUVJTXULMLP-UHFFFAOYSA-N")}
TARGETS = {"alkane": {2: "C"*10+"(=O)O", 3: "C"*12+"(=O)O"},
           "ester": {2: "C"*14+"O"}, "acid": {1: "C"*12+"(=O)O"},
           "recovery": {1: "C"*8+"O"}}
PROPS = {"Normal melting temperature, K": "tm_K",
         "Molar enthalpy of transition or fusion, kJ/mol": "fusion_J_mol",
         "Solid-liquid equilibrium temperature, K": "last_K", "Eutectic temperature, K": "te_K",
         "Eutectic composition: mole fraction": "x1"}


def source(name):
    path = Path("quarantine", STUDIES[name] + ".json")
    doc = json.loads(path.read_bytes())
    assert doc["Citation"]["sDOI"] == "10.1016/" + STUDIES[name]
    return doc, digest(path)


def library():
    locks = json.loads((OLD / "lock.json").read_bytes())
    cards, identities = {}, {}
    for year, ids in [("2019", range(2, 10)), ("2014", (5, 6))]:
        data = extract(year)
        assert data["sha256"] == locks["sources"][year]
        for i in ids:
            p = data["pure"][i]
            formula = p["formula"]
            n = int(formula[1:3])
            key = "C"*n + ("(=O)O" if formula.endswith("O2") else "O")
            assert key not in cards and model.structure(key)[2] == molar_mass(formula)
            cards[key] = model.Solid(molar_mass(formula), p["tm_K"], p["fusion_J_mol"])
            identities[key] = p["key"]
    return cards, identities


def kind(r):
    prop, = r["Property"]
    mid = prop["Property-MethodID"]
    descriptions = [p["ePropName"] for p in mid["PropertyGroup"].values() if isinstance(p, dict)]
    if descriptions == ["Eutectic composition: mole fraction"]:
        assert mid["RegNum"]["nOrgNum"] == 1
    name, = descriptions
    return PROPS[name]


def partner(name, doc, cards):
    if name == "acid":
        return None
    if name == "recovery":
        return cards["C"*10+"O"]
    constants = {}
    for r in doc["PureOrMixtureData"]:
        if [c["RegNum"]["nOrgNum"] for c in r["Component"]] != [1]:
            continue
        k = kind(r)
        assert k in ("tm_K", "fusion_J_mol") and k not in constants
        row, = r["NumValues"]
        value, = row["PropertyValue"]
        constants[k] = value["nPropValue"] * (1000 if k == "fusion_J_mol" else 1)
    mass = 18 * 12.011 + 38 * 1.008 if name == "alkane" else molar_mass(PARTNERS[name][0])
    return model.Solid(mass, **constants)


def predict():
    cards, identities = library()
    inputs, rows = {}, []
    for name in STUDIES:
        doc, inputs[name] = source(name)
        species = {c["RegNum"]["nOrgNum"]: (c["sFormulaMolec"], c["sStandardInChIKey"])
                   for c in doc["Compound"]}
        if name in PARTNERS:
            assert species[1] == PARTNERS[name]
        if name == "recovery":
            assert species[1][0] == "C8H18O" and species[2][1] == identities["C"*10+"O"]
        other = partner(name, doc, cards)
        for i, key in TARGETS[name].items():
            if name != "recovery":
                assert species[i][1] == identities[key]
            training = {k: v for k, v in cards.items() if k != key}
            result = model.chain_card(key, training)
            for r in doc["PureOrMixtureData"]:
                ids = sorted(c["RegNum"]["nOrgNum"] for c in r["Component"])
                if i not in ids or (name == "recovery" and ids != [1, 2]):
                    continue
                k = kind(r)
                for index, pt in enumerate(r["NumValues"]):
                    x = None
                    if k == "last_K":
                        var, = r["Variable"]
                        value, = pt["VariableValue"]
                        assert var["VarPhaseID"]["eVarPhase"] == "Liquid"
                        assert var["nVarNumber"] == value["nVarNumber"]
                        v = var["VariableID"]
                        x = value["nVarValue"]
                        assert 0 <= x <= 1
                        if x in (0, 1):
                            continue
                        if name == "ester":
                            assert v["VariableType"]["eComponentComposition"] == "Mass fraction"
                            assert v["RegNum"]["nOrgNum"] == 2
                            a, b = (1 - x) / other.g_mol, x / result["card"]["g_mol"]
                            x = a / (a + b)
                        else:
                            assert v["VariableType"]["eComponentComposition"] == "Mole fraction"
                            assert v["RegNum"]["nOrgNum"] == 1
                    row = dict(study=name, group=r["nPureOrMixtureDataNumber"], row=index, kind=k, target=key)
                    for tag in ("card", "nearest"):
                        target = model.Solid(**result[tag])
                        pair = (target, other) if i == 1 else (other, target)
                        if k == "last_K":
                            y = model.binary(pair, x)
                        elif k in ("te_K", "x1"):
                            y = model.invariant(pair)[int(k == "x1")]
                        else:
                            y = result[tag][k]
                        row[tag] = y
                    rows.append(row)
    return model.report(inputs=inputs, rows=rows)


if __name__ == "__main__":
    if not __debug__:
        raise ValueError("Use Python with assertion checks enabled")
    report = predict()
    save(Path("cold.json"), report)
    print(len(report["rows"]), digest(Path("cold.json")))

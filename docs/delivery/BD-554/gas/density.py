"""New holdout after sound-speed reveal. Use identical PR code, no changes to input constants.

Real gas density primary, ideal gas density control. Same engineering screens as
the sound trial. Require mean absolute relative error <=1%, 90% within 2% and
beat ideal per paper. For p <=1 MPa require mean <=0.5%, 90% within 1%.
"""
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from inputs import check, verified
import forecast

RECORDS = {
    "acs.jced.6b00687": ("46448e12bbe8e6c4fa40de6cdf5c242bd36315db17e691cda4b1aa7d0c6c8bfb", 57),
    "acs.jced.5b00625": ("d34e32dac7deb92394bf5d716a63c12c66d944fa2aa1b6736021f96717a83666", 150),
    "acs.jced.6b00120": ("b9a509d477f367cd02d2cb2b7eb1912b496127cb17f8edb242266ffa5d26ff62", 38),
}


def source(key):
    digest, n = RECORDS[key]
    data = json.loads(verified(Path("quarantine", key+".json"), digest))
    group, = data["PureOrMixtureData"]
    prop, = group["Property"]
    field = prop["Property-MethodID"]["PropertyGroup"]["VolumetricProp"]
    check(field["ePropName"] == "Mass density, kg/m3" and prop["PropPhaseID"]["ePropPhase"] == "Gas",
          "Wrong density property")
    check(len(group["NumValues"]) == n, "Missing rows")
    names = {s["RegNum"]["nOrgNum"]: s["sFormulaMolec"] for s in data["Compound"]}
    check(names.keys() == {s["RegNum"]["nOrgNum"] for s in group["Component"]}, "Wrong components")
    return names, group


def point(names, group, row):
    variables = {v["nVarNumber"]: v["VariableID"] for v in group["Variable"]}
    x = {}
    for c in group.get("Constraint", []):
        field = c["ConstraintID"]
        check(field["ConstraintType"]["eComponentComposition"] == "Mole fraction", "Wrong basis")
        x[names[field["RegNum"]["nOrgNum"]]] = c["nConstraintValue"]
    p, t = None, None
    for v in row["VariableValue"]:
        val = v["nVarValue"]
        field = variables[v["nVarNumber"]]
        unit = field["VariableType"]
        if unit.get("ePressure") == "Pressure, kPa":
            p = 1000*val
        elif unit.get("eTemperature") == "Temperature, K":
            t = val
        else:
            check(unit["eComponentComposition"] == "Mole fraction", "Wrong variable")
            x[names[field["RegNum"]["nOrgNum"]]] = val
    last, = set(names.values()) - x.keys()
    x[last] = round(1-sum(x.values()), 12)
    check(t > 0 and p > 0 and min(x.values()) > 0, "Invalid state")
    return tuple(sorted(x.items())), t, p


def project():
    result = {}
    for key in RECORDS:
        names, group = source(key)
        rows = group["NumValues"]
        projection = sorted({point(names, group, row) for row in rows})
        redacted = [dict(VariableValue=row["VariableValue"]) for row in reversed(rows)]
        check(projection == sorted({point(names, dict(group, NumValues=redacted), row) for row in redacted}),
              "Input changed on redaction")
        result[key] = projection
    return result


def predict(cards, design):
    mass = {k: (d["lo"]+d["hi"])/2000 for k, d in cards["masses"].items()}
    result = {}
    for key, rows in design.items():
        output = []
        for mix, t, p in rows:
            x = dict(mix)
            model = forecast.state(x, t, mass, p=p)
            ideal = p*sum(mass[i]*x[i] for i in x)/(forecast.R*t)
            output.append(dict(pr=model["rho"], ideal=ideal))
        result[key] = output
    return dict(colour="Estimated", admitted=False, grants=[], predictions=result)


if __name__ == "__main__":
    check(sys.argv[1:] in (["project"], ["predict"]), "Use project or predict")
    result = project() if sys.argv[1] == "project" else predict(
        json.loads(Path("mass.json").read_bytes()), json.loads(Path("densities.json").read_bytes()))
    print(json.dumps(result, sort_keys=True, allow_nan=False))

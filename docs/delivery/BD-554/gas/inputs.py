"""Project only gas composition, T and pressure. All other raw fields stay in private storage."""
from copy import deepcopy
from hashlib import sha256
import json
from pathlib import Path
from random import Random

ARCHIVE = {
    "acs.jced.6b00720": ("b27021a6a86df6eee433d6b658de8f3267f04e4c57f81ebcce13f4221634b0c6", 211),
    "j.jct.2016.03.036": ("b54a2abcdde5ec70f1cb92b1f6637840bcb28a21467c152070c7738bce6af626", 149),
    "j.jct.2019.07.011": ("fde352b49284cd246f4e4830ca9d88925924025a7fbf9e21b13f00539b1aa14d", 223),
}


def check(test, message):
    if not test:
        raise ValueError(message)


def verified(path, expected):
    raw = path.read_bytes()
    check(sha256(raw).hexdigest() == expected, f"Changed bytes in {path}")
    return raw


def sources():
    return {key: json.loads(verified(Path("quarantine", key+".json"), h))
            for key, (h, _) in ARCHIVE.items()}


def records(doc):
    names = {s["RegNum"]["nOrgNum"]: s["sFormulaMolec"] for s in doc["Compound"]}
    for group in doc["PureOrMixtureData"]:
        prop, = group["Property"]
        field = prop["Property-MethodID"]["PropertyGroup"]["RefractionSurfaceTensionSoundSpeed"]
        check(field["ePropName"] == "Speed of sound, m/s" and prop["PropPhaseID"]["ePropPhase"] == "Gas",
              "Wrong observable")
        species = {names[s["RegNum"]["nOrgNum"]] for s in group["Component"]}
        variables = {v["nVarNumber"]: v["VariableID"] for v in group["Variable"]}
        for row in group["NumValues"]:
            conditions = [(v["ConstraintID"], v["nConstraintValue"], "ConstraintType")
                          for v in group.get("Constraint", [])]
            conditions.extend((variables[v["nVarNumber"]], v["nVarValue"], "VariableType")
                              for v in row["VariableValue"])
            fractions, t, pressure = {}, None, None
            for field, value, kind in conditions:
                unit = field[kind]
                if unit.get("eTemperature") == "Temperature, K":
                    t = value
                elif unit.get("ePressure") == "Pressure, kPa":
                    pressure = value*1000
                elif unit.get("eComponentComposition") == "Mole fraction":
                    fractions[names[field["RegNum"]["nOrgNum"]]] = value
                else:
                    check(unit.get("eMiscellaneous") == "Frequency, MHz", "Unknown design field")
            last, = species - fractions.keys()
            fractions[last] = round(1-sum(fractions.values()), 12)
            check(fractions.keys() == species and min(fractions.values()) > 0 and t > 0 and pressure > 0,
                  "Invalid composition or state")
            yield (tuple(sorted(fractions.items())), t, pressure), row


def project(docs):
    design = {}
    for key, doc in docs.items():
        coords = [pt for pt, _ in records(doc)]
        check(len(coords) == ARCHIVE[key][1], "Wrong denominator")
        design[key] = sorted(set(coords))
    return design


def masked():
    docs = sources()
    design = project(docs)
    scrambled = deepcopy(docs)
    rng = Random(712)
    for doc in scrambled.values():
        doc["Citation"] = None
        rng.shuffle(doc["PureOrMixtureData"])
        for group in doc["PureOrMixtureData"]:
            rng.shuffle(group["NumValues"])
            for row in group["NumValues"]:
                row["PropertyValue"] = None
    check(project(scrambled) == design, "Outcome or order leakage")
    return design


if __name__ == "__main__":
    print(json.dumps(masked(), sort_keys=True, allow_nan=False))

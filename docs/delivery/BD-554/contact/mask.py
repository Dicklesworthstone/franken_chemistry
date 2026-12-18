"""Extract controls or anonymized design coordinates only, from pinned private records."""
from copy import deepcopy
from itertools import combinations
import json
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[3] / "lab-notebook/thermal-memory/extension"))
from crystal_score import activity_inputs, pinned
from lattice_trial import SLE, component_ids, property_name

ACID, SPLIT, SALT = "je500684w", "j.tca.2009.06.012", "je9010932"
SOURCES = {
    ACID: "f8e2beae071461d15aaa495b243e8d25b63a26ef54c9a667d3325503f7fc6dc7",
    SPLIT: "8c2213741c0a3d81e01d6fbc09b0913b06c4529abb574e5691f3c5c4086077b9",
    SALT: "13091398547182d24d5f4b6ddae9092651e223ee54b5c3dd5ebe25153e799b4a",
}
PAIRS = {ACID: [(1, 2), (1, 3), (1, 4), (2, 5), (3, 5), (4, 5)],
         SPLIT: [(1, 2)], SALT: list(combinations(range(1, 6), 2))}
N = {ACID: 99, SPLIT: 14, SALT: 90}


def sources():
    return {k: json.loads(pinned(Path("quarantine", k + ".json"), digest))["PureOrMixtureData"]
            for k, digest in SOURCES.items()}


def value(row):
    field, = row["PropertyValue"]
    return field["nPropValue"]


def fraction(group, row):
    var, = group["Variable"]
    measurement, = row["VariableValue"]
    focus = var["VariableID"]
    assert focus["VariableType"]["eComponentComposition"] == "Mole fraction"
    return orient(group, focus, measurement["nVarValue"])


def orient(group, field, x):
    i, j = component_ids(group)
    component = field["RegNum"]["nOrgNum"]
    assert component in (i, j) and 0 <= x <= 1
    return x if component == i else round(1-x, 12)


def extract(records, design):
    output = {}
    for key, groups in records.items():
        temperatures, heats = {}, {}
        coords = set()
        for group in groups:
            prop, pair = property_name(group), component_ids(group)
            if len(pair) == 1 and not design:
                row, = group["NumValues"]
                if prop == "Normal melting temperature, K":
                    temperatures[pair[0]] = value(row)
                elif prop == "Molar enthalpy of transition or fusion, kJ/mol":
                    heats[pair[0]] = 1000 * value(row)
            elif prop == SLE and (design or key == ACID):
                assert pair in PAIRS[key]
                for row in group["NumValues"]:
                    x = fraction(group, row)
                    if not design and x in (0, 1):
                        i = pair[0 if x == 1 else 1]
                        assert temperatures.setdefault(i, value(row)) == value(row)
                    elif design and 0 < x < 1:
                        coords.add((*pair, x))
        if design:
            output[key] = sorted(coords)
        else:
            ids = sorted({i for pair in PAIRS[key] for i in pair})
            assert sorted(temperatures) == ids and sorted(heats) == ([] if key == SALT else ids)
            output[key] = dict(pairs=PAIRS[key], tm=temperatures, heat=heats)
    if not design:
        output[ACID]["parameters"] = activity_inputs(
            dict(CH3="[1]CH2", CH2="[1]CH2", CH="[1]CH2", C="[1]CH2", COOH="[20]COOH"))
    return output


def poison(records):
    """Destroy all response fields except allowed pure controls. Also scramble group and row order."""
    altered = deepcopy(records)
    for key, groups in altered.items():
        groups.reverse()
        for group in groups:
            if len(component_ids(group)) == 1:
                continue
            group["NumValues"].reverse()
            group["Phase"] = None
            group["Property"][0]["PropPhaseID"] = None
            for row in group["NumValues"]:
                if key == ACID and property_name(group) == SLE and fraction(group, row) in (0, 1):
                    continue
                row["PropertyValue"] = None
    return altered


if __name__ == "__main__":
    if not __debug__ or sys.argv[1:] not in (["pure"], ["design"]):
        raise SystemExit("Run without -O and choose pure or design.")
    records = sources()
    design = sys.argv[1] == "design"
    inputs = extract(records, design)
    assert inputs == extract(poison(records), design)
    print(json.dumps(inputs, allow_nan=False, sort_keys=True))
